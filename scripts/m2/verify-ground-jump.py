"""Compare signed macOS game runs against the observed Java ground jump."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
from zlib import crc32


root = Path(__file__).resolve().parents[2]
execute = runpy.run_path(str(root / "scripts/benchmark-macos.py"))["execute"]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("app", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("source_manifest", type=Path)
parser.add_argument("java_result", type=Path)
args = parser.parse_args()
out = args.output.resolve()
if not out.is_relative_to(root / "dist"):
    parser.error("Use a fresh output directory under dist")
out.mkdir()


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


app = args.app.resolve()
binary = app / "Contents/MacOS/rustcraft"
result = {
    "status": "failed",
    "binary_sha256": digest(binary),
    "source_manifest_sha256": digest(args.source_manifest),
    "java_result_sha256": digest(args.java_result),
    "verifier_sha256": digest(Path(__file__)),
    "maximum_allowed_height_error_blocks": 0.00005,
    "cases": {},
}
try:
    subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
    java = json.loads(args.java_result.read_bytes())
    if java["status"] != "passed" or not java["real_world_directory_matches"]:
        raise ValueError("The Java reference run did not pass")
    for name in ("tap", "held", "ceiling"):
        fixture = out / f"fixture-{name}.json"
        player = {"feet": [77.5, 45.0, 79.5], "yaw": 0.0, "pitch": 0.0, "flying": False}
        body = json.dumps({
            "format": 5, "generator": 1, "seed": 42, "pose": player,
            "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
            "edits": [[[77, y, 79], "Stone" if y == 44 or (name == "ceiling" and y == 47) else "Air"]
                      for y in range(44, 49)],
        }, separators=(",", ":")).encode()
        fixture.write_bytes(f"RUSTCRAFT 5 {crc32(body):08x}\n".encode() + body)
        output = out / name
        run_ok = execute(binary, output, f"jump-{name}", 5, 1, fixture, check_gpu=True)
        log = output / "process.log"
        samples = [(int(tick), float(y) - 45.0) for tick, y in re.findall(
            r"(?m)^jump_sample tick=(\d+) y=([\d.]+)$", log.read_text())]
        reference = java["jump_samples"][name]
        if [tick for tick, _ in samples] != [sample["tick"] for sample in reference]:
            result["cases"][name] = {"status": "failed", "samples": samples, "log_sha256": digest(log)}
            continue
        errors = [abs(height - sample["height"]) for (_, height), sample in zip(samples, reference)]
        save = output / "world.json"
        saved_player = json.loads(save.read_bytes().split(b"\n", 1)[1])["pose"]
        reopen = out / f"{name}-reopen"
        reopen_ok = execute(binary, reopen, "static", 3, 1, save, check_gpu=True)
        hashes_match = digest(save) == digest(reopen / "world.json")
        pose_ok = (
            saved_player["feet"][::2] == [77.5, 79.5] and not saved_player["flying"]
            and abs(saved_player["feet"][1] - 45.0 - samples[-1][1]) < 0.00005
        )
        peak_tick, peak = max(samples, key=lambda sample: sample[1])
        passed = run_ok and reopen_ok and hashes_match and pose_ok and max(errors) <= 0.00005
        result["cases"][name] = {
            "status": "passed" if passed else "failed",
            "maximum_error_blocks": max(errors), "peak_height_blocks": peak, "peak_tick": peak_tick,
            "samples": samples, "saved_pose": saved_player, "saved_sha256": digest(save),
            "reopened_sha256": digest(reopen / "world.json"), "log_sha256": digest(log),
            "run_passed": run_ok, "reopen_passed": reopen_ok, "pose_matches_samples": pose_ok,
        }
    if all(case["status"] == "passed" for case in result["cases"].values()):
        result["status"] = "passed"
except (AssertionError, OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
    result["error"] = str(error)
(out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
print(result["status"], {name: case["status"] for name, case in result["cases"].items()})
raise SystemExit(result["status"] != "passed")
