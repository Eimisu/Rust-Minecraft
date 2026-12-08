"""Replay local commands and check saved effects and original HUD sprites."""

import argparse
from hashlib import sha256
from io import BytesIO
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from zlib import crc32

from PIL import Image

share = runpy.run_path(str(Path(__file__).with_name("verify-cow-milk.py")))
ROOT, digest, protected, write_world, make_fixture = (
    share[name] for name in ("ROOT", "digest", "protected", "write_world", "make_fixture")
)
INFINITE = (1 << 32) - 1


def fixture(save, name):
    make_fixture(save, False, 1, 82.1, False)
    state = json.loads(save.read_bytes().split(b"\n", 1)[1])
    if name == "clear":
        state["format"] = 58
        state["effects"] = {"speed": {"ticks": 600, "amplifier": 0},
                            "slowness": {"ticks": 600, "amplifier": 1}}
    write_world(save, state)


def sprite_match(frame, icon, row, scale):
    x, y = frame.width - 22 * scale, (4 + 26 * row) * scale
    width, height = icon.size
    exact = 0
    opaque = 0
    for dy in range(height):
        for dx in range(width):
            original = icon.getpixel((dx, dy))
            if original[3] == 255:
                opaque += 1
                sample = frame.getpixel((x + dx * scale + scale // 2, y + dy * scale + scale // 2))
                exact += sample[:3] == original[:3]
    return exact / opaque


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--layers", type=Path, help="check layered effects using this Java reference")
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
        reference = json.loads(args.reference.read_text())
        assert reference["status"] == "passed" and reference["real_world_directory_matches"] and reference["source_fixture_matches"]
        assert digest(args.reference.with_name("process.log")) == reference["log_sha256"]
        if args.layers:
            layers = json.loads(args.layers.read_text())
            assert layers["status"] == "passed" and layers["client_sha256"] == reference["client_sha256"]
            assert layers["real_world_directory_matches"] and layers["source_fixture_matches"]
            assert digest(args.layers.with_name("process.log")) == layers["log_sha256"]
            assert len(layers["cases"]) == 9
            result["layers_reference_sha256"] = digest(args.layers)
        jar = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert digest(jar) == reference["client_sha256"]
        with ZipFile(jar) as archive:
            resources = {effect: archive.read(f"assets/minecraft/textures/mob_effect/{effect}.png")
                         for effect in ("speed", "slowness")}
        icons = {effect: Image.open(BytesIO(data)).convert("RGBA") for effect, data in resources.items()}
        result["icon_sha256"] = {effect: sha256(data).hexdigest() for effect, data in resources.items()}
        reference_frame = args.reference.with_name("effect-hud.png")
        with Image.open(reference_frame) as frame:
            result["java_icon_match"] = [sprite_match(frame, icons[effect], row, 4) for row, effect in enumerate(icons)]
        assert all(score > 0.9 for score in result["java_icon_match"]), result["java_icon_match"]
        result["reference_frame_sha256"] = digest(reference_frame)
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        names = ("layer-checkpoint", "layer-reopen", "layer-clear") if args.layers else (
            "settings", "denied", "invalid", "both", "hidden", "clear", "expire", "reopen",
        )
        for name in names:
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            if name in {"layer-reopen", "layer-clear"}:
                save.write_bytes((out / "layer-checkpoint/world.json").read_bytes())
            elif name == "reopen":
                save.write_bytes((out / "both/world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            options = save.with_suffix(".json.options.json")
            if name in {"both", "reopen"}:
                options.write_bytes((out / "settings/world.json.options.json").read_bytes())
            else:
                options.write_text(json.dumps({"gui_scale": 2, "allow_commands": name not in {"settings", "denied"}}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"effect-{name}",
                      "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(case / "frame.ppm"),
                      "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=30)
            contents = log.read_text()
            record = {"returncode": process.returncode, "environment": config, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents, name
            if name == "settings":
                assert "screen_changed screen=world_rules" in contents
                assert "quit reason=window saved=false" in contents
                assert record["output_sha256"] == before
                assert json.loads(options.read_text())["allow_commands"] is True
                record["allow_commands_saved"] = True
                record["options_sha256"] = digest(options)
                continue
            assert "quit reason=window saved=true" in contents, name
            expected = [] if name in {"layer-reopen", "reopen"} else (
                [name not in {"denied", "invalid"}] * (2 if name in {"both", "layer-checkpoint"} else 1)
            )
            actual = [line == "command_submitted success=true" for line in contents.splitlines()
                      if line.startswith("command_submitted success=")]
            assert actual == expected, (name, actual)
            assert contents.count("screen_changed screen=command") == len(expected), name
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == before
            effects = state.get("effects", {})
            if name == "layer-checkpoint":
                assert state["format"] == 60 and set(effects) == {"speed"}
                speed = effects["speed"]
                assert 0 < speed["ticks"] < 40 and speed["amplifier"] == 1 and speed["hidden"] is True
                assert speed["covered"] == [{"ticks": INFINITE, "amplifier": 0}]
            elif name == "layer-reopen":
                assert state["format"] == 59 and effects == {"speed": {"ticks": INFINITE, "amplifier": 0}}
            elif name in {"both", "reopen"}:
                assert state["format"] == 59 and set(effects) == {"speed", "slowness"}
                assert 0 < effects["speed"]["ticks"] < 600 and effects["speed"]["amplifier"] == 0
                assert effects["slowness"] == {"ticks": INFINITE, "amplifier": 0}
            elif name == "hidden":
                assert state["format"] == 59 and effects == {"speed": {"ticks": INFINITE, "amplifier": 1, "hidden": True}}
            elif name == "clear":
                assert set(effects) == {"slowness"}
            else:
                assert not effects, (name, effects)
            with Image.open(case / "frame.ppm") as frame:
                record["icon_match"] = [sprite_match(frame, icons[effect], row, 2) for row, effect in enumerate(icons)]
                frame.save(case / "frame.png")
            if name in {"both", "reopen"}:
                assert all(score > 0.9 for score in record["icon_match"]), (name, record["icon_match"])
            elif name == "layer-reopen":
                assert record["icon_match"][0] > 0.9 and record["icon_match"][1] < 0.2
            elif name in {"denied", "invalid", "hidden", "layer-checkpoint", "layer-clear"}:
                assert all(score < 0.2 for score in record["icon_match"]), (name, record["icon_match"])
            record.update(effects=effects, format=state["format"], submitted=actual, frame_sha256=digest(case / "frame.png"))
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
