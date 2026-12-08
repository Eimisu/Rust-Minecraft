"""Replay poplar leaf harvesting and sapling growth in isolated macOS saves."""

import argparse
import hashlib
from importlib import util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib


spec = util.spec_from_file_location("oak_growth", Path(__file__).with_name("verify-oak-growth.py"))
oak = util.module_from_spec(spec)
spec.loader.exec_module(oak)
LEAVES = {"PoplarLeaves", "OrangePoplarLeaves", "RedPoplarLeaves"}


def fixture(path, roof, seed=42):
    oak.make_fixture(path, roof)
    _, body = path.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    state["seed"] = seed
    state["hotbar"]["blocks"][0] = "Air"
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 38 {zlib.crc32(body):08x}\n".encode() + body)


def replay(binary, out, case, initial, record):
    folder = out / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(folder),
        "RUSTCRAFT_M0_SCENE": "survival-poplar-full" if case == "yellow" else f"survival-poplar-{case}",
        "RUSTCRAFT_M0_CAPTURE": "1",
        "RUSTCRAFT_M0_WARMUP": "1.5", "RUSTCRAFT_M0_SECONDS": "4.0",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=oak.digest(initial))
    with log.open("wb") as stream:
        result = subprocess.run([binary], env=env | overrides, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=30)
    contents = log.read_text()
    record.update(returncode=result.returncode, log_sha256=oak.digest(log), save_sha256=oak.digest(save))
    assert result.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert state["format"] == 44 and header == f"RUSTCRAFT 44 {zlib.crc32(body):08x}".encode()
    assert state["generator"] == 2 and not state.get("oak_harvests")
    assert state["hotbar"]["blocks"][0] == "Air"
    assert "Apple" not in state["hotbar"]["blocks"]
    assert all(drop["stack"]["item"] != "Apple" for drop in state.get("dropped_items", ()))
    assert (folder / "world.bak").read_bytes() == initial.read_bytes()
    harvests = state["poplar_harvests"]
    if case != "resume":
        assert f"M3_POPLAR_HARVEST {harvests} Some(ItemStack {{ item: PoplarSapling, count: 1," in contents
        assert "M3_POPLAR_PLACED PoplarSapling" in contents
    edits = {tuple(point): block for point, block in state["edits"]}
    meal = state["hotbar"]["hotbar_counts"][1]
    record.update(format=state["format"], harvests=harvests, bone_meal=meal,
                  frame_sha256=oak.digest(folder / "frame.ppm"))
    if case == "checkpoint":
        assert "M3_POPLAR_BLOCKED PoplarSaplingReady roof=Glass" in contents
        assert meal == 32 and edits[oak.POINT] == "PoplarSaplingReady" and edits[oak.ROOF] == "Glass"
    else:
        x, y, z = oak.POINT
        height = 0
        while edits.get((x, y + height, z)) == "PoplarLog":
            height += 1
        assert 7 <= height <= 11
        canopy = {point: block for point, block in edits.items() if block in LEAVES}
        assert len(set(canopy.values())) == 1 and len(canopy) > 10
        assert any(x >= 80 for x, _, _ in canopy)
        if case == "natural":
            assert re.search(r"M3_POPLAR_NATURAL PoplarLog tick=\d+", contents)
            assert meal == 64 and "vegetation_attempts" not in state
        else:
            assert "M3_POPLAR_TREE PoplarLog" in contents and 0 < meal < 32
        record.update(trunk_height=height, foliage=next(iter(canopy.values())), leaves=len(canopy))
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(oak.ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    before = oak.protected()
    receipt = {"status": "failed", "command": sys.argv, "script_sha256": oak.digest(Path(__file__)),
               "binary_sha256": oak.digest(binary), "java_result_sha256": oak.digest(args.java_result),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert oak.digest(args.java_client) == java["client_sha256"]
        names = ["data/minecraft/recipe/poplar_planks.json", "assets/minecraft/blockstates/poplar_sapling.json",
                 "assets/minecraft/textures/block/poplar_sapling.png"]
        for color in ("yellow", "orange", "red"):
            names += [f"data/minecraft/worldgen/feature/{color}_poplar.json",
                      f"data/minecraft/loot_table/blocks/{color}_poplar_leaves.json",
                      f"assets/minecraft/textures/block/{color}_poplar_leaves.png"]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {name: hashlib.sha256(archive.read(name)).hexdigest()
                                                for name in names}}
        covered, open_air, yellow = out / "covered.json", out / "open.json", out / "yellow.json"
        fixture(covered, "Glass")
        fixture(open_air, None)
        fixture(yellow, "Glass", seed=92)
        for case, initial in [("full", covered), ("checkpoint", covered),
                              ("resume", out / "checkpoint/world.json"), ("natural", open_air),
                              ("yellow", yellow)]:
            replay(binary, out, case, initial, receipt["cases"].setdefault(case, {}))
        assert {receipt["cases"][case]["foliage"] for case in ("full", "natural", "yellow")} == LEAVES
        assert (out / "full/world.json").read_bytes() == (out / "resume/world.json").read_bytes()
        assert before == oak.protected()
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = oak.protected()
        (out / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
