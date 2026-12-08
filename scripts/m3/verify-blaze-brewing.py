"""Craft an acquired Blaze Rod, fuel a brew, and finish it after reopening."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sugar-brewing.py")))
ROOT, digest, protected, write_world, read_world = (
    shared[key] for key in ("ROOT", "digest", "protected", "write_world", "read_world")
)
STAND = (79, 52, 80)


def prepare(replay, report):
    receipt_path = replay / "result.json"
    receipt = json.loads(receipt_path.read_bytes())
    assert receipt["status"] == "passed" and receipt["binary_sha256"] == report["binary_sha256"]
    assert receipt["source_manifest_sha256"] == report["source_manifest_sha256"]
    pickup = receipt["cases"]["kill"]
    reopened = receipt["cases"]["reopen"]
    source = replay / "reopen/world.json"
    assert digest(source) == reopened["output_sha256"] == pickup["output_sha256"]
    pickup_log = replay / "kill/process.log"
    assert digest(pickup_log) == pickup["log_sha256"]
    assert "drop_picked item=BlazeRod count=1" in pickup_log.read_text()
    report.update(pickup_result_sha256=digest(receipt_path), pickup_world_sha256=digest(source))
    state = read_world(source)
    hotbar = state["hotbar"]
    assert hotbar["blocks"] == ["BlazeRod"] + ["Air"] * 8
    assert hotbar.get("hotbar_counts", [1])[0] in (0, 1)
    assert state["dimensions"]["active"] == "nether"
    assert not state.get("brewing_stands") and not state.get("blazes")
    # Only the stand, its ingredients and the start position are supplied by the fixture.
    edits = {tuple(point): block for point, block in state["edits"]}
    assert edits[STAND] == "Air" and edits[(79, 51, 80)] == "Stone"
    edits[STAND] = "BrewingStand"
    state["edits"] = sorted(edits.items())
    state["pose"] = {"feet": [77.5, 52., 80.5], "yaw": 0., "pitch": -.63, "flying": False}
    state["brewing_stands"] = [{
        "point": STAND, "slots": [{"item": "WaterBottle", "count": 1}] * 3
        + [{"item": "NetherWart", "count": 1}, None],
        "fuel": 0, "remaining": 0, "ingredient": None,
    }]
    return state


def count_first(hotbar, item, count):
    assert hotbar["blocks"] == [item] + ["Air"] * 8, hotbar
    assert hotbar.get("hotbar_counts", [0])[0] == count, hotbar
    assert not hotbar.get("carried") and not hotbar.get("crafting"), hotbar


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "pickup", "blaze_reference", "brew_reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out, pickup = (path.resolve() for path in (args.app, args.output, args.pickup))
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out, pickup))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "script_sha256": digest(Path(__file__)), "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        references = ((args.blaze_reference, "craft_blaze_powder"), (args.brew_reference, "brew_three"))
        for path, check in references:
            reference = json.loads(path.read_bytes())
            assert reference["status"] == "passed" and reference["real_world_directory_matches"]
            assert digest(path.with_name("process.log")) == reference["log_sha256"]
            assert any(case.startswith(f"M1_CASE {check} passed ") for case in reference["cases"])
        report["reference_sha256"] = {str(path): digest(path) for path, _ in references}
        state = prepare(pickup, report)
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        previous = None
        modes = (("craft", "blaze-craft"), ("fuel", "brewing-blaze-fuel"),
                 ("finish", "brewing-sugar-finish"))
        for name, mode in modes:
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if previous is None:
                write_world(save, state)
            else:
                save.write_bytes(previous.read_bytes())
            previous = save
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": mode,
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            contents = log.read_text()
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            report["cases"][name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert "game_entered survival=true created=false" in contents and "quit reason=window saved=true" in contents
            state = read_world(save)
            backup = save.with_suffix(".bak")
            backup_state = read_world(backup)
            assert state["dimensions"]["active"] == "nether" and state["format"] == 72
            stand, = state["brewing_stands"]
            hotbar = state["hotbar"]
            case.update(format=state["format"], stand=stand, hotbar=hotbar, backup_sha256=digest(backup))
            if name != "finish":
                assert case["backup_sha256"] == before
            else:
                assert backup_state["brewing_stands"][0]["fuel"] == 19
            assert tuple(stand["point"]) == STAND
            bottles = "AwkwardPotion" if name == "finish" else "WaterBottle"
            assert stand["slots"][:3] == [{"item": bottles, "count": 1}] * 3, case
            if name == "craft":
                count_first(hotbar, "BlazePowder", 2)
                assert "screen_changed screen=inventory" in contents
                assert (stand["fuel"], stand["remaining"], stand["ingredient"], stand["slots"][4]) == (0, 0, None, None)
            else:
                count_first(hotbar, "Air", 0)
                assert f"chest_opened point={list(STAND)} slots=5" in contents
                assert stand["fuel"] == 19 and stand["slots"][4] == {"item": "BlazePowder", "count": 1}, case
                if name == "fuel":
                    assert 0 < stand["remaining"] < 400 and stand["ingredient"] == "NetherWart", case
                else:
                    assert stand["remaining"] == 0 and stand["ingredient"] is None, case
            expected_ingredient = None if name == "finish" else {"item": "NetherWart", "count": 1}
            assert stand["slots"][3] == expected_ingredient, case
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
        assert digest(pickup / "reopen/world.json") == report["pickup_world_sha256"]
        assert protected() == report["protected_before"]
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_before"] != report["protected_after"]:
            report.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    return report["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
