"""Run the packaged RustCraft renderer against fresh, isolated worlds."""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import shutil
import statistics
import subprocess
import sys
import time
import zlib


def summarize(directory):
    with (directory / "frames.csv").open() as source:
        rows = list(csv.DictReader(source))
    with (directory / "process.csv").open() as source:
        samples = list(csv.DictReader(source))
    frames = sorted(float(row["frame_ms"]) for row in rows)
    if not frames or len(samples) < 2:
        raise ValueError("Insufficient frame or resident-memory samples")
    first, last = samples[0], samples[-1]
    elapsed = float(last["elapsed_s"]) - float(first["elapsed_s"])
    if elapsed <= 0.0:
        raise ValueError("Invalid process sample interval")
    rss = [int(sample["rss_bytes"]) for sample in samples]
    times = [float(sample["elapsed_s"]) for sample in samples]
    weighted_rss = sum((a + b) / 2 * (end - start)
                       for a, b, start, end in zip(rss, rss[1:], times, times[1:])) / elapsed
    return {
        "frame_clock": "RustCraft process frame loop",
        "frames": len(frames),
        "frame_interval_sum_s": sum(frames) / 1000,
        "mean_fps": 1000 / statistics.mean(frames),
        "one_percent_low_fps": 1000 / statistics.mean(frames[-math.ceil(len(frames) / 100):]),
        "p99_frame_ms": frames[math.ceil(len(frames) * .99) - 1],
        "cpu_percent_one_core": (int(last["cpu_ns"]) - int(first["cpu_ns"])) * 100 / (1e9 * elapsed),
        "mean_rss_bytes_time_weighted": weighted_rss,
        "peak_sampled_rss_bytes": max(rss),
        "process_samples": len(samples),
        "process_window_seconds": elapsed,
        "median_process_interval_s": statistics.median(b - a for a, b in zip(times, times[1:])),
    }


def read_world(path):
    data = path.read_bytes()
    header, _, payload = data.partition(b"\n")
    checksum = zlib.crc32(payload)
    versions = {f"RUSTCRAFT {version} {checksum:08x}".encode(): version for version in range(2, 48)}
    if header not in versions:
        raise ValueError(f"Unsupported save header or invalid checksum at {path}")
    world = json.loads(payload)
    if world["format"] != versions[header]:
        raise ValueError(f"Save version does not match the header at {path}")
    return world["seed"], {tuple(point): block for point, block in world["edits"]}


