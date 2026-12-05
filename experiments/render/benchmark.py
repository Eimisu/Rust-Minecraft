"""Run the two locally built Metal probes and retain their raw measurements."""

import argparse
import csv
import hashlib
import json
import math
from pathlib import Path
import platform
import re
import runpy
import statistics
import subprocess
import sys
import time
from decimal import Decimal

ROOT = Path(__file__).resolve().parent
GAME_BENCHMARK = ROOT.parents[1] / "scripts" / "benchmark-macos.py"
summarize = runpy.run_path(str(GAME_BENCHMARK))["summarize"]
FRAME_CLOCKS = {
    "bevy": "Bevy Update schedule",
    "winit_wgpu": "winit redraw loop after wgpu present request",
}
FRAMEBUFFER_SIZE = (1536, 1024)
DISPLAY_SCALE = 2.0
SURFACE = re.compile(
    r'^(probe_started|probe_finished) framework=(\w+) backend=(\w+) adapter="(.+)" '
    r'width=(\d+) height=(\d+) scale=([\d.]+) present=(\w+)$', re.MULTILINE,
)


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def surface_settings(log, framework):
    reports = SURFACE.findall(log)
    if [report[0] for report in reports] != ["probe_started", "probe_finished"]:
        raise ValueError("Probe must report surface settings at startup and completion")
    _, name, backend, adapter, width, height, scale, present = reports[0]
    settings = {
        "backend": backend, "adapter": adapter, "width": int(width), "height": int(height),
        "scale": float(scale), "present_mode": present,
    }
    if name != framework or backend != "Metal" or present != "Fifo":
        raise ValueError("Probe did not report the expected framework, Metal backend and FIFO mode")
    if (settings["width"], settings["height"]) != FRAMEBUFFER_SIZE or settings["scale"] != DISPLAY_SCALE:
        raise ValueError("Probe did not report the 1536 × 1024 framebuffer and 2× Retina scale")
    if reports[0][1:] != reports[1][1:]:
        raise ValueError("Probe surface settings changed between startup and completion")
    return settings


def ps_sample(pid):
    sample = subprocess.run(
        ["/bin/ps", "-p", str(pid), "-o", "time=", "-o", "rss="],
        capture_output=True, text=True, timeout=2,
    )
    if sample.returncode == 1 and not sample.stdout.strip():
        return None
    sample.check_returncode()
    cpu_time, rss_kib = sample.stdout.split()
    total = Decimal(0)
    for unit in cpu_time.split(":"):
        total = total * 60 + Decimal(unit)
    return int(total * 1_000_000_000), int(rss_kib) * 1024


def execute_probe(binary, directory):
    directory.mkdir()
    command = [str(binary), str(directory / "frames.csv")]
    result = {"argv": command}
    wall_start = time.time()
    start = time.monotonic()
    log_path = directory / "process.log"
    try:
        with (directory / "process.csv").open("w", newline="") as samples, log_path.open("wb") as log:
            writer = csv.writer(samples)
            writer.writerow(("elapsed_s", "cpu_ns", "rss_bytes"))
            with subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT) as child:
                deadline = start + 35
                next_sample = start
                try:
                    while child.poll() is None:
                        now = time.monotonic()
                        if now >= deadline:
                            raise TimeoutError("Probe exceeded the 35-second process timeout")
                        if now >= next_sample:
                            markers = log_path.read_text(errors="replace")
                            if "probe_sample_started" in markers and "probe_complete" not in markers:
                                sample = ps_sample(child.pid)
                                if sample is not None:
                                    writer.writerow((time.monotonic() - start, *sample))
                                next_sample = now + 1
                        time.sleep(0.1)
                finally:
                    if child.poll() is None:
                        child.kill()
                    result["returncode"] = child.wait()
        result["wall_elapsed_s"] = time.time() - wall_start
        result["monotonic_elapsed_s"] = time.monotonic() - start
        log = log_path.read_text(errors="replace")
        completed = re.search(r"^probe_complete samples=(\d+)$", log, re.MULTILINE)
        if result["returncode"] != 0 or completed is None:
            raise RuntimeError("Probe did not finish and report its frame count")
        result.update(summarize(directory))
        if result["frames"] != int(completed[1]):
            raise ValueError("Frame CSV does not match the probe completion record")
        if (
            not math.isfinite(result["mean_fps"])
            or result["frame_interval_sum_s"] < 9.5
            or result["process_window_seconds"] < 7
            or abs(result["wall_elapsed_s"] - result["monotonic_elapsed_s"]) > 1
        ):
            raise ValueError("Incomplete or interrupted measurement")
        result["status"] = "passed"
    except (OSError, ValueError, RuntimeError, ArithmeticError, subprocess.SubprocessError) as error:
        result.update(status="failed", error=str(error))
    result["frame_clock"] = "Probe CPU frame loop"
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bevy", type=Path)
    parser.add_argument("winit", type=Path)
    parser.add_argument("output", type=Path, help="new results directory")
    args = parser.parse_args()
    binaries = {
        "bevy": args.bevy.resolve(strict=True),
        "winit_wgpu": args.winit.resolve(strict=True),
    }
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    lock = ROOT / "Cargo.lock"
    sources = [ROOT / "Cargo.toml", lock]
    sources.extend(path for path in sorted((ROOT / "src").rglob("*")) if path.is_file())
    (output / "run.json").write_text(json.dumps({
        "argv": sys.argv,
        "hardware": subprocess.check_output(["/usr/sbin/sysctl", "-n", "hw.model"], text=True).strip(),
        "macos": platform.mac_ver()[0],
        "architecture": platform.machine(),
        "source_sha256": {str(path.relative_to(ROOT)): digest(path) for path in sources},
        "binaries": {
            name: {"path": str(path), "sha256": digest(path)} for name, path in binaries.items()
        },
        "benchmark_script_sha256": digest(Path(__file__)),
        "statistics_script_sha256": digest(GAME_BENCHMARK),
    }, indent=2) + "\n")
    names = list(binaries)
    results = []
    for pair in range(3):
        order = names if pair % 2 == 0 else list(reversed(names))
        for name in order:
            directory = output / f"{pair + 1}-{name}"
            result = execute_probe(binaries[name], directory)
            result.update(framework=name, frame_clock=FRAME_CLOCKS[name])
            if result["status"] == "passed":
                try:
                    result["surface"] = surface_settings(
                        (directory / "process.log").read_text(errors="replace"), name,
                    )
                except ValueError as error:
                    result.update(status="failed", error=str(error))
            (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n")
            results.append(result)
            print(f"{directory.name} {result['status']}", flush=True)
    if any(result["status"] == "failed" for result in results):
        summary = {"status": "failed", "error": "One or more probe runs failed"}
    elif any(result["surface"] != results[0]["surface"] for result in results):
        summary = {"status": "failed", "error": "Metal adapter, framebuffer or presentation settings differ"}
    else:
        metrics = (
            "mean_fps", "one_percent_low_fps", "p99_frame_ms", "cpu_percent_one_core",
            "mean_rss_bytes_time_weighted", "peak_sampled_rss_bytes",
        )
        medians = {}
        for name in names:
            runs = [result for result in results if result["framework"] == name]
            medians[name] = {
                metric: statistics.median(run[metric] for run in runs) for metric in metrics
            }
        summary = {
            "status": "passed",
            "surface": results[0]["surface"],
            "medians": medians,
        }
    summary["results"] = results
    (output / "comparison.json").write_text(json.dumps(summary, indent=2) + "\n")
    return int(summary["status"] != "passed")


if __name__ == "__main__":
    sys.exit(main())
