"""Exercise natural spawning and hotbar wheat through the signed macOS window."""
import argparse
import json
from math import dist
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from hashlib import sha256
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sneak-use.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))


def write_world(save, state):
    body = json.dumps(state, separators=(",", ":")).encode()
    save.write_bytes(f"RUSTCRAFT {state['format']} {crc32(body):08x}\n".encode() + body)


def fixture(save, natural):
    edits = [
        ([x, y, z], "Grass" if y == 60 else "Air")
        for x in range(75, 92) for y in range(60, 64) for z in range(81, 90)
    ]
    state = {
        "format": 53 if natural else 55, "seed": 42, "generator": 6,
        "edits": [] if natural else edits,
        "pose": {"feet": [80.5, 47., 80.5] if natural else [86.5, 61., 85.5],
                 "yaw": 3.14159265, "pitch": -.11, "flying": natural},
        "hotbar": {"selected": 0, "blocks": ["Air", "Wheat"] + ["Air"] * 7},
    }
    if not natural:
        state["cows"] = [{"feet": [79.5, 61., 85.5], "yaw": 0., "gait": 0., "moving": False}]
    write_world(save, state)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    app = args.app.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        jar_path = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(jar_path) == java["client_sha256"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        texture = "assets/minecraft/textures/entity/cow/cow_temperate.png"
        with ZipFile(jar_path) as jar:
            result["texture"] = {"path": texture, "sha256": sha256(jar.read(texture)).hexdigest()}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("empty", "wheat", "reopen", "natural"):
            case = out / name
            case.mkdir()
            save = case / "world.json"
            if name == "reopen":
                prior = (out / "wheat/world.json").read_bytes()
                save.write_bytes(prior)
            else:
                fixture(save, name == "natural")
            input_digest = digest(save)
            save.with_suffix(".json.options.json").write_text('{"gui_scale":2}\n')
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                      "BACKPACK_QA_MODE": f"cow-{name}", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()),
                      "BACKPACK_QA_FRAME": str(case / "frame.ppm"), "BACKPACK_QA_LOG": str(case / "process.log")}
            log = case / "process.log"
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream,
                                       stderr=subprocess.STDOUT, check=False, timeout=30)
            contents = log.read_text()
            record = {"environment": config, "returncode": child.returncode, "log_sha256": digest(log),
                      "input_sha256": input_digest, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert child.returncode == 0 and "quit reason=window saved=true" in contents
            assert "world_loaded existing=true recovered=false" in contents
            capture = contents.index("backpack_window_step=4")
            game_start = contents.rindex("screen_changed screen=game", 0, capture)
            assert "screen_changed screen=pause" not in contents[game_start:capture]
            assert f"cow_texture loaded={texture}" in contents
            header, body = save.read_bytes().split(b"\n", 1)
            assert header == f"RUSTCRAFT 55 {crc32(body):08x}".encode(), header
            assert input_digest == digest(save.with_suffix(".bak"))
            state = json.loads(body)
            record["cows"] = state["cows"]
            record["selected"] = state["hotbar"]["selected"]
            if name != "natural":
                target = state["cows"][0]["feet"]
                assert len(state["cows"]) <= 11
                if name == "empty":
                    assert record["selected"] == 0 and target[0] < 83, target
                else:
                    assert record["selected"] == 1 and 83 <= target[0] <= 84.2, target
                    assert abs(target[2] - 85.5) < .25, target
                with Image.open(case / "frame.ppm") as frame:
                    frame.save(case / "frame.png")
                record["frame_sha256"] = digest(case / "frame.png")
            else:
                assert 1 <= len(state["cows"]) <= 10
                origin = state["pose"]["feet"]
                distances = [dist(cow["feet"], origin) for cow in state["cows"]]
                record["distance_from_player"] = distances
                assert all(20 <= distance < 52 for distance in distances), distances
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
