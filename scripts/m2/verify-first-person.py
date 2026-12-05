"""Compare packaged first-person silhouettes and colors against Java 26.3."""

import argparse
import hashlib
import json
from math import pi
from pathlib import Path
import runpy
from statistics import mean
import subprocess
import zlib

from PIL import Image


ROOT = Path(__file__).resolve().parents[2]
BENCHMARK = ROOT / "scripts/benchmark-macos.py"
execute = runpy.run_path(str(BENCHMARK))["execute"]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def silhouette(image):
    pixels = image.convert("RGB").load()
    return {(x, y) for y in range(470, image.height)
            for x in range(740 if y < 640 else 850, image.width)
            if pixels[x, y][1] > 18 and pixels[x, y][2] * 2 >= pixels[x, y][1]}


def bounds(points):
    return [min(x for x, _ in points), min(y for _, y in points),
            max(x for x, _ in points), max(y for _, y in points)] if points else None


def check(binary, output, java, name, held, check_light, check_item_color):
    south = name.endswith("-south")
    if south:
        layout = [[[x, y, z], "AmberConcrete" if z == 82 else "Air"]
                  for y in range(42, 51) for x in range(73, 83) for z in range(80, 83)]
    else:
        layout = [[[80, y, z], "AmberConcrete"] for y in range(42, 51) for z in range(75, 85)]
    payload = json.dumps({
        "format": 5, "seed": 42, "generator": 1,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": pi / 2 if south else 0, "pitch": 0, "flying": True},
        "hotbar": {"blocks": [held] + ["Air"] * 8, "selected": 0},
        "edits": layout,
    }, separators=(",", ":")).encode()
    fixture = output / f"{name}-fixture.json"
    fixture.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(payload):08x}\n".encode() + payload)
    sample = output / name
    if not execute(binary, sample, "first-person-reference", 3, 2, fixture, check_gpu=True):
        return {"status": "failed", "error": "Native game replay failed"}
    reference = java / f"{name}.png"
    frame = sample / "frame.ppm"
    compare_color = (check_light and held == "Air") or (check_item_color and held == "Stone")
    light_reference = java / f"{name}-light.png" if compare_color and not south else reference
    with (Image.open(reference) as original, Image.open(frame) as current,
          Image.open(light_reference) as light):
        if original.size != (1140, 720) or current.size != original.size:
            return {"status": "failed", "error": "Expected two 1140 x 720 frames"}
        java_pixels, rust_pixels = silhouette(original), silhouette(current)
        coverage = len(java_pixels & rust_pixels) / len(java_pixels | rust_pixels) if java_pixels else 0
        comparison = Image.new("RGB", (1140, 640))
        for index, image in enumerate((light, current)):
            comparison.paste(image.resize((570, 360)), (index * 570, 0))
            comparison.paste(image.crop((700, 460, 1140, 720)), (index * 570 + 65, 380))
        comparison.save(output / f"{name}-comparison.png")
        passed = coverage >= 0.98 and bounds(java_pixels) == bounds(rust_pixels)
        result = {"overlap": coverage, "java_bounds": bounds(java_pixels), "rust_bounds": bounds(rust_pixels),
                  "java_frame_sha256": digest(reference), "rust_frame_sha256": digest(frame)}
        if compare_color:
            common = silhouette(light) & rust_pixels
            interior = {(x, y) for x, y in common
                        if all((x + dx, y + dy) in common for dx, dy in
                               ((-1, 0), (0, -1), (1, 0), (0, 1)))}
            light_rgb, current_rgb = light.convert("RGB"), current.convert("RGB")
            differences = (abs(java_value - rust_value) for pixel in interior
                           for java_value, rust_value in
                           zip(light_rgb.getpixel(pixel), current_rgb.getpixel(pixel)))
            error = mean(differences) if interior else 255
            item = "arm" if held == "Air" else "item"
            result.update({f"{item}_pixels_compared": len(interior),
                           f"{item}_rgb_mean_absolute_error": error,
                           "java_unvignetted_frame_sha256": digest(light_reference)})
            passed = passed and len(interior) > 30_000 and error <= 2.0
        result["status"] = "passed" if passed else "failed"
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("--check-light", action="store_true")
    parser.add_argument("--check-item-color", action="store_true")
    args = parser.parse_args()
    if not args.output.resolve().is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    args.output.mkdir()
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    java_result = args.java / "result.json"
    java = json.loads(java_result.read_bytes())
    scenes = [("empty", "Air"), ("stone", "Stone")]
    frames = ["empty", "stone"]
    if args.check_light:
        frames.extend(("empty-light", "empty-south"))
        scenes.append(("empty-south", "Air"))
    if args.check_item_color:
        frames.extend(("stone-light", "stone-south"))
        scenes.append(("stone-south", "Stone"))
    if java["status"] != "passed" or any(
        digest(args.java / f"{name}.png") != java["frame_sha256"][name] for name in frames
    ):
        raise ValueError("A passing Java capture with matching frame hashes is required")
    cases = {name: check(binary, args.output, args.java, name, held, args.check_light, args.check_item_color)
             for name, held in scenes}
    passed = all(case["status"] == "passed" for case in cases.values())
    result = {"status": "passed" if passed else "failed", "cases": cases,
              "binary_sha256": digest(binary), "source_sha256": digest(args.source_manifest),
              "java_result_sha256": digest(java_result), "script_sha256": digest(Path(__file__))}
    (args.output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
