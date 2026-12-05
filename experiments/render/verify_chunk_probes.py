#!/usr/bin/env python3
"""Verify the offscreen lifecycle of identical chunk meshes on both Metal probes."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess


PHASES = ["empty", "load", "reuse", "edit", "unload", "revisit", "shutdown"]
ROOT = Path(__file__).resolve().parent
BEVY_FIELDS = ("meshes", "frames", "stable_allocations", "shared_buffers", "metal_buffers")
WGPU_FIELDS = ("chunks", "frames", "uploaded", "released", "buffers", "metal_buffers", "metal_buffer_bytes")


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def run(binary, fixture, log, fields):
    command = [str(binary), str(fixture)]
    try:
        with log.open("wb") as output:
            returncode = subprocess.run(command, stdout=output, stderr=subprocess.STDOUT,
                                        timeout=60, check=False).returncode
    except (OSError, subprocess.TimeoutExpired) as error:
        return {"command": command, "error": str(error), "phases": {}}
    lines = log.read_text(errors="replace").splitlines()
    counters = [f"{field}=(true|false)" if field == "stable_allocations" else rf"{field}=(\d+)"
                for field in fields]
    pattern = re.compile(r"phase=(\w+) " + " ".join(counters) + r" image=([0-9a-f]{16})")
    phases = {}
    for line in lines:
        if not line.startswith("phase="):
            continue
        match = pattern.fullmatch(line)
        if match is None or match[1] in phases:
            return {"command": command, "returncode": returncode,
                    "error": f"Invalid or duplicate phase: {line}", "phases": phases}
        phase, *values, image = match.groups()
        phases[phase] = {field: int(value) if value.isdecimal() else value
                         for field, value in zip(fields, values, strict=True)}
        phases[phase]["image"] = image
    return {"command": command, "returncode": returncode,
            "metal_m5": 'adapter="Apple M5" backend=Metal' in lines, "phases": phases}


def verify(bevy, wgpu):
    checks = {
        "both_processes_exited_successfully": all(result.get("returncode") == 0 for result in (bevy, wgpu)),
        "both_used_m5_metal": all(result.get("metal_m5", False) for result in (bevy, wgpu)),
        "both_reported_all_phases": all(list(result["phases"]) == PHASES for result in (bevy, wgpu)),
    }
    if not checks["both_reported_all_phases"]:
        return checks
    b, w = bevy["phases"], wgpu["phases"]
    empty_phases = ("empty", "unload", "shutdown")
    loaded_phases = ("load", "reuse", "edit", "revisit")
    checks.update({
        "same_mesh_counts_for_eight_columns": all(
            w[p]["chunks"] == 8 and b[p]["meshes"] > 0
            and w[p]["buffers"] == w["empty"]["buffers"] + 2 * b[p]["meshes"]
            for p in loaded_phases
        ),
        "both_reused_static_geometry_for_twelve_readbacks": (
            b["reuse"]["frames"] == w["reuse"]["frames"] == 12
            and b["reuse"]["stable_allocations"] == "true"
            and all(b["reuse"][key] == b["load"][key] for key in ("shared_buffers", "metal_buffers"))
            and all(w["reuse"][key] == w["load"][key] for key in ("uploaded", "buffers", "metal_buffers"))
        ),
        "both_saw_edit_and_revisit_in_gpu_readback": all(
            phases["load"]["image"] == phases["reuse"]["image"] == phases["revisit"]["image"]
            and len({phases[p]["image"] for p in ("empty", "load", "edit")}) == 3
            and all(phases[p]["image"] == phases["empty"]["image"] for p in empty_phases)
            for phases in (b, w)
        ),
        "bevy_released_all_terrain_mesh_allocations": all(
            b[p]["meshes"] == b[p]["shared_buffers"] == 0 for p in empty_phases
        ),
        "wgpu_released_all_terrain_buffers": all(
            w[p]["uploaded"] == w[p]["released"] and w[p]["buffers"] == w["empty"]["buffers"]
            and w[p]["metal_buffers"] == w["empty"]["metal_buffers"] for p in empty_phases
        ),
    })
    return checks


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bevy", type=Path)
    parser.add_argument("wgpu", type=Path)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True)
    bevy_log, wgpu_log = (args.output / f"{name}.log" for name in ("bevy", "wgpu"))
    bevy = run(args.bevy.resolve(), args.fixture.resolve(), bevy_log, BEVY_FIELDS)
    wgpu = run(args.wgpu.resolve(), args.fixture.resolve(), wgpu_log, WGPU_FIELDS)
    checks = verify(bevy, wgpu)
    files = [args.bevy, args.wgpu, args.fixture, bevy_log, wgpu_log, Path(__file__).resolve(),
             ROOT / "Cargo.lock", ROOT / "Cargo.toml", ROOT / "src/chunk_fixture.rs",
             ROOT / "src/bin/bevy_chunk_probe.rs", ROOT / "src/bin/wgpu_chunk_probe.rs",
             ROOT / "src/bin/chunk_probe.wgsl"]
    passed = all(checks.values())
    report = {"status": "passed" if passed else "failed", "checks": checks, "bevy": bevy,
              "wgpu": wgpu, "sha256": {str(path.resolve()): digest(path) for path in files if path.is_file()}}
    (args.output / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"status": report["status"], "checks": checks}, indent=2))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
