"""Verify cave lamp and torch lighting, including reopening during lamp shutoff."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sky-light.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))
STAGES = ("dark", "lamp", "stone", "glass", "both", "pending", "torch", "off")


def fixture(path):
    edits = {(x, y, z): "Air" if z == 79 and (
        y == -18 and 79 <= x <= 97 or x == 82 and -20 < y < -16
    ) else "Stone" for x in range(77, 99) for y in range(-20, -15) for z in range(78, 81)}
    edits[(79, -18, 79)] = "RedstoneLamp"
    state = {"format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
             "pose": {"feet": [82.5, -19., 79.5], "yaw": 3.14159265, "pitch": -.04, "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    app = args.app.resolve()
    if not out.is_relative_to(ROOT / "dist") or not app.is_relative_to(ROOT / "dist"):
        parser.error("Use an isolated package and a fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "java_result_sha256": digest(args.java),
              "script_sha256": digest(Path(__file__)), "protected_before": before, "cases": {}}
    original = out / "fixture.json"
    fixture(original)
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_bytes())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert java["log_sha256"] == digest(args.java.with_name("process.log"))
        expected = {row.split(" ", 3)[1].removeprefix("lamp_light_"): json.loads(row.split(" passed ")[1])
                    for row in java["cases"]}
        expected["pending"] = expected["both"]
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        for case, stages, source in (("full", STAGES, original), ("checkpoint", STAGES[:6], original),
                                     ("resume", STAGES[6:], out / "checkpoint/world.json")):
            directory = out / case
            directory.mkdir()
            save = directory / "world.json"
            shutil.copyfile(source, save)
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(directory),
                      "RUSTCRAFT_M0_SCENE": f"lamp-light-{case}", "RUSTCRAFT_M0_SECONDS": "4",
                      "RUSTCRAFT_M0_WARMUP": "2", "RUSTCRAFT_M0_LOG": "1"}
            log = directory / "process.log"
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=environment | config, stdout=stream,
                                         stderr=subprocess.STDOUT, timeout=35, check=False)
            contents = log.read_text()
            samples = re.findall(r"(?m)^M3_LAMP_LIGHT (\w+) (\d+) (\[.*\])$", contents)
            result["cases"][case] = {"environment": config, "log_sha256": digest(log),
                                     "input_sha256": digest(source), "output_sha256": digest(save),
                                     "samples": samples, "returncode": process.returncode}
            assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=benchmark saved=true" in contents
            assert [stage for stage, *_ in samples] == list(stages)
            for stage, remaining, levels in samples:
                assert json.loads(levels) == expected[stage], (stage, levels, expected[stage])
                assert int(remaining) == int(stage == "pending")
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
            assert state["pose"]["feet"] == [82.5, -19., 79.5]
            assert digest(save.with_suffix(".bak")) == digest(source)
            if case == "checkpoint":
                assert state["lamp_ticks"] == [{"point": [79, -18, 79], "remaining": 1}]
            else:
                assert not state.get("lamp_ticks")
        assert (out / "full/world.json").read_bytes() == (out / "resume/world.json").read_bytes()
        frames = {}
        for name in ("dark", "powered", "stone", "glass", "off"):
            source = out / "full" / f"lamp-{name}.ppm"
            with Image.open(source) as image:
                width, height = image.size
                interior = image.convert("L").crop((width // 4, height // 4, width * 3 // 4, height * 3 // 4))
                counts = interior.histogram()
                brightness = sum(value * count for value, count in enumerate(counts)) / interior.width / interior.height
                image.save(source.with_suffix(".png"))
            frames[name] = {"brightness": brightness, "sha256": digest(source.with_suffix(".png"))}
        result["frames"] = frames
        assert min(frames[name]["brightness"] for name in ("powered", "glass")) > 2 * max(
            frames[name]["brightness"] for name in ("dark", "stone", "off"))
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != before:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
