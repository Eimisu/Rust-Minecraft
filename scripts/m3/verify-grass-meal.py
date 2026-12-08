"""Exercise bone meal, vegetation persistence and growth particles on macOS."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib

from PIL import Image, ImageChops


ROOT = Path(__file__).resolve().parents[2]
PLANTS = {"Poppy", "Dandelion", "AzureBluet", "ShortGrass", "TallGrassLower", "TallGrassUpper"}
TICKS = {"checkpoint": 29, "full": 58, "resume": 29, "tall": 29, "wheat": 29, "harvest": 112}
HARVEST_SEEDS = (42, 43, 44, 45)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) if (profile / name).is_file() else None
            for name in ("world.json", "world.bak")}


def fixture(path, case, seed=42):
    edits = {(x, y, z): "Grass" if y == 44 else "Air"
             for x in range(69, 90) for z in range(69, 91) for y in range(44, 55)}
    edits[82, 45, 79] = "Glass"
    if case == "tall":
        edits[78, 45, 77] = "ShortGrass"
    if case == "wheat":
        edits[78, 44, 77] = "Farmland7"
        edits[78, 45, 77] = "WheatCrop0"
    state = {
        "format": 35, "seed": seed, "generator": 1,
        "pose": {"feet": [76.5, 45, 79.5], "yaw": -.13, "pitch": -.40, "flying": False},
        "edits": [[point, block] for point, block in sorted(edits.items())],
        "hotbar": {"blocks": ["BoneMeal"] + ["Air"] * 8, "selected": 0, "hotbar_counts": [2] + [0] * 8},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 35 {zlib.crc32(body):08x}\n".encode() + body)


def visible_particles(folder):
    active_path = folder / "growth-particles.ppm"
    cleared_path = folder / "growth-cleared.ppm"
    with Image.open(active_path) as first, Image.open(cleared_path) as later:
        width, height = first.size
        area = (width // 4, height // 3, width * 3 // 4, height * 4 // 5)
        active = first.convert("RGB").crop(area)
        cleared = later.convert("RGB").crop(area)
        delta = ImageChops.difference(active, cleared).convert("L")
        changed = sum(count for value, count in enumerate(delta.histogram()) if value >= 30)
        assert changed >= 25, changed
        first.save(folder / "growth-particles.png")
    return {"active_sha256": digest(active_path), "cleared_sha256": digest(cleared_path),
            "changed_pixels": changed, "region": area}


def run(binary, folder, name, initial, record):
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2,"foliage_motion":"off"}\n')
    overrides = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "RUSTCRAFT_M0_OUTPUT": str(folder),
        "RUSTCRAFT_M0_SCENE": f"survival-vegetation-{name}", "RUSTCRAFT_M0_WARMUP": ".8",
        "RUSTCRAFT_M0_SECONDS": "6.6" if name == "harvest" else "3.4", "RUSTCRAFT_M0_CAPTURE": "1",
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    log = folder / "process.log"
    record.update(environment=overrides, initial_sha256=digest(initial))
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | overrides, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=30)
    record.update(returncode=process.returncode, log_sha256=digest(log), save_sha256=digest(save))
    contents = log.read_text()
    assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
    assert "quit reason=benchmark saved=true" in contents
    trace = {int(tick): (int(growth), int(meal)) for tick, growth, meal in re.findall(
        r"^M3_VEGETATION (\d+) growth=(\d+) meal=(\d+)$", contents, re.M)}
    assert set(trace) == set(range(1, TICKS[name] + 1))
    assert trace[1] == (15 if name in ("tall", "wheat") else 45, 0 if name == "resume" else 1)
    assert trace[26][0] == 0
    if name == "full":
        assert trace[30] == (45, 0) and trace[56] == (0, 0)
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert state["generator"] == 1 and header == f"RUSTCRAFT {state['format']} {zlib.crc32(body):08x}".encode()
    edits = {tuple(point): block for point, block in state["edits"]}
    assert edits[82, 45, 79] == "Glass"
    if name in ("full", "checkpoint", "resume", "harvest"):
        assert state["format"] == (40 if name == "harvest" else 37)
        assert state["vegetation_attempts"] == (2 if name in ("full", "resume") else 1)
        plants = Counter(block for block in edits.values() if block in PLANTS)
        if name != "harvest":
            assert plants["ShortGrass"] + plants["TallGrassLower"] > 0
        for (x, y, z), block in edits.items():
            if block == "TallGrassLower":
                assert edits[x, y + 1, z] == "TallGrassUpper"
            elif block == "TallGrassUpper":
                assert edits[x, y - 1, z] == "TallGrassLower"
        record["plants"] = dict(plants)
    elif name == "tall":
        assert edits[78, 45, 77] == "TallGrassLower" and edits[78, 46, 77] == "TallGrassUpper"
    else:
        assert edits[78, 45, 77] in {f"WheatCrop{age}" for age in range(2, 6)}
    if name == "harvest":
        assert state["loot_sequence"] > 0
        seeds = sum(drop["stack"]["count"] for drop in state.get("dropped_items", [])
                    if drop["stack"]["item"] == "WheatSeeds")
        # Each grass break consumes one roll and each generated seed stack consumes another.
        record.update(seeds_dropped=seeds, grass_harvested=state["loot_sequence"] - seeds)
        assert 0 < record["grass_harvested"] and seeds <= record["grass_harvested"]
    if name in ("full", "wheat"):
        record["visual"] = visible_particles(folder)
    record["trace"] = trace
    return save


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    output.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    before = protected()
    receipt = {"status": "failed", "command": sys.argv, "script_sha256": digest(Path(__file__)),
               "binary_sha256": digest(binary), "java_sha256": digest(args.java_result),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        assert java["client_sha256"] == digest(args.java_client)
        paths = ["assets/minecraft/particles/happy_villager.json", "assets/minecraft/textures/particle/glint.png",
                 "data/minecraft/worldgen/placed_feature/grass_bonemeal.json",
                 "data/minecraft/worldgen/feature/flower_default.json",
                 "data/minecraft/loot_table/blocks/short_grass.json",
                 "data/minecraft/loot_table/blocks/tall_grass.json",
                 *(f"assets/minecraft/textures/block/{name}.png" for name in
                   ("tall_grass_top", "tall_grass_bottom", "poppy", "dandelion", "azure_bluet"))]
        with ZipFile(args.java_client) as archive:
            receipt["reference"] = {"version": "26.3", "client_sha256": java["client_sha256"],
                                    "entries": {name: hashlib.sha256(archive.read(name)).hexdigest() for name in paths}}
        cases = receipt["cases"]
        results = {}
        for name in ("checkpoint", "full", "resume", "tall", "wheat"):
            seed = output / f"fixture-{name}.json"
            if name == "resume":
                seed = results["checkpoint"]
            else:
                fixture(seed, name)
            results[name] = run(binary, output / name, name, seed, cases.setdefault(name, {}))
        assert digest(results["full"]) == digest(results["resume"])
        for world_seed in HARVEST_SEEDS:
            name = f"harvest-{world_seed}"
            seed = output / f"fixture-{name}.json"
            fixture(seed, "harvest", world_seed)
            run(binary, output / name, "harvest", seed, cases.setdefault(name, {}))
        harvests = [cases[f"harvest-{seed}"] for seed in HARVEST_SEEDS]
        assert sum(case["grass_harvested"] for case in harvests) >= 36
        assert sum(case["seeds_dropped"] for case in harvests) > 0
        receipt["status"] = "passed"
    except Exception as error:
        receipt["error"] = repr(error)
        raise
    finally:
        receipt["protected_after"] = protected()
        if receipt["protected_after"] != before:
            receipt["status"] = "failed"
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(receipt["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
