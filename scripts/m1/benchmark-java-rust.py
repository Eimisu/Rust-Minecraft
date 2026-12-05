"""Measure the local Java 26.3 client and signed Rust game in a shared static room."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import re
import runpy
import shlex
import shutil
import struct
import subprocess
import sys
import zlib


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def make_room(out):
    names = {"air": "Air", "stone": "Stone", "glass": "Glass", "sea_lantern": "Light"}
    cells = {}
    for x in range(72, 85):
        for y in range(44, 51):
            for z in range(74, 85):
                enclosed = x in (72, 84) or y in (44, 50) or z in (74, 84)
                cells[x, y, z] = "stone" if enclosed else "air"
    cells.update({(83, 46, 78): "glass", (83, 47, 78): "glass", (83, 46, 80): "glass",
                  (84, 47, 77): "sea_lantern", (84, 47, 81): "sea_lantern"})
    layout = out / "layout.tsv"
    layout.write_text("".join(f"{x}\t{y}\t{z}\t{block}\n" for (x, y, z), block in cells.items()))
    fixture = out / "fixture.json"
    body = json.dumps({"format": 2, "seed": 42,
                       "pose": {"feet": [77.5, 45.0, 79.5], "yaw": 0., "pitch": 0., "flying": True},
                       "edits": [[point, names[block]] for point, block in cells.items()]},
                      separators=(",", ":")).encode()
    fixture.write_bytes(f"RUSTCRAFT 2 {zlib.crc32(body):08x}\n".encode() + body)
    return layout, fixture


def run_case(engine, case, root, package, layout, fixture, seconds):
    if engine == "java":
        command = [sys.executable, str(root / "scripts/m1/run-vanilla-client.py"), str(case),
                   "--benchmark-seconds", str(seconds), "--benchmark-layout", str(layout)]
        status = subprocess.run(command, cwd=root, capture_output=True, text=True, timeout=seconds + 140)
        (case.parent / f"{case.name}-driver.log").write_text(status.stdout + status.stderr)
        result = json.loads((case / "result.json").read_text())
        if status.returncode or result["status"] != "passed":
            raise ValueError(f"Java benchmark failed. See {case / 'process.log'}")
        metrics = result["measurements"]
        png_header = (case / "frame.png").read_bytes()[:24]
        if not png_header.startswith(b"\x89PNG\r\n\x1a\n") or png_header[12:16] != b"IHDR":
            raise ValueError("Java screenshot is not a PNG")
        size = struct.unpack(">II", png_header[16:24])
        x, y, z, yaw, pitch = metrics["camera"]
        checks = (metrics["layout_sha256"] == sha(layout),
                  abs(x - 77.5) < .001, abs(y - 46.61) <= .02, abs(z - 79.5) < .001,
                  abs(yaw + 90) < .001, abs(pitch) < .001)
        if not all(checks):
            raise ValueError(f"Invalid Java layout or camera: {metrics['camera']}")
    else:
        execute = runpy.run_path(str(root / "scripts/benchmark-macos.py"))["execute"]
        binary = package / "release/Minecraft.app/Contents/MacOS/rustcraft"
        if not execute(binary, case, "static", seconds, 10, fixture, check_gpu=True):
            raise ValueError(f"Rust benchmark failed. See {case / 'process.log'}")
        metrics = json.loads((case / "result.json").read_text())
        with (case / "frame.ppm").open("rb") as frame:
            if frame.readline() != b"P6\n":
                raise ValueError("Rust screenshot is not a binary PPM")
            size = tuple(map(int, frame.readline().split()))
        snapshot = json.loads((case / "world.json").read_bytes().split(b"\n", 1)[1])
        initial = json.loads(fixture.read_bytes().split(b"\n", 1)[1])
        if snapshot["pose"] != initial["pose"] or not metrics["fixture_seed_and_edits_verified"]:
            raise ValueError("Rust camera or room changed during the static test")

    if (size != (1140, 720) or not seconds - .5 <= metrics["frame_interval_sum_s"] <= seconds + .8
            or metrics["process_window_seconds"] < seconds - 2):
        raise ValueError(f"Invalid framebuffer size or measurement length for {case.name}")
    keys = ("frames", "frame_clock", "frame_interval_sum_s", "mean_fps", "one_percent_low_fps",
            "p99_frame_ms", "cpu_percent_one_core", "mean_rss_bytes_time_weighted", "peak_sampled_rss_bytes")
    return {"engine": engine, "result_path": str(case.relative_to(case.parent) / "result.json"),
            "framebuffer": size, **{key: metrics[key] for key in keys}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--seconds", type=int, choices=range(12, 121), default=30, metavar="12..120")
    parser.add_argument("--pairs", type=int, choices=range(1, 4), default=3)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    dist = root / "dist"
    out = args.output.resolve()
    if not out.is_relative_to(dist) or out == dist:
        parser.error("Use a fresh output directory under dist")
    out.mkdir(parents=True)
    package = dist / "m1-water-occlusion"
    release = package / "release"
    app = release / "Minecraft.app"
    for name, manifest in (("package", package / "versions.sha256"), ("source", package / "source-sha256.txt"),
                           ("protected-before", dist / "m1-shelf-mushroom/protected.sha256")):
        with (out / f"{name}.log").open("wb") as log:
            subprocess.run(["/usr/bin/shasum", "-a", "256", "-c", str(manifest)], cwd=root, stdout=log,
                           stderr=subprocess.STDOUT, check=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", str(app)], check=True)
    for script in (Path(__file__), root / "scripts/benchmark-macos.py", root / "experiments/render/benchmark.py"):
        destination = out / ("macos-sampler.py" if script.name == "benchmark.py" else script.name)
        shutil.copyfile(script, destination)
    layout, fixture = make_room(out)
    runs = []
    record = {"test": "Static shared room benchmark for Java 26.3 and signed macOS Rust game",
              "status": "failed", "command": shlex.join([sys.executable, *sys.argv]),
              "device": subprocess.check_output(["/usr/sbin/sysctl", "-n", "machdep.cpu.brand_string", "hw.model",
                                                 "hw.memsize"], text=True).splitlines(),
              "macos": platform.mac_ver()[0], "architecture": platform.machine(),
              "power": subprocess.check_output(["/usr/bin/pmset", "-g", "batt"], text=True).splitlines()[0],
              "package_zip_sha256": sha(release / "Minecraft-macOS.zip"),
              "source_manifest_sha256": sha(package / "source-sha256.txt"), "layout_sha256": sha(layout),
              "warmup_seconds": 10, "measurement_seconds": args.seconds, "runs": runs}
    try:
        for pair in range(1, args.pairs + 1):
            order = ("java", "rust") if pair % 2 else ("rust", "java")
            for engine in order:
                case = out / f"{pair}-{engine}"
                print(f"Starting {case.name}", flush=True)
                runs.append(run_case(engine, case, root, package, layout, fixture, args.seconds))
                print(json.dumps(runs[-1]), flush=True)
        record["status"] = "passed"
    except (OSError, ValueError, subprocess.SubprocessError) as problem:
        record["error"] = str(problem)
    finally:
        with (out / "protected-after.log").open("wb") as log:
            protection = subprocess.run(["/usr/bin/shasum", "-a", "256", "-c",
                                         "dist/m1-shelf-mushroom/protected.sha256"], cwd=root, stdout=log,
                                        stderr=subprocess.STDOUT)
        if protection.returncode:
            record.update(status="failed", protection_error="Protected Rust save hashes differ")
        record["protected_rust_saves_match"] = protection.returncode == 0
        record["evidence"] = {str(path.relative_to(out)): sha(path) for path in sorted(out.rglob("*"))
                              if path.is_file() and path.relative_to(out).parts[1:2] not in (("game",), ("natives",))
                              and path.suffix != ".lock"}
        (out / "result.json").write_text(json.dumps(record, indent=2) + "\n")
    return record["status"] != "passed"


if __name__ == "__main__":
    sys.exit(main())
