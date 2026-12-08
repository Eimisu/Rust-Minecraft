"""Verify hand-placed and waterlogged leaves in isolated macOS worlds."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def protected():
    path = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(path / name) for name in ("world.json", "world.bak")}


def make_fixture(path):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 85) for z in range(75, 85) for y in range(44, 55)}
    edits[79, 45, 80] = "Water"
    edits.update({(x, 45, z): "Stone" for x, z in ((80, 80), (79, 81), (79, 79))})
    state = {
        "format": 38, "seed": 42, "generator": 2, "edits": list(edits.items()),
        "pose": {"feet": [76.5, 45, 79.5], "yaw": 0, "pitch": -0.12, "flying": False},
        "hotbar": {"blocks": ["OakLeaves", "PoplarLeaves", "EmptyBucket", "StonePickaxe",
                              *["Air"] * 5], "selected": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 38 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, folder, case, fixture, record):
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(fixture, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    overrides = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                 "RUSTCRAFT_M0_OUTPUT": str(folder), "RUSTCRAFT_M0_SCENE": f"survival-leaves-{case}",
                 "RUSTCRAFT_M0_CAPTURE": "1", "RUSTCRAFT_M0_SECONDS": "3.6", "RUSTCRAFT_M0_WARMUP": "1.5"}
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=digest(fixture))
    with log.open("wb") as stream:
        result = subprocess.run([binary], env=env | overrides, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=30)
    record.update(returncode=result.returncode, log_sha256=digest(log), save_sha256=digest(save))
    contents = log.read_text()
    assert result.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    assert "M3_LEAVES_PLACEMENT PlacedOakLeaves WaterloggedPlacedPoplarLeaves" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    version = 41 if case == "checkpoint" else 44
    assert state["format"] == version and header == f"RUSTCRAFT {version} {zlib.crc32(body):08x}".encode()
    assert state.get("poplar_harvests", 0) == (0 if case == "checkpoint" else 1)
    edits = {tuple(point): block for point, block in state["edits"]}
    assert edits[79, 45, 78] == "PlacedOakLeaves"
    if case == "checkpoint":
        assert edits[79, 45, 80] == "WaterloggedPlacedPoplarLeaves"
    else:
        assert "M3_LEAVES_DRAINED PlacedPoplarLeaves" in contents
        assert "M3_LEAVES_REFILLED WaterloggedPlacedPoplarLeaves" in contents
        assert "M3_LEAVES_BREAK PlacedOakLeaves Water" in contents
        assert edits[79, 45, 80] == "Water"
    assert state["hotbar"]["blocks"][:3] == ["Air", "Air", "EmptyBucket"]
    record.update(format=state["format"], dry=edits[79, 45, 78], wet=edits[79, 45, 80],
                  frame_sha256=digest(folder / "frame.ppm"))
    return save


def main():
    if len(sys.argv) != 5:
        raise SystemExit("usage: verify-leaf-states.py APP NEW_DIST_DIR JAVA_RESULT JAVA_CLIENT_JAR")
    app, out, java_result, java_client = map(lambda arg: Path(arg).resolve(), sys.argv[1:])
    if not out.is_relative_to(Path(__file__).resolve().parents[2] / "dist"):
        raise SystemExit("Use a fresh directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    record = {"status": "failed", "command": sys.argv, "script_sha256": digest(Path(__file__)),
              "binary_sha256": digest(binary), "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert java["client_sha256"] == digest(java_client)
        with ZipFile(java_client) as archive:
            paths = ["net/minecraft/world/level/block/LeavesBlock.class",
                     "assets/minecraft/blockstates/oak_leaves.json",
                     "assets/minecraft/blockstates/yellow_poplar_leaves.json"]
            record["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                   "java_result_sha256": digest(java_result),
                                   "entries": {name: hashlib.sha256(archive.read(name)).hexdigest()
                                               for name in paths}}
        fixture = out / "fixture.json"
        make_fixture(fixture)
        cases = record["cases"]
        checkpoint = run(binary, out / "checkpoint", "checkpoint", fixture, cases.setdefault("checkpoint", {}))
        full = run(binary, out / "full", "full", fixture, cases.setdefault("full", {}))
        resume = run(binary, out / "resume", "resume", checkpoint, cases.setdefault("resume", {}))
        assert full.read_bytes() == resume.read_bytes()
        assert protected() == before
        record["status"] = "passed"
    except Exception as error:
        record["error"] = repr(error)
        raise
    finally:
        record["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(record, indent=2) + "\n")


if __name__ == "__main__":
    main()
