"""Verify drinking, interruption and reopening through the signed macOS window."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow-milk.py")))
ROOT, digest, protected, write_world, make_fixture = (
    shared[name] for name in ("ROOT", "digest", "protected", "write_world", "make_fixture")
)


def fixture(save, layered):
    make_fixture(save, False, 1, 82.1, False)
    state = json.loads(save.read_bytes().split(b"\n", 1)[1])
    state.pop("cows")
    state["format"] = 58
    state["hotbar"]["blocks"][:2] = ["MilkBucket", "Stone"]
    state["effects"] = {"speed": {"ticks": 600, "amplifier": 0},
                        "slowness": {"ticks": 600, "amplifier": 1}}
    if layered:
        state["format"] = 60
        state["effects"]["speed"].update(amplifier=1, covered=[{"ticks": 800, "amplifier": 0}])
    write_world(save, state)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--layered", action="store_true", help="start with a covered speed effect")
    parser.add_argument("--audio", action="store_true", help="verify local drink assets, cues and device playback")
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
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        if args.audio:
            row = next(row for row in java["cases"] if row.startswith("M1_CASE milk_sound_ticks passed "))
            ticks = json.loads(row.split("passed ", 1)[1])
            meta = ROOT / "dist/m1-java-resources.E40Q2T/26.3.json"
            index = json.loads(meta.read_text())["assetIndex"]
            assets = Path.home() / "Downloads/.minecraft/assets"
            index_path = assets / "indexes" / f'{index["id"]}.json'
            assert hashlib.sha1(index_path.read_bytes()).hexdigest() == index["sha1"]
            entries = json.loads(index_path.read_text())["objects"]
            result["audio_assets"] = {}
            for key in ("minecraft/sounds.json", "minecraft/sounds/random/drink.ogg"):
                info = entries[key]
                path = assets / "objects" / info["hash"][:2] / info["hash"]
                data = path.read_bytes()
                assert len(data) == info["size"] and hashlib.sha1(data).hexdigest() == info["hash"]
                result["audio_assets"][key] = {"sha256": hashlib.sha256(data).hexdigest(), "size": len(data)}
                if key.endswith(".json"):
                    assert json.loads(data)["entity.generic.drink"]["sounds"] == ["random/drink"]
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        cases = ("survival", "creative", "abort", "switch", "reopen")
        if args.audio:
            cases += ("muted", "half", "player-muted")
        for name in cases:
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            if name == "reopen":
                save.write_bytes((out / "abort/world.json").read_bytes())
            else:
                fixture(save, args.layered)
            original = save.read_bytes()
            before = hashlib.sha256(original).hexdigest()
            initial = json.loads(original.split(b"\n", 1)[1])
            options = {"gui_scale": 2, "survival": name != "creative"}
            if name == "muted":
                options["muted"] = True
            elif name == "half":
                options.update(player_volume=0.5, block_volume=0.)
            elif name == "player-muted":
                options["player_volume"] = 0.
            save.with_suffix(".json.options.json").write_text(json.dumps(options))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"milk-drink-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(case / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=30)
            contents = log.read_text()
            record = {"returncode": child.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert child.returncode == 0 and "world_loaded existing=true recovered=false" in contents, name
            game = contents.index("screen_changed screen=game", contents.index("screen_changed screen=worlds"))
            pressed = contents.index("milk_window_start", game)
            assert "quit reason=window saved=true" in contents[pressed:], name
            transitions = [line for line in contents[pressed:].splitlines() if line.startswith("milk_drink active=")]
            assert transitions == ([] if name == "reopen" else ["milk_drink active=true", "milk_drink active=false"]), (name, transitions)
            if args.audio:
                actual = [int(tick) for tick in re.findall(r"^drink_sound_event tick=(\d+)$", contents, re.M)]
                plays = re.findall(r"^drink_audio_play id=(\d+) event=entity\.generic\.drink tick=(\d+) sample=random/drink pitch=([\d.]+) gain=([\d.]+)$", contents, re.M)
                suppressed = [int(tick) for tick in re.findall(r"^drink_audio_muted event=entity\.generic\.drink tick=(\d+)$", contents, re.M)]
                rendered = set(re.findall(r"^drink_audio_rendered id=(\d+) position_ms=\d+$", contents, re.M))
                record.update(sound_ticks=actual, plays=plays, suppressed=suppressed, rendered=sorted(rendered))
                if name == "reopen":
                    assert not actual
                elif name in {"abort", "switch"}:
                    assert 0 < len(actual) < len(ticks) and actual == ticks[:len(actual)], (name, actual)
                else:
                    assert actual == ticks, (name, actual)
                if name in {"muted", "player-muted"}:
                    assert not plays and suppressed == actual and not rendered
                else:
                    assert not suppressed and [int(play[1]) for play in plays] == actual, (name, plays)
                    assert all(0.9 <= float(play[2]) <= 1. and float(play[3]) == (0.25 if name == "half" else 0.5) for play in plays)
                    assert {play[0] for play in plays} == rendered
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == before
            assert state.get("hunger", {}).get("food", 20) == 20
            held = state["hotbar"]["blocks"][0]
            assert held == ("EmptyBucket" if name in {"survival", "muted", "half", "player-muted"} else "MilkBucket"), (name, held)
            assert state["hotbar"]["selected"] == (1 if name == "switch" else 0), name
            effects = state.get("effects", {})
            if name in {"abort", "switch", "reopen"}:
                assert state["format"] == (60 if args.layered else 58) and set(effects) == {"speed", "slowness"}
                for key, effect in effects.items():
                    assert 0 < effect["ticks"] < initial["effects"][key]["ticks"]
                    assert effect["amplifier"] == initial["effects"][key]["amplifier"]
                if args.layered:
                    active = effects["speed"]
                    assert active["covered"] == [{"ticks": active["ticks"] + 200, "amplifier": 0}]
            else:
                assert not effects
            record.update(held=held, effects=effects, format=state["format"], transitions=transitions)
            with Image.open(case / "frame.ppm") as frame:
                frame.save(case / "frame.png")
            record["frame_sha256"] = digest(case / "frame.png")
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
