"""Verify planting and harvesting through the macOS game, including backpack crafting."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from hashlib import sha256
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow.py")))
ROOT, digest, protected, write_world = (shared[key] for key in ("ROOT", "digest", "protected", "write_world"))
BASE = (79, 61, 85)
TIP = (79, 62, 85)


def fixture(save, case):
    edits = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(76, 83) for z in range(82, 89) for y in range(59, 65)}
    edits[79, 59, 85] = "Stone"
    edits[79, 60, 85] = "Sand"
    if case != "dry":
        edits[79, 60, 86] = "Water"
        edits[79, 59, 86] = "Stone"
    harvest = case == "harvest"
    if harvest:
        edits[BASE] = edits[TIP] = "SugarCane"
    write_world(save, {"format": 64, "generator": 6, "seed": 42,
                       "edits": sorted(edits.items()),
                       "hotbar": {"selected": 0, "blocks": ["Air" if harvest else "SugarCane"] + ["Air"] * 9},
                       "pose": {"feet": [79.08 if harvest else 77.7, 61., 85.5],
                                "yaw": 0., "pitch": 0. if harvest else -.73, "flying": False}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "script_sha256": digest(Path(__file__)),
              "helper_sha256": digest(args.helper), "reference_sha256": digest(args.reference),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        with ZipFile(jar) as source:
            files = ("assets/minecraft/textures/block/sugar_cane.png", "assets/minecraft/textures/item/sugar_cane.png",
                     "assets/minecraft/models/block/sugar_cane.json", "data/minecraft/loot_table/blocks/sugar_cane.json",
                     "data/minecraft/recipe/sugar_from_sugar_cane.json")
            result["java_resources"] = {entry: sha256(source.read(entry)).hexdigest() for entry in files}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("plant", "dry", "harvest", "reopen"):
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            if name == "reopen":
                save.write_bytes((out / "harvest/world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"sugar-cane-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_LOG": str(log),
                      "BACKPACK_QA_FRAME": str(case / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=35)
            contents = log.read_text()
            receipt = {"returncode": child.returncode, "input_sha256": before, "log_sha256": digest(log)}
            result["cases"][name] = receipt
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=window saved=true" in contents
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode()
            edits = dict((tuple(point), block) for point, block in state["edits"])
            held = state["hotbar"]["blocks"][0]
            receipt.update(base=edits[BASE], tip=edits[TIP], held=held, format=state["format"],
                           output_sha256=digest(save), dropped=state.get("dropped_items", []))
            if name == "dry":
                assert edits[BASE] == "Air" and held == "SugarCane" and state["format"] == 64
            elif name == "plant":
                assert edits[BASE].startswith("SugarCane") and held == "Air" and state["format"] == 64
                assert "block_edit point=[79, 61, 85] block=SugarCane" in contents
            else:
                assert edits[BASE].startswith("SugarCane") and edits[TIP] == "Air" and held == "Sugar"
                assert state["format"] == 64
                if name == "harvest":
                    assert "block_edit point=[79, 62, 85] block=Air" in contents
                    assert "screen_changed screen=inventory" in contents
            assert digest(save.with_suffix(".bak")) == before
            with Image.open(case / "frame.ppm") as frame:
                frame.save(case / "frame.png")
            receipt["frame_sha256"] = digest(case / "frame.png")
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result["status"] = "failed"
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        assert result["protected_before"] == result["protected_after"]


if __name__ == "__main__":
    main()
