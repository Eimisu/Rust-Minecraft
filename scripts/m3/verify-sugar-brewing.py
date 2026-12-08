"""Brew with an ingredient from an earlier game replay, then reopen and drink the result."""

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

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow.py")))
ROOT, digest, protected, write_world = (shared[key] for key in ("ROOT", "digest", "protected", "write_world"))
TARGET = (79, 62, 87)


def read_world(path):
    header, body = path.read_bytes().split(b"\n", 1)
    world = json.loads(body)
    assert header == f"RUSTCRAFT {world['format']} {crc32(body):08x}".encode()
    return world


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "harvest", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--swiftness-source", type=Path, help="use previously brewed Swiftness for a Slowness run")
    parser.add_argument("--brewing-reference", type=Path, help="Java recipe receipt for the Slowness run")
    args = parser.parse_args()
    if bool(args.swiftness_source) != bool(args.brewing_reference):
        parser.error("--swiftness-source and --brewing-reference must be supplied together")
    app, out, harvest = (path.resolve() for path in (args.app, args.output, args.harvest))
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out, harvest))
    slowness = args.swiftness_source is not None
    source_case = "craft" if slowness else "harvest"
    ingredient = "FermentedSpiderEye" if slowness else "Sugar"
    product = "SlownessPotion" if slowness else "SwiftnessPotion"
    effect = "slowness" if slowness else "speed"
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "helper_sha256": digest(args.helper), "script_sha256": digest(Path(__file__)),
              "source_manifest_sha256": digest(args.manifest), "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        receipt = json.loads((harvest / "result.json").read_bytes())
        harvest_world = harvest / source_case / "world.json"
        assert receipt["status"] == "passed" and receipt["binary_sha256"] == report["binary_sha256"]
        assert digest(harvest_world) == receipt["cases"][source_case]["output_sha256"]
        report["harvest_result_sha256"] = digest(harvest / "result.json")
        report["harvest_world_sha256"] = digest(harvest_world)
        reference = json.loads(args.reference.read_bytes())
        assert reference["status"] == "passed" and reference["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == reference["log_sha256"]
        cases = {row.split()[1]: row for row in reference["cases"]}
        if slowness:
            assert args.swiftness_source.resolve().is_relative_to(ROOT / "dist")
            java_brew = json.loads(args.brewing_reference.read_bytes())
            assert java_brew["status"] == "passed" and java_brew["real_world_directory_matches"]
            assert digest(args.brewing_reference.with_name("process.log")) == java_brew["log_sha256"]
            assert any(row.startswith("M1_CASE brew_slowness passed ") for row in java_brew["cases"])
            report["brewing_reference_sha256"] = digest(args.brewing_reference)
            source_receipt = args.swiftness_source / "result.json"
            source = json.loads(source_receipt.read_bytes())
            assert source["status"] == "passed"
            source_save = args.swiftness_source / "finish/world.json"
            assert digest(source_save) == source["cases"]["finish"]["output_sha256"]
            source_stand, = read_world(source_save)["brewing_stands"]
            assert source_stand == source["cases"]["finish"]["stand"]
            assert source_stand["slots"] == [{"item": "SwiftnessPotion", "count": 1}] * 3 + [None] * 2
            assert source_stand["remaining"] == 0 and source_stand["ingredient"] is None
            input_bottles, fuel = source_stand["slots"][:3], source_stand["fuel"]
            report["swiftness_result_sha256"] = digest(source_receipt)
            report["swiftness_world_sha256"] = digest(source_save)
            java_effect = cases["potion_creative_finish"]
        else:
            assert "passed" in cases["potion_brew_swiftness"]
            input_bottles, fuel = [{"item": "AwkwardPotion", "count": 1}] * 3, 19
            java_effect = cases["potion_survival_finish"]
        duration = int(re.search(rf"effect\.minecraft\.{effect}, Duration: (\d+)", java_effect)[1])
        report["reference_sha256"] = digest(args.reference)
        report["reference_effect_ticks"] = {effect: duration}
        world = read_world(harvest_world)
        assert world["hotbar"]["blocks"][0] == ingredient
        edits = {tuple(point): block for point, block in world["edits"]}
        assert edits[TARGET] == "Air"
        edits[TARGET] = "BrewingStand"
        world["edits"] = sorted(edits.items())
        world["pose"] = {"feet": [77.5, 61., 87.5], "yaw": 0., "pitch": 0., "flying": False}
        brewed = {"item": product, "count": 1}
        world["brewing_stands"] = [{"point": TARGET, "slots": input_bottles + [None] * 2,
                                    "fuel": fuel, "remaining": 0, "ingredient": None}]
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        previous = None
        for name in ("start", "finish", "drink"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if previous is None:
                write_world(save, world)
            else:
                save.write_bytes(previous.read_bytes())
            previous = save
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"brewing-sugar-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            before = digest(save)
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            report["cases"][name] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert contents.count(f"chest_opened point={list(TARGET)} slots=5") == 1
            assert "quit reason=window saved=true" in contents
            state = read_world(save)
            backup = save.with_suffix(".bak")
            read_world(backup)
            if name != "finish":
                assert digest(backup) == before
            stand, = state["brewing_stands"]
            held = state["hotbar"]["blocks"][0]
            effects = state.get("effects", {})
            record.update(stand=stand, held=held, effects=effects, backup_sha256=digest(backup), format=state["format"])
            assert state["format"] == world["format"] and state["generator"] == world["generator"]
            assert stand["fuel"] == fuel - 1 and stand["slots"][4] is None
            if name == "start":
                assert stand["slots"] == input_bottles + [{"item": ingredient, "count": 1}, None]
                assert 0 < stand["remaining"] < 400 and stand["ingredient"] == ingredient and held == "Air"
            elif name == "finish":
                assert stand["slots"] == [brewed] * 3 + [None] * 2 and held == "Air"
                assert stand["remaining"] == 0 and stand["ingredient"] is None
            else:
                assert stand["slots"] == [None, brewed, brewed, None, None] and held == "GlassBottle"
                assert f"potion_drink item={product} active=true" in contents and "drink_sound_event tick=32" in contents
                assert set(effects) == {effect}
                assert effects[effect]["amplifier"] == 0 and duration - 100 < effects[effect]["ticks"] < duration
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            record["frame_sha256"] = digest(folder / "frame.png")
        assert digest(harvest_world) == report["harvest_world_sha256"]
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_after"] != report["protected_before"]:
            report["status"] = "failed"
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
        assert report["protected_after"] == report["protected_before"]


if __name__ == "__main__":
    main()
