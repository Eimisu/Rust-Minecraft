"""Replay portal activation, removal and persistence in the signed macOS game."""

import argparse
from hashlib import sha256
import json
from math import pi
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sugar-brewing.py")))
ROOT, digest, protected, write_world, read_world = (
    shared[key] for key in ("ROOT", "digest", "protected", "write_world", "read_world")
)

START = (79, 61, 85)
SIDE = (78, 62, 85)
CORNER = (78, 60, 85)


def fixture(save, case):
    x_axis = case != "z"
    width = {"small": 1, "maximum": 21, "too-wide": 22}.get(case, 2)
    height = 21 if case == "maximum" else 3
    x0, y0, z0 = START
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(74, 105) for z in range(80, 95) for y in range(60, 66)}
    for y in range(-1, height + 1):
        for x in range(-1, width + 1):
            side, cap = x in (-1, width), y in (-1, height)
            cell = (x0 + (x if x_axis else 0), y0 + y, z0 + (0 if x_axis else x))
            edits[cell] = "Obsidian" if side != cap else "Air"
    feet = [79.5, 61., 82.5] if x_axis else [76.5, 61., 85.5]
    yaw = pi / 2 if x_axis else 0.
    inventory = {"selected": 0, "blocks": ["FlintAndSteel"] + ["Air"] * 8}
    if case == "last":
        inventory["hotbar_damage"] = [63] + [0] * 8
    write_world(save, {"format": 69, "generator": 11, "seed": 42, "edits": sorted(edits.items()),
                       "hotbar": inventory,
                       "pose": {"feet": feet, "yaw": yaw, "pitch": -.52, "flying": False}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        with ZipFile(jar) as archive:
            result["java_assets"] = {path: sha256(archive.read(path)).hexdigest() for path in (
                "assets/minecraft/blockstates/nether_portal.json", "assets/minecraft/models/block/nether_portal_ns.json",
                "assets/minecraft/textures/block/nether_portal.png", "assets/minecraft/textures/block/nether_portal.png.mcmeta",
                "assets/minecraft/textures/block/fire_0.png",
            )}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        cases = result["cases"]
        for name in ("x", "reopen", "corner", "break", "z", "small", "maximum", "too-wide", "last"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name in ("reopen", "corner", "break"):
                prior = out / "x/world.json"
                assert digest(prior) == cases["x"]["output_sha256"]
                if name == "reopen":
                    save.write_bytes(prior.read_bytes())
                else:
                    state = read_world(prior)
                    state["pose"]["feet"] = [78.5, 61., 82.5]
                    state["pose"]["pitch"] = -.60 if name == "corner" else -.19
                    if name == "corner":
                        assert dict((tuple(point), block) for point, block in state["edits"])[CORNER] == "Air"
                        edits = {tuple(point): block for point, block in state["edits"]}
                        edits[CORNER] = "Obsidian"
                        edits[(78, 60, 84)] = "Air"
                        state["edits"] = sorted(edits.items())
                    write_world(save, state)
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({
                "gui_scale": 2, "survival": name not in ("break", "corner"),
            }))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"portal-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            if name in ("x", "z"):
                config["BACKPACK_QA_REST_FRAME"] = str(folder / "animation.ppm")
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=35)
            contents = log.read_text()
            case = {"environment": config, "returncode": child.returncode, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            cases[name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=window saved=true" in contents and digest(save.with_suffix(".bak")) == before
            state = read_world(save)
            edits = {tuple(point): block for point, block in state["edits"]}
            hotbar = state["hotbar"]
            portals = {point: block for point, block in edits.items() if block in ("PortalX", "PortalZ")}
            case.update(format=state["format"], hotbar=hotbar, portal_cells=len(portals),
                        start=edits.get(START), side=edits.get(SIDE), corner=edits.get(CORNER))
            with Image.open(folder / "frame.ppm") as image:
                image.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            assert state["generator"] == 11
            assert state["format"] == (69 if name == "break" else 70), case
            if name == "break":
                assert not portals and case["side"] == "Air", case
            elif name in ("small", "too-wide"):
                assert not portals and case["start"] == "Fire", case
            else:
                width, height = (21, 21) if name == "maximum" else (2, 3)
                axis = "PortalZ" if name == "z" else "PortalX"
                expected = {
                    (START[0] + (x if axis == "PortalX" else 0), START[1] + y,
                     START[2] + (x if axis == "PortalZ" else 0)): axis
                    for y in range(height) for x in range(width)
                }
                assert portals == expected, case
                if name == "corner":
                    assert case["corner"] == "Air", case
            if name == "last":
                assert hotbar["blocks"][0] == "Air", case
            else:
                assert hotbar["blocks"][0] == "FlintAndSteel" and hotbar["hotbar_damage"][0] == 1, case
            if name in ("x", "z"):
                with Image.open(folder / "animation.ppm") as second:
                    second.save(folder / "animation.png")
                    with Image.open(folder / "frame.png") as first:
                        region = (first.width * 45 // 100, first.height // 8, first.width * 56 // 100, first.height * 43 // 100)
                        a = first.crop(region).tobytes()
                        b = second.crop(region).tobytes()
                changed = sum(a[i:i + 3] != b[i:i + 3] and a[i + 2] > a[i + 1] * 1.3
                              and a[i] > a[i + 1] * 1.3 for i in range(0, len(a), 3))
                case.update(animation_sha256=digest(folder / "animation.png"), animated_purple_pixels=changed)
                assert changed > 100, case
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
