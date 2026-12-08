"""Compare leaf propagation with a Java trace and verify isolated save recovery."""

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


CHAIN = [(x, 46, 79) for x in range(80, 86)]
PROTECTED = Path.home() / "Library/Application Support/RustCraft"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def protected():
    return {name: digest(PROTECTED / name) for name in ("world.json", "world.bak")}


def make_fixture(path, legacy=False):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 88) for z in range(75, 84) for y in range(44, 50)}
    edits[79, 46, 79] = "OakLog"
    edits[79, 46, 77] = "PoplarLeaves" if legacy else "PlacedPoplarLeaves"
    edits.update(dict.fromkeys(CHAIN, "OakLeaves"))
    version = 41 if legacy else 42
    state = {"format": version, "seed": 42, "generator": 2, "edits": list(edits.items()),
             "pose": {"feet": [76.5, 45, 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {version} {zlib.crc32(body):08x}\n".encode() + body)


def make_branch_fixture(path):
    edits = {(x, y, z): "Stone" if y == 44 else "Air"
             for x in range(75, 88) for z in range(85, 94) for y in range(44, 52)}
    edits.update({(x, 46, 88): "OakLeaves" for x in range(80, 84)})
    edits.update({(79, 46, 88): "OakLog", (84, 46, 88): "OakLog", (81, 47, 88): "OakLeaves",
                  (81, 48, 88): "OakLeaves", (81, 48, 89): "PlacedOakLeaves", (81, 48, 90): "OakLeaves"})
    state = {"format": 42, "seed": 42, "generator": 2, "edits": list(edits.items()),
             "pose": {"feet": [76.5, 45, 88.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 42 {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, root, case, fixture, reference, record):
    folder = root / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(fixture, save)
    overrides = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                 "RUSTCRAFT_M0_OUTPUT": str(folder), "RUSTCRAFT_M0_SCENE": f"survival-leaf-decay-{case}",
                 "RUSTCRAFT_M0_SECONDS": "3.6", "RUSTCRAFT_M0_WARMUP": "1.5"}
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=digest(fixture))
    with log.open("wb") as stream:
        result = subprocess.run([binary], env=env | overrides, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=30)
    contents = log.read_text()
    line_prefix = "M3_LEAF_BRANCH" if case.startswith("branch-") else "M3_LEAF_DECAY"
    trace = {int(tick): json.loads(row) for tick, row in re.findall(
        rf"{line_prefix} (\d+) (\[[^\n]+\])", contents)}
    record.update(returncode=result.returncode, log_sha256=digest(log), save_sha256=digest(save), trace=trace)
    assert result.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f'RUSTCRAFT {state["format"]} {zlib.crc32(body):08x}'.encode()
    edits = {tuple(point): block for point, block in state["edits"]}
    if case.startswith("branch-"):
        assert edits[81, 48, 89] == "PlacedOakLeaves"
        ticks = range(0, 6) if case == "branch-checkpoint" else range(
            5 if case == "branch-resume" else 0, 13)
        assert trace == {tick: reference[tick] for tick in ticks}, trace
        if case == "branch-checkpoint":
            assert state["format"] == 43 and len(state["leaf_work"]["pending"]) > 1
        else:
            assert edits[79, 46, 88] == edits[81, 49, 90] == "OakLog"
            assert edits[84, 46, 88] == "Air"
        record.update(format=state["format"], leaf_work=state.get("leaf_work"))
        return save
    assert edits[79, 46, 77] == "PlacedPoplarLeaves"
    record.update(format=state["format"], leaf_work=state.get("leaf_work"),
                  harvests=state.get("oak_harvests", 0))
    if case == "legacy":
        assert all(edits[point] == "PlacedOakLeaves" for point in CHAIN)
        assert state["format"] == 41 and not record["harvests"]
        assert (folder / "world.bak").read_bytes() == fixture.read_bytes()
        return save
    ticks = range(0, 4) if case == "checkpoint" else range(3 if case == "resume" else 0, 8)
    assert trace == {tick: reference[tick] for tick in ticks}, trace
    if case == "checkpoint":
        assert state["format"] == 43 and state["leaf_work"]["pending"]
    else:
        assert all(edits[point] == "Air" for point in CHAIN)
        assert record["harvests"] == 6 and "leaf_work" not in state
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_log", type=Path)
    parser.add_argument("--branches", action="store_true")
    args = parser.parse_args()
    app, out, java_log = map(Path.resolve, (args.app, args.output, args.java_log))
    if not out.is_relative_to(Path(__file__).resolve().parents[2] / "dist"):
        raise SystemExit("Use a fresh directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
               "script_sha256": digest(Path(__file__)), "java_log_sha256": digest(java_log),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        line_prefix = "M3_LEAF_BRANCH" if args.branches else "M3_LEAVES"
        reference = {int(tick): json.loads(row) for tick, row in re.findall(
            rf"{line_prefix} (\d+) (\[[^\n]+\])", java_log.read_text())}
        assert set(reference) == set(range(13 if args.branches else 8))
        fixture = out / "fixture.json"
        if args.branches:
            make_branch_fixture(fixture)
        else:
            make_fixture(fixture)
        cases = receipt["cases"]
        prefix = "branch-" if args.branches else ""
        checkpoint_case, full_case, resume_case = (prefix + case for case in ("checkpoint", "full", "resume"))
        full = run(binary, out, full_case, fixture, reference, cases.setdefault(full_case, {}))
        checkpoint = run(binary, out, checkpoint_case, fixture, reference, cases.setdefault(checkpoint_case, {}))
        resume = run(binary, out, resume_case, checkpoint, reference, cases.setdefault(resume_case, {}))
        assert full.read_bytes() == resume.read_bytes()
        if not args.branches:
            legacy = out / "legacy-fixture.json"
            make_fixture(legacy, legacy=True)
            run(binary, out, "legacy", legacy, reference, cases.setdefault("legacy", {}))
        assert protected() == before
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
