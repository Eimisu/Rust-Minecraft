"""Verify natural oak generation and the apple harvest path on macOS."""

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

from PIL import Image


ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def fixture(path):
    edits = [[[x, y, z], "Stone" if y == 44 else "Air"]
             for x in range(75, 84) for z in range(76, 83) for y in range(44, 54)]
    state = {
        "format": 34, "seed": 42, "generator": 2, "edits": edits,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": 0., "pitch": -.05, "flying": False},
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
        "hunger": {"food": 12, "saturation": 0., "exhaustion": 0., "timer": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 34 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, output, name, initial, record):
    folder = output / name
    folder.mkdir()
    save = folder / "world.json"
    if initial is not None:
        shutil.copyfile(initial, save)
        save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(folder),
        "RUSTCRAFT_M0_SCENE": f"survival-oak-{name}", "RUSTCRAFT_M0_WARMUP": "1.5",
        "RUSTCRAFT_M0_SECONDS": "3.4", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=digest(initial) if initial else None)
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=30)
    contents = log.read_text()
    record.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(save))
    assert process.returncode == 0 and "quit reason=benchmark saved=true" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f"RUSTCRAFT {state['format']} {zlib.crc32(body):08x}".encode()
    if name == "terrain":
        assert state["format"] == 45
        assert "world_loaded existing=false recovered=false" in contents
        assert state["generator"] == 4
        (distance, x, y, z, leaves), = re.findall(
            r"M3_OAK_NATURAL log=Some\(\((\d+), \[(\d+), (\d+), (\d+)\]\)\) leaves=(\d+)", contents)
        assert int(distance) <= 2048 and int(leaves) > 10 and not state["edits"]
        with Image.open(folder / "frame.ppm") as image:
            image.save(folder / "oak.png")
        record.update(log_location=[int(x), int(y), int(z)], natural_leaves=int(leaves),
                      frame_sha256=digest(folder / "frame.ppm"))
        return save
    assert state["format"] == 44 and state["loot_sequence"] > 0 and state["poplar_harvests"] == 1
    assert state["generator"] == 2 and "world_loaded existing=true recovered=false" in contents
    assert not state.get("dropped_items")
    if name != "resume":
        assert "M3_OAK_POPLAR removed=true harvests=0" in contents
    (harvests,) = re.findall(r"M3_OAK_END harvests=(\d+)", contents)
    assert state["oak_harvests"] == int(harvests)
    if name == "checkpoint":
        assert int(harvests) == 68 and "M3_OAK_APPLE" not in contents
        assert "Apple" not in state["hotbar"]["blocks"] and state["hunger"]["food"] == 12
    else:
        assert int(harvests) > 68 and f"M3_OAK_APPLE harvest={harvests}" in contents
        assert "M3_OAK_EAT food=16 saturation=2.40 apples=0" in contents
        assert state["hunger"]["food"] == 16 and state["hunger"]["saturation"] == 2.4
        assert "Apple" not in state["hotbar"]["blocks"]
    record.update(harvests=int(harvests), hotbar=state["hotbar"])
    return save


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
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "script_sha256": digest(Path(__file__)),
               "binary_sha256": digest(binary), "java_sha256": digest(args.java_result),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert java["client_sha256"] == digest(args.java_client)
        paths = ["data/minecraft/loot_table/blocks/oak_leaves.json",
                 "data/minecraft/loot_table/blocks/yellow_poplar_leaves.json",
                 "data/minecraft/recipe/oak_planks.json",
                 *(f"assets/minecraft/textures/block/{name}.png" for name in
                   ("oak_leaves", "oak_log", "oak_log_top", "oak_sapling", "oak_planks"))]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {path: hashlib.sha256(archive.read(path)).hexdigest() for path in paths}}
        cases = receipt["cases"]
        run(binary, output, "terrain", None, cases.setdefault("terrain", {}))
        seed = output / "fixture.json"
        fixture(seed)
        checkpoint = run(binary, output, "checkpoint", seed, cases.setdefault("checkpoint", {}))
        continuous = run(binary, output, "full", seed, cases.setdefault("full", {}))
        reopened = run(binary, output, "resume", checkpoint, cases.setdefault("resume", {}))
        assert digest(continuous) == digest(reopened)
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
