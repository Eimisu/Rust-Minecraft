"""Replay diamond mining, crafting, obsidian recovery and tool wear on macOS."""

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
TARGET = (79, 61, 85)
ORE_CASES = ("iron", "deep", "extra")
MINED = {"stone": "DiamondOre", "iron": "DiamondOre", "extra": "DiamondOre",
         "deep": "DeepslateDiamondOre", "craft": "CraftingTable", "obsidian": "Obsidian",
         "worn": "Obsidian", "last": "Stone"}


def fixture(save, case, out, records):
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(74, 89) for z in range(82, 90) for y in range(60, 66)}
    # The held attack stays within reach after the target breaks.
    for x in (80, 81):
        edits[x, 60, 85] = "Air"
    edits[TARGET] = MINED[case]
    blocks = ["IronPickaxe", "Air"] + ["Air"] * 7
    inventory = {"blocks": blocks, "selected": 0}
    seed = 43 if case == "extra" else 42
    if case == "stone":
        blocks[0] = "StonePickaxe"
    if case == "craft":
        diamonds = 0
        for name in ORE_CASES:
            source = out / name / "world.json"
            assert digest(source) == records[name]["output_sha256"]
            diamonds += sum(drop["stack"]["count"] for drop in read_world(source)["dropped_items"]
                            if drop["stack"]["item"] == "Diamond")
        assert diamonds == 3
        blocks[:2] = ["Diamond", "Stick"]
        inventory["hotbar_counts"] = [diamonds, 2] + [0] * 7
    if case in ("obsidian", "worn", "last"):
        source = out / "craft/world.json"
        assert digest(source) == records["craft"]["output_sha256"]
        blocks[0] = read_world(source)["hotbar"]["blocks"][0]
        assert blocks[0] == "DiamondPickaxe"
        if case != "obsidian":
            damage = 1559 if case == "worn" else 1560
            inventory["hotbar_damage"] = [damage] + [0] * 8
    write_world(save, {"format": 69, "generator": 10, "seed": seed, "edits": sorted(edits.items()),
                       "hotbar": inventory, "pose": {"feet": [77.5, 61., 85.5], "yaw": 0.,
                                                    "pitch": -.46, "flying": False}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "script_sha256": digest(Path(__file__)), "java_reference_sha256": digest(args.reference),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        paths = ("data/minecraft/recipe/diamond_pickaxe.json", "data/minecraft/loot_table/blocks/diamond_ore.json",
                 "data/minecraft/loot_table/blocks/deepslate_diamond_ore.json",
                 "assets/minecraft/textures/block/diamond_ore.png", "assets/minecraft/textures/block/deepslate_diamond_ore.png",
                 "assets/minecraft/textures/item/diamond.png", "assets/minecraft/textures/item/diamond_pickaxe.png")
        with ZipFile(jar) as archive:
            report["java_assets"] = {path: sha256(archive.read(path)).hexdigest() for path in paths}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        cases = report["cases"]
        for name in (*ORE_CASES, "stone", "craft", "obsidian", "worn", "reopen", "last"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name == "reopen":
                save.write_bytes((out / "worn/world.json").read_bytes())
            else:
                fixture(save, name, out, cases)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"diamond-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=40)
            contents = log.read_text()
            case = {"environment": config, "returncode": child.returncode, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            cases[name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=window saved=true" in contents and digest(save.with_suffix(".bak")) == before
            state = read_world(save)
            edits = {tuple(point): block for point, block in state["edits"]}
            inventory = state["hotbar"]
            drops = [drop["stack"] for drop in state.get("dropped_items", [])]
            xp = state.get("experience", 0) + sum(orb["points"] for orb in state.get("experience_orbs", []))
            case.update(format=state["format"], block=edits[TARGET], hotbar=inventory, drops=drops, experience=xp)
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            assert state["generator"] == 10
            assert case["block"] == ("CraftingTable" if name == "craft" else "Air"), case
            assert not inventory.get("crafting") and not inventory.get("carried")
            if name in ORE_CASES:
                assert drops == [{"item": "Diamond", "count": 1}] and 3 <= xp <= 7, case
                assert inventory["hotbar_damage"][0] == 1
            elif name == "stone":
                assert drops == [] and xp == 0 and inventory["hotbar_damage"][0] == 1, case
            elif name == "craft":
                assert inventory["blocks"][:2] == ["DiamondPickaxe", "Air"], case
                assert "screen_changed screen=crafting_table" in contents
                assert state["format"] == 69
            elif name in ("obsidian", "worn", "reopen"):
                assert state["format"] == 69 and drops == [{"item": "Obsidian", "count": 1}] and xp == 0, case
                assert inventory["blocks"][0] == "DiamondPickaxe"
                assert inventory["hotbar_damage"][0] == (1 if name == "obsidian" else 1560), case
            else:
                assert inventory["blocks"][0] == "Air" and drops == [{"item": "Cobble", "count": 1}], case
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
