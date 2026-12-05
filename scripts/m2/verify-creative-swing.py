"""Render creative attacks in an isolated signed macOS world and verify the save."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import zlib

from PIL import Image, ImageChops


ROOT = Path(__file__).resolve().parents[2]
BENCHMARK = ROOT / "scripts/benchmark-macos.py"
RENDER_PATH = runpy.run_path(str(BENCHMARK))["execute"]
FRAMES = ("hit", "rest", "miss", "cleared")


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def run(binary, output, held, phases):
    output.mkdir()
    fixture = output / "fixture.json"
    body = json.dumps({
        "format": 5, "seed": 42, "generator": 1,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": 0, "pitch": 0, "flying": True},
        "hotbar": {"blocks": [held] + ["Air"] * 8, "selected": 0},
        "edits": [[[79, 46, 79], "Stone"], [[82, 46, 80], "AmberConcrete"]],
    }, separators=(",", ":")).encode()
    fixture.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(body):08x}\n".encode() + body)
    before = sha256(fixture)
    result = {"status": "failed", "fixture_sha256": before}
    replay = output / "replay"
    try:
        if not RENDER_PATH(binary, replay, "creative-swing", 4, 2, fixture,
                           check_gpu=True, expected_edits={(79, 46, 79): "Air"}):
            raise ValueError("Creative swing did not exit with the expected world edit")
        log = (replay / "process.log").read_text()
        edits = re.findall(r"^swing_edit .+$", log, re.MULTILINE)
        if edits != ["swing_edit [79, 46, 79] Air"]:
            raise ValueError(f"Expected one hit edit and no miss edits: {edits}")
        progress = {int(tick): float(phase) for tick, phase in re.findall(
            r"^swing_tick=(\d+) progress=([\d.]+)$", log, re.MULTILINE)}
        if set(progress) != set(range(1, 75)):
            raise ValueError("Incomplete fixed-step trace")
        expected = dict.fromkeys(progress, 0)
        for start in (11, 56):
            expected.update(enumerate(phases, start))
        for tick, observed in progress.items():
            if abs(observed - expected[tick]) > 0.000001:
                raise ValueError(f"Tick {tick} produced swing progress {observed}")
        images = {phase: Image.open(replay / f"swing-{phase}.ppm").convert("RGB") for phase in FRAMES}
        width, height = images["rest"].size
        region = (width // 2, height * 2 // 3, width, height - 54)
        crops = {phase: frame.crop(region) for phase, frame in images.items()}
        differences = {}
        for phase in ("hit", "miss", "cleared"):
            difference = ImageChops.difference(crops["rest"], crops[phase]).convert("L")
            histogram = difference.histogram()
            differences[phase] = sum(histogram[12:])
        result["changed_pixels_in_item_region"] = differences
        if min(differences["hit"], differences["miss"]) < 500 or differences["cleared"] > 40:
            raise ValueError(f"Unexpected first-person region changes: {differences}")
        contact = Image.new("RGB", (width, height))
        for index, phase in enumerate(("rest", "hit", "cleared", "miss")):
            contact.paste(images[phase].resize((width // 2, height // 2)),
                          (index % 2 * (width // 2), index // 2 * (height // 2)))
        contact.save(output / "comparison.png")
        reopened = output / "reopen"
        save = replay / "world.json"
        if not RENDER_PATH(binary, reopened, "static", 3, 2, save, check_gpu=True):
            raise ValueError("Independent save reopen failed")
        if before != sha256(fixture) or sha256(save) != sha256(reopened / "world.json"):
            raise ValueError("Fixture or independently reopened save changed")
        result.update(status="passed", edits=edits, trace_ticks=len(progress), item_region=list(region),
                      save_sha256=sha256(save), reopen_sha256=sha256(reopened / "world.json"),
                      frames_sha256={phase: sha256(replay / f"swing-{phase}.ppm") for phase in FRAMES})
    except (OSError, ValueError) as error:
        result["error"] = str(error)
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    if not args.output.resolve().is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    args.output.mkdir()
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    java = json.loads(args.java_result.read_text())
    prefix = "M1_CASE swing_frame_phase passed "
    phases = [json.loads(case.removeprefix(prefix)) for case in java["cases"] if case.startswith(prefix)]
    if java["status"] != "passed" or len(phases) != 1 or len(phases[0]) != 8:
        raise ValueError("A passing Java 26.3 swing trace is required")
    cases = {held: run(binary, args.output / held.lower(), held, phases[0]) for held in ("Stone", "Air")}
    passed = all(case["status"] == "passed" for case in cases.values())
    report = {"status": "passed" if passed else "failed", "cases": cases,
              "binary_sha256": sha256(binary), "source_manifest_sha256": sha256(args.source_manifest),
              "java_result_sha256": sha256(args.java_result), "java_tick_phases": phases[0],
              "harness_sha256": sha256(Path(__file__)), "benchmark_sha256": sha256(BENCHMARK)}
    (args.output / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