def execute(binary, directory, scene, seconds, warmup, fixture=None, stream_check=False,
            check_column_data=False, check_gpu=False, expected_edits=None, capture_frame=False):
    directory.mkdir()
    settings = {
        "RUSTCRAFT_SAVE": str(directory / "world.json"),
        "RUSTCRAFT_M0_OUTPUT": str(directory),
        "RUSTCRAFT_M0_SCENE": scene,
        "RUSTCRAFT_M0_SECONDS": str(seconds),
        "RUSTCRAFT_M0_WARMUP": str(warmup),
    }
    start = time.time()
    result = {"argv": [str(binary)], "environment_overrides": settings}
    if stream_check or check_gpu:
        settings["RUSTCRAFT_M0_LOG"] = "1"
    if capture_frame or (check_gpu and scene == "static"):
        settings["RUSTCRAFT_M0_CAPTURE"] = "1"
    save = directory / "world.json"
    try:
        if fixture is not None:
            shutil.copyfile(fixture, save)
            result["fixture"] = str(fixture)
            result["before_sha256"] = hashlib.sha256(save.read_bytes()).hexdigest()
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith("RUSTCRAFT_")}
        with (directory / "process.log").open("wb") as log:
            completed = subprocess.run([str(binary)], env={**environment, **settings},
                                       stdout=log, stderr=subprocess.STDOUT,
                                       timeout=seconds + warmup + 60, check=False)
        result["returncode"] = completed.returncode
        result["wall_elapsed_s"] = time.time() - start
        log = (directory / "process.log").read_text(errors="replace")
        if save.is_file():
            result["after_sha256"] = hashlib.sha256(save.read_bytes()).hexdigest()
        quit_event = re.search(r"^quit reason=(\S+) saved=(true|false)$", log, re.MULTILINE)
        if quit_event:
            result["quit_reason"] = quit_event[1]
            result["saved_on_exit"] = quit_event[2] == "true"
        if completed.returncode or "quit reason=benchmark saved=true" not in log:
            if (directory / "frames.csv").is_file() and (directory / "process.csv").is_file():
                try:
                    result["partial_measurements"] = summarize(directory)
                except ValueError:
                    pass
            raise RuntimeError("Benchmark process did not finish and save")
        if fixture is not None:
            if "world_loaded existing=true recovered=false" not in log:
                raise RuntimeError("Process did not load the supplied save")
            seed, old_edits = read_world(fixture)
            saved_seed, new_edits = read_world(save)
            if callable(expected_edits):
                expected_edits = expected_edits(log)
            edit_targets = {(79, 25, 79), (80, 25, 79)} if scene in ("edit", "stream", "stress") else set()
            replay_targets = {(79, 46, 79), (80, 46, 79)} if scene == "simulation" else set()
            edited = edit_targets | replay_targets | set(expected_edits or {})
            untouched = (old_edits.keys() | new_edits.keys()) - edited
            if seed != saved_seed or any(old_edits.get(p) != new_edits.get(p) for p in untouched):
                raise RuntimeError("Saved seed or untouched edits changed")
            if edit_targets and (not edit_targets.issubset(new_edits)
                                  or len({new_edits[p] for p in edit_targets}) != 1
                                  or any(new_edits[p] not in ("Air", "Glass") for p in edit_targets)):
                raise RuntimeError("Cross-column edits did not round-trip")
            if expected_edits and any(new_edits.get(point) != block for point, block in expected_edits.items()):
                raise RuntimeError("Saved edits did not match the supplied scene expectations")
            if replay_targets:
                expected_events = [
                    "simulation_edit point=[79, 46, 79] block=Glass",
                    "simulation_edit point=[79, 46, 79] block=Air",
                    "simulation_edit point=[80, 46, 79] block=Air",
                ]
                events = [line for line in log.splitlines() if line.startswith("simulation_edit ")]
                if events != expected_events or "simulation_replay_complete ticks=20" not in log:
                    raise RuntimeError("Fixed-step replay did not produce the expected events")
                if any(new_edits.get(point) != "Air" for point in replay_targets):
                    raise RuntimeError("Fixed-step edits were not saved")
                pose = json.loads(save.read_bytes().split(b"\n", 1)[1])["pose"]
                if not pose["flying"] or pose["feet"][0] <= 80.0:
                    raise RuntimeError("Fixed-step replay did not move across the column edge")
                result["simulation"] = {"ticks": 20, "events": events, "saved_pose": pose}
            result["fixture_seed_and_edits_verified"] = True
        if stream_check:
            events = [tuple(map(int, fields)) for fields in re.findall(
                r"mesh_cache built=(\d+) rebuilt=(\d+) evicted=(\d+) resident=(\d+)", log)]
            if not events or not any(rebuilt == 4 for _, rebuilt, _, _ in events):
                raise RuntimeError("Expected a batched cross-column mesh rebuild")
            first_eviction = next((i for i, (_, _, evicted, _) in enumerate(events) if evicted), None)
            if first_eviction is None or not any(built for built, _, _, _ in events[first_eviction + 1:]):
                raise RuntimeError("Expected mesh eviction followed by a new build")
            result["mesh_cache"] = {
                "new_builds": sum(built for built, _, _, _ in events),
                "rebuilds": sum(rebuilt for _, rebuilt, _, _ in events),
                "evictions": sum(evicted for _, _, evicted, _ in events),
                "peak_resident_columns": max(resident for _, _, _, resident in events),
            }
        if seconds >= 1800:
            result["autosaves"] = len(re.findall(r"^save_completed kind=auto ", log, re.MULTILINE))
            if not result["autosaves"] or "save_failed kind=" in log:
                raise RuntimeError("Expected repeated successful autosaves")
        if check_column_data:
            columns = [tuple(map(int, fields)) for fields in re.findall(
                r"world_stream loaded=(\d+) evicted=(\d+) discarded=(\d+) resident=(\d+) pending=(\d+)",
                log)]
            if not columns:
                raise RuntimeError("Expected column data streaming events")
            if any(loaded > 4 or pending > 8 for loaded, _, _, _, pending in columns):
                raise RuntimeError("Column data streaming exceeded its per-frame or queue budget")
            first_eviction = next((i for i, (_, evicted, _, _, _) in enumerate(columns) if evicted), None)
            if first_eviction is None or not any(loaded for loaded, _, _, _, _ in columns[first_eviction + 1:]):
                raise RuntimeError("Expected column data eviction followed by loading")
            result["world_stream"] = {
                "loads": sum(loaded for loaded, _, _, _, _ in columns),
                "evictions": sum(evicted for _, evicted, _, _, _ in columns),
                "discarded": sum(discarded for _, _, discarded, _, _ in columns),
                "peak_resident_columns": max(resident for _, _, _, resident, _ in columns),
                "peak_pending_jobs": max(pending for _, _, _, _, pending in columns),
            }
        if check_gpu:
            gpu_events = [tuple(map(int, fields)) for fields in re.findall(
                r"mesh_cache .*uploaded_bytes=(\d+) released_bytes=(\d+)", log)]
            shutdown = re.search(r"mesh_cache_shutdown released_bytes=(\d+)", log)
            uploaded = sum(event[0] for event in gpu_events)
            replaced_or_evicted = sum(event[1] for event in gpu_events)
            if not shutdown or uploaded <= 0:
                raise RuntimeError("Expected immutable terrain uploads and shutdown cleanup")
            shutdown_bytes = int(shutdown[1])
            if uploaded != replaced_or_evicted + shutdown_bytes:
                raise RuntimeError("Terrain buffer bytes did not balance")
            if stream_check and not replaced_or_evicted:
                raise RuntimeError("Expected terrain buffer deletion while streaming")
            if scene == "static":
                _, marker, measured_log = log.partition("benchmark_sample_window_started")
                if not marker or re.search(r"mesh_cache .*uploaded_bytes=[1-9]", measured_log):
                    raise RuntimeError("Static terrain was re-uploaded after warmup")
                if not (directory / "frame.ppm").is_file():
                    raise RuntimeError("Expected a captured frame")
            result["terrain_gpu_buffers"] = {
                "uploaded_bytes": uploaded,
                "released_during_run_bytes": replaced_or_evicted,
                "released_on_shutdown_bytes": shutdown_bytes,
                "static_reused_after_warmup": scene == "static",
            }
        result.update(summarize(directory))
        if result["frame_interval_sum_s"] < seconds - 1:
            raise RuntimeError("Recorded frame window is shorter than planned")
        # On macOS the game's monotonic clock can exclude system sleep.
        if seconds >= 1800:
            overhead = result["wall_elapsed_s"] - warmup - result["frame_interval_sum_s"]
            result["wall_time_outside_sample_and_warmup_s"] = overhead
            if not -1.0 <= overhead <= 15.0:
                raise RuntimeError("Wall time does not match a continuous stress run")
        result["status"] = "passed"
    except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired) as error:
        result.update(status="failed", error=str(error))
    result.setdefault("wall_elapsed_s", time.time() - start)
    (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"run": directory.name, **result}), flush=True)
    return result["status"] == "passed"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path, help="new results directory")
    parser.add_argument("--mode",
                        choices=("baseline", "stress", "preflight", "pilot", "stream", "column-stream",
                                 "gpu-stream", "gpu-stress", "simulation"),
                        default="baseline")
    parser.add_argument("--source-manifest", required=True, type=Path)
    parser.add_argument("--fixture", type=Path, help="copy an existing checksummed RustCraft test save")
    args = parser.parse_args()
    if args.mode in ("stream", "column-stream", "gpu-stream", "gpu-stress") and args.fixture is None:
        parser.error(f"{args.mode} mode requires --fixture")
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    metadata = {
        "python": sys.version,
        "argv": sys.argv,
        "macos": platform.mac_ver()[0],
        "architecture": platform.machine(),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "benchmark_script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "source_manifest_sha256": hashlib.sha256(args.source_manifest.read_bytes()).hexdigest(),
        "source_manifest": str(args.source_manifest.resolve()),
    }
    (output / "run.json").write_text(json.dumps(metadata, indent=2) + "\n")
    if args.mode == "baseline":
        cases = [(scene, repeat, 120, 10) for repeat in range(1, 4)
                 for scene in ("static", "flight", "edit")]
    elif args.mode == "stress":
        cases = [("stress", 1, 1800, 10)]
    elif args.mode == "gpu-stress":
        return 0 if execute(binary, output / "stress-1", "stream", 1800, 10, args.fixture,
                            stream_check=True, check_column_data=True, check_gpu=True) else 1
    elif args.mode == "pilot":
        cases = [("static", 1, 8, 2), ("edit", 1, 8, 2)]
    elif args.mode == "simulation":
        fixture = output / "replay-fixture.json"
        body = json.dumps({
            "format": 2,
            "seed": 42,
            "pose": {"feet": [77.5, 45.0, 79.5], "yaw": 0.0, "pitch": 0.0, "flying": False},
            "edits": [[[80, 46, 79], "Stone"], [[73, 48, 76], "Wool"]],
        }, separators=(",", ":")).encode()
        fixture.write_bytes(f"RUSTCRAFT 2 {zlib.crc32(body):08x}\n".encode() + body)
        replay = output / "replay-1"
        if not execute(binary, replay, "simulation", 4, 1, fixture):
            return 1
        return 0 if execute(binary, output / "restart-1", "static", 4, 1,
                            replay / "world.json") else 1
    elif args.mode in ("stream", "column-stream", "gpu-stream"):
        check_gpu = args.mode == "gpu-stream"
        stream = output / "stream-1"
        if not execute(binary, stream, "stream", 12, 2, args.fixture, stream_check=True,
                       check_column_data=args.mode != "stream", check_gpu=check_gpu):
            return 1
        return 0 if execute(binary, output / "restart-1", "static", 4, 1,
                            stream / "world.json", check_gpu=check_gpu) else 1
    else:
        cases = [("static", 1, 8, 2)]
    results = [execute(binary, output / f"{scene}-{repeat}", scene, seconds, warmup, args.fixture)
               for scene, repeat, seconds, warmup in cases]
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
