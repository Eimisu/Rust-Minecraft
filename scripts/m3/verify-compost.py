"""Verify the survival composter and wheat growth in an isolated macOS app."""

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
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 84) for z in range(76, 84) for y in range(44, 54)}
    edits.update({(79, 44, 80): "Farmland7", (79, 45, 80): "WheatCrop0",
                  (81, 44, 79): "Water", (81, 43, 79): "Stone"})
    record = {
        "format": 35, "seed": 42, "generator": 2,
        "pose": {"feet": [77.5, 45, 79.5], "yaw": 0, "pitch": -.65, "flying": False},
        "edits": [[point, block] for point, block in sorted(edits.items())],
        "hotbar": {"blocks": ["Air", "WheatSeeds", "Stick", "Bone"] + ["Air"] * 5,
                   "selected": 0, "hotbar_counts": [0, 64, 0, 2] + [0] * 5},
    }
    body = json.dumps(record, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 35 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, output, name, initial, case):
    directory = output / name
    directory.mkdir()
    save = directory / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
        "RUSTCRAFT_M0_OUTPUT": str(directory), "RUSTCRAFT_M0_SCENE": f"survival-compost-{name}",
        "RUSTCRAFT_M0_WARMUP": ".8", "RUSTCRAFT_M0_SECONDS": "2.4", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    log = directory / "process.log"
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    case.update(environment=overrides, initial_sha256=digest(initial))
    with log.open("wb") as output_stream:
        process = subprocess.run([binary], env=env | overrides, stdout=output_stream,
                                 stderr=subprocess.STDOUT, timeout=30)
    case.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(save))
    contents = log.read_text()
    assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
    assert "quit reason=benchmark saved=true" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    version = 36 if state.get("compost_attempts") else 35
    assert state["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    if name != "resume":
        assert "M3_COMPOST_CRAFT slabs=true count=12 composter=true meal=true" in contents
        assert "M3_COMPOST_REFUSE level=Some(0) count=1" in contents
        additions = [(int(level), int(count)) for level, count in re.findall(
            r"M3_COMPOST_ADD level=Some\((\d+)\) remaining=(\d+)", contents)]
        assert additions[0] == (1, 63) and additions[-1][0] == 7
        assert all(level <= new_level <= level + 1 and new_count == count - 1
                   for (level, count), (new_level, new_count) in zip(additions, additions[1:]))
        assert any(level == new_level for (level, _), (new_level, _) in zip(additions, additions[1:]))
        case["additions"] = additions
    waiting = [(int(tick), int(level), int(count)) for tick, level, count in re.findall(
        r"M3_COMPOST_WAIT tick=(\d+) level=Some\((\d+)\) seeds=(\d+)", contents)]
    start, end = {"checkpoint": (1, 10), "full": (1, 21), "resume": (10, 21)}[name]
    assert [tick for tick, _, _ in waiting] == list(range(start, end)), waiting
    assert len({count for _, _, count in waiting}) == 1
    assert all(level == (8 if tick == 20 else 7) for tick, level, _ in waiting)
    case["waiting"] = waiting
    if name == "checkpoint":
        assert state["compost_ticks"] == [{"point": [79, 45, 79], "remaining": 11}]
    else:
        assert "M3_COMPOST_EXTRACT level=Some(0) drops=1" in contents
        assert not state.get("compost_ticks")
        drops = [drop for drop in state["dropped_items"] if drop["stack"]["item"] == "BoneMeal"]
        assert len(drops) == 1 and drops[0]["stack"]["count"] == 1
        applications = [tuple(map(int, row)) for row in re.findall(
            r"M3_COMPOST_MEAL attempt=(\d+) before=Some\((\d+)\) after=Some\((\d+)\) remaining=(\d+)", contents)]
        assert len(applications) == 5 and applications[0][1] == 0
        assert all((min(7, before + 2) <= after <= min(7, before + 5)) for _, before, after, _ in applications)
        assert applications[-1][1:3] == (7, 7)
        count = 6
        for _, before, _, remaining in applications:
            count -= int(before < 7)
            assert remaining == count
        assert count > 0
        case["applications"] = applications
        frame = directory / "compost-ready.ppm"
        case["frame_sha256"] = digest(frame)
        with Image.open(frame) as image:
            image.save(directory / "compost-ready.png")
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
        parser.error("Use a fresh output directory under dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
               "java_sha256": digest(args.java_result), "script_sha256": digest(Path(__file__)),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert java["client_sha256"] == digest(args.java_client)
        with ZipFile(args.java_client) as archive:
            selected = [path for path in archive.namelist() if
                        path.startswith(("assets/minecraft/models/block/composter",
                                         "assets/minecraft/textures/block/composter_",
                                         "data/minecraft/context_int_provider/compostable/")) and not path.endswith("/")]
            selected += ["assets/minecraft/textures/item/bone.png", "assets/minecraft/textures/item/bone_meal.png",
                         "data/minecraft/recipe/bone_meal.json", "data/minecraft/recipe/composter.json",
                         "data/minecraft/recipe/poplar_slab.json"]
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {path: hashlib.sha256(archive.read(path)).hexdigest() for path in selected}}
        seed = output / "fixture.json"
        fixture(seed)
        cases = receipt["cases"]
        checkpoint = run(binary, output, "checkpoint", seed, cases.setdefault("checkpoint", {}))
        full = run(binary, output, "full", seed, cases.setdefault("full", {}))
        resumed = run(binary, output, "resume", checkpoint, cases.setdefault("resume", {}))
        assert digest(full) == digest(resumed)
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
