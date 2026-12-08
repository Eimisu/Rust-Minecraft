"""Run oak sapling interactions and a save/reopen round trip in isolated profiles."""

import argparse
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
POINT = (79, 45, 79)
ROOF = (79, 46, 79)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {file: digest(profile / file) if (profile / file).is_file() else None
            for file in ("world.json", "world.bak")}


def make_fixture(path, roof=None):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 85) for z in range(75, 85) for y in range(44, 55)}
    edits[(79, 44, 79)] = "Soil"
    if roof:
        edits[ROOF] = roof
    state = {
        "format": 38, "seed": 42, "generator": 2, "edits": list(edits.items()),
        "pose": {"feet": [76.5, 45, 79.5], "yaw": 0.0, "pitch": -0.12, "flying": False},
        "hotbar": {"blocks": ["OakSapling", "BoneMeal", "StonePickaxe", *(["Air"] * 6)],
                   "selected": 0, "hotbar_counts": [0, 64, 0, 0, 0, 0, 0, 0, 0]},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 38 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, out, case, fixture, record, roof=None):
    folder = out / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(fixture, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(folder),
        "RUSTCRAFT_M0_SCENE": f"survival-sapling-{case}", "RUSTCRAFT_M0_CAPTURE": "1",
        "RUSTCRAFT_M0_WARMUP": "1.5", "RUSTCRAFT_M0_SECONDS": "3.6",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=digest(fixture))
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=40)
    record.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(save))
    contents = log.read_text()
    assert process.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f'RUSTCRAFT {state["format"]} {zlib.crc32(body):08x}'.encode()
    assert state["generator"] == 2 and state["hotbar"]["blocks"][0] == "Air"
    if case != "resume":
        assert "M3_SAPLING_PLACED OakSapling" in contents
    if case in ("full", "checkpoint"):
        assert f"M3_SAPLING_BLOCKED OakSaplingReady roof={roof}" in contents
    edits = {tuple(point): block for point, block in state["edits"]}
    meal = state["hotbar"]["hotbar_counts"][1]
    record.update(format=state["format"], farm_ticks=state.get("farm_tick"),
                  bone_meal=meal, frame_sha256=digest(folder / "frame.ppm"))
    if case == "checkpoint":
        assert state["format"] == 39 and edits[POINT] == "OakSaplingReady"
        assert edits[ROOF] == roof and meal == 32 and state["vegetation_attempts"] == 32
        assert "OakLog" not in edits.values()
    else:
        assert edits[POINT] == "OakLog" and edits[ROOF] == "OakLog"
        logs = sum(block == "OakLog" for block in edits.values())
        leaves = sum(block == "OakLeaves" for block in edits.values())
        assert 4 <= logs <= 6 and leaves > 10
        assert any(x >= 80 and block == "OakLeaves" for (x, _, _), block in edits.items())
        record.update(logs=logs, leaves=leaves)
        if case == "natural":
            assert re.search(r"M3_SAPLING_NATURAL OakLog tick=\d+", contents) and meal == 64
            assert "vegetation_attempts" not in state
        else:
            assert "M3_SAPLING_TREE OakLog" in contents and 0 < meal < 32
            assert state["vegetation_attempts"] == 64 - meal
        if roof == "Stone":
            assert state["format"] == 43 and state["leaf_work"]["pending"]
            assert state["loot_sequence"] == 1
            drop, = state["dropped_items"]
            assert drop["stack"] == {"item": "Cobble", "count": 1}
            record["drop"] = drop
        else:
            assert not state.get("dropped_items")
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    parser.add_argument("--stone", action="store_true", help="include the cobblestone drop in the reopen comparison")
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "script_sha256": digest(Path(__file__)),
               "binary_sha256": digest(binary), "java_result_sha256": digest(args.java_result),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert digest(args.java_client) == java["client_sha256"]
        names = ["net/minecraft/world/level/block/SaplingBlock.class",
                 "net/minecraft/world/level/block/grower/TreeGrower.class",
                 "net/minecraft/world/item/BoneMealItem.class",
                 "data/minecraft/tags/block/supports_vegetation.json",
                 "assets/minecraft/blockstates/oak_sapling.json",
                 "assets/minecraft/textures/block/oak_sapling.png"]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {name: hashlib.sha256(archive.read(name)).hexdigest()
                                                for name in names}}
        covered = out / "covered-fixture.json"
        open_air = out / "open-fixture.json"
        roof = "Stone" if args.stone else "Glass"
        make_fixture(covered, roof)
        make_fixture(open_air)
        cases = receipt["cases"]
        checkpoint = run(binary, out, "checkpoint", covered, cases.setdefault("checkpoint", {}), roof)
        full = run(binary, out, "full", covered, cases.setdefault("full", {}), roof)
        resume = run(binary, out, "resume", checkpoint, cases.setdefault("resume", {}), roof)
        assert full.read_bytes() == resume.read_bytes()
        receipt["reopen_matches_continuous"] = True
        run(binary, out, "natural", open_air, cases.setdefault("natural", {}))
        assert before == protected()
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    main()
