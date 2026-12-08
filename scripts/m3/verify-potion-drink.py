"""Verify potion use and saving through a packaged macOS window."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
from zipfile import ZipFile
from hashlib import sha256
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow-milk.py")))
ROOT, digest, protected, write_world, make_fixture = (
    shared[name] for name in ("ROOT", "digest", "protected", "write_world", "make_fixture")
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--pose", action="store_true", help="capture the bottle before and during drinking")
    parser.add_argument("--third-person", action="store_true", help="also replay and capture both third-person views")
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        assert java["status"] == "passed" and java["source_fixture_matches"] and java["real_world_directory_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        cases = {row.split()[1]: row for row in java["cases"]}
        assert "held=1 minecraft:glass_bottle" in cases["potion_survival_finish"]
        assert "held=1 minecraft:potion" in cases["potion_creative_finish"]
        durations = {effect: int(re.search(rf"effect.minecraft.{effect}, Duration: (\d+)", cases[case])[1])
                     for effect, case in (("speed", "potion_survival_finish"), ("slowness", "potion_creative_finish"))}
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(client) == java["client_sha256"]
        with ZipFile(client) as jar:
            entries = [f"assets/minecraft/textures/item/{name}.png" for name in ("glass_bottle", "potion", "potion_overlay")]
            result["texture_sha256"] = {entry: sha256(jar.read(entry)).hexdigest() for entry in entries}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        cases_to_run = ()
        if args.pose:
            cases_to_run += ("pose",)
        if args.third_person:
            cases_to_run += ("pose-back", "pose-front")
        cases_to_run += ("survival", "creative", "abort", "switch", "reopen")
        for name in cases_to_run:
            pose = name.startswith("pose")
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            potion = "SlownessPotion" if name == "creative" else "SwiftnessPotion"
            if name == "reopen":
                save.write_bytes((out / "survival/world.json").read_bytes())
            else:
                make_fixture(save, False, 1, 82.1, False)
                state = json.loads(save.read_bytes().split(b"\n", 1)[1])
                state.pop("cows")
                state["format"] = 61
                state["hotbar"]["blocks"][:2] = [potion, "Stone"]
                write_world(save, state)
            initial = json.loads(save.read_bytes().split(b"\n", 1)[1])
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": name != "creative"}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"milk-drink-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(case / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            if pose:
                config["BACKPACK_QA_REST_FRAME"] = str(case / "rest.ppm")
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=30)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            game = contents.index("screen_changed screen=game", contents.index("screen_changed screen=worlds"))
            pressed = contents.index("milk_window_start", game)
            if name in {"pose-back", "pose-front"}:
                perspectives = re.findall(r"^view_perspective mode=(\d+) distance=([\d.]+)$", contents[game:pressed], re.M)
                assert [mode for mode, _ in perspectives] == (["1"] if name == "pose-back" else ["1", "2"])
                assert float(perspectives[-1][1]) > 3., perspectives
                record["perspectives"] = perspectives
            assert "quit reason=window saved=true" in contents[pressed:]
            transitions = re.findall(r"^potion_drink item=(\w+) active=(\w+)$", contents[pressed:], re.M)
            cues = [int(tick) for tick in re.findall(r"^drink_sound_event tick=(\d+)$", contents, re.M)]
            assert transitions == ([] if name == "reopen" else [(potion, "true"), (potion, "false")]), (name, transitions)
            if name in {"survival", "creative"}:
                assert cues == [9, 13, 17, 21, 25, 29, 32]
            elif name == "reopen":
                assert not cues
            else:
                assert cues and 32 not in cues
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT 61 {crc32(body):08x}".encode() and state["format"] == 61
            assert digest(save.with_suffix(".bak")) == before
            assert state.get("hunger", {}).get("food", 20) == 20
            held = state["hotbar"]["blocks"][0]
            assert held == ("GlassBottle" if name in {"survival", "reopen"} else potion)
            assert state["hotbar"]["selected"] == (1 if name == "switch" else 0)
            effects = state.get("effects", {})
            if name in {"abort", "switch"} or pose:
                assert not effects
            else:
                effect = "slowness" if name == "creative" else "speed"
                assert set(effects) == {effect} and effects[effect]["amplifier"] == 0
                upper = initial["effects"][effect]["ticks"] if name == "reopen" else durations[effect]
                assert upper - 100 < effects[effect]["ticks"] < upper
            with Image.open(case / "frame.ppm") as frame:
                frame.save(case / "frame.png")
            if pose:
                with Image.open(case / "rest.ppm") as frame:
                    frame.save(case / "rest.png")
                record["rest_frame_sha256"] = digest(case / "rest.png")
                assert record["rest_frame_sha256"] != digest(case / "frame.png")
            record.update(held=held, effects=effects, transitions=transitions, sound_ticks=cues,
                          frame_sha256=digest(case / "frame.png"))
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result["status"] = "failed"
            result["profile_error"] = "User profile or backup changed during verification"
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        assert result["protected_before"] == result["protected_after"]


if __name__ == "__main__":
    main()
