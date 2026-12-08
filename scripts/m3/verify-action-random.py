"""Compare furnace XP and player snowball state across independent macOS launches."""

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
FURNACES = [[81, 46, 75], [81, 46, 82]]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).exists() else None
            for name in ("world.json", "world.bak")}


def fixture(path):
    edits = {(x, y, z): "Stone" if y == 44 or x == 85 else "Air"
             for x in range(74, 86) for y in range(44, 50) for z in range(73, 85)}
    furnaces = []
    for point in FURNACES:
        edits[tuple(point)] = "FurnaceWest"
        furnaces.append({"point": point, "slots": [None, None, {"item": "Stone", "count": 5}],
                         "burn_remaining": 0, "burn_total": 0, "cook_progress": 0,
                         "smelted": [5, 0, 0]})
    state = {"format": 32, "seed": 42, "generator": 1,
             "pose": {"feet": [76.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"blocks": ["Snowball"] + ["Air"] * 8, "selected": 0,
                        "hotbar_counts": [2] + [0] * 8},
             "edits": sorted(edits.items()), "furnaces": furnaces}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 32 {zlib.crc32(body):08x}\n".encode() + body)


def read_save(path):
    header, body = path.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f"RUSTCRAFT {state['format']} {zlib.crc32(body):08x}".encode()
    return state


def run(binary, out, case, initial, record):
    directory = out / case
    directory.mkdir()
    save = directory / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(directory),
                "RUSTCRAFT_M0_SCENE": f"survival-random-{case}", "RUSTCRAFT_M0_LOG": "1",
                "RUSTCRAFT_M0_SECONDS": "2", "RUSTCRAFT_M0_WARMUP": "1.2",
                "RUSTCRAFT_M0_CAPTURE": "1"}
    log = directory / "process.log"
    record.update(environment=settings, input_sha256=digest(initial))
    with log.open("wb") as stream, subprocess.Popen([binary], env=env | settings,
                                                    stdout=stream, stderr=subprocess.STDOUT) as proc:
        record["pid"] = proc.pid
        try:
            record["returncode"] = proc.wait(timeout=25)
        except subprocess.TimeoutExpired:
            proc.kill()
            raise
    contents = log.read_text()
    record["log_sha256"] = digest(log)
    assert record["returncode"] == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    assert save.with_name("world.bak").read_bytes() == initial.read_bytes()
    state = read_save(save)
    rows = [list(map(int, row)) for row in re.findall(
        r"^M3_RANDOM_ACTION phase=(\d+) xp=(\d+) snowballs_left=(\d+)$", contents, re.M)]
    assert [(phase, left) for phase, _, left in rows] == {
        "full": [(0, 1), (1, 0)], "checkpoint": [(0, 1)], "resume": [(1, 0)],
    }[case]
    snowballs = state.get("snowballs", [])
    assert [ball["age"] for ball in snowballs] == ([] if case == "checkpoint" else [1])
    for furnace in state["furnaces"]:
        if case == "checkpoint" and furnace["point"] == FURNACES[1]:
            assert furnace["slots"][2]["count"] == 5 and furnace["smelted"] == [5, 0, 0]
        else:
            assert furnace["slots"][2] is None and "smelted" not in furnace
    record.update(samples=rows, save_sha256=digest(save), frame_sha256=digest(directory / "frame.ppm"),
                  snowballs=snowballs, random_actions=state.get("random_actions"))
    return save, state, rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline", action="store_true")
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    out.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "script_sha256": digest(Path(__file__)), "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        initial = out / "fixture-v32.json"
        fixture(initial)
        full, full_state, full_rows = run(binary, out, "full", initial, result["cases"].setdefault("full", {}))
        check, check_state, check_rows = run(binary, out, "checkpoint", initial,
                                            result["cases"].setdefault("checkpoint", {}))
        resume, resumed_state, resume_rows = run(binary, out, "resume", check,
                                                result["cases"].setdefault("resume", {}))
        assert len({entry["pid"] for entry in result["cases"].values()}) == 3
        assert full_rows[:1] == check_rows
        if args.baseline:
            assert full_rows[1][1] != resume_rows[0][1]
            assert full_state["snowballs"][0]["velocity"] != resumed_state["snowballs"][0]["velocity"]
            assert full.read_bytes() != resume.read_bytes()
        else:
            assert full_rows == check_rows + resume_rows == [[0, 0, 1], [1, 1, 0]]
            assert check_state["format"] == full_state["format"] == resumed_state["format"] == 46
            assert check_state["random_actions"] == {"furnace_rounds": 1, "snowball_throws": 1}
            assert full_state["random_actions"] == {"furnace_rounds": 2, "snowball_throws": 2}
            assert len(full_state["experience_orbs"]) == 1 and full_state["experience_orbs"][0]["points"] == 1
            assert full.read_bytes() == resume.read_bytes()
        assert before == protected()
        result["status"] = "reproduced" if args.baseline else "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
