"""Verify natural leaves across real column eviction and an independent reopen."""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import zlib
from pathlib import Path

# The related verifier supplies this same cross-column leaf chain.
from importlib import util


ROOT = Path(__file__).resolve().parents[2]
spec = util.spec_from_file_location("leaf_decay", Path(__file__).with_name("verify-leaf-decay.py"))
fixtures = util.module_from_spec(spec)
spec.loader.exec_module(fixtures)


def replay(binary, output, case, initial, receipt):
    folder = output / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(initial, save)
    options = folder / "world.json.options.json"
    options.write_text('{"render_distance":4}\n')
    overrides = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                 "RUSTCRAFT_M0_OUTPUT": str(folder),
                 "RUSTCRAFT_M0_SCENE": f"survival-leaf-revisit-{case}",
                 "RUSTCRAFT_M0_SECONDS": "5.5", "RUSTCRAFT_M0_WARMUP": "1.25"}
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record = receipt["cases"].setdefault(case, {})
    record.update(environment=overrides, initial_sha256=fixtures.digest(initial))
    with log.open("wb") as stream:
        result = subprocess.run([binary], env=env | overrides, stdout=stream,
                                stderr=subprocess.STDOUT, timeout=35)
    contents = log.read_text()
    stages = re.findall(r"^M3_LEAF_REVISIT (.+)$", contents, re.MULTILINE)
    record.update(returncode=result.returncode, log_sha256=fixtures.digest(log),
                  save_sha256=fixtures.digest(save), stages=stages)
    assert result.returncode == 0 and "quit reason=benchmark saved=true" in contents
    assert "world_loaded existing=true recovered=false" in contents
    unsupported = "[" + ", ".join(["Some(7)"] * 6) + "]"
    expected = {
        "checkpoint": [f"loaded {unsupported}", f"evicted {unsupported}"],
        "full": [f"loaded {unsupported}", f"evicted {unsupported}", f"reloaded {unsupported}"],
        "resume": [f"resumed {unsupported}", f"reloaded {unsupported}"],
    }[case]
    assert stages[:len(expected)] == expected, stages
    if case != "resume":
        load_pos = contents.index("M3_LEAF_REVISIT loaded")
        evict_pos = contents.index("M3_LEAF_REVISIT evicted")
        evictions = re.findall(r"world_stream loaded=\d+ evicted=([1-9]\d*)",
                               contents[load_pos:evict_pos])
        assert evictions
        record["columns_evicted_before_away_tick_completion"] = sum(map(int, evictions))
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f'RUSTCRAFT {state["format"]} {zlib.crc32(body):08x}'.encode()
    edits = {tuple(point): block for point, block in state["edits"]}
    assert edits[79, 46, 77] == "PlacedPoplarLeaves"
    if case == "checkpoint":
        assert len(stages) == len(expected)
        assert state["format"] == 43 and not state.get("oak_harvests")
        assert state["pose"]["feet"] == [-176.5, 45.0, -176.5]
        assert state["leaf_work"] == {
            "distances": [[list(point), 7] for point in fixtures.CHAIN],
            "pending": [], "decay_tick": 2051,
        }
        assert all(edits[point] == "OakLeaves" for point in fixtures.CHAIN)
    else:
        assert len(stages) == len(expected) + 1
        decayed = re.fullmatch(
            r"decayed (\d+) \[Air, Air, Air, Air, Air, Air\] PlacedPoplarLeaves", stages[-1])
        assert decayed and 0 < int(decayed[1]) <= 16_384
        assert all(edits[point] == "Air" for point in fixtures.CHAIN)
        assert state["oak_harvests"] == 6 and "leaf_work" not in state
        record["decay_completed_after_active_ticks"] = int(decayed[1])
    assert (folder / "world.bak").read_bytes() == initial.read_bytes()
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    app, output = args.app.resolve(), args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    output.mkdir()
    before = fixtures.protected()
    binary = app / "Contents/MacOS/rustcraft"
    receipt = {"status": "failed", "command": sys.argv, "binary_sha256": fixtures.digest(binary),
               "script_sha256": fixtures.digest(Path(__file__)),
               "fixture_script_sha256": fixtures.digest(Path(fixtures.__file__)),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        initial = output / "fixture.json"
        fixtures.make_fixture(initial)
        _, body = initial.read_bytes().split(b"\n", 1)
        state = json.loads(body)
        state["pose"]["flying"] = True
        raw = json.dumps(state, separators=(",", ":")).encode()
        initial.write_bytes(f"RUSTCRAFT 42 {zlib.crc32(raw):08x}\n".encode() + raw)
        full = replay(binary, output, "full", initial, receipt)
        checkpoint = replay(binary, output, "checkpoint", initial, receipt)
        resumed = replay(binary, output, "resume", checkpoint, receipt)
        assert full.read_bytes() == resumed.read_bytes()
        assert fixtures.protected() == before
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = fixtures.protected()
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
