"""Run iron harvesting, smelting and shearing end to end in isolated worlds."""

import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib


ROOT = Path(__file__).resolve().parents[2]
FURNACE = (81, 46, 79)
COLORS = ["OakLeaves", "PoplarLeaves", "OrangePoplarLeaves", "RedPoplarLeaves"]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def protected():
    root = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(root / name) for name in ("world.json", "world.bak")}


def fixture(path, last_use=False):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(74, 87) for z in range(75, 84) for y in range(44, 51)}
    state = {"format": 45, "seed": 42, "generator": 2,
             "pose": {"feet": [76.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
    if last_use:
        edits[79, 46, 79] = "PlacedOakLeaves"
        state["hotbar"]["blocks"][0] = "Shears"
        state["hotbar"]["hotbar_damage"] = [237] + [0] * 8
    else:
        edits.update({(79, 46, z): "IronOre" for z in (78, 79, 80)})
        edits[FURNACE] = "FurnaceWest"
        state["furnaces"] = [{"point": list(FURNACE), "slots": [None] * 3,
                              "burn_remaining": 0, "burn_total": 0, "cook_progress": 0}]
        state["hotbar"]["blocks"][:3] = ["WoodenPickaxe", "StonePickaxe", "Charcoal"]
    state["edits"] = list(edits.items())
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 45 {zlib.crc32(body):08x}\n".encode() + body)


def expected_ticks(progress):
    progress = ctypes.c_float(progress).value
    ticks, total = 1, 0.0
    while total < 1.0:
        total = ctypes.c_float(total + progress).value
        ticks += 1
    return ticks


def replay(binary, out, case, initial, expected_mining, records):
    phase = case.removesuffix("-open")
    folder = out / case
    folder.mkdir()
    save = folder / "world.json"
    if initial is not None:
        shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(folder),
        "RUSTCRAFT_M0_SCENE": f"survival-iron-{case}", "RUSTCRAFT_M0_CAPTURE": "1",
        "RUSTCRAFT_M0_WARMUP": "1.3", "RUSTCRAFT_M0_SECONDS": "3.6",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record = records.setdefault(case, {})
    record.update(environment=overrides, initial_sha256=digest(initial) if initial else None)
    with log.open("wb") as stream:
        result = subprocess.run([binary], env=env | overrides, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=30)
    contents = log.read_text()
    record.update(returncode=result.returncode, log_sha256=digest(log), save_sha256=digest(save))
    assert result.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert f"world_loaded existing={'true' if initial else 'false'} recovered=false" in contents
    record["frame_sha256"] = digest(folder / "frame.ppm")
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    version = 40 if case == "last-use" else 45
    assert state["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    if initial:
        assert (folder / "world.bak").read_bytes() == initial.read_bytes()
    if case == "terrain":
        ore, = re.findall(r"M3_IRON_TERRAIN generator=4 ore=(\d+)", contents)
        assert state["generator"] == 4 and int(ore) > 10 and not state["edits"]
        record["natural_ore"] = int(ore)
        return save
    assert state["generator"] == 2
    blocks = state["hotbar"]["blocks"]
    if case == "last-use":
        assert "M3_SHEARS_LAST 1 Some(ItemStack { item: OakLeaves, count: 1, damage: 0 })" in contents
        assert "Shears" not in blocks and blocks.count("OakLeaves") == 1
        assert state["loot_sequence"] == 1
        return save
    if phase != "resume":
        mining = [list(map(int, row)) for row in re.findall(r"M3_IRON_MINE (\d+) (\d+) (\d+) (\d+)", contents)]
        record["mining"] = mining
        assert mining == [[0, expected_mining[0], 0, 1],
                          [1, expected_mining[1], 1, 1], [2, expected_mining[1], 1, 2]]
    smelting = [list(map(int, row)) for row in re.findall(r"M3_IRON_SMELT (\d+) (\d+)", contents)]
    record["smelting"] = smelting
    assert smelting == {
        "full": [[199, 0], [200, 1], [399, 1], [400, 2]],
        "checkpoint": [[199, 0], [200, 1]],
        "resume": [[200, 1], [399, 1], [400, 2]],
    }[phase]
    furnace, = state["furnaces"]
    assert furnace["point"] == list(FURNACE) and furnace["cook_progress"] == 0
    assert "RawIron" not in blocks and "IronIngot" not in blocks
    if case == "checkpoint":
        assert furnace["smelted_iron"] == 1
        assert furnace["slots"] == [{"item": "RawIron", "count": 1}, None, {"item": "IronIngot", "count": 1}]
        assert "water_work" not in state
    else:
        assert "M3_SHEARS_CRAFT true" in contents
        assert furnace["slots"] == [None] * 3 and "smelted_iron" not in furnace
        sheared = re.findall(r"M3_SHEARS_LEAF (\d+) (\d+) (\d+) (\w+)", contents)
        assert sheared == [(str(i), "1", str(i + 1), "Water" if i == 3 else "Air") for i in range(4)]
        assert blocks.count("Shears") == 1 and state["hotbar"]["hotbar_damage"][blocks.index("Shears")] == 4
        assert all(blocks.count(item) == 1 for item in COLORS)
        assert not state.get("dropped_items")
        water = state["water_work"]
        if phase == case:
            assert water == {"tick": 0, "pending": []}
        else:
            assert water["tick"] == 0
            assert water["pending"] == [[[78, 46, 79], 2], [[79, 45, 78], 2],
                                         [[79, 45, 79], 2], [[79, 45, 80], 2],
                                         [[79, 46, 78], 2], [[79, 46, 79], 2],
                                         [[79, 46, 80], 2], [[80, 46, 79], 2]]
        record["water_work"] = water
        assert state["experience"] in (1, 2)
        record["experience"] = state["experience"]
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
               "script_sha256": digest(Path(__file__)), "java_result_sha256": digest(args.java_result),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert digest(args.java_client) == java["client_sha256"]
        progress = []
        for tool in ("wood", "stone"):
            line, = [line for line in java["cases"] if line.startswith(f"M1_CASE iron_{tool}_pick passed ")]
            progress.append(float(re.search(r"progress=([\d.]+)", line)[1]))
        expected_mining = [expected_ticks(value) for value in progress]
        paths = ["data/minecraft/loot_table/blocks/iron_ore.json",
                 "data/minecraft/recipe/iron_ingot_from_smelting_raw_iron.json",
                 "data/minecraft/recipe/shears.json", "assets/minecraft/textures/block/iron_ore.png",
                 *(f"assets/minecraft/textures/item/{name}.png" for name in ("raw_iron", "iron_ingot", "shears"))]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {name: hashlib.sha256(archive.read(name)).hexdigest()
                                                for name in paths}, "destroy_progress": progress}
        initial, last = out / "fixture.json", out / "one-durability.json"
        fixture(initial)
        fixture(last, last_use=True)
        checkpoint = out / "checkpoint/world.json"
        for case, source in [("full", initial), ("checkpoint", initial), ("resume", checkpoint),
                             ("full-open", initial), ("resume-open", checkpoint),
                             ("last-use", last), ("terrain", None)]:
            replay(binary, out, case, source, expected_mining, receipt["cases"])
        assert (out / "full/world.json").read_bytes() == (out / "resume/world.json").read_bytes()
        assert (out / "full-open/world.json").read_bytes() == (out / "resume-open/world.json").read_bytes()
        assert before == protected()
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
