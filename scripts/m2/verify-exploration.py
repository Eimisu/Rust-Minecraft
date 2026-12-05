"""Run the signed macOS game on isolated worlds and verify exploration and saves."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import runpy
import subprocess
import sys
import zlib

ROOT = Path(__file__).resolve().parents[2]
BENCHMARK = ROOT / "scripts/benchmark-macos.py"
execute = runpy.run_path(str(BENCHMARK))["execute"]
HOTBAR = {
    "blocks": ["Air", "Stone", "PoplarPlanks", "PoplarLog", "PoplarLeaves",
               "RedShrub", "ShelfMushroom", "Glass", "AmberConcrete"],
    "selected": 8,
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def encode(world):
    body = json.dumps(world, separators=(",", ":")).encode()
    return f"RUSTCRAFT {world['format']} {zlib.crc32(body):08x}\n".encode() + body


def decode(path):
    header, body = path.read_bytes().split(b"\n", 1)
    world = json.loads(body)
    if header != f"RUSTCRAFT {world['format']} {zlib.crc32(body):08x}".encode():
        raise ValueError(f"Bad save checksum in {path}")
    return world


def run_case(binary, output, feet, yaw, forward):
    output.mkdir()
    dx, dz = forward
    x, _, z = feet
    x, z = math.floor(x + dx * 10), math.floor(z + dz * 10)
    placed = (x - dz * 2, 50, z + dx * 2)
    support = (x - dz * 3, 50, z + dx * 3)
    removed = (x + dz * 3, 50, z - dx * 3)
    world = {
        "format": 5, "seed": 42, "generator": 1, "hotbar": HOTBAR,
        "pose": {"feet": feet, "yaw": yaw, "pitch": 0, "flying": True},
        "edits": [(support, "Stone"), (removed, "Stone")],
    }
    fixture = output / "initial.json"
    fixture.write_bytes(encode(world))
    before = sha(fixture)
    try:
        walk = output / "walk"
        if not execute(binary, walk, "explore", 5, 2, fixture=fixture,
                       check_gpu=True, expected_edits={placed: "Glass", removed: "Air"}):
            raise RuntimeError("The exploration process failed")
        saved = decode(walk / "world.json")
        expected = {support: "Stone", removed: "Air", placed: "Glass"}
        if {tuple(point): block for point, block in saved["edits"]} != expected:
            raise ValueError(f"Unexpected saved edits {saved['edits']}")
        x_saved, height, z_saved = saved["pose"]["feet"]
        if (math.floor(x_saved), height, math.floor(z_saved)) != (x, 49, z):
            raise ValueError(f"Player did not reach the expected cell {saved['pose']}")
        log = (walk / "process.log").read_text()
        events = re.findall(r"^explore_edit point=(\[.+?\]) block=(\w+)$", log, re.MULTILINE)
        actual = [(tuple(json.loads(point)), block) for point, block in events]
        if actual != [(placed, "Glass"), (placed, "Air"), (placed, "Glass"), (removed, "Air")]:
            raise ValueError(f"Unexpected block action sequence {actual}")
        expected_area = (x // 16, z // 16)
        arrived = re.search(r"^explore_arrived .*area_crc32=([a-f0-9]+)$", log, re.MULTILINE)
        returned = re.search(r"^explore_revisited area_crc32=([a-f0-9]+)$", log, re.MULTILINE)
        eviction = f"explore_evicted home=({expected_area[0]},{expected_area[1]})"
        if eviction not in log or not arrived or not returned or arrived[1] != returned[1]:
            raise ValueError("Eviction or terrain-and-edit checksum after revisit did not match")
        restart = output / "restart"
        if not execute(binary, restart, "static", 3, 2, walk / "world.json", check_gpu=True):
            raise RuntimeError("The independent restart process failed")
        if saved["hotbar"] != HOTBAR or sha(walk / "world.json") != sha(restart / "world.json"):
            raise ValueError("The hotbar or save bytes did not survive independent restart")
        result = {"status": "passed", "fixture_sha256": before,
                  "save_sha256": sha(walk / "world.json"), "reopen_sha256": sha(restart / "world.json"),
                  "pose": saved["pose"], "events": actual, "area_crc32": returned[1]}
    except (ValueError, OSError, RuntimeError) as error:
        result = {"status": "failed", "error": str(error)}
    result["fixture_preserved"] = sha(fixture) == before
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def migrate(binary, output, fixture):
    source_sha = sha(fixture)
    result = {"status": "failed", "fixture_sha256": source_sha}
    try:
        if not execute(binary, output, "static", 3, 2, fixture, check_gpu=True):
            raise RuntimeError("The migration process failed")
        previous = decode(fixture)
        written = decode(output / "world.json")
        if written["format"] != 5 or written["generator"] != 1:
            raise ValueError("Migration failed to record the generator")
        if any(previous[key] != written[key] for key in ("pose", "edits", "seed")):
            raise ValueError("Legacy pose, edits or seed changed")
        if sha(output / "world.bak") != source_sha or sha(fixture) != source_sha:
            raise ValueError("Legacy backup or fixture changed")
        result.update(status="passed", migrated_sha256=sha(output / "world.json"),
                      legacy_backup_sha256=sha(output / "world.bak"))
    except (ValueError, OSError, RuntimeError) as error:
        result["error"] = str(error)
    return result


def continuous_route(binary, output):
    output.mkdir()
    start = [176.5, 49, 79.5]
    turn = [-191.5, 49, 79.5]
    world = {
        "format": 5, "seed": 42, "generator": 1, "hotbar": HOTBAR,
        "pose": {"feet": start, "yaw": math.pi, "pitch": -0.30, "flying": True},
        "edits": [[[-190, 50, 81], "Stone"], [[178, 50, 81], "Glass"]],
    }
    fixture = output / "initial.json"
    fixture.write_bytes(encode(world))
    before = sha(fixture)
    flight, restart = output / "flight", output / "restart"
    result = {"status": "failed", "fixture_sha256": before}
    try:
        if not execute(binary, flight, "explore-stream", 80, 2, fixture,
                       check_column_data=True, check_gpu=True):
            raise RuntimeError("The continuous exploration process failed")
        log = (flight / "process.log").read_text()
        waypoints = re.findall(r"^explore_route phase=(\w+) feet=(\[.*?\]) (.+)$", log, re.MULTILINE)
        if [phase for phase, _, _ in waypoints] != ["start", "turn", "return"]:
            raise ValueError(f"Incomplete exploration route: {waypoints}")
        measured = {phase: json.loads(feet) for phase, feet, _ in waypoints}
        result["waypoints"] = measured
        if any(math.dist(measured[phase], expected) > 0.05
               for phase, expected in (("start", start), ("turn", turn), ("return", start))):
            raise ValueError(f"Exploration route missed a waypoint: {measured}")
        if waypoints[1][2] != "home_resident=false turn_area_resident=true":
            raise ValueError("Start column remained resident or turn area was unavailable")
        start_area, return_area = waypoints[0][2], waypoints[2][2]
        if start_area != return_area or not re.fullmatch(r"area_crc32=[a-f0-9]{8}", start_area):
            raise ValueError("The start area checksum changed on return")
        crossings = [(int(x), int(z), resident) for x, z, resident in re.findall(
            r"^explore_route_column x=(-?\d+) z=(-?\d+) resident=(true|false)$", log, re.MULTILINE)]
        start_column, turn_column = (math.floor(feet[0]) // 16 for feet in (start, turn))
        expected_route = [*range(start_column - 1, turn_column - 1, -1),
                          *range(turn_column + 1, start_column + 1)]
        result["column_crossings"] = len(crossings)
        if crossings != [(x, 4, "true") for x in expected_route]:
            raise ValueError(f"Unexpected or unloaded column on the flight path: {crossings}")
        measured_run = json.loads((flight / "result.json").read_text())
        if measured_run["terrain_gpu_buffers"]["released_during_run_bytes"] <= 0:
            raise ValueError("No terrain GPU frees were observed while exploring")
        saved = decode(flight / "world.json")
        if saved["hotbar"] != HOTBAR or any(saved[key] != world[key] for key in ("seed", "generator", "edits")):
            raise ValueError("World edits, generator or inventory changed")
        pose = saved["pose"]
        if pose["feet"] != measured["return"] or pose["yaw"] != 0 or not pose["flying"]:
            raise ValueError("Saved position, orientation or flight state did not match the route")
        if not execute(binary, restart, "static", 3, 2, flight / "world.json", check_gpu=True):
            raise RuntimeError("The independent restart process failed")
        saved_sha, reopen_sha = sha(flight / "world.json"), sha(restart / "world.json")
        if saved_sha != reopen_sha:
            raise ValueError("Save bytes changed on independent restart")
        result.update(status="passed", save_sha256=saved_sha, reopen_sha256=reopen_sha,
                      area_crc32=start_area.split("=", 1)[1], measurement=measured_run)
    except (ValueError, OSError, RuntimeError) as error:
        result["error"] = str(error)
    result["fixture_preserved"] = sha(fixture) == before
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("legacy_fixture", type=Path, nargs="?")
    parser.add_argument("--continuous", action="store_true", help="run the sustained flight and restart case")
    args = parser.parse_args()
    if not args.continuous and args.legacy_fixture is None:
        parser.error("the four-direction and migration run requires a legacy fixture")
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    out = args.output.resolve()
    out.mkdir()
    directions = {
        "east": ([158.5, 49, 79.5], 0, (1, 0)),
        "west": ([1.5, 49, 79.5], math.pi, (-1, 0)),
        "south": ([79.5, 49, 158.5], math.pi / 2, (0, 1)),
        "north": ([79.5, 49, 1.5], 3 * math.pi / 2, (0, -1)),
    }
    report = {"argv": sys.argv, "binary_sha256": sha(binary),
              "source_manifest_sha256": sha(args.source_manifest),
              "driver_sha256": sha(Path(__file__)), "benchmark_sha256": sha(BENCHMARK),
              "hardware": subprocess.check_output(["/usr/sbin/sysctl", "-n", "hw.model"], text=True).strip(),
              "macos": subprocess.check_output(["/usr/bin/sw_vers", "-productVersion"], text=True).strip(),
              "cases": {}}
    if args.continuous:
        report["cases"]["continuous"] = continuous_route(binary, out / "continuous")
    else:
        for name, case in directions.items():
            report["cases"][name] = run_case(binary, out / name, *case)
        report["cases"]["migration"] = migrate(binary, out / "migration", args.legacy_fixture.resolve())
    passed = all(result["status"] == "passed" and result.get("fixture_preserved", True)
                 for result in report["cases"].values())
    report["status"] = "passed" if passed else "failed"
    (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    return int(not passed)


if __name__ == "__main__":
    sys.exit(main())
