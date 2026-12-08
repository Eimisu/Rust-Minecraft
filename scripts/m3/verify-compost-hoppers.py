"""Compare composter automation against a local Java 26.3 run."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import zlib


ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def fixture(path):
    state = {
        "format": 5, "seed": 42, "generator": 1,
        "pose": {"feet": [76.5, 49., 78.5], "yaw": 0., "pitch": -.35, "flying": True},
        "edits": [[[x, y, z], "Air"] for x in range(75, 85) for y in range(44, 53) for z in range(68, 92)],
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, output, name, initial, record):
    directory = output / name
    directory.mkdir()
    save = directory / "world.json"
    shutil.copyfile(initial, save)
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(directory),
        "RUSTCRAFT_M0_SCENE": f"compost-hoppers-{name}", "RUSTCRAFT_M0_WARMUP": ".8",
        "RUSTCRAFT_M0_SECONDS": "3.4", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = directory / "process.log"
    record.update(environment=overrides, initial_sha256=digest(initial))
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=25)
    record.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(save))
    contents = log.read_text()
    assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
    assert "quit reason=benchmark saved=true" in contents
    rows = {(int(tick), int(lane)): {"tick": int(tick), "lane": int(lane), "level": int(level),
            "comparator": int(signal), "slots": slots.split()}
            for tick, lane, level, signal, slots in re.findall(
                r"^M3_COMPOST_HOPPERS (\d+) (\d+) (\d+) (\d+) (.+)$", contents, re.M)}
    start, end = {"full": (0, 36), "checkpoint": (0, 16), "resume": (16, 36)}[name]
    assert set(rows) == {(tick, lane) for tick in range(start, end + 1) for lane in range(6)}
    header, body = save.read_bytes().split(b"\n", 1)
    assert header == f"RUSTCRAFT 36 {zlib.crc32(body):08x}".encode()
    state = json.loads(body)
    assert state["format"] == 36 and state["compost_attempts"] > 0
    assert not state.get("dropped_items"), "Automatic extraction should transfer directly into the hopper"
    if name == "checkpoint":
        waiting = {(79, 46, 74), (79, 46, 78)}
        assert {tuple(entry["point"]) for entry in state["compost_ticks"] if entry["remaining"] == 4} == waiting
        assert state["compost_attempts"] == 2
    record.update(samples=list(rows.values()), compost_attempts=state["compost_attempts"])
    return save, rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "script_sha256": digest(Path(__file__)), "java_sha256": digest(args.java_result),
              "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        rows = java["compost_hopper_timeline"]
        assert len(rows) == 105
        seed = output / "fixture.json"
        fixture(seed)
        cases = result["cases"]
        full_save, full = run(binary, output, "full", seed, cases.setdefault("full", {}))
        result["differences"] = [{"java": expected, "rust": full[expected["tick"], expected["lane"]]}
                                 for expected in rows if full[expected["tick"], expected["lane"]] != expected]
        checkpoint_save, checkpoint = run(binary, output, "checkpoint", seed, cases.setdefault("checkpoint", {}))
        resumed_save, resumed = run(binary, output, "resume", checkpoint_save, cases.setdefault("resume", {}))
        assert all(full[key] == sample for runs in (checkpoint, resumed) for key, sample in runs.items())
        assert digest(full_save) == digest(resumed_save)
        assert not result["differences"], result["differences"]
        result.update(status="passed", java_samples_matched=len(rows), reopen_samples_matched=len(resumed))
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != before:
            result["status"] = "failed"
        (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return int(result["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
