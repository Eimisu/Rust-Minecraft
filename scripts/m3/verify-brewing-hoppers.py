"""Verify brewing automation and restart with isolated macOS save files."""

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
    shared[name] for name in ("ROOT", "digest", "protected", "write_world", "read_world")
)
STAND = (79, 62, 85)
TOP = (79, 63, 85)
SIDE = (80, 62, 85)
BOTTOM = (79, 61, 85)


def item(name, count=1):
    return {"item": name, "count": count}


def hopper(point, *stacks):
    return {"point": point, "slots": list(stacks) + [None] * (5 - len(stacks)), "cooldown": 0}


def fixture(case):
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(75, 84) for y in range(60, 66) for z in range(82, 89)}
    edits.update({STAND: "BrewingStand", TOP: "Hopper", SIDE: "HopperWest"})
    stand = {"point": STAND, "slots": [None] * 5, "fuel": 0, "remaining": 0, "ingredient": None}
    top = hopper(TOP, item("WaterBottle"), item("NetherWart"))
    side = hopper(SIDE, item("WaterBottle"), item("BlazePowder"))
    hoppers = [top, side]
    if case == "extract":
        edits[BOTTOM] = "Hopper"
        stand["slots"][0] = item("WaterBottle")
        stand["slots"][3:] = [item("NetherWart"), item("BlazePowder", 2)]
        stand["fuel"] = 19
        top["slots"][1] = None
        side["slots"] = [None] * 5
        hoppers.append(hopper(BOTTOM))
    elif case == "powder":
        top["slots"][1] = item("BlazePowder")
        side["slots"] = [None] * 5
    return {
        "format": 63, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        "pose": {"feet": [77.5, 61., 85.5], "yaw": 0., "pitch": 0., "flying": False},
        "hotbar": {"selected": 0, "blocks": ["Air"] * 9},
        "brewing_stands": [stand], "hoppers": hoppers,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "script_sha256": digest(Path(__file__)), "java_reference_sha256": digest(args.reference),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        reference = json.loads(args.reference.read_bytes())
        assert reference["status"] == "passed" and reference["real_world_directory_matches"]
        assert reference["source_fixture_matches"] and len(reference["cases"]) == 7
        assert digest(args.reference.with_name("process.log")) == reference["log_sha256"]
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("start", "finish", "extract", "powder", "powder-reopen"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            previous = {"finish": "start", "powder-reopen": "powder"}.get(name)
            if previous:
                prior = out / previous / "world.json"
                assert digest(prior) == result["cases"][previous]["output_sha256"]
                save.write_bytes(prior.read_bytes())
            else:
                write_world(save, fixture(name))
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                      "BACKPACK_QA_MODE": f"brewing-hoppers-{name}", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()),
                      "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            contents = log.read_text()
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert "game_entered survival=true created=false" in contents and "quit reason=window saved=true" in contents
            state = read_world(save)
            backup = save.with_suffix(".bak")
            read_world(backup)
            if name != "finish":
                assert digest(backup) == before
            stand, = state["brewing_stands"]
            hoppers = {tuple(hopper["point"]): hopper for hopper in state["hoppers"]}
            case.update(format=state["format"], stand=stand, hoppers=state["hoppers"], backup_sha256=digest(backup))
            assert state["format"] == (74 if name.startswith("powder") else 63) and state["generator"] == 6, case
            assert tuple(stand["point"]) == STAND
            assert hoppers[TOP]["slots"] == [item("WaterBottle")] + [None] * 4, case
            assert hoppers[SIDE]["slots"] == [None] * 5, case
            if name == "start":
                assert stand["slots"] == [item("WaterBottle"), None, None, item("NetherWart"), None], case
                assert stand["fuel"] == 19 and 0 < stand["remaining"] < 400, case
            elif name == "finish":
                assert stand["slots"] == [item("AwkwardPotion")] + [None] * 4, case
                assert stand["fuel"] == 19 and stand["remaining"] == 0, case
            elif name == "extract":
                assert stand["slots"] == [None, None, None, item("NetherWart"), item("BlazePowder", 2)], case
                assert hoppers[BOTTOM]["slots"] == [item("WaterBottle")] + [None] * 4, case
                assert stand["fuel"] == 19 and stand["remaining"] == 0, case
            else:
                assert stand["slots"] == [None, None, None, item("BlazePowder"), None], case
                assert stand["fuel"] == stand["remaining"] == 0, case
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
        assert protected() == result["protected_before"]
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
