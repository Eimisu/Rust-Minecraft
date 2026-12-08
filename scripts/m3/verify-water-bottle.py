"""Verify glass bottle crafting, water use and saving through the macOS window."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow.py")))
ROOT, digest, protected, write_world = (shared[name] for name in ("ROOT", "digest", "protected", "write_world"))
TARGET = (79, 62, 85)
CASES = {
    "craft": ("CraftingTable", "Glass", 3, "GlassBottle", 3, 0),
    "source": ("Water", "GlassBottle", 1, "WaterBottle", 1, 1),
    "stack": ("Water", "GlassBottle", 3, "GlassBottle", 2, 1),
    "full": ("Water", "GlassBottle", 3, "GlassBottle", 2, 0),
    "flowing": ("Water1", "GlassBottle", 1, "GlassBottle", 1, 0),
    "waterlogged": ("WaterloggedPlacedOakLeaves", "GlassBottle", 1, "WaterBottle", 1, 1),
    "creative": ("Water", "GlassBottle", 3, "GlassBottle", 3, 1),
    "cauldron-draw": ("WaterCauldron1", "GlassBottle", 1, "WaterBottle", 1, 1),
    "cauldron-pour": ("Cauldron", "WaterBottle", 1, "GlassBottle", 1, 0),
    "cauldron-full": ("WaterCauldron3", "WaterBottle", 1, "WaterBottle", 1, 1),
    "drink": ("Stone", "WaterBottle", 1, "GlassBottle", 1, 0),
    "reopen": ("Water", "WaterBottle", 1, "WaterBottle", 1, 1),
}


def fixture(save, case, block, item, count):
    edits = {(x, y, z): "Stone" if y == 60 else "Air" for x in range(75, 83)
             for y in range(60, 65) for z in range(82, 89)}
    edits[TARGET] = block
    if case == "flowing":
        edits.update({(79, 62, 86): "Water", (79, 61, 86): "Stone", (79, 61, 85): "Stone"})
    full = case == "full"
    hotbar = {"selected": 0, "blocks": [item] + ["Stone" if full else "Air"] * 9,
              "hotbar_counts": [count if count > 1 else 0] + [64 if full else 0] * 9}
    if full:
        hotbar.update(storage=["Stone"] * 27, extra_storage=["Stone"] * 27,
                      storage_counts=[64] * 27, extra_counts=[64] * 27,
                      wide_storage=[{"item": "Stone", "count": 64}] * 12)
    state = {"format": 62 if item == "WaterBottle" else 61, "seed": 42, "generator": 6,
             "edits": sorted(edits.items()), "pose": {"feet": [77.5, 61., 85.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": hotbar}
    if case == "drink":
        state["effects"] = {"speed": {"ticks": 600, "amplifier": 0}}
    write_world(save, state)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        recipe = "data/minecraft/recipe/glass_bottle.json"
        with ZipFile(jar) as source:
            data = source.read(recipe)
            result["recipe"] = {"version": "26.3", "path": recipe, "sha256": sha256(data).hexdigest()}
            assert json.loads(data)["result"] == {"count": 3, "id": "minecraft:glass_bottle"}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name, (block, item, count, held, remaining, bottles) in CASES.items():
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            if name == "reopen":
                save.write_bytes((out / "source/world.json").read_bytes())
            else:
                fixture(save, name, block, item, count)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": name != "creative"}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"water-bottle-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(case / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=30)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, name
            game = contents.index("screen_changed screen=game", contents.index("screen_changed screen=worlds"))
            assert "quit reason=window saved=true" in contents[game:]
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            fmt = 62 if bottles or name == "full" else 61
            assert header == f"RUSTCRAFT {fmt} {crc32(body):08x}".encode() and state["format"] == fmt, (name, state["format"])
            backup = save.with_suffix(".bak")
            record["backup_sha256"] = digest(backup)
            if name == "drink" and "save_completed kind=auto" in contents:
                backup_header, backup_body = backup.read_bytes().split(b"\n", 1)
                backup_state = json.loads(backup_body)
                backup_format = backup_state["format"]
                assert backup_header == f"RUSTCRAFT {backup_format} {crc32(backup_body):08x}".encode()
                assert (backup_format, backup_state["hotbar"]["blocks"][0]) in {
                    (61, "GlassBottle"), (62, "WaterBottle"),
                }
                assert state["effects"]["speed"]["ticks"] <= backup_state["effects"]["speed"]["ticks"] < 600
            else:
                assert record["backup_sha256"] == before
            hotbar = state["hotbar"]
            assert hotbar["blocks"][0] == held and (hotbar.get("hotbar_counts", [0] * 10)[0] or 1) == remaining, (name, hotbar)
            carried = sum(hotbar.get(section, []).count("WaterBottle") for section in ("blocks", "storage", "extra_storage"))
            carried += sum(slot["count"] for slot in hotbar.get("wide_storage", []) if slot and slot["item"] == "WaterBottle")
            dropped = sum(drop["stack"]["count"] for drop in state.get("dropped_items", []) if drop["stack"]["item"] == "WaterBottle")
            target = dict((tuple(point), value) for point, value in state["edits"])[TARGET]
            expected = {"cauldron-draw": "Cauldron", "cauldron-pour": "WaterCauldron1"}.get(name, block)
            assert (target, carried, dropped) == (expected, bottles, int(name == "full")), (name, target, carried, dropped)
            if name == "craft":
                assert "crafting_table_opened" in contents[game:] and not hotbar.get("carried")
                assert not any(hotbar.get("crafting", [])) and "Glass" not in hotbar["blocks"]
            if name == "drink":
                assert 0 < state["effects"]["speed"]["ticks"] < 600
                assert state.get("hunger", {}).get("food", 20) == 20
                assert "potion_drink item=WaterBottle active=true" in contents[game:]
                assert "drink_sound_event tick=32" in contents[game:]
            with Image.open(case / "frame.ppm") as frame:
                frame.save(case / "frame.png")
            record.update(held=held, count=remaining, target=target, inventory_water_bottles=carried,
                          dropped_water_bottles=dropped, format=fmt, frame_sha256=digest(case / "frame.png"))
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result["status"] = "failed"
            result["profile_error"] = "User profile or backup changed during verification"
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        assert result["protected_before"] == result["protected_after"]


if __name__ == "__main__":
    main()
