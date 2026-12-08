"""Verify Blaze spawning, combat, loot, and world restoration on macOS."""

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


def fixture(name):
    empty = {"selected": 0, "blocks": ["Air"] * 9}
    pose = {"feet": [77.5, 52., 80.5], "yaw": 0., "pitch": 0., "flying": False}
    idle = {"format": 69, "seed": 42, "generator": 11, "pose": pose, "edits": [], "hotbar": empty}
    state = {
        "format": 73, "seed": 42, "generator": 12, "edits": [], "hotbar": empty, "pose": pose,
        "dimensions": {"active": "nether", "cooldown": 0, "idle": idle},
    }
    if name == "spawn":
        state["pose"] = pose | {"feet": [43.5, 52., 22.5], "yaw": pi / 2}
        return state
    edits = {(x, y, z): "Stone" if y == 51 else "Air"
             for x in range(74, 88) for z in range(78, 83) for y in range(51, 57)}
    if name == "wall":
        for y in range(52, 56):
            for z in range(78, 83):
                edits[(81, y, z)] = "Stone"
    state["edits"] = sorted(edits.items())
    state["blazes"] = [{
        "feet": [80.2 if name == "kill" else 84.5, 52.1, 80.5],
        "yaw": pi, "health": 1 if name == "kill" else 20,
        "attack_step": 0, "cooldown": 0, "hurt_delay": 0,
    }]
    if name == "kill":
        state["loot_sequence"] = 1
    return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--reopen-active-from", type=Path, help="reopen the active combat save from a passed replay")
    args = parser.parse_args()
    out = args.output.resolve()
    assert out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    result = {
        "status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
        "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
        "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        with ZipFile(jar) as archive:
            result["assets"] = {path: sha256(archive.read(path)).hexdigest() for path in (
                "assets/minecraft/textures/entity/blaze/blaze.png",
                "data/minecraft/loot_table/entities/blaze.json",
                "data/minecraft/recipe/blaze_powder.json",
            )}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        active_source = args.reopen_active_from
        names = ("reopen-active",) if active_source else ("spawn", "attack", "wall", "kill", "reopen")
        for name in names:
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if active_source:
                assert active_source.resolve().is_relative_to(ROOT / "dist")
                receipt = json.loads((active_source / "result.json").read_bytes())
                assert receipt["status"] == "passed" and receipt["binary_sha256"] == result["binary_sha256"]
                assert receipt["source_manifest_sha256"] == result["source_manifest_sha256"]
                prior = active_source / "attack/world.json"
                assert digest(prior) == receipt["cases"]["attack"]["output_sha256"]
                start = read_world(prior)
                assert start["format"] == 73 and start["vitals"]["blaze_burn_ticks"] > 30
                assert len(start["blazes"]) == 1 and start["blazes"][0]["cooldown"] > 30
                result["active_source_sha256"] = digest(prior)
                result["active_receipt_sha256"] = digest(active_source / "result.json")
                save.write_bytes(prior.read_bytes())
            elif name == "reopen":
                prior = out / "kill/world.json"
                assert digest(prior) == result["cases"]["kill"]["output_sha256"]
                save.write_bytes(prior.read_bytes())
            else:
                write_world(save, fixture(name))
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({
                "gui_scale": 2, "survival": True, "difficulty": "normal",
            }))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                      "BACKPACK_QA_MODE": f"blaze-{name}", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()),
                      "BACKPACK_QA_FRAME": str(folder / "frame.ppm"), "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=45)
            contents = log.read_text()
            state = read_world(save)
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save), "feet": state["pose"]["feet"],
                    "health": state.get("vitals", {}).get("health", 20), "vitals": state.get("vitals"),
                    "blazes": state.get("blazes", []), "fireballs": state.get("blaze_fireballs", []),
                    "drops": state.get("dropped_items", []), "hotbar": state["hotbar"],
                    "format": state["format"]}
            result["cases"][name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert "quit reason=window saved=true" in contents and digest(save.with_suffix(".bak")) == before, case
            assert state["dimensions"]["active"] == "nether"
            with Image.open(folder / "frame.ppm") as image:
                image.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name == "spawn":
                assert len(case["blazes"]) == 1 and case["blazes"][0]["health"] == 20 and state["format"] == 73, case
            elif name == "attack":
                assert 0 < case["health"] <= 15 and case["vitals"]["blaze_burn_ticks"] > 0, case
            elif name == "wall":
                assert case["health"] == 20 and not case["fireballs"], case
            elif name == "reopen-active":
                assert case["format"] == 73 and len(case["blazes"]) == 1, case
                assert 0 < case["vitals"]["blaze_burn_ticks"] < start["vitals"]["blaze_burn_ticks"], case
                assert 0 < case["blazes"][0]["cooldown"] < start["blazes"][0]["cooldown"], case
                assert case["feet"] == start["pose"]["feet"] and case["hotbar"] == start["hotbar"], case
                assert digest(prior) == result["active_source_sha256"]
            else:
                assert not case["blazes"] and "BlazeRod" in case["hotbar"]["blocks"], case
                if name == "kill":
                    assert "drop_picked item=BlazeRod count=1" in contents, case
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
