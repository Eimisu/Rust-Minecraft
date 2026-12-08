"""Follow both Blaze Powder recipes through the macOS window and verify Strength damage."""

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

shared = runpy.run_path(str(Path(__file__).with_name("verify-blaze.py")))
ROOT, digest, protected, write_world, read_world, blaze_fixture = (
    shared[name] for name in ("ROOT", "digest", "protected", "write_world", "read_world", "fixture")
)
STAND = (79, 62, 85)


def stack(item, count=1):
    return {"item": item, "count": count}


def brew_fixture():
    cells = {(x, y, z): "Stone" if y == 60 else "Air"
             for x in range(75, 83) for y in range(60, 65) for z in range(82, 89)}
    cells[STAND] = "BrewingStand"
    return {
        "format": 63, "seed": 42, "generator": 6, "edits": sorted(cells.items()),
        "pose": {"feet": [77.5, 61., 85.5], "yaw": 0., "pitch": 0., "flying": False},
        "hotbar": {"selected": 0, "blocks": ["WaterBottle", "AwkwardPotion", "GlassBottle",
                    "BlazePowder", "BlazePowder"] + ["Air"] * 4, "hotbar_counts": [0, 0, 0, 2, 0] + [0] * 4},
        "brewing_stands": [{"point": STAND, "slots": [None] * 5, "fuel": 0, "remaining": 0, "ingredient": None}],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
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
        reference = json.loads(args.reference.read_bytes())
        assert reference["status"] == "passed" and reference["source_fixture_matches"] and reference["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == reference["log_sha256"]
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert reference["client_sha256"] == digest(jar)
        with ZipFile(jar) as archive:
            report["java_resources"] = {path: sha256(archive.read(path)).hexdigest() for path in (
                "data/minecraft/recipe/brewing/potion_water_blaze_powder.json",
                "data/minecraft/recipe/brewing/potion_awkward_blaze_powder.json",
                "assets/minecraft/textures/mob_effect/strength.png", "assets/minecraft/textures/item/potion.png",
                "assets/minecraft/textures/item/potion_overlay.png",
            )}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        modes = (("start", "brewing-checkpoint"), ("finish", "brewing-resume"),
                 ("mundane", "brewing-mundane-drink"), ("drink", "brewing-strength-drink"),
                 ("baseline", "blaze-hit"), ("strength", "blaze-hit"))
        for name, mode in modes:
            folder = out / name
            folder.mkdir()
            save, log = folder / "world.json", folder / "process.log"
            if name == "start":
                write_world(save, brew_fixture())
            elif name in ("finish", "mundane", "drink"):
                previous = "start" if name == "finish" else "finish"
                prior = out / previous / "world.json"
                assert digest(prior) == report["cases"][previous]["output_sha256"]
                save.write_bytes(prior.read_bytes())
            else:
                state = blaze_fixture("kill")
                state["blazes"][0]["health"] = 20
                if name == "strength":
                    prior = out / "drink/world.json"
                    assert digest(prior) == report["cases"]["drink"]["output_sha256"]
                    state["effects"] = read_world(prior)["effects"]
                    state["format"] = 75
                write_world(save, state)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": True}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": mode,
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(folder / "frame.ppm")}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            logs = log.read_text()
            case = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                    "input_sha256": before, "output_sha256": digest(save)}
            report["cases"][name] = case
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in logs
            assert "game_entered survival=true created=false" in logs and "quit reason=window saved=true" in logs
            state = read_world(save)
            backup = save.with_suffix(".bak")
            read_world(backup)
            if name != "finish":
                assert digest(backup) == before
            case.update(format=state["format"], hotbar=state["hotbar"], effects=state.get("effects", {}),
                        backup_sha256=digest(backup))
            if name in ("start", "finish", "mundane", "drink"):
                assert logs.count(f"chest_opened point={list(STAND)} slots=5") == 1
                stand, = state["brewing_stands"]
                case["stand"] = stand
                assert stand["fuel"] == 19 and stand["slots"][4] is None
                if name == "start":
                    assert state["format"] == 74 and 0 < stand["remaining"] < 400
                    assert stand["slots"][:4] == [stack("WaterBottle"), stack("AwkwardPotion"),
                                                 stack("GlassBottle"), stack("BlazePowder", 2)]
                    assert stand["ingredient"] == "BlazePowder"
                else:
                    assert state["format"] == 75 and stand["remaining"] == 0 and stand["ingredient"] is None
                    mundane = None if name == "mundane" else stack("MundanePotion")
                    strength = None if name == "drink" else stack("StrengthPotion")
                    assert stand["slots"][:4] == [mundane, strength, stack("GlassBottle"), stack("BlazePowder")]
                if name in ("mundane", "drink"):
                    assert state["hotbar"]["blocks"][0] == "GlassBottle" and "drink_sound_event tick=32" in logs
                if name == "mundane":
                    assert case["effects"] == {}
                if name == "drink":
                    assert 3500 < case["effects"]["strength"]["ticks"] <= 3600
                    assert case["effects"]["strength"]["amplifier"] == 0
            else:
                blaze, = state["blazes"]
                case["blaze_health"] = blaze["health"]
                assert blaze["health"] == (19 if name == "baseline" else 16), case
                assert state["format"] == (73 if name == "baseline" else 75)
            with Image.open(folder / "frame.ppm") as frame:
                frame.save(folder / "frame.png")
            case["frame_sha256"] = digest(folder / "frame.png")
        assert protected() == report["protected_before"]
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_before"] != report["protected_after"]:
            report.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    return report["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
