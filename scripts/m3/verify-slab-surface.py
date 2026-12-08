"""Compare the same half-slab face before and after a neighboring lamp changes."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sky-light.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))
STAGES = ("bottom_dark", "bottom_lit", "bottom_dark_again", "top_lit", "top_dark")


def write_fixture(path):
    edits = {}
    for x in range(78, 85):
        for y in range(-27, -22):
            for z in range(83, 88):
                interior = 78 < x < 84 and -27 < y < -23 and 83 < z < 87
                edits[x, y, z] = "Air" if interior else "Stone"
    state = {
        "format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        "pose": {
            "feet": [82.5, -26., 85.5], "yaw": 3.14159265, "pitch": -.20943951, "flying": False,
        },
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def measure(path, stage):
    with Image.open(path) as image:
        width, height = image.size
        top, bottom = (26, 32) if stage.startswith("top") else (53, 58)
        # Both regions lie inside the front of the slab, left of the crosshair.
        bounds = (width * 43 // 100, height * top // 100, width * 47 // 100, height * bottom // 100)
        crop = image.convert("L").crop(bounds)
        counts = crop.histogram()
        return {
            "roi_pixels": bounds,
            "mean_luminance": sum(level * count for level, count in enumerate(counts)) / crop.width / crop.height,
            "sha256": digest(path),
        }


def changed_with_light(frames):
    luma = {name: data["mean_luminance"] for name, data in frames.items()}
    return (
        luma["bottom_lit"] > 3 * max(luma["bottom_dark"], luma["bottom_dark_again"])
        and luma["top_lit"] > 3 * luma["top_dark"]
        and min(luma["bottom_lit"], luma["top_lit"]) > 30
        and abs(luma["bottom_dark"] - luma["bottom_dark_again"]) < 2
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    if not all(path.is_relative_to(ROOT / "dist") for path in (app, out)):
        parser.error("Use a local test package and fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    save = out / "world.json"
    write_fixture(save)
    config = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(out), "RUSTCRAFT_M0_SCENE": "slab-surface",
        "RUSTCRAFT_M0_WARMUP": "2", "RUSTCRAFT_M0_SECONDS": "4", "RUSTCRAFT_M0_LOG": "1",
    }
    result = {
        "status": "failed", "command": sys.argv, "environment": config, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "java_result_sha256": digest(args.java),
        "script_sha256": digest(Path(__file__)), "protected_before": protected(), "fixture_sha256": digest(save),
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_bytes())
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert java["client_sha256"] == digest(client)
        assert java["log_sha256"] == digest(args.java.with_name("process.log"))
        reference = {
            name: json.loads(levels) for name, levels in re.findall(
                r"M1_CASE slab_surface_(\w+) passed (\[.*\])", "\n".join(java["cases"]))
        }
        java_frames = {name: measure(args.java.with_name(f"{name}.png"), name) for name in STAGES}
        assert all(data["sha256"] == java["frame_sha256"][f"{name}.png"] for name, data in java_frames.items())
        result["java_frames"] = java_frames
        assert changed_with_light(java_frames), java_frames
        env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        log = out / "process.log"
        with log.open("wb") as stream:
            process = subprocess.run([binary], env=env | config, stdout=stream,
                                     stderr=subprocess.STDOUT, timeout=35, check=False)
        contents = log.read_text()
        result.update(returncode=process.returncode, log_sha256=digest(log))
        assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
        assert "quit reason=benchmark saved=true" in contents
        rows = re.findall(r"(?m)^M3_SLAB_SURFACE (\d+) (\[.*\])$", contents)
        assert [int(stage) for stage, _ in rows] == list(range(len(STAGES)))
        result["rust_levels"] = {name: json.loads(levels) for name, (_, levels) in zip(STAGES, rows)}
        assert result["rust_levels"] == reference
        frames = {}
        for name in STAGES:
            frame = out / f"{name}.png"
            with Image.open(frame.with_suffix(".ppm")) as image:
                image.save(frame)
            frames[name] = measure(frame, name)
        result["rust_frames"] = frames
        header, body = save.read_bytes().split(b"\n", 1)
        assert header == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
        assert digest(save.with_suffix(".bak")) == result["fixture_sha256"]
        result["output_sha256"] = digest(save)
        assert changed_with_light(frames), frames
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != result["protected_before"]:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
