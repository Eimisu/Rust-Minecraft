"""Compare the macOS iron pickaxe and earlier tools with Java 26.3 samples."""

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
MATERIALS = ("stone", "iron_ore", "redstone_block")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")}


def fixture(path, last_use):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(74, 85) for y in range(44, 50) for z in range(76, 83)}
    edits[81, 45, 79] = "CraftingTable"
    blocks = ["WoodenPickaxe", "StonePickaxe", "IronIngot", "Stick"] + ["Air"] * 5
    version = 47 if last_use else 45
    inventory = {"blocks": blocks, "selected": 0, "hotbar_counts": [0, 0, 3, 2] + [0] * 5}
    if last_use:
        inventory["blocks"] = ["Air"] * 4 + ["IronPickaxe"] + ["Air"] * 4
        inventory["hotbar_counts"] = [0] * 9
        inventory["hotbar_damage"] = [0] * 4 + [249] + [0] * 4
    state = {"format": version, "seed": 42, "generator": 1, "edits": sorted(edits.items()),
             "hotbar": inventory,
             "pose": {"feet": [76.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {version} {zlib.crc32(body):08x}\n".encode() + body)


def mining_ticks(progress):
    progress = ctypes.c_float(progress).value
    total, ticks = 0.0, 1
    while total < 1.0:
        total = ctypes.c_float(total + progress).value
        ticks += 1
    return ticks


def run(binary, out, case, initial, expected, record):
    folder = out / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(folder),
                "RUSTCRAFT_M0_SCENE": f"survival-pickaxe-{case}", "RUSTCRAFT_M0_LOG": "1",
                "RUSTCRAFT_M0_WARMUP": "1.3", "RUSTCRAFT_M0_SECONDS": "2.3",
                "RUSTCRAFT_M0_CAPTURE": "1"}
    log = folder / "process.log"
    record.update(environment=settings, input_sha256=digest(initial))
    with log.open("wb") as stream, subprocess.Popen([binary], env=env | settings,
                                                    stdout=stream, stderr=subprocess.STDOUT) as process:
        record["pid"] = process.pid
        try:
            record["returncode"] = process.wait(timeout=25)
        except subprocess.TimeoutExpired:
            process.kill()
            raise
    contents = log.read_text()
    assert record["returncode"] == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    samples = [list(map(int, row)) for row in re.findall(
        r"^M3_IRON_PICKAXE_MINE (\d+) (\d+) (\d+) (-?\d+)$", contents, re.M)]
    record.update(samples=samples, expected=expected, log_sha256=digest(log),
                  frame_sha256=digest(folder / "frame.ppm"), output_sha256=digest(save))
    assert samples == expected, (case, samples, expected)
    assert ("M3_IRON_PICKAXE_CRAFT true" in contents) == (case in ("full", "checkpoint"))
    assert save.with_name("world.bak").read_bytes() == initial.read_bytes()
    header, body = save.read_bytes().split(b"\n", 1)
    data = json.loads(body)
    version = 40 if case == "last-use" else 47
    assert data["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    inventory = data["hotbar"]
    assert not inventory.get("crafting") and not inventory.get("carried")
    assert inventory["blocks"][2:4] == ["Air", "Air"]
    if case == "last-use":
        assert "IronPickaxe" not in inventory["blocks"]
        assert [entity["stack"] for entity in data["dropped_items"]] == [{"item": "Cobble", "count": 1}]
    else:
        assert inventory["blocks"][4] == "IronPickaxe"
        assert inventory["hotbar_damage"][4] == (1 if case == "checkpoint" else 3)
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
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "script_sha256": digest(Path(__file__)), "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(args.java_client) == java["client_sha256"]
        assert digest(args.java_result.with_name("process.log")) == java["log_sha256"]
        assert "M1_CASE craft_iron_pickaxe passed iron_pickaxe:1" in java["cases"]
        assert "M1_CASE iron_pickaxe_last_use passed max_damage=250" in java["cases"]
        expected = []
        for tier in range(1, 4):
            for index, block in enumerate(MATERIALS):
                prefix = f"M1_CASE pickaxe_{tier}_{block} passed "
                line, = [line for line in java["cases"] if line.startswith(prefix)]
                progress, _, drops, _ = re.fullmatch(
                    r"progress=([\d.]+) speed=([\d.]+) drops=(\d+) damage=(\d+)", line[len(prefix):]
                ).groups()
                expected.append([len(expected), mining_ticks(float(progress)), int(drops), index + 1])
        paths = ["data/minecraft/recipe/iron_pickaxe.json", "data/minecraft/tags/block/needs_stone_tool.json",
                 "data/minecraft/tags/block/needs_iron_tool.json", "assets/minecraft/items/iron_pickaxe.json",
                 "assets/minecraft/models/item/iron_pickaxe.json", "assets/minecraft/textures/item/iron_pickaxe.png"]
        with ZipFile(args.java_client) as archive:
            result["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                   "receipt_sha256": digest(args.java_result),
                                   "entries": {path: hashlib.sha256(archive.read(path)).hexdigest() for path in paths}}
        initial, last = out / "fixture-v45.json", out / "one-durability-v47.json"
        fixture(initial, False)
        fixture(last, True)
        checkpoint = out / "checkpoint/world.json"
        for case, source, samples in [("full", initial, expected), ("checkpoint", initial, expected[:7]),
                                      ("resume", checkpoint, expected[7:]),
                                      ("last-use", last, [[9, expected[6][1], 1, -1]])]:
            run(binary, out, case, source, samples, result["cases"].setdefault(case, {}))
        assert len({case["pid"] for case in result["cases"].values()}) == 4
        assert (out / "full/world.json").read_bytes() == (out / "resume/world.json").read_bytes()
        assert before == protected()
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
