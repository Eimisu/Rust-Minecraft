"""Replay food particles in a macOS test app using disposable world files."""

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import zlib

from PIL import Image, ImageChops


ROOT = Path(__file__).resolve().parents[2]
TRACE = re.compile(r"^M3_EATING tick=(\d+) progress=([\d.]+) particles=(\d+) matching=(\d+)$", re.M)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected_world():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: sha256(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def run(binary, output, item, food, release, bursts, record):
    output.mkdir()
    save = output / "world.json"
    edits = [([x, y, z], "Stone" if y == 44 else "Air")
             for x in range(75, 84) for y in range(44, 51) for z in range(76, 84)]
    edits.extend(([x, y, 76], "Stone") for x in range(75, 84) for y in range(45, 51))
    state = {
        "format": 33, "seed": 42, "generator": 1, "edits": edits,
        "pose": {"feet": [77.5, 45., 79.5], "yaw": -math.pi / 2, "pitch": 0., "flying": False},
        "hotbar": {"blocks": [item] + ["Air"] * 8, "selected": 0, "hotbar_counts": [2] + [0] * 8},
        "vitals": {"health": 20.0, "air": 300, "drowning": 0, "fall": 0.0},
        "hunger": {"food": food, "saturation": 0.0, "exhaustion": 0.0, "timer": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    fixture = output / "fixture.json"
    fixture.write_bytes(f"RUSTCRAFT 33 {zlib.crc32(body):08x}\n".encode() + body)
    save.write_bytes(fixture.read_bytes())
    options = save.with_suffix(".json.options.json")
    options.write_text('{"survival":true,"gui_scale":2,"foliage_motion":"off"}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
        "RUSTCRAFT_M0_SCENE": "survival-eat-release" if release else "survival-eat-bread",
        "RUSTCRAFT_M0_WARMUP": "1", "RUSTCRAFT_M0_SECONDS": "3",
        "RUSTCRAFT_M0_OUTPUT": str(output), "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = output / "process.log"
    record.update(environment=overrides, fixture_sha256=sha256(fixture), status="failed")
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=20)
    saved = log.read_text()
    record.update(returncode=process.returncode, log_sha256=sha256(log))
    assert process.returncode == 0
    assert "world_loaded existing=true recovered=false" in saved
    assert "quit reason=benchmark saved=true" in saved
    rows = [(int(tick), float(progress), int(count), int(matching))
            for tick, progress, count, matching in TRACE.findall(saved)]
    assert [row[0] for row in rows] == list(range(1, 42)), rows
    expected = {tick: count for tick, count in bursts
                if food < 20 and (not release or tick <= 14)}
    for tick, progress, count, matching in rows:
        # A fragment is visible on the emission tick and for eight following ticks.
        assert count == matching == sum(expected.get(age, 0) for age in range(tick - 8, tick + 1)), rows
        held = tick <= (14 if release else 31) and food < 20
        assert abs(progress - (tick / 32 if held else 0.0)) < 0.001, rows
    snapshot = json.loads(save.read_bytes().split(b"\n", 1)[1])
    finished = food < 20 and not release
    assert snapshot["hotbar"].get("hotbar_counts", [1])[0] == (1 if finished else 2)
    if finished:
        assert snapshot["hunger"]["food"] == (17 if item == "Bread" else 16)
        assert math.isclose(snapshot["hunger"]["saturation"], 6. if item == "Bread" else 2.4)
    record.update(status="passed", emitted=expected, save_sha256=sha256(save), trace=rows)


def verify_frames(output, complete, control):
    frames = {}
    for phase in ("before", "chew", "particles", "near-end", "cleared"):
        path = complete / f"eating-{phase}.ppm"
        with Image.open(path) as frame:
            frames[phase] = frame.convert("RGB")
    with Image.open(control / "eating-particles.ppm") as control_burst, \
            Image.open(control / "eating-cleared.ppm") as control_clear:
        steady = ImageChops.difference(control_burst.convert("RGB"), control_clear.convert("RGB"))
    width, height = frames["particles"].size
    rect = (width // 2, int(height * .50), int(width * .83), int(height * .85))
    active = ImageChops.difference(frames["particles"], frames["cleared"]).crop(rect)
    peak = active.convert("L").point(lambda value: 255 if value >= 45 else 0)
    control_peak = steady.crop(rect).convert("L").point(lambda value: 255 if value >= 45 else 0)
    visible = peak.histogram()[255]
    background = control_peak.histogram()[255]
    assert visible >= 100 and background == 0, (visible, background)
    sheet = Image.new("RGB", (active.width * 3, active.height))
    for number, phase in enumerate(("chew", "particles", "cleared")):
        sheet.paste(frames[phase].crop(rect), (number * active.width, 0))
    sheet.save(output / f"{complete.name}-particles.png")
    return {
        "sample_region": rect, "visible_pixels_at_completion": visible,
        "control_pixels": background, "changed_region": peak.getbbox(),
        "frame_sha256": {phase: sha256(complete / f"eating-{phase}.ppm") for phase in frames},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected_world()
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": sha256(binary),
               "java_result_sha256": sha256(args.java_result), "script_sha256": sha256(Path(__file__)),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        for case, item, food, release in (("bread", "Bread", 12, False), ("apple", "Apple", 12, False),
                                          ("released", "Bread", 12, True), ("full", "Bread", 20, False)):
            prefix = f"M1_CASE food_particles_{item.lower()} passed "
            (counts,) = [json.loads(line.removeprefix(prefix)) for line in java["cases"]
                         if line.startswith(prefix)]
            bursts = list(zip(counts[::2], counts[1::2], strict=True))
            record = receipt["cases"][case] = {}
            run(binary, output / case, item, food, release, bursts, record)
        receipt["pixels"] = {case: verify_frames(output, output / case, output / "full")
                             for case in ("bread", "apple")}
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected_world()
        if receipt["protected_after"] != before:
            receipt["status"] = "failed"
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(receipt["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
