"""Exercise feeding and a saved cow courtship in the signed macOS window."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zlib import crc32

from PIL import Image

milk = runpy.run_path(str(Path(__file__).with_name("verify-cow-milk.py")))
ROOT, digest, protected, write_world, make_fixture = (
    milk[name] for name in ("ROOT", "digest", "protected", "write_world", "make_fixture")
)
CASES = ("repeat", "creative", "cooldown", "calf", "calf-milk", "courtship", "birth", "mature")


def fixture(save, name):
    make_fixture(save, False, 2, 82.1, False)
    state = json.loads(save.read_bytes().split(b"\n", 1)[1])
    cow = state["cows"][0]
    state["hotbar"]["blocks"][0] = "EmptyBucket" if name == "calf-milk" else "Wheat"
    if name in {"calf", "calf-milk", "mature"}:
        cow["lifecycle"] = {"age": -10 if name == "mature" else -12000, "love": 0}
        state["pose"]["pitch"] = -.5
    elif name == "cooldown":
        cow["lifecycle"] = {"age": 6000, "love": 0}
    elif name == "courtship":
        cow["lifecycle"] = {"age": 0, "love": 600}
        state["cows"].append(dict(cow, feet=[79.5, 61., 87.]))
        state["hotbar"]["blocks"][0] = "Stone"
    if "lifecycle" in cow:
        state["format"] = 57
    write_world(save, state)


def validate(name, state, contents):
    cows = state["cows"]
    life = cows[0].get("lifecycle", {})
    wheat = state["hotbar"].get("hotbar_counts", [0])[0] or 1
    feed = contents.count("cow_feed survival=")
    assert feed == (1 if name in {"repeat", "creative", "calf"} else 0), (name, feed)
    assert wheat == (1 if name in {"repeat", "calf"} else 2), (name, wheat)
    if name in {"repeat", "creative"}:
        assert 520 < life["love"] < 600 and life["age"] == 0, life
    elif name == "cooldown":
        assert 5900 < life["age"] < 6000 and life["love"] == 0, life
    elif name == "calf":
        assert -10920 <= life["age"] <= -10700 and life["love"] == 0, life
    elif name == "calf-milk":
        assert state["hotbar"]["blocks"][0] == "EmptyBucket" and "cow_milk survival=" not in contents
    elif name == "courtship":
        for index, parent in enumerate(cows[:2]):
            assert parent["lifecycle"]["courtship"]["partner"] == 1 - index, parent
            assert 0 < parent["lifecycle"]["courtship"]["ticks"] < 60, parent
        assert all(cow.get("lifecycle", {}).get("age", 0) >= 0 for cow in cows)
    elif name == "birth":
        calves = [cow for cow in cows if cow.get("lifecycle", {}).get("age", 0) < 0]
        assert len(calves) == 1 and -24000 <= calves[0]["lifecycle"]["age"] < -23800, calves
        assert all(5800 < cow["lifecycle"]["age"] <= 6000 and cow["lifecycle"]["love"] == 0 for cow in cows[:2])
    elif name == "mature":
        assert not life and state["format"] == 55, life
    return {"successful_feeds": feed, "held_count": wheat, "cows": cows}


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
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in CASES:
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            if name == "birth":
                save.write_bytes((out / "courtship/world.json").read_bytes())
            else:
                fixture(save, name)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": name != "creative"}))
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"cow-feed-{name}",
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
            capture = contents.index("backpack_window_step=4", game)
            assert "quit reason=window saved=true" in contents[capture:], name
            assert "cow_texture loaded=assets/minecraft/textures/entity/cow/cow_temperate_baby.png" in contents
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == before
            record.update(validate(name, state, contents[game:]))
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
