"""Compare a signed macOS build's wheat cycle and saved checkpoint."""

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
from zipfile import ZipFile
import zlib

from PIL import Image


ROOT = Path(__file__).resolve().parents[2]
PLOTS = [(79, 44, 78), (79, 44, 79), (79, 44, 80)]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def write_fixture(path):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 85) for z in range(76, 85) for y in range(44, 55)}
    edits.update({point: "Soil" for point in PLOTS})
    edits[81, 44, 79] = "Water"
    edits[81, 43, 79] = "Stone"
    blocks = ["Air", "WheatSeeds"] + ["Air"] * 7
    snapshot = {
        "format": 34, "generator": 2, "seed": 42,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": 0, "pitch": -math.pi / 4, "flying": False},
        "edits": [[point, block] for point, block in sorted(edits.items())],
        "hotbar": {"selected": 0, "blocks": blocks, "hotbar_counts": [0, 3] + [0] * 7},
    }
    body = json.dumps(snapshot, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 34 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, root, name, initial, receipt):
    output = root / name
    output.mkdir()
    world = output / "world.json"
    shutil.copyfile(initial, world)
    world.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(world), "RUSTCRAFT_M0_LOG": "1",
        "RUSTCRAFT_M0_OUTPUT": str(output), "RUSTCRAFT_M0_SCENE": f"survival-farm-{name}",
        "RUSTCRAFT_M0_WARMUP": "1", "RUSTCRAFT_M0_SECONDS": "6", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTCRAFT_", "DYLD_"))}
    logfile = output / "process.log"
    record = receipt["cases"][name] = {"environment": overrides, "initial_sha256": digest(initial)}
    with logfile.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=30)
    record.update(returncode=process.returncode, log_sha256=digest(logfile), save_sha256=digest(world))
    log = logfile.read_text()
    assert process.returncode == 0 and "world_loaded existing=true recovered=false" in log
    assert "quit reason=benchmark saved=true" in log
    header, body = world.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    version = 34 if name == "checkpoint" else 40
    assert state["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    assert ("loot_sequence" in state) == (name != "checkpoint")
    assert state["generator"] == 2
    assert state["hotbar"]["blocks"][0] == "WoodenHoe" and state["hotbar"]["hotbar_damage"][0] == 3
    assert "WheatCrop0" not in state["hotbar"]["blocks"] and not state["hotbar"].get("crafting")
    edits = {tuple(point): block for point, block in state["edits"]}
    if name == "checkpoint":
        assert all(edits[x, y + 1, z] == "WheatCrop0" for x, y, z in PLOTS)
        assert all(edits[point] == "Farmland0" for point in PLOTS)
        assert "WheatSeeds" not in state["hotbar"]["blocks"]
        record["farm_tick"] = state["farm_tick"]
    else:
        (tick,) = re.findall(r"^M3_FARM_MATURE tick=(\d+) farmland=\[Farmland7, Farmland7, Farmland7\]$", log, re.M)
        ages = [(int(x), int(z), int(age)) for x, z, age in re.findall(
            r"^M3_FARM_EDIT \[(\d+), 45, (\d+)\] WheatCrop(\d+)$", log, re.M)]
        for x, _, z in PLOTS:
            assert [age for px, pz, age in ages if (px, pz) == (x, z)] == list(
                range(0 if name == "full" else 1, 8))
            assert edits[x, 45, z] == "Air"
        (seeds,) = re.findall(r"^M3_FARM_HARVEST wheat=3 seeds=(\d+)$", log, re.M)
        assert int(seeds) <= 9 and not state.get("dropped_items")
        assert "M3_FARM_BREAD crafted=true" in log and "Bread" in state["hotbar"]["blocks"]
        frame = output / "wheat-mature.ppm"
        with Image.open(frame) as image:
            image.save(output / "wheat-mature.png")
        record.update(mature_tick=int(tick), seeds=int(seeds), frame_sha256=digest(frame), ages=ages)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "binary_sha256": digest(binary), "script_sha256": digest(Path(__file__)),
               "protected_before": before, "java_result_sha256": digest(args.java_result), "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["client_sha256"] == digest(args.java_client)
        assert java["real_world_directory_matches"]
        shader_paths = [
            "assets/minecraft/models/block/crop.json",
            "assets/minecraft/models/block/farmland.json",
            "assets/minecraft/textures/block/short_grass.png",
            "assets/minecraft/textures/block/farmland.png",
            "assets/minecraft/textures/block/farmland_moist.png",
            "assets/minecraft/textures/item/wheat_seeds.png",
            "assets/minecraft/textures/item/wooden_hoe.png",
            "data/minecraft/loot_table/blocks/short_grass.json",
            "data/minecraft/loot_table/blocks/wheat.json",
            "data/minecraft/recipe/wooden_hoe.json",
            "data/minecraft/recipe/bread.json",
            *(f"assets/minecraft/textures/block/wheat_stage{age}.png" for age in range(8)),
        ]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {
                "source": "local Mojang Java client", "version": "26.3", "client_sha256": java["client_sha256"],
                "entries": {path: hashlib.sha256(archive.read(path)).hexdigest() for path in shader_paths},
            }
        fixture = output / "fixture.json"
        write_fixture(fixture)
        checkpoint = run(binary, output, "checkpoint", fixture, receipt)
        full = run(binary, output, "full", fixture, receipt)
        resumed = run(binary, output, "resume", output / "checkpoint/world.json", receipt)
        assert checkpoint["save_sha256"] == resumed["initial_sha256"]
        assert full["mature_tick"] == resumed["mature_tick"] and full["save_sha256"] == resumed["save_sha256"]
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
