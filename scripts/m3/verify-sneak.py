"""Compare packaged macOS sneak replays against the Java 26.3 client."""

import argparse
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import runpy
import subprocess
from zlib import crc32

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
execute = runpy.run_path(str(ROOT / "scripts/benchmark-macos.py"))["execute"]


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")
            if (profile / name).is_file()}


def fixture(path, name, pose=None):
    diagonal = name.endswith("_diagonal")
    corner = name == "corner_diagonal"
    edits = []
    for x in range(75, 98):
        for y in range(44 if diagonal else 30, 49):
            for z in range(78, 98 if diagonal else 81):
                block = "Air"
                if y == 44 and (name != "edge" or x < 78):
                    block = "Stone"
                if name.startswith("step_") and y == 45 and x >= 78:
                    block = "Stone" if name == "step_full" else "PoplarSlab"
                if name in ("ceiling", "step_blocked") and y == 46 and z == 79 and 78 <= x < 81:
                    block = "PoplarSlabTop"
                if name == "step_low" and y == 47 and z == 79 and 78 <= x < 81:
                    block = "Stone"
                if corner and (x, z) == (78, 80) and y in (45, 46):
                    block = "Stone"
                edits.append(([x, y, z], block))
    version = 35 if name == "ceiling" or name.startswith("step_") else 14
    state = {
        "format": version, "generator": 1, "seed": 42, "edits": edits,
        "pose": pose or {"feet": [77.5, 45., 79.414 if corner else 79.5],
                         "yaw": math.radians(55 if corner else 45 if diagonal else 0),
                         "pitch": 0., "flying": False},
        "hotbar": {"selected": 0, "blocks": ["Air"] * 9},
    }
    payload = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {version} {crc32(payload):08x}\n".encode() + payload)


def sample(log, name):
    pattern = rf"(?m)^M3_SNEAK {re.escape(name)} (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) (true|false)(?: (-?[\d.]+))?$"
    return [{"tick": int(tick), "x": float(x), "y": float(y), "eye": float(eye),
             "crouching": crouch == "true", **({"z": float(z)} if z else {})}
            for tick, x, y, eye, crouch, z in re.findall(pattern, log.read_text())]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("--diagonal-only", action="store_true")
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    summary = {
        "status": "failed",
        "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.source_manifest),
        "java_result_sha256": digest(args.java_result),
        "protected_before": protected(),
        "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", str(args.app)], check=True)
        reference = json.loads(args.java_result.read_bytes())
        assert reference["status"] == "passed" and reference["real_world_directory_matches"]
        for name, java in reference["sneak_samples"].items():
            if args.diagonal_only and not name.endswith("_diagonal"):
                continue
            initial = out / f"{name}.json"
            fixture(initial, name)
            output = out / name
            run_ok = execute(binary, output, f"sneak-{name}", 2, 1, initial, check_gpu=True)
            log = output / "process.log"
            rows = sample(log, name)
            # Both fixtures have clear air during the initial ledge descent.
            # Below that range, the two world generators have different terrain.
            compare = slice(0, 42 if name == "edge" else 75)
            pairs = list(zip(rows[compare], java[compare], strict=True))
            posture_mismatch = [a["tick"] for a, b in pairs if a["crouching"] != b["crouching"]]
            max_error = {key: max(abs(a[key] - b[key]) for a, b in pairs) for key in ("x", "y", "eye")}
            checks = {
                "runtime": run_ok,
                "ticks": [row["tick"] for row in rows] == list(range(75)),
                "posture": not posture_mismatch,
                "eye_height": max_error["eye"] < 0.00001,
                "horizontal_path": max_error["x"] < 0.005,
                "vertical_path": max_error["y"] < 0.005,
            }
            if name.endswith("_diagonal"):
                max_error["z"] = (max(abs(a["z"] - b["z"]) for a, b in pairs)
                                  if all("z" in a and "z" in b for a, b in pairs) else None)
                checks["depth_path"] = max_error["z"] is not None and max_error["z"] < 0.005
            summary["cases"][name] = {"checks": checks, "max_error_blocks": max_error,
                                      "compared_ticks": len(pairs),
                                      "posture_mismatch_ticks": posture_mismatch, "samples": rows,
                                      "log_sha256": digest(log), "fixture_sha256": digest(initial)}
        if args.diagonal_only:
            assert len(summary["cases"]) == 2, "Missing diagonal references"
        else:
            for name in ("avatar-standing", "avatar"):
                initial = out / f"{name}.json"
                fixture(initial, name)
                output = out / name
                run_ok = execute(binary, output, f"sneak-{name}", 2, 1, initial, check_gpu=True, capture_frame=True)
                rows = sample(output / "process.log", name)
                summary["cases"][name] = {
                    "checks": {"runtime": run_ok, "posture": rows[-1]["crouching"] == (name == "avatar")},
                    "last_sample": rows[-1],
                    "frame_sha256": digest(output / "frame.ppm"),
                }
            poses = [Image.open(out / name / "frame.ppm").convert("RGB") for name in ("avatar-standing", "avatar")]
            width, height = poses[0].size
            assert poses[1].size == (width, height)
            comparison = Image.new("RGB", (width, height // 2))
            leg_extents = []
            for index, frame in enumerate(poses):
                center = frame.crop((int(width * .42), int(height * .52), int(width * .58), int(height * .88)))
                rows = [i // center.width for i, (r, g, b) in enumerate(center.get_flattened_data())
                        if 30 < b < 160 and b > r * 1.4 and b > g * 1.4]
                assert rows, "Avatar leg pixels missing"
                leg_extents.append(max(rows) - min(rows))
                comparison.paste(frame.resize((width // 2, height // 2)), (index * width // 2, 0))
            comparison.save(out / "avatar-comparison.png")
            summary["cases"]["avatar"]["checks"]["shortened_leg_projection"] = leg_extents[0] - leg_extents[1] >= 20
            summary["cases"]["avatar"]["leg_extents_pixels"] = leg_extents
            summary["cases"]["avatar"]["comparison_sha256"] = digest(out / "avatar-comparison.png")

            initial = out / "under-ceiling.json"
            pose = {"feet": [79.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False}
            fixture(initial, "ceiling", pose)
            record = summary["cases"]["ceiling-reopen"] = {"checks": {}}
            for name, source in (("under-ceiling", initial), ("under-ceiling-reopen", out / "under-ceiling/world.json")):
                output = out / name
                run_ok = execute(binary, output, "sneak-avatar-standing", 2, 1, source, check_gpu=True)
                rows = sample(output / "process.log", "avatar-standing")
                snapshot = (output / "world.json").read_bytes()
                record["checks"][name] = (run_ok and len(rows) == 75 and all(row["crouching"] for row in rows)
                                          and json.loads(snapshot.split(b"\n", 1)[1])["pose"] == pose)
                record[f"{name}_sha256"] = sha256(snapshot).hexdigest()
        assert all(all(case["checks"].values()) for case in summary["cases"].values())
        summary["status"] = "passed"
    except (AssertionError, KeyError, IndexError, OSError, ValueError, subprocess.SubprocessError) as error:
        summary["error"] = str(error)
    finally:
        summary["protected_after"] = protected()
        if summary["protected_after"] != summary["protected_before"]:
            summary["status"] = "failed"
            summary["error"] = "Real Rust profile hashes changed during isolated replays"
        (out / "result.json").write_text(json.dumps(summary, indent=2) + "\n")
    for name, case in summary["cases"].items():
        print(name, case["checks"], case.get("max_error_blocks"), case.get("posture_mismatch_ticks"))
    print(summary["status"], summary.get("error", ""))
    return summary["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
