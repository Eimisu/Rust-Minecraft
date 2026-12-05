"""Verify signed macOS particle replays against the local Java 26.3 baseline."""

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
execute = runpy.run_path(str(BENCHMARK))["execute"]


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def run(binary, output, scene, expected_count):
    output.mkdir()
    fixture = output / "fixture.json"
    target = (79, 46, 79)
    backdrop = {(83, y, z): "AmberConcrete" for y in range(44, 50) for z in range(77, 83)}
    body = json.dumps({
        "format": 5, "seed": 42, "generator": 1,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": 0, "pitch": 0, "flying": True},
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
        "edits": [[target, "Stone"], *backdrop.items()],
    }, separators=(",", ":")).encode()
    fixture.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(body):08x}\n".encode() + body)
    initial_hash = sha256(fixture)
    occluded = scene.endswith("occluded")
    edits = {target: "Air"}
    if occluded:
        edits.update({(78, y, z): "AmberConcrete" for y in range(44, 50) for z in range(77, 83)})
    replay, reopened = output / "replay", output / "reopen"
    result = {"status": "failed", "fixture_sha256": initial_hash}
    try:
        if not execute(binary, replay, scene, 4, 2, fixture, check_gpu=True, expected_edits=edits):
            raise ValueError("Replay edit or shutdown check failed")
        log = (replay / "process.log").read_text()
        if re.findall(r"^debris_edit .+$", log, re.MULTILINE) != ["debris_edit [79, 46, 79] Air"]:
            raise ValueError("Expected a single player edit, with no edit on miss")
        trace = {int(tick): (int(live), int(stone)) for tick, live, stone in re.findall(
            r"^debris_tick=(\d+) live=(\d+) stone=(\d+)$", log, re.MULTILINE)}
        if set(trace) != set(range(1, 65)) or trace[11] != (expected_count, expected_count):
            raise ValueError("Particle burst diverged from Java or the trace is incomplete")
        if any(trace[tick] != (0, 0) for tick in (*range(1, 11), *range(52, 65))):
            raise ValueError("Particles remained past the original maximum lifetime or appeared on a miss")
        if any(live != stone or live > expected_count for live, stone in trace.values()):
            raise ValueError("A burst included an incorrect material or exceeded its fragment count")
        frames = {phase: replay / f"debris-{phase}.ppm" for phase in ("burst", "cleared")}
        with Image.open(frames["burst"]) as burst, Image.open(frames["cleared"]) as cleared:
            if burst.size != cleared.size:
                raise ValueError("Frame sizes differ")
            width, height = burst.size
            area = (width * 3 // 8, height * 3 // 8, width * 5 // 8, height * 5 // 8)
            difference = ImageChops.difference(burst.crop(area), cleared.crop(area))
            changed = sum(pixel != (0, 0, 0) for pixel in difference.getdata())
            result.update(changed_pixels=changed, sample_region=list(area), peak=trace[11][0])
            if (occluded and changed != 0) or (not occluded and changed < 200):
                raise ValueError(f"Depth or visible-particle check failed in the center region: {changed}")
            burst.save(output / "debris-burst.png")
            cleared.save(output / "debris-cleared.png")
        save = replay / "world.json"
        if not execute(binary, reopened, "static", 3, 2, save, check_gpu=True):
            raise ValueError("Independent save reopen failed")
        if sha256(fixture) != initial_hash or sha256(save) != sha256(reopened / "world.json"):
            raise ValueError("Fixture or reloaded save changed")
        result.update(status="passed", save_sha256=sha256(save), reopen_sha256=sha256(reopened / "world.json"),
                      frames_sha256={phase: sha256(path) for phase, path in frames.items()})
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
    java = json.loads(args.java_result.read_text())
    prefix = "M1_CASE debris_stone_count passed "
    counts = [int(case.removeprefix(prefix)) for case in java["cases"] if case.startswith(prefix)]
    if java["status"] != "passed" or len(counts) != 1:
        raise ValueError("A passing Java 26.3 particle baseline is required")
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    args.output.mkdir()
    cases = {scene: run(binary, args.output / scene, scene, counts[0])
             for scene in ("break-particles", "break-particles-occluded")}
    passed = all(case["status"] == "passed" for case in cases.values())
    report = {"status": "passed" if passed else "failed", "cases": cases,
              "binary_sha256": sha256(binary), "source_manifest_sha256": sha256(args.source_manifest),
              "java_result_sha256": sha256(args.java_result), "script_sha256": sha256(Path(__file__)),
              "benchmark_sha256": sha256(BENCHMARK)}
    (args.output / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
