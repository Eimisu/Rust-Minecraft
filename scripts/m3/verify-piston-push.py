"""Compare signed RustCraft window runs with Java 26.3 player displacement."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import zlib


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_receipt", type=Path)
    parser.add_argument("source_manifest", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    out = args.output.resolve()
    if not out.is_relative_to(root / "dist"):
        parser.error("Use a fresh directory below dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    protected = Path.home() / "Library/Application Support/RustCraft"
    originals = [protected / "world.json", protected / "world.bak"]

    def live_hashes():
        return {path.name: digest(path) if path.is_file() else None for path in originals}

    java = json.loads(args.java_receipt.read_text())
    scenes = ("east", "wall", "up", "side", "pull")
    tolerance = 0.00005
    result = {
        "status": "failed",
        "binary_sha256": digest(binary),
        "source_sha256": digest(args.source_manifest),
        "java_sha256": digest(args.java_receipt),
        "driver_sha256": digest(Path(__file__)),
        "protected_before": live_hashes(),
        "maximum_axis_tolerance_blocks": tolerance,
        "cases": {},
    }
    try:
        process = java["first_process"]
        assert java["status"] == "passed"
        assert digest(args.java_receipt.with_name(process["log"])) == process["log_sha256"]
        reference = {(scene, tick): xyz for scene, tick, *xyz in java["piston_push_samples"]}
        assert list(reference) == [(scene, tick) for scene in scenes for tick in range(12)]

        fixture = out / "fixture.json"
        data = {"format": 5, "generator": 1, "seed": 42, "edits": [],
                "pose": {"feet": [84.5, 50, 79.5], "yaw": 3.14, "pitch": 0, "flying": True},
                "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
        payload = json.dumps(data, separators=(",", ":")).encode()
        fixture.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(payload):08x}\n".encode() + payload)
        original_environment = {key: value for key, value in os.environ.items()
                                if not key.startswith("RUSTCRAFT_")}

        def run(name, reference_scene, first=0, last=11, saved=fixture):
            folder = out / name
            folder.mkdir()
            world = folder / "world.json"
            shutil.copyfile(saved, world)
            log = folder / "process.log"
            environment = {
                "RUSTCRAFT_SAVE": str(world),
                "RUSTCRAFT_M0_OUTPUT": str(folder),
                "RUSTCRAFT_M0_SCENE": f"piston-push-{name}",
                "RUSTCRAFT_M0_LOG": "1",
                "RUSTCRAFT_M0_WARMUP": "1.5",
                "RUSTCRAFT_M0_SECONDS": "1.5",
                "RUSTCRAFT_M0_CAPTURE": "1",
            }
            case = {"argv": [str(binary)], "environment": environment, "input_sha256": digest(saved)}
            result["cases"][name] = case
            with log.open("wb") as output:
                with subprocess.Popen([binary], env=original_environment | environment,
                                      cwd=root, stdout=output, stderr=subprocess.STDOUT) as child:
                    case["pid"] = child.pid
                    try:
                        case["returncode"] = child.wait(timeout=25)
                    except subprocess.TimeoutExpired:
                        child.kill()
                        child.wait()
                        raise
            raw = log.read_text()
            rows = [(scene, int(tick), [float(value) for value in xyz.split()])
                    for scene, tick, xyz in re.findall(r"(?m)^M3_PISTON_PUSH (\w+) (\d+) (.+)$", raw)]
            expected = [reference[reference_scene, tick] for tick in range(first, last + 1)]
            case.update(samples=rows, expected=expected, log_sha256=digest(log))
            assert case["returncode"] == 0 and "world_loaded existing=true recovered=false" in raw
            assert "quit reason=benchmark saved=true" in raw and "benchmark_capture_failed" not in raw
            assert [(scene, tick) for scene, tick, _ in rows] == [
                (reference_scene, tick) for tick in range(first, last + 1)]
            assert all(len(xyz) == 3 for _, _, xyz in rows)
            case["maximum_axis_error_blocks"] = max(
                abs(a - b) for (_, _, xyz), values in zip(rows, expected)
                for a, b in zip(xyz, values))
            case.update(output_sha256=digest(world), frame_sha256=digest(folder / "frame.ppm"))
            assert case["maximum_axis_error_blocks"] <= tolerance, name
            case["status"] = "passed"
            return world

        worlds = {scene: run(scene, scene) for scene in scenes}
        checkpoint = run("wall-checkpoint", "wall", last=3)
        header, body = checkpoint.read_bytes().split(b"\n", 1)
        snapshot = json.loads(body)
        assert header == f"RUSTCRAFT 21 {zlib.crc32(body):08x}".encode()
        assert snapshot["piston_motions"][0]["remaining"] == 1
        resumed = run("wall-resume", "wall", first=3, saved=checkpoint)
        assert resumed.read_bytes() == worlds["wall"].read_bytes()
        assert result["cases"]["wall-resume"]["pid"] != result["cases"]["wall-checkpoint"]["pid"]
        result["status"] = "passed"
    except (AssertionError, OSError, KeyError, ValueError, subprocess.SubprocessError) as error:
        result["error"] = repr(error)
    result["protected_after"] = live_hashes()
    if result["protected_after"] != result["protected_before"]:
        result.update(status="failed", error="Live profile hash changed")
    (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(result["status"], result.get("error", ""))
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
