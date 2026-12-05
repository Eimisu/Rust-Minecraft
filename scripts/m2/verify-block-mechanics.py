"""Compare signed Rust game replays with the local Java 26.3 observations."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
import zlib

ROOT = Path(__file__).resolve().parents[2]
BENCHMARK = ROOT / "scripts/benchmark-macos.py"
execute = runpy.run_path(str(BENCHMARK))["execute"]
SOURCE = (78, 46, 79)
BELOW = (78, 45, 79)
SIDE = (77, 45, 79)
FLOOR = (78, 44, 79)
TARGET = (79, 46, 79)
JAVA_WATER = {
    "water_source_level_0": "Block{minecraft:water}[level=0]",
    "water_below_is_flowing": "Block{minecraft:water}[level=8]",
    "water_sideways_is_flowing": "Block{minecraft:water}[level=8]",
}
JAVA_SAND = {
    "sand_supported": "Block{minecraft:sand}",
    "sand_original_cell_empty": "Block{minecraft:air}",
    "sand_landed_one_cell_lower": "Block{minecraft:sand}",
    "sand_landing_floor_retained": "Block{minecraft:stone}",
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fixture(path, scene):
    edits = {TARGET: "Stone"}
    if scene == "water":
        edits.update({(x, 44, 79): "Stone" for x in range(72, 81)})
    else:
        edits.update({BELOW: "Stone", FLOOR: "Stone"})
    world = {
        "format": 4, "seed": 42,
        "pose": {"feet": [77.5, 45.0, 79.5], "yaw": 0.0, "pitch": 0.0, "flying": True},
        "edits": sorted(edits.items()),
    }
    body = json.dumps(world, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 4 {zlib.crc32(body):08x}\n".encode() + body)


def observations(log, scene):
    if f"mechanics_complete scene={scene} ticks=120" not in log:
        raise ValueError("The fixed-step scene did not finish")
    events = [
        (tuple(json.loads(point)), block) for point, block in
        re.findall(r"^mechanics_edit point=(\[.+?\]) block=(\w+)$", log, re.MULTILINE)
    ]
    if scene == "water":
        edits = dict(events)
        if not events or events[0] != (SOURCE, "Water") or any(
            edits.get(point) != block for point, block in (
                (SOURCE, "Water"), (BELOW, "FallingWater"), (SIDE, "FallingWater"),
            )
        ):
            raise ValueError("Rust did not match observed Java water levels")
    else:
        expected = [(SOURCE, "Sand"), (BELOW, "Air"), (SOURCE, "Air"), (BELOW, "Sand")]
        if events != expected:
            raise ValueError(f"Rust did not match observed Java sand transitions: {events}")
    return dict(events)


def run_case(binary, output, scene, reference):
    output.mkdir()
    java_report = json.loads((reference / "result.json").read_text())
    names = JAVA_WATER if scene == "water" else JAVA_SAND
    expected = [f"M1_CASE {name} passed {state}" for name, state in names.items()]
    had_reference = (
        java_report["status"] == "passed" and java_report["source_fixture_matches"]
        and java_report["real_world_directory_matches"]
        and all(line in java_report["cases"] for line in expected)
    )
    if not had_reference:
        return {"status": "failed", "error": "Java observations do not match the required cases"}
    baseline = output / "initial.json"
    fixture(baseline, scene)
    first = output / "first"
    bench = execute(binary, first, scene, 7, 2, baseline, check_gpu=True,
                    expected_edits=lambda log: observations(log, scene))
    if not bench:
        return {"status": "failed", "error": "The signed Rust replay failed"}
    world = first / "world.json"
    reopen = output / "reopen"
    loaded = execute(binary, reopen, "static", 3, 2, world, check_gpu=True)
    persisted = loaded and sha(world) == sha(reopen / "world.json")
    return {
        "status": "passed" if persisted else "failed", "java_result": str(reference / "result.json"),
        "java_result_sha256": sha(reference / "result.json"), "java_cases": expected,
        "rust_events": str(first / "process.log"), "rust_result": str(first / "result.json"),
        "rust_save_sha256": sha(world), "independent_reopen_matches": persisted,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_water", type=Path)
    parser.add_argument("java_sand", type=Path)
    args = parser.parse_args()
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    out = args.output.resolve()
    out.mkdir()
    results = {scene: run_case(binary, out / scene, scene, reference.resolve())
               for scene, reference in (("water", args.java_water), ("sand", args.java_sand))}
    passed = all(case["status"] == "passed" for case in results.values())
    (out / "result.json").write_text(json.dumps({
        "status": "passed" if passed else "failed", "argv": sys.argv, "cases": results,
        "source_manifest_sha256": sha(args.source_manifest), "binary_sha256": sha(binary),
        "benchmark_sha256": sha(BENCHMARK), "driver_sha256": sha(Path(__file__)),
    }, indent=2) + "\n")
    return int(not passed)


if __name__ == "__main__":
    sys.exit(main())
