"""Compare farmland landings and reopens in a signed macOS build."""

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import zlib

from PIL import Image


ROOT = Path(__file__).resolve().parents[2]
SOIL = (79, 44, 79)
CROP = (79, 45, 79)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def fixture(path, distance, mature=False, seed=42):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 84) for z in range(75, 84) for y in range(44, 54)}
    edits.update({SOIL: "Farmland7", CROP: "WheatCrop7" if mature else "WheatCrop0",
                  (81, 44, 79): "Water", (81, 43, 79): "Stone"})
    state = {
        "format": 34, "seed": seed, "generator": 2,
        "pose": {"feet": [79.5, 44 + 15 / 16 + distance, 79.5],
                 "yaw": 0, "pitch": -math.pi / 3, "flying": False},
        "edits": [[point, block] for point, block in sorted(edits.items())],
        "hotbar": {"selected": 0, "blocks": ["Air"] * 9},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 34 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, output, case, initial, record, scene=None, survival=True, fall_damage=True):
    output.mkdir()
    world = output / "world.json"
    shutil.copyfile(initial, world)
    world.with_suffix(".json.options.json").write_text(json.dumps({
        "survival": survival, "fall_damage": fall_damage, "natural_regeneration": False, "gui_scale": 2,
    }))
    overrides = {
        "RUSTCRAFT_SAVE": str(world), "RUSTCRAFT_M0_LOG": "1",
        "RUSTCRAFT_M0_OUTPUT": str(output), "RUSTCRAFT_M0_SCENE": f"survival-trample-{scene or case}",
        "RUSTCRAFT_M0_WARMUP": ".8", "RUSTCRAFT_M0_SECONDS": "2.6", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = output / "process.log"
    record.update(environment=overrides, initial_sha256=digest(initial))
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=25)
    record.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(world))
    contents = log.read_text()
    assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
    assert "quit reason=benchmark saved=true" in contents
    rows = re.findall(r"^M3_TRAMPLE tick=(\d+) feet_y=([\d.]+) health=([\d.]+)$", contents, re.M)
    count = 0 if scene == "view" else 5 if case == "checkpoint" else 35
    assert [int(row[0]) for row in rows] == list(range(1, count + 1)), rows
    header, body = world.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    version = 40 if state.get("dropped_items") else 34
    assert state["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    assert ("loot_sequence" in state) == (version == 40)
    edits = {tuple(point): block for point, block in state["edits"]}
    drops = {}
    for drop in state.get("dropped_items", []):
        stack = drop["stack"]
        drops[stack["item"]] = drops.get(stack["item"], 0) + stack["count"]
    record.update(feet_y=state["pose"]["feet"][1], health=state.get("vitals", {}).get("health", 20),
                  fall=state.get("vitals", {}).get("fall", 0), soil=edits[SOIL], crop=edits[CROP],
                  drops=drops)
    if rows:
        record["peak_feet_y"] = max(float(y) for _, y, _ in rows)
    if count:
        updates = re.findall(r"^M3_TRAMPLE_EDIT tick=(\d+) \[(.*?)\] (\w+)$", contents, re.M)
        changes = [block for _, point, block in updates if point in ("79, 44, 79", "79, 45, 79")]
        record["target_edits"] = changes
        if record["soil"] == "Soil":
            assert changes == ["Soil", "Air"], changes
    return world


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
               "java_sha256": digest(args.java_result), "script_sha256": digest(Path(__file__)),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        expected = {name: (int(changed), int(wheat), int(seeds)) for name, changed, wheat, seeds in
                    (re.fullmatch(r"M1_CASE trample_(\w+) passed changed:(\d+)/\d+ wheat:(\d+) seeds:(\d+)", line).groups()
                     for line in java["cases"])}
        cases = receipt["cases"]
        configs = {"short": .5, "high": 1.5, "no_damage": 5., "damage": 5.,
                   "creative": 1.5, "mature": 1.5, "checkpoint": 3.}
        for case, distance in configs.items():
            initial = output / f"fixture-{case}.json"
            fixture(initial, distance, mature=case == "mature")
            state = cases[case] = {}
            saved = run(binary, output / case, case, initial, state,
                        survival=case != "creative", fall_damage=case != "no_damage")
            if case == "checkpoint":
                assert state["soil"] == "Farmland7" and state["crop"] == "WheatCrop0"
                assert state["feet_y"] > 45.5 and state["fall"] > .5
                resume = cases["resume"] = {}
                run(binary, output / "resume", "resume", saved, resume)
                assert resume["soil"] == "Soil" and resume["crop"] == "Air"
                assert resume["feet_y"] == 45. and resume["drops"] == {"WheatSeeds": 1}
                continue
            changed, wheat, seeds = expected["no_damage" if case == "damage" else case]
            assert state["soil"] == ("Soil" if changed else "Farmland7")
            assert state["crop"] == ("Air" if changed else "WheatCrop0")
            assert state["feet_y"] == (45. if changed else 44 + 15 / 16)
            assert state["health"] == (18 if case == "damage" else 20)
            assert state["drops"].get("Wheat", 0) == wheat
            if case == "mature":
                assert state["drops"].get("WheatSeeds", 0) <= 3
            else:
                assert state["drops"].get("WheatSeeds", 0) == seeds
        reopen = cases["reopen"] = {}
        run(binary, output / "reopen", "reopen", output / "high/world.json", reopen, scene="view")
        assert reopen["save_sha256"] == cases["high"]["save_sha256"]
        # These seeds produce opposite outcomes at normal jump height.
        for case, seed, changed in (("jump_trampled", 50, True), ("jump_retained", 1352, False)):
            initial = output / f"fixture-{case}.json"
            fixture(initial, 0., seed=seed)
            state = cases[case] = {}
            run(binary, output / case, case, initial, state, scene="jump")
            assert 46.18 < state["peak_feet_y"] < 46.20
            assert state["soil"] == ("Soil" if changed else "Farmland7")
            assert state["crop"] == ("Air" if changed else "WheatCrop0")
            assert state["feet_y"] == (45. if changed else 44 + 15 / 16)
            assert state["drops"] == ({"WheatSeeds": 1} if changed else {})
        for case in ("short", "high"):
            with Image.open(output / case / "frame.ppm") as image:
                image.save(output / f"{case}.png")
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected()
        if receipt["protected_after"] != before:
            receipt["status"] = "failed"
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(receipt["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
