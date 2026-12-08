"""Compare the Java and macOS blast furnace automation timelines."""
import argparse
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
import zlib

common = runpy.run_path(str(Path(__file__).with_name("verify-redstone-ore.py")))
ROOT, digest, protected_profile, run = (common[name] for name in ("ROOT", "digest", "protected_profile", "run"))

CHECKPOINT = 101


def item(name, count=1):
    return {"item": name, "count": count}


def fixture(path):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(76, 82) for y in range(44, 50) for z in range(78, 108)}
    furnaces, hoppers, chests = [], [], []
    for lane in range(6):
        z = 90 + 3 * lane
        point, top, side, below, chest = ([79, 46, z], [79, 47, z], [80, 46, z], [79, 45, z], [80, 45, z])
        for pos, block in zip((point, top, side, below, chest),
                              ("BlastFurnaceWest", "Hopper", "HopperWest", "HopperEast", "Chest"), strict=True):
            edits[tuple(pos)] = block
        x = 77 if lane == 5 else 78
        edits[x, 45, z] = "Stone"
        edits[x, 46, z] = "ComparatorEast"
        if lane == 5:
            edits[78, 46, z] = "Stone"
        source = {0: item("RawIron", 2), 1: item("Sand", 2), 5: item("RawIron", 2)}.get(lane)
        fuel_source = {0: item("PoplarPlanks", 2), 1: item("Sand", 2), 2: item("EmptyBucket", 2),
                       5: item("PoplarPlanks", 2)}.get(lane)
        fuel = {2: item("EmptyBucket"), 3: item("Charcoal"), 4: item("Water")}.get(lane)
        product = {2: item("IronIngot"), 5: item("IronIngot", 64)}.get(lane)
        furnaces.append({"point": point, "slots": [None, fuel, product],
                         "burn_remaining": 0, "burn_total": 0, "cook_progress": 0})
        for pos, stack in ((top, source), (side, fuel_source)):
            hoppers.append({"point": pos, "slots": [stack] + [None] * 4, "cooldown": 0})
        hoppers.append({"point": below, "slots": [item("Soil", 64) if lane == 5 else None] * 5, "cooldown": 0})
        if lane == 5:
            chests.append({"point": chest, "slots": [item("Soil", 64)] * 27})
    state = {"format": 52, "seed": 42, "generator": 1, "edits": sorted(edits.items()),
             "pose": {"feet": [77.5, 45, 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
             "hoppers": hoppers, "furnaces": furnaces, "chests": chests}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 52 {zlib.crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "cases": {}, "binary_sha256": digest(binary),
              "script_sha256": digest(Path(__file__)), "protected_before": protected_profile()}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        report["java_sha256"] = digest(args.java)
        expected = java["blast_hopper_timeline"]
        assert len(expected) == 216
        initial = output / "fixture.json"
        fixture(initial)
        continuous = checkpoint = None
        for phase in ("full", "checkpoint", "resume"):
            name = f"blast-hoppers-{phase}"
            log, saved, state = run(binary, output, phase, checkpoint if phase == "resume" else initial,
                                    report, name, qualified_scene=True)
            assert state["format"] == 52
            rows = [{"tick": int(tick), "lane": int(lane), "lit": lit == "true",
                     "comparator": int(comparator), "slots": stacks.split()}
                    for tick, lane, lit, comparator, stacks in re.findall(
                        r"^M3_BLAST_HOPPERS (\d+) (\d+) (true|false) (\d+) (.+)$", log, re.M)]
            wanted = [row for row in expected if phase == "full" or (
                      row["tick"] <= CHECKPOINT if phase == "checkpoint" else row["tick"] >= CHECKPOINT)]
            report["cases"][phase]["samples"] = rows
            assert len(rows) == len(wanted), (phase, len(rows), len(wanted))
            differences = [{"expected": expected_row, "observed": actual}
                           for expected_row, actual in zip(wanted, rows, strict=True) if expected_row != actual]
            report["cases"][phase]["differences"] = differences
            assert not differences, (phase, len(differences), differences[:4])
            assert not state.get("experience_orbs")
            furnace = next(furnace for furnace in state["furnaces"] if furnace["point"] == [79, 46, 90])
            if phase == "full":
                assert furnace["smelted_iron"] == 2 and furnace["slots"][2] is None
                continuous = saved
            elif phase == "checkpoint":
                assert furnace["smelted_iron"] == 1 and furnace["cook_progress"] == 1
                hopper = next(hopper for hopper in state["hoppers"] if hopper["point"] == [79, 45, 90])
                assert hopper["cooldown"] == 7 and hopper["slots"][0] == item("IronIngot")
                checkpoint = saved
            else:
                assert saved.read_bytes() == continuous.read_bytes()
        assert report["protected_before"] == protected_profile()
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected_profile()
        (output / "result.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
