"""Start a three-bottle brew in the window, save, and finish it after reopening."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from hashlib import sha256
from zipfile import ZipFile
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-water-bottle.py")))
ROOT, digest, protected, write_world, bottle_fixture, TARGET = (
    shared[name] for name in ("ROOT", "digest", "protected", "write_world", "fixture", "TARGET")
)
DIRECT = (TARGET[0] + 1, TARGET[1], TARGET[2])
THROUGH_STONE = (TARGET[0], TARGET[1], TARGET[2] + 2)


def read_save(path):
    header, body = path.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f"RUSTCRAFT 63 {crc32(body):08x}".encode() and state["format"] == 63
    assert dict((tuple(point), block) for point, block in state["edits"])[TARGET] == "BrewingStand"
    return state


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--comparator-reference", type=Path, help="verify the comparator while one bottle brews")
    args = parser.parse_args()
    comparator_test = args.comparator_reference is not None
    app, out = args.app.resolve(), args.output.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "reference_sha256": digest(args.reference),
              "script_sha256": digest(Path(__file__)), "helper_sha256": digest(args.helper),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == java["client_sha256"]
        if comparator_test:
            reference = json.loads(args.comparator_reference.read_bytes())
            assert reference["status"] == "passed" and reference["real_world_directory_matches"]
            assert digest(args.comparator_reference.with_name("process.log")) == reference["log_sha256"]
            assert reference["client_sha256"] == java["client_sha256"]
            assert "M1_CASE brew_analog_completion passed during=4 after=3" in reference["cases"]
            report["comparator_reference_sha256"] = digest(args.comparator_reference)
        assets = ["assets/minecraft/models/block/brewing_stand.json",
                  "assets/minecraft/textures/gui/container/brewing_stand.png"]
        recipes = ["brewing_stand", "blaze_powder", "brewing/potion_water_nether_wart",
                   "brewing/potion_awkward_sugar", "brewing/potion_swiftness_fermented_spider_eye"]
        with ZipFile(jar) as source:
            report["java_resources"] = {entry: sha256(source.read(entry)).hexdigest() for entry in
                                        assets + [f"data/minecraft/recipe/{recipe}.json" for recipe in recipes]}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for case in ("checkpoint", "resume"):
            folder = out / case
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            resume = case == "resume"
            if resume:
                save.write_bytes((out / "checkpoint/world.json").read_bytes())
            else:
                bottle_fixture(save, case, "BrewingStand", "WaterBottle", 1)
                state = json.loads(save.read_bytes().split(b"\n", 1)[1])
                state["format"] = 63
                state["hotbar"]["blocks"][:5] = ["WaterBottle"] * 3 + ["NetherWart", "BlazePowder"]
                state["hotbar"]["hotbar_counts"][3] = 2
                if comparator_test:
                    state["hotbar"]["blocks"][1:3] = ["Air", "Air"]
                    state["hotbar"]["hotbar_counts"][3] = 5
                    edits = {tuple(point): block for point, block in state["edits"]}
                    for rx, ry, rz in (DIRECT, THROUGH_STONE):
                        edits[rx, ry - 1, rz] = "Stone"
                    edits[DIRECT] = "ComparatorWest"
                    edits[THROUGH_STONE] = "ComparatorNorth"
                    edits[TARGET[0], TARGET[1], TARGET[2] + 1] = "Stone"
                    state["edits"] = sorted(edits.items())
                state["brewing_stands"] = [{"point": TARGET, "slots": [None] * 5, "fuel": 0,
                                            "remaining": 0, "ingredient": None}]
                write_world(save, state)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"brewing-{case}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            report["cases"][case] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, case
            assert f"chest_opened point={list(TARGET)} slots=5" in contents and "quit reason=window saved=true" in contents, case
            saved = read_save(save)
            stand, = saved["brewing_stands"]
            assert saved["hotbar"]["blocks"][:5] == ["Air"] * 5, saved["hotbar"]
            assert stand["fuel"] == 19 and stand["slots"][4] is None, stand
            expected_item = "AwkwardPotion" if resume else "WaterBottle"
            bottles = [{"item": expected_item, "count": 1}]
            assert stand["slots"][:3] == (bottles + [None, None] if comparator_test else bottles * 3), stand
            ingredient_count = (5 if comparator_test else 2) - int(resume)
            assert stand["slots"][3] == {"item": "NetherWart", "count": ingredient_count}, stand
            if comparator_test:
                levels = {tuple(entry["point"]): entry["level"] for entry in saved["comparator_outputs"]}
                record["readers"] = [{"point": point, "level": levels.get(point)} for point in (DIRECT, THROUGH_STONE)]
                assert levels == dict.fromkeys((DIRECT, THROUGH_STONE), 3 if resume else 4), record
            if resume:
                assert stand["remaining"] == 0 and stand["ingredient"] is None, stand
            else:
                assert 0 < stand["remaining"] < 400 and stand["ingredient"] == "NetherWart", stand
            backup = save.with_suffix(".bak")
            read_save(backup)
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            record.update(stand=stand, backup_sha256=digest(backup), frame_sha256=digest(folder / "frame.png"))
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_before"] != report["protected_after"]:
            report["status"] = "failed"
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
        assert report["protected_before"] == report["protected_after"]


if __name__ == "__main__":
    main()
