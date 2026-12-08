"""Verify deepslate orientation, remelting and save compatibility in macOS windows."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
from zipfile import ZipFile
from zlib import crc32


shared = runpy.run_path(str(Path(__file__).with_name("verify-deep-world.py")))
ROOT, digest, protected, run, probe_snapshot = (
    shared[name] for name in ("ROOT", "digest", "protected", "run", "probe_snapshot")
)
FACES = {"east": (3, -19, 0), "west": (1, -19, 0), "up": (2, -18, 0),
         "down": (2, -20, 0), "south": (2, -19, 1), "north": (2, -19, -1)}


def fixture(path):
    edits = {(x, y, z): "Stone" if y == -23 else "Air"
             for x in range(-4, 8) for y in range(-23, -12) for z in range(-5, 7)}
    edits[(2, -19, 0)] = "Stone"
    body = json.dumps({
        "format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        "pose": {"feet": [-1.5, -22, .5], "yaw": 0., "pitch": .43, "flying": False},
        "hotbar": {"selected": 0, "blocks": ["Air"] * 9},
    }, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def read_java(reference, result):
    java = json.loads(reference.read_bytes())
    client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
    assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
    assert java["client_sha256"] == digest(client)
    assert java["log_sha256"] == digest(reference.with_name("process.log"))
    result["java"] = {"version": "26.3", "result_sha256": digest(reference), "client_sha256": digest(client)}
    paths = ("assets/minecraft/blockstates/deepslate.json", "assets/minecraft/models/block/deepslate.json",
             "assets/minecraft/textures/block/deepslate.png", "assets/minecraft/textures/block/deepslate_top.png",
             "data/minecraft/recipe/deepslate.json")
    with ZipFile(client) as jar:
        result["java"]["entries"] = {name: sha256(jar.read(name)).hexdigest() for name in paths}
    assert len(java["cases"]) == 16
    return {case.split(" ", 3)[1]: case.split(" ", 3)[3] for case in java["cases"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("old_app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("legacy_checkpoint", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if any(not path.resolve().is_relative_to(ROOT / "dist")
           for path in (out, args.app, args.old_app, args.legacy_checkpoint)):
        parser.error("Use local packages, a fixture and a fresh output under dist")
    out.mkdir()
    subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.source_manifest), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        java = read_java(args.reference, report)
        initial = out / "fixture-v53.json"
        fixture(initial)
        axes_save = out / "axes/world.json"
        checkpoint = out / "checkpoint/world.json"
        final = out / "full/world.json"
        axis_blocks = {"x": "DeepslateX", "y": "Deepslate", "z": "DeepslateZ"}
        expected_axes = {face: (axis_blocks[axis], count)
                         for face in FACES for axis, count in [java[f"deepslate_axis_{face}"].split()]}
        for phase, source in (("axes", initial), ("axes-reopen", axes_save), ("full", initial),
                              ("checkpoint", initial), ("resume", checkpoint)):
            log, saved, state = run(binary, out, phase, source, report, "deepslate-" + phase)
            record = report["cases"][phase]
            assert state["generator"] == 6 and state["pose"]["feet"] == [-1.5, -22., .5]
            if phase.startswith("axes"):
                samples = {face: (block, count) for face, block, count in re.findall(
                    r"(?m)^M3_DEEPSLATE_AXIS (\w+) (\w+) (\d+)$", log)}
                record["axes"] = samples
                assert samples == expected_axes
                assert record["format"] == 54
                edits = {tuple(point): block for point, block in state["edits"]}
                assert all(edits[point] == expected_axes[face][0] for face, point in FACES.items())
                if phase == "axes-reopen":
                    assert saved.read_bytes() == axes_save.read_bytes()
                continue
            ticks = {"full": (199, 200, 1999, 2000), "checkpoint": (199, 200, 1999), "resume": (2000,)}[phase]
            samples = re.findall(r"(?m)^M3_DEEPSLATE_COOK (\d+) (\d+) (\w+) (\d+) (\d+) (\d+)$", log)
            record["cooking"] = samples
            assert [(int(tick), int(lane)) for tick, lane, *_ in samples] == [
                (tick, lane) for tick in ticks for lane in range(2)]
            for tick, lane, item, count, material, fuel in samples:
                assert count == java[f"deepslate_cook_{tick}_{lane}"]
                assert item == ("Air" if count == "0" else "Deepslate")
                if lane == "1":
                    assert (material, fuel) == ("10", "2")
            if phase == "checkpoint":
                assert record["format"] == 54
                furnace = next(value for value in state["furnaces"] if value["point"] == [0, -22, 3])
                assert furnace["cook_progress"] == 199 and furnace["smelted_cobbled_deepslate"] == 9
            else:
                for index, name in ((1, "first"), (2, "second")):
                    assert f"M3_DEEPSLATE_TAKE {index} Deepslate {java[f'deepslate_take_{name}']}\n" in log
                assert record["format"] == 53
                assert state["hotbar"]["blocks"][0] == "Deepslate" and state["hotbar"]["hotbar_counts"][0] == 10
        assert final.read_bytes() == (out / "resume/world.json").read_bytes()
        report["continuous_matches_resume"] = True
        _, saved, legacy_state = run(binary, out, "legacy-v53", args.legacy_checkpoint, report, "static",
                                     qualified_scene=True)
        assert legacy_state["format"] == 53 and saved.read_bytes() == args.legacy_checkpoint.read_bytes()
        for name, source in (("old-axis-reader", axes_save), ("old-furnace-reader", checkpoint)):
            old = probe_snapshot(args.old_app.resolve(), out / name, source)
            report[name] = old
            assert old["returncode"] == 0 and old["unsupported"] and not old["saved"] and old["before"] == old["after"]
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_before"] != report["protected_after"]:
            report.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    return report["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
