"""Exercise signed macOS Nether travel using ordinary movement and isolated saves."""

import argparse
import json
from math import floor, pi
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sugar-brewing.py")))
ROOT, digest, protected, write_world, read_world = (
    shared[key] for key in ("ROOT", "digest", "protected", "write_world", "read_world")
)
OVERWORLD_PORTAL = (79, 61, 85)
WORLD_MARKER = (76, 61, 85)


def fixture(path):
    edits = {(x, 60, z): "Stone" for x in range(75, 84) for z in range(80, 90)}
    edits.update({(x, y, z): "Air" for x in range(75, 84) for z in range(80, 90)
                  for y in range(61, 66)})
    for y in range(60, 65):
        for x in range(78, 82):
            frame = x in (78, 81) or y in (60, 64)
            edits[(x, y, 85)] = "Obsidian" if frame else "PortalX"
    edits[WORLD_MARKER] = "Glass"
    write_world(path, {
        "format": 70, "generator": 11, "seed": 42, "edits": sorted(edits.items()), "experience": 30,
        "hotbar": {"selected": 0, "blocks": ["Diamond", "FlintAndSteel"] + ["Air"] * 7},
        "pose": {"feet": [79.5, 61., 84.3], "yaw": pi / 2, "pitch": 0., "flying": False},
    })


def portal_cells(state):
    return {tuple(point) for point, block in state["edits"] if block == "PortalX"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--dimension-format", type=int, choices=(71, 72), default=72)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {
        "status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
        "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
        "protected_before": protected(), "cases": {},
    }
    cases = result["cases"]
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert java["source_fixture_matches"] and java["restart_process"]["status"] == "passed"
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        assert digest(args.reference.with_name("restart.log")) == java["restart_process"]["log_sha256"]
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name, mode, previous, expected_dimension, expected_travel in (
            ("wait", "wait", None, "overworld", []),
            ("survival", "enter", None, "nether", ["Nether"]),
            ("reopen", "reopen", "survival", "nether", []),
            ("return", "return", "reopen", "overworld", ["Overworld"]),
            ("overworld-reopen", "reopen", "return", "overworld", []),
            ("creative", "wait", None, "nether", ["Nether"]),
        ):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if previous:
                prior = out / previous / "world.json"
                assert digest(prior) == cases[previous]["output_sha256"]
                shutil.copyfile(prior, save)
            else:
                fixture(save)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({
                "gui_scale": 2, "survival": name != "creative", "render_distance": 4,
            }))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                      "BACKPACK_QA_MODE": f"nether-travel-{mode}", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()),
                      "BACKPACK_QA_FRAME": str(folder / "frame.ppm"), "BACKPACK_QA_LOG": str(log)}
            if name == "return":
                config["BACKPACK_QA_REST_FRAME"] = str(folder / "outside.ppm")
            with log.open("wb") as stream:
                child = subprocess.Popen([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT)
                try:
                    returncode = child.wait(timeout=35)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                    raise
            contents = log.read_text()
            state = read_world(save)
            dimensions = state.get("dimensions", {})
            actual = dimensions.get("active", "overworld")
            traveled = re.findall(r"portal_travel dimension=(\w+)", contents)
            case = {"pid": child.pid, "returncode": returncode, "environment": config,
                    "log_sha256": digest(log), "input_sha256": before, "output_sha256": digest(save),
                    "format": state["format"], "dimension": actual, "traveled": traveled,
                    "feet": state["pose"]["feet"], "cooldown": dimensions.get("cooldown", 0)}
            cases[name] = case
            assert returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert "quit reason=window saved=true" in contents, case
            assert actual == expected_dimension and traveled == expected_travel, case
            assert digest(save.with_suffix(".bak")) == before, case
            assert not previous or child.pid != cases[previous]["pid"], case
            assert state["experience"] == 30 and state["hotbar"]["blocks"][:2] == ["Diamond", "FlintAndSteel"], case
            with Image.open(folder / "frame.ppm") as image:
                image.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name == "return":
                with Image.open(folder / "outside.ppm") as image:
                    image.save(folder / "outside.png")
                case["outside_frame_sha256"] = digest(folder / "outside.png")
            if name == "wait":
                assert state["format"] == 70 and tuple(map(floor, case["feet"])) == OVERWORLD_PORTAL, case
                continue
            assert state["format"] == args.dimension_format and case["cooldown"] == 10, case
            idle = dimensions["idle"]
            overworld, nether = (idle, state) if actual == "nether" else (state, idle)
            assert dict((tuple(point), block) for point, block in overworld["edits"])[WORLD_MARKER] == "Glass"
            assert len(portal_cells(overworld)) == len(portal_cells(nether)) == 6, case
            assert tuple(map(floor, case["feet"])) in portal_cells(state), case
            if previous:
                previous_state = read_world(out / previous / "world.json")
                previous_nether = (previous_state if previous_state["dimensions"]["active"] == "nether"
                                   else previous_state["dimensions"]["idle"])
                assert nether["edits"] == previous_nether["edits"], case
        assert protected() == result["protected_before"]
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
