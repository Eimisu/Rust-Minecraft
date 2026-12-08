"""Compare macOS Shift movement in water and flight with a local Java 26.3 run."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
from zlib import crc32

ROOT = Path(__file__).resolve().parents[2]
execute = runpy.run_path(str(ROOT / "scripts/benchmark-macos.py"))["execute"]
CASES = ("shallow_shift", "deep_shift", "flight_shift", "flight_ground", "flight_ceiling")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")
            if (profile / name).is_file()}


def fixture(path, name):
    flight = name.startswith("flight_")
    fluid_top = {"shallow_shift": 45, "deep_shift": 47}.get(name, 44)
    start_y = {"shallow_shift": 45., "deep_shift": 45.5, "flight_ground": 46.5}.get(name, 49.)
    start = [77.5, start_y, 79.5]
    edits = []
    for x in range(74, 98):
        for z in range(78, 81):
            for y in range(44, 54):
                wall = z != 79 or x in (74, 97)
                block = "Air"
                if y == 44 or (name == "flight_ceiling" and y == 51) or (wall and y <= fluid_top):
                    block = "Stone"
                elif y <= fluid_top:
                    block = "Water"
                edits.append(([x, y, z], block))
    payload = json.dumps({
        "format": 5, "generator": 1, "seed": 42, "edits": edits,
        "pose": {"feet": start, "yaw": 0., "pitch": 0., "flying": flight},
        "hotbar": {"selected": 0, "blocks": ["Air"] * 9},
    }, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 5 {crc32(payload):08x}\n".encode() + payload)
    return start


def read_samples(log, name, start):
    pattern = rf"(?m)^M3_DESCEND {name} (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) (true|false) (true|false)$"
    return [
        {"tick": int(tick), "x": float(x) - start[0], "y": float(y) - start[1], "eye": float(eye),
         "crouching": crouching == "true", "flying": flying == "true"}
        for tick, x, y, eye, crouching, flying in re.findall(pattern, log.read_text())
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    summary = {
        "status": "failed", "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.source_manifest), "reference_sha256": digest(args.java_result),
        "verifier_sha256": digest(Path(__file__)), "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app], check=True)
        reference = json.loads(args.java_result.read_bytes())
        assert reference["status"] == "passed" and reference["real_world_directory_matches"]
        for name in CASES:
            initial = out / f"{name}.json"
            start = fixture(initial, name)
            output = out / name
            ran = execute(binary, output, f"movement-{name}", 2, 1, initial, check_gpu=True)
            log = output / "process.log"
            rows = read_samples(log, name, start)
            java = reference["descend_samples"][name]
            full = len(rows) == len(java) == 25
            pairs = list(zip(rows, java))
            error = {key: max((abs(a[key] - b[key]) for a, b in pairs), default=None)
                     for key in ("x", "y", "eye")}
            checks = {
                "runtime": ran, "ticks": full and all(a["tick"] == b["tick"] for a, b in pairs),
                "posture": full and all(a["crouching"] == b["crouching"] for a, b in pairs),
                "flight": full and all(a["flying"] == b["flying"] for a, b in pairs),
                "eye": full and error["eye"] < 0.00001,
                "path": full and max(error["x"], error["y"]) < 0.00015,
            }
            summary["cases"][name] = {"checks": checks, "max_error_blocks": error, "samples": rows,
                                      "fixture_sha256": digest(initial), "log_sha256": digest(log)}
            print(name, checks, error, flush=True)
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
