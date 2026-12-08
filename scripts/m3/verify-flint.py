"""Verify mined gravel, crafting and falling gravel in the signed macOS game."""

import argparse
from hashlib import sha256
import json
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
TARGET = (79, 61, 85)
SOURCE = (83, 120, 85)
LANDING = (83, 61, 85)


def fixture(save, case):
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(74, 90) for z in range(82, 89) for y in range(60, 66)}
    falling = case == "air"
    edits[SOURCE if falling else TARGET] = "Gravel"
    items = ["IronIngot"] + ["Air"] * 9 if case == "craft" else ["Air"] * 10
    write_world(save, {"format": 67, "generator": 8, "seed": int(case == "craft"),
                       "edits": sorted(edits.items()), "hotbar": {"selected": 0, "blocks": items},
                       "pose": {"feet": [77.5, 61., 85.5], "yaw": 0.,
                                "pitch": 1.39 if falling else -0.60, "flying": False}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    out, app = args.output.resolve(), args.app.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (out, app))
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
                    "assets/minecraft/textures/block/gravel.png", "assets/minecraft/textures/item/flint.png",
                    "assets/minecraft/textures/item/flint_and_steel.png",
                    "data/minecraft/loot_table/blocks/gravel.json", "data/minecraft/recipe/flint_and_steel.json",
                )
            }
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("craft", "craft-reopen", "gravel", "air", "land"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name in ("craft-reopen", "land"):
                previous = "craft" if name == "craft-reopen" else "air"
                save.write_bytes((out / previous / "world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"flint-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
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
            assert state["format"] == 67 and state["generator"] == 8
            edits = {tuple(point): block for point, block in state["edits"]}
            hotbar = state["hotbar"]
            falling = state.get("falling_sand", [])
            case.update(hotbar=hotbar, falling=falling, source=edits.get(SOURCE), landing=edits.get(LANDING))
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name in ("craft", "craft-reopen"):
                assert edits[TARGET] == "Air"
                assert hotbar["blocks"][:3] == ["FlintAndSteel", "Air", "Air"], hotbar
                assert not hotbar.get("crafting") and not hotbar.get("carried")
                if name == "craft":
                    assert "drop_picked item=Flint count=1" in contents
                    assert "screen_changed screen=inventory" in contents
            elif name == "gravel":
                assert edits[TARGET] == "Air" and hotbar["blocks"][0] == "Gravel"
                assert "drop_picked item=Gravel count=1" in contents
            elif name == "air":
                block, = falling
                assert block["block"] == "Gravel" and LANDING[1] < block["y"] < SOURCE[1]
                assert edits[SOURCE] == "Air" and edits[LANDING] == "Air"
            else:
                assert not falling and edits[LANDING] == "Gravel" and edits[SOURCE] == "Air"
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
