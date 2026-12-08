"""Compare Shift and right-click in RustCraft windows with the local Java 26.3 client."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
from zlib import crc32

ROOT = Path(__file__).resolve().parents[2]
TARGET = (79, 46, 79)
ADJACENT = (78, 46, 79)
CASES = ("lever_held", "lever_empty", "chest_held", "chest_empty")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")
            if (profile / name).is_file()}


def write_fixture(path, target, held):
    edits = {(x, y, 79): "Stone" if y == 44 else "Air"
             for x in range(74, 82) for y in range(44, 49)}
    edits[TARGET] = target
    edits[(80, 46, 79)] = "Stone"
    state = {
        "format": 14, "generator": 1, "seed": 42, "edits": sorted(edits.items()),
        "pose": {"feet": [77.5, 45., 79.5], "yaw": 0., "pitch": 0.1308997, "flying": False},
        "hotbar": {"selected": 0, "blocks": [held] + ["Air"] * 8},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 14 {crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("helper", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("source_manifest", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    app = args.app.resolve()
    if not out.is_relative_to(ROOT / "dist") or not app.is_relative_to(ROOT / "dist") or app.name != "Minecraft.app":
        parser.error("Use the local RustCraft package and a fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    summary = {
        "status": "failed", "binary_sha256": digest(binary), "helper_sha256": digest(args.helper),
        "reference_sha256": digest(args.reference), "source_manifest_sha256": digest(args.source_manifest),
        "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for case in CASES:
            directory = out / case
            directory.mkdir()
            lever = case.startswith("lever")
            held = case.endswith("held")
            target = "LeverWallWest" if lever else "ChestWest"
            item = "Glass" if held else "Air"
            save = directory / "world.json"
            write_fixture(save, target, item)
            original = digest(save)
            save.with_suffix(".json.options.json").write_text('{"gui_scale":2}\n')
            settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                        "BACKPACK_QA_MODE": "sneak-use", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve())}
            record = summary["cases"][case] = {"input_sha256": original, "environment": settings}
            log = directory / "process.log"
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=environment | settings, stdout=stream,
                                         stderr=subprocess.STDOUT, timeout=25, check=False)
            logs = log.read_text()
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            edits = {tuple(point): block for point, block in state["edits"]}
            expected_target = "LeverWallWestOn" if lever and not held else target
            checks = {
                "window_exit": process.returncode == 0 and "quit reason=window saved=true" in logs,
                "loaded_fixture": "world_loaded existing=true recovered=false" in logs,
                "opened_chest": ("chest_opened point=[79, 46, 79] slots=27" in logs) == (not lever and not held),
                "target": edits.get(TARGET) == expected_target,
                "adjacent": edits.get(ADJACENT, "Air") == item,
                "placement_feedback": ("block_placed point=[78, 46, 79] block=Glass" in logs) == held,
                "held_item": state["hotbar"]["blocks"][0] == item,
                "snapshot_crc": header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode(),
            }
            record.update(checks=checks, target=edits.get(TARGET), adjacent=edits.get(ADJACENT, "Air"),
                          output_sha256=digest(save), log_sha256=digest(log))
            print(case, checks, flush=True)
        if all(all(case["checks"].values()) for case in summary["cases"].values()):
            summary["status"] = "passed"
    except (AssertionError, KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        summary["error"] = str(error)
    finally:
        summary["protected_after"] = protected()
        if summary["protected_after"] != summary["protected_before"]:
            summary["status"] = "failed"
            summary["error"] = "Main Rust profile hashes changed during isolated tests"
        (out / "result.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(summary["status"], summary.get("error", ""))
    return summary["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
