"""Replay lava and water interactions and a timed v68 restart on macOS."""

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
MIX = (79, 61, 85)
WATER = (80, 61, 85)
UPPER = (79, 62, 85)


def fixture(save, case):
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(74, 90) for z in range(80, 92) for y in range(60, 66)}
    if case == "pending":
        edits.update({MIX: "Water", UPPER: "Lava"})
        hold_water = [(78, 85), (80, 85), (79, 84), (79, 86)]
        edits.update({(x, 61, z): "Stone" for x, z in hold_water})
    elif case != "pour":
        edits[MIX] = "Lava1" if case == "flow" else "Lava"
    held = {"bucket": "EmptyBucket", "pour": "Lava", "source": "Water", "flow": "Water"}.get(case, "Air")
    if case == "damage":
        feet, yaw, pitch = [79.5, 61., 85.5], 0., -.25
    elif case in ("source", "flow"):
        feet, yaw, pitch = [80.5, 61., 82.8], pi / 2, -.53
    else:
        feet, yaw, pitch = [77.5, 61., 85.5], 0., -.60
    write_world(save, {"format": 68, "generator": 9, "seed": 42,
                       "edits": sorted(edits.items()), "hotbar": {"selected": 0, "blocks": [held] + ["Air"] * 9},
                       "pose": {"feet": feet, "yaw": yaw, "pitch": pitch, "flying": False}})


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
        ref = json.loads(args.reference.read_bytes())
        assert ref["status"] == "passed" and ref["source_fixture_matches"] and ref["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == ref["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == ref["client_sha256"]
        with ZipFile(jar) as source:
            result["java_assets"] = {
                entry: sha256(source.read(entry)).hexdigest() for entry in (
                    "assets/minecraft/textures/block/lava_still.png", "assets/minecraft/textures/block/obsidian.png",
                    "assets/minecraft/textures/item/lava_bucket.png", "data/minecraft/tags/block/needs_diamond_tool.json",
                )
            }
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("bucket", "pour", "source", "flow", "pending", "reopen", "damage"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name == "reopen":
                save.write_bytes((out / "pending/world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({
                "gui_scale": 2, "survival": True, "natural_regeneration": False,
            }))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"lava-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=35)
            contents = log.read_text()
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = case
            assert child.returncode == 0 and "quit reason=window saved=true" in contents
            assert "world_loaded existing=true recovered=false" in contents
            assert digest(save.with_suffix(".bak")) == before
            state = read_world(save)
            edits = {tuple(point): block for point, block in state["edits"]}
            case.update(item=state["hotbar"]["blocks"][0], mix=edits[MIX],
                        water=edits[WATER], upper=edits[UPPER], health=state.get("vitals", {}).get("health", 20),
                        fluid_work=state.get("water_work"))
            assert state["format"] == (67 if name == "flow" else 68) and state["generator"] == 9
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name == "bucket":
                assert case["item"] == "Lava" and case["mix"] == "Air", case
            elif name == "pour":
                assert case["item"] == "EmptyBucket" and case["mix"] == "Lava", case
            elif name in ("source", "flow"):
                assert case["item"] == "EmptyBucket" and case["water"] == "Water", case
                assert case["mix"] == ("Obsidian" if name == "source" else "Cobble"), case
            elif name == "pending":
                assert case["mix"] == "Water" and case["upper"] == "Lava", case
                assert any(point == list(UPPER) and due > case["fluid_work"]["tick"]
                           for point, due in case["fluid_work"]["pending"]), case
            elif name == "reopen":
                assert case["mix"] == "Stone" and case["upper"] == "Lava", case
            else:
                assert 0 < case["health"] <= 16 and case["mix"] == "Lava", case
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
