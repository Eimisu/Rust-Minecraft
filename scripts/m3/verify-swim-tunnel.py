"""Compare Java 26.3 and macOS tunnel traversal and reopen a crawl checkpoint."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
from zlib import crc32

shared = runpy.run_path(str(Path(__file__).with_name("verify-sneak.py")))
ROOT, execute, protected = (shared[name] for name in ("ROOT", "execute", "protected"))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def fixture(path, name):
    wet = name != "crawl"
    bank = name.startswith("bank_")
    surface = bank or name.startswith("surface_")
    water_top = 46 if bank else 47
    edits = []
    for x in range(74, 97):
        for z in range(78, 81):
            for y in range(44, 51):
                wall = z != 79 or x in (74, 96)
                roof = (not surface and 79 <= x < 82 and y == 46
                        or bank and name != "bank_open" and 80 <= x < 84 and y == 48)
                block = ("Stone" if y == 44 or roof or y <= water_top and (wet and wall or bank and x >= 80)
                         else "Water" if wet and y <= water_top else "Air")
                edits.append(([x, y, z], block))
    start_x = 77.7 if name == "bank_entry" else 77.5 if wet else 79.5
    pose = {"feet": [start_x, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False}
    state = {"format": 14, "generator": 1, "seed": 42, "edits": edits, "pose": pose,
             "hotbar": {"selected": 0, "blocks": ["Air"] * 9}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 14 {crc32(body):08x}\n".encode() + body)
    return pose


def samples(log, name):
    pattern = (rf"(?m)^M3_SWIM {name} (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) ([\d.]+) "
               r"(\w+) (true|false)(?: (true|false))?$")
    return [{"tick": int(tick), "x": float(x), "y": float(y), "eye": float(eye),
             "body": float(body), "pose": pose, "swimming": swimming == "true",
             **({"eye_wet": eye_wet == "true"} if eye_wet else {})}
            for tick, x, y, eye, body, pose, swimming, eye_wet in re.findall(pattern, log.read_text())]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_result", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    output.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "protected_before": protected(), "cases": {},
              "source_manifest_sha256": digest(args.source_manifest), "binary_sha256": digest(binary),
              "java_result_sha256": digest(args.java_result), "verifier_sha256": digest(Path(__file__))}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app], check=True)
        java = json.loads(args.java_result.read_bytes())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        for name, reference in java["swim_samples"].items():
            save = output / f"{name}.json"
            pose = fixture(save, name)
            if name == "crawl":
                crawl_pose = pose
            run = output / name
            ran = execute(binary, run, f"tunnel-{name}", 2, 1, save, check_gpu=True)
            log = run / "process.log"
            rows = samples(log, name)
            full = len(rows) == len(reference) == 60
            pairs = list(zip(rows, reference))
            error = {key: max((abs(a[key] - b[key]) for a, b in pairs), default=None)
                     for key in ("x", "y", "eye", "body")}
            mismatch = [a["tick"] for a, b in pairs if (a["pose"], a["swimming"]) != (b["pose"], b["swimming"])]
            checks = {"runtime": ran, "ticks": full and [a["tick"] for a in rows] == list(range(60)),
                      "posture": full and not mismatch,
                      "path": full and max(error["x"], error["y"]) < .005,
                      "dimensions": full and max(error["eye"], error["body"]) < .00001}
            if reference and "eye_wet" in reference[0]:
                checks["waterline"] = full and all(a.get("eye_wet") == b["eye_wet"] for a, b in pairs)
            result["cases"][name] = {"checks": checks, "max_error_blocks": error, "posture_mismatch": mismatch,
                                     "samples": rows, "fixture_sha256": digest(save), "log_sha256": digest(log)}
        first = output / "first-checkpoint"
        second = output / "reopened-checkpoint"
        first_ok = execute(binary, first, "tunnel-reopen", 2, 1, output / "crawl.json",
                           check_gpu=True, capture_frame=True)
        second_ok = execute(binary, second, "tunnel-reopen", 2, 1, first / "world.json", check_gpu=True)
        first_save = first / "world.json"
        reopened_save = second / "world.json"
        result["cases"]["reopen"] = {
            "checks": {
                "runtime": first_ok and second_ok,
                "prone_at_both_starts": all(
                    len(rows) == 1 and rows[0]["pose"] == "SWIMMING" and not rows[0]["swimming"]
                    and abs(rows[0]["eye"] - .4) < .00001
                    for rows in (samples(first / "process.log", "reopen"),
                                 samples(second / "process.log", "reopen"))
                ),
                "save_unchanged": digest(first_save) == digest(reopened_save),
                "location_kept": json.loads(first_save.read_bytes().split(b"\n", 1)[1])["pose"] == crawl_pose,
            },
            "save_sha256": digest(reopened_save),
        }
        if all(all(case["checks"].values()) for case in result["cases"].values()):
            result["status"] = "passed"
    except (AssertionError, KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != result["protected_before"]:
            result.update(status="failed", error="Real profile hashes changed")
        (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    for name, case in result["cases"].items():
        print(name, case["checks"], case.get("max_error_blocks"), case.get("posture_mismatch"))
    print(result["status"], result.get("error", ""))
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
