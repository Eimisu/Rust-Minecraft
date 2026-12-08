"""Exercise cave spawning, melee and spider loot through the signed macOS window."""

import argparse
from hashlib import sha256
import json
from math import dist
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


def fixture(save, case):
    natural = case == "natural"
    shaded = case in ("inventory", "melee", "wall")
    edits = {
        (x, y, z): "Stone" if y == 60 or (shaded and y == 65) else "Air"
        for x in range(75, 93) for z in range(80, 91) for y in range(60, 67)
    }
    if natural:
        edits.update({
            (x, y, z): "Stone" if y in (60, 65) or x in (103, 113) or z in (80, 90) else "Air"
            for x in range(103, 114) for z in range(80, 91) for y in range(60, 66)
        })
    if case == "wall":
        edits.update({(81, y, z): "Stone" for z in range(80, 91) for y in range(61, 65)})
    state = {
        "format": 65 if natural else 66, "generator": 8, "seed": 4855 if natural else 0,
        "edits": sorted(edits.items()),
        "hotbar": {"selected": 0, "blocks": ["Air"] * 10},
        "pose": {"feet": [80.5, 61., 85.5], "yaw": 0., "pitch": -.55, "flying": False},
    }
    if not natural:
        state["spiders"] = [{
            "feet": [81.7 if case in ("inventory", "melee") else 82.5, 61., 85.5],
            "yaw": 3.14159265, "gait": 0., "health": 1 if case == "combat" else 16,
            "chase": False, "attack_delay": 0, "hurt_delay": 0,
        }]
    write_world(save, state)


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
        java = json.loads(args.reference.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        assert {"spider_dimensions", "spider_melee", "spider_loot_environment", "spider_loot_player"} <= {
            line.split()[1] for line in java["cases"]
        }
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        texture_paths = tuple(f"assets/minecraft/textures/entity/spider/{name}.png"
                              for name in ("spider", "spider_eyes"))
        with ZipFile(jar) as archive:
            result["java_assets"] = {
                entry: sha256(archive.read(entry)).hexdigest() for entry in
                (*texture_paths, "data/minecraft/loot_table/entities/spider.json",
                 "assets/minecraft/textures/item/string.png")
            }
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("combat", "reopen", "melee", "melee-reopen", "wall", "natural", "inventory"):
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name in ("reopen", "melee-reopen"):
                source = "combat" if name == "reopen" else "melee"
                save.write_bytes((out / source / "world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({
                "gui_scale": 2, "survival": True, "natural_regeneration": False,
            }))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"spider-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=35)
            contents = log.read_text()
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = case
            assert child.returncode == 0 and "quit reason=window saved=true" in contents
            assert "world_loaded existing=true recovered=false" in contents
            assert all(f"spider_texture loaded={path}" in contents for path in texture_paths)
            assert digest(save.with_suffix(".bak")) == before
            state = read_world(save)
            assert state["format"] == 66 and state["generator"] == 8
            case.update(spiders=state.get("spiders", []), health=state.get("vitals", {}).get("health", 20.),
                        experience=state.get("experience", 0), loot_sequence=state.get("loot_sequence", 0),
                        hotbar=state["hotbar"], drops=state.get("dropped_items", []))
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
            if name in ("combat", "reopen"):
                assert case["loot_sequence"] == 1 and case["experience"] == 5
                assert not case["spiders"] and not case["drops"]
                hotbar = case["hotbar"]
                blocks = hotbar["blocks"]
                assert "SpiderEye" in blocks and "StringItem" in blocks, hotbar
                assert hotbar["hotbar_counts"][blocks.index("StringItem")] == 2, hotbar
            elif name in ("melee", "melee-reopen", "inventory"):
                assert len(case["spiders"]) == 1 and case["spiders"][0]["chase"]
                assert case["spiders"][0]["health"] == 16 and 0 < case["health"] < 20, case
                if name == "melee-reopen":
                    assert case["health"] < result["cases"]["melee"]["health"], case
                if name == "inventory":
                    assert "screen_changed screen=inventory" in contents
            elif name == "wall":
                assert case["health"] == 20 and case["spiders"][0]["health"] == 16, case
            else:
                distances = [dist(spider["feet"], state["pose"]["feet"]) for spider in case["spiders"]]
                assert distances and all(24 <= distance < 48 for distance in distances), distances
                assert any(spider["feet"] == [107.5, 61., 85.5] for spider in case["spiders"]), case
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
