"""Harvest and plant generated Nether wart, then brew from the harvested stack."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sugar-brewing.py")))
ROOT, digest, protected, write_world, read_world = (
    shared[key] for key in ("ROOT", "digest", "protected", "write_world", "read_world")
)
CROP = (45, 52, 26)
STAND = (79, 62, 87)
POSE = {"feet": [43.5, 52., 26.5], "yaw": 0., "pitch": -.50, "flying": False}


def case_state(state):
    return {tuple(point): block for point, block in state["edits"]}


def hotbar_count(state):
    hotbar = state["hotbar"]
    if hotbar["blocks"][0] == "Air":
        return 0
    assert hotbar["blocks"][0] == "NetherWart", hotbar
    return hotbar.get("hotbar_counts", [0])[0] or 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "brewing_reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {
        "status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
        "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
        "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        for reference in (args.reference, args.brewing_reference):
            java = json.loads(reference.read_bytes())
            assert java["status"] == "passed" and java["real_world_directory_matches"]
            assert digest(reference.with_name("process.log")) == java["log_sha256"]
        result["brewing_reference_sha256"] = digest(args.brewing_reference)
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(client) == json.loads(args.reference.read_bytes())["client_sha256"]
        with ZipFile(client) as jar:
            paths = (
                "data/minecraft/loot_table/blocks/nether_wart.json",
                "data/minecraft/worldgen/structure/fortress.json",
                "assets/minecraft/blockstates/nether_wart.json",
                "assets/minecraft/textures/block/soul_sand.png",
                "assets/minecraft/textures/block/nether_wart_stage0.png",
                "assets/minecraft/textures/block/nether_wart_stage1.png",
                "assets/minecraft/textures/block/nether_wart_stage2.png",
                "assets/minecraft/textures/block/nether_bricks.png",
            )
            result["assets"] = {path: sha256(jar.read(path)).hexdigest() for path in paths}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        empty = {"selected": 0, "blocks": ["Air"] * 9}
        overworld = {"format": 69, "seed": 42, "generator": 11, "pose": POSE, "edits": [], "hotbar": empty}
        world = {"format": 72, "seed": 42, "generator": 12, "pose": POSE, "edits": [], "hotbar": empty,
                 "dimensions": {"active": "nether", "cooldown": 0, "idle": overworld}}
        previous = None
        for name, mode in (
            ("harvest", "nether-wart-harvest"), ("plant", "nether-wart-replant"),
            ("reopen", "nether-wart-reopen"), ("brew_start", "brewing-sugar-start"),
            ("brew_finish", "brewing-sugar-finish"),
        ):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name == "plant":
                world["pose"] = POSE | {"pitch": -.72}
            if name == "brew_start":
                assert world["dimensions"]["active"] == "nether" and hotbar_count(world) >= 1
                source = out / "reopen/world.json"
                assert digest(source) == result["cases"]["reopen"]["output_sha256"]
                result["ingredient_source_sha256"] = digest(source)
                nether, world = world, world["dimensions"]["idle"]
                nether.pop("dimensions")
                nether["hotbar"] = empty
                world["format"] = 72
                world["dimensions"] = {"active": "overworld", "cooldown": 0, "idle": nether}
                world["hotbar"] = {"selected": 0, "blocks": ["NetherWart"] + ["Air"] * 8}
                world["pose"] = {"feet": [77.5, 61., 87.5], "yaw": 0., "pitch": 0., "flying": False}
                edits = {(x, 60, z): "Stone" for x in range(75, 83) for z in range(85, 91)}
                edits.update({(x, y, z): "Air" for x in range(75, 83) for z in range(85, 91)
                              for y in range(61, 65)})
                edits[STAND] = "BrewingStand"
                world["edits"] = sorted(edits.items())
                world["brewing_stands"] = [{
                    "point": STAND, "slots": [{"item": "WaterBottle", "count": 1}] * 3 + [None, None],
                    "fuel": 19, "remaining": 0, "ingredient": None,
                }]
            if name in ("reopen", "brew_finish"):
                save.write_bytes(previous.read_bytes())
            else:
                write_world(save, world)
            previous = save
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": mode,
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.Popen([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT)
                try:
                    returncode = child.wait(timeout=60)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                    raise
            contents = log.read_text()
            world = read_world(save)
            case = {"pid": child.pid, "returncode": returncode, "environment": config,
                    "log_sha256": digest(log), "input_sha256": before, "output_sha256": digest(save),
                    "feet": world["pose"]["feet"], "wart_in_hand": hotbar_count(world),
                    "wart_block": case_state(world).get(CROP), "format": world["format"]}
            result["cases"][name] = case
            assert returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert "quit reason=window saved=true" in contents and world["format"] == 72, case
            backup = save.with_suffix(".bak")
            read_world(backup)
            if name != "brew_finish":
                assert digest(backup) == before, case
            with Image.open(folder / "frame.ppm") as image:
                image.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name == "harvest":
                assert case["wart_block"] == "Air" and 2 <= case["wart_in_hand"] <= 4, case
                assert "drop_picked item=NetherWart" in contents, case
            elif name in ("plant", "reopen"):
                assert case["wart_block"] == "NetherWartCrop0", case
                assert case["wart_in_hand"] == result["cases"]["harvest"]["wart_in_hand"] - 1, case
                assert "portal_travel" not in contents, case
            else:
                stand, = world["brewing_stands"]
                case["stand"] = stand
                assert case["wart_in_hand"] == 0 and stand["fuel"] == 18, case
                assert case_state(world["dimensions"]["idle"])[CROP] == "NetherWartCrop0", case
                if name == "brew_start":
                    assert 0 < stand["remaining"] < 400 and stand["ingredient"] == "NetherWart", case
                else:
                    assert stand["remaining"] == 0 and stand["ingredient"] is None, case
                    expected = [{"item": "AwkwardPotion", "count": 1}] * 3 + [None, None]
                    assert stand["slots"] == expected, case
        assert protected() == result["protected_before"]
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
