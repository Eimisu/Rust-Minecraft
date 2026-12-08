"""Harvest a brown mushroom, craft a fermented spider eye and reopen the save."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from hashlib import sha256

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sugar-brewing.py")))
ROOT, digest, protected, write_world, read_world = (
    shared[key] for key in ("ROOT", "digest", "protected", "write_world", "read_world")
)
TARGET = (79, 61, 85)


def fixture(save, eye):
    edits = {(x, y, z): "Stone" if y in (60, 64) else "Air"
             for x in range(75, 84) for z in range(81, 90) for y in range(60, 65)}
    edits[TARGET] = "BrownMushroom"
    write_world(save, {"format": 65, "generator": 8, "seed": 42, "edits": sorted(edits.items()),
                       "hotbar": {"selected": 0, "blocks": [eye, "Sugar"] + ["Air"] * 8},
                       "pose": {"feet": [77.5, 61., 85.5], "yaw": 0., "pitch": -.65, "flying": False}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--spider-source", type=Path, help="use a spider eye from a verified combat save")
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert all(path.is_relative_to(ROOT / "dist") for path in (app, out))
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "helper_sha256": digest(args.helper), "script_sha256": digest(Path(__file__)),
              "source_manifest_sha256": digest(args.manifest), "reference_sha256": digest(args.reference),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        eye = "SpiderEye"
        if args.spider_source:
            source = args.spider_source.resolve()
            assert source.is_relative_to(ROOT / "dist")
            receipt_path = source / "result.json"
            receipt = json.loads(receipt_path.read_bytes())
            assert receipt["status"] == "passed" and receipt["binary_sha256"] == report["binary_sha256"]
            world_path = source / "combat/world.json"
            assert digest(world_path) == receipt["cases"]["combat"]["output_sha256"]
            assert "drop_picked item=SpiderEye count=1" in (source / "combat/process.log").read_text()
            assert digest(source / "combat/process.log") == receipt["cases"]["combat"]["log_sha256"]
            hotbar = read_world(world_path)["hotbar"]
            slot = hotbar["blocks"].index("SpiderEye")
            assert hotbar["hotbar_counts"][slot] == 0
            eye = hotbar["blocks"][slot]
            report["spider_source"] = {"result_sha256": digest(receipt_path), "world_sha256": digest(world_path), "slot": slot}
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        entries = ("data/minecraft/recipe/fermented_spider_eye.json", "data/minecraft/loot_table/blocks/brown_mushroom.json",
                   "assets/minecraft/textures/block/brown_mushroom.png", "assets/minecraft/textures/item/spider_eye.png")
        with ZipFile(jar) as archive:
            report["java_assets"] = {entry: sha256(archive.read(entry)).hexdigest() for entry in entries}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("craft", "reopen"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name == "craft":
                fixture(save, eye)
            else:
                save.write_bytes((out / "craft/world.json").read_bytes())
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"fermented-eye-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=35)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            report["cases"][name] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=window saved=true" in contents
            state = read_world(save)
            assert state["format"] == 65 and state["generator"] == 8
            mushroom = {tuple(point): block for point, block in state["edits"]}[TARGET]
            hotbar = state["hotbar"]
            record.update(block=mushroom, hotbar=hotbar, drops=state.get("dropped_items", []))
            assert mushroom == "Air" and hotbar["blocks"][:3] == ["FermentedSpiderEye", "Air", "Air"]
            assert not hotbar.get("crafting") and not hotbar.get("carried") and not record["drops"]
            if name == "craft":
                assert f"block_edit point={list(TARGET)} block=Air" in contents and "screen_changed screen=inventory" in contents
            assert digest(save.with_suffix(".bak")) == before
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            record["frame_sha256"] = digest(folder / "frame.png")
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_after"] != report["protected_before"]:
            report["status"] = "failed"
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
        assert report["protected_after"] == report["protected_before"]


if __name__ == "__main__":
    main()
