"""Resave a v1 shelf mushroom fixture and reopen it in the signed macOS game."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import zlib


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify_manifest(path, log, root):
    with log.open("wb") as stream:
        subprocess.run(["/usr/bin/shasum", "-a", "256", "-c", str(path)], cwd=root,
                       stdout=stream, stderr=subprocess.STDOUT, check=True)


def run_static(binary, directory, fixture):
    directory.mkdir()
    world = directory / "world.json"
    shutil.copyfile(fixture, world)
    settings = {
        "RUSTCRAFT_SAVE": str(world), "RUSTCRAFT_M0_OUTPUT": str(directory),
        "RUSTCRAFT_M0_SCENE": "static", "RUSTCRAFT_M0_SECONDS": "4", "RUSTCRAFT_M0_WARMUP": "1",
        "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    args = [str(binary)]
    before = sha(world)
    (directory / "command.json").write_text(json.dumps({"argv": args, "environment": settings}, indent=2) + "\n")
    env = {key: value for key, value in os.environ.items() if not key.startswith("RUSTCRAFT_")}
    with (directory / "process.log").open("wb") as log:
        process = subprocess.Popen(args, env={**env, **settings}, stdout=log, stderr=subprocess.STDOUT)
        try:
            returncode = process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            raise
    log = (directory / "process.log").read_text(errors="replace")
    return {
        "pid": process.pid, "returncode": returncode, "before_sha256": before, "after_sha256": sha(world),
        "loaded_and_saved": returncode == 0 and "world_loaded existing=true recovered=false" in log
        and "quit reason=benchmark saved=true" in log,
        "captured_frame": (directory / "frame.ppm").is_file(),
    }


def checksummed_snapshot(path):
    header, body = path.read_bytes().split(b"\n", 1)
    if header != f"RUSTCRAFT 2 {zlib.crc32(body):08x}".encode():
        raise ValueError(f"Expected a valid v2 save at {path}")
    return json.loads(body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    dist = root / "dist"
    out = args.output.resolve()
    if not out.is_relative_to(dist) or out == dist:
        parser.error("Use a fresh output directory under dist")
    out.mkdir(parents=True)
    package = dist / "m1-water-occlusion"
    app = package / "release/Minecraft.app"
    binary = app / "Contents/MacOS/rustcraft"
    package_sha, binary_sha, source_sha = [line.split()[0] for line in
                                          (package / "versions.sha256").read_text().splitlines()]
    fixture_v4 = dist / "m1-shelf-mushroom/fixture-v4.json"
    protected = dist / "m1-shelf-mushroom/protected.sha256"
    protected_manifest = out / "protected.sha256"
    protected_manifest.write_text(protected.read_text() + f"{sha(fixture_v4)}  {fixture_v4}\n")
    verify_manifest(protected_manifest, out / "protected-before.log", root)
    verify_manifest(package / "versions.sha256", out / "package.log", root)
    verify_manifest(package / "source-sha256.txt", out / "source.log", root)
    with (out / "codesign.log").open("wb") as log:
        subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", "--verbose=2", str(app)],
                       stdout=log, stderr=subprocess.STDOUT, check=True)

    snapshot = json.loads(fixture_v4.read_bytes().split(b"\n", 1)[1])
    block = [79, 46, 79]
    entry = next(edit for edit in snapshot["edits"] if edit[0] == block)
    if entry[1] != "ShelfMushroomWest":
        raise ValueError("Expected west-facing shelf mushroom in source fixture")
    entry[1] = "ShelfMushroom"
    snapshot["format"] = 1
    fixture = out / "fixture-v1.json"
    fixture.write_text(json.dumps(snapshot, separators=(",", ":")))

    result = {
        "test": "Signed macOS app round-trips a legacy shelf mushroom and preserves the v1 backup",
        "status": "failed", "device": subprocess.check_output(
            ["/usr/sbin/sysctl", "-n", "machdep.cpu.brand_string", "hw.model"], text=True).splitlines(),
        "macos": platform.mac_ver()[0], "architecture": platform.machine(),
        "package_zip_sha256": package_sha, "binary_sha256": binary_sha, "source_manifest_sha256": source_sha,
        "command": [sys.executable, *sys.argv], "fixture_v1_sha256": sha(fixture),
        "test_cell": block, "before_block": entry[1],
    }
    try:
        migration = out / "migration"
        result["migration"] = run_static(binary, migration, fixture)
        updated = migration / "world.json"
        first = checksummed_snapshot(updated)
        result["after_block"] = next(value for cell, value in first["edits"] if cell == block)
        snapshot["format"] = 2
        result["migration"]["state_preserved"] = first == snapshot
        result["migration"]["v1_backup_preserved"] = sha(migration / "world.bak") == sha(fixture)
        result["reopen"] = run_static(binary, out / "reopen", updated)
        result["reopen"]["same_bytes"] = sha(out / "reopen/world.json") == sha(updated)
        result["reopen"]["independent_process"] = result["reopen"]["pid"] != result["migration"]["pid"]
        checks = {
            "both_processes_loaded_rendered_and_saved": all(
                result[step]["loaded_and_saved"] and result[step]["captured_frame"]
                for step in ("migration", "reopen")),
            "legacy_snapshot_state_preserved": result["migration"]["state_preserved"],
            "legacy_source_backup_preserved": result["migration"]["v1_backup_preserved"],
            "same_bytes_on_independent_reopen": result["reopen"]["same_bytes"]
            and result["reopen"]["independent_process"],
        }
        result["checks"] = checks
        if all(checks.values()):
            result["status"] = "passed"
    except (OSError, ValueError, StopIteration, subprocess.SubprocessError) as problem:
        result["error"] = str(problem)
    try:
        verify_manifest(protected_manifest, out / "protected-after.log", root)
    except subprocess.CalledProcessError as problem:
        result.update(status="failed", protected_error=str(problem))
    result["protected_files_match"] = "protected_error" not in result
    result["evidence"] = {str(path.relative_to(root)): sha(path) for path in
                          [Path(__file__).resolve(), *sorted(out.rglob("*"))]
                          if path.is_file() and path.suffix != ".lock"}
    (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({key: value for key, value in result.items() if key != "evidence"}, indent=2))
    return result["status"] != "passed"


if __name__ == "__main__":
    sys.exit(main())
