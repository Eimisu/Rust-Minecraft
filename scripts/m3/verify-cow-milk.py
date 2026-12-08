"""Exercise milking through the packaged window and validate the saved inventory."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zipfile import ZipFile
from hashlib import sha256
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-cow.py")))
ROOT, digest, protected, write_world = (shared[name] for name in ("ROOT", "digest", "protected", "write_world"))
CASES = {
    "single": (True, 1, False, 82.5, False, 0, 1, 0, 1),
    "stack": (True, 3, False, 82.5, False, 2, 1, 0, 1),
    "full": (True, 2, True, 82.5, False, 1, 0, 1, 1),
    "creative": (False, 2, False, 84.5, False, 2, 1, 0, 2),
    "blocked": (True, 1, False, 82.5, True, 1, 0, 0, 0),
    "far": (True, 1, False, 84.5, False, 1, 0, 0, 0),
    "reopen": (True, 1, False, 82.5, False, 0, 1, 0, 0),
}


def make_fixture(save, full, count, x, blocked):
    edits = {
        (x, y, z): "Stone" if y == 60 else "Air"
        for x in range(75, 91) for y in range(60, 65) for z in range(82, 89)
    }
    if blocked:
        for y in (61, 62):
            edits[81, y, 85] = "Glass"
    hotbar = {"selected": 0, "blocks": ["EmptyBucket"] + ["Stone" if full else "Air"] * 9,
              "hotbar_counts": [0 if count == 1 else count] + [64 if full else 0] * 9}
    if full:
        hotbar.update(storage=["Stone"] * 27, extra_storage=["Stone"] * 27, storage_counts=[64] * 27,
                      extra_counts=[64] * 27, wide_storage=[{"item": "Stone", "count": 64}] * 12)
    write_world(save, {
        "format": 55, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        "pose": {"feet": [x, 61., 85.5], "yaw": 3.14159265, "pitch": -.23, "flying": False},
        "hotbar": hotbar, "cows": [{"feet": [79.5, 61., 85.5], "yaw": 0., "gait": 0., "moving": False}],
    })


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "reference", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    if not all(directory.is_relative_to(ROOT / "dist") for directory in (app, out)):
        parser.error("Use an isolated candidate and fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
              "java_reference_sha256": digest(args.reference), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_text())
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert digest(client) == java["client_sha256"]
        assert digest(args.reference.with_name("process.log")) == java["log_sha256"]
        cases = {row.split()[1] for row in java["cases"]}
        assert {"cow_milk_1", "cow_milk_3", "cow_milk_full", "cow_milk_creative", "cow_milk_baby"} <= cases
        texture = "assets/minecraft/textures/item/milk_bucket.png"
        with ZipFile(client) as jar:
            result["texture"] = {"path": texture, "sha256": sha256(jar.read(texture)).hexdigest()}
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name, (survival, count, full, x, blocked, buckets, milk, drops, clicks) in CASES.items():
            case = out / name
            case.mkdir()
            save = case / "world.json"
            if name == "reopen":
                save.write_bytes((out / "single/world.json").read_bytes())
            else:
                make_fixture(save, full, count, x, blocked)
            before = digest(save)
            save.with_suffix(".json.options.json").write_text(json.dumps({"gui_scale": 2, "survival": survival}))
            log = case / "process.log"
            config = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                      "BACKPACK_QA_MODE": f"cow-milk-{name}", "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()),
                      "BACKPACK_QA_FRAME": str(case / "frame.ppm"), "BACKPACK_QA_LOG": str(log)}
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream,
                                       stderr=subprocess.STDOUT, check=False, timeout=30)
            contents = log.read_text()
            record = {"environment": config, "returncode": child.returncode, "log_sha256": digest(log),
                      "input_sha256": before, "output_sha256": digest(save)}
            result["cases"][name] = record
            assert child.returncode == 0, (name, child.returncode)
            assert "world_loaded existing=true recovered=false" in contents, (name, "fixture did not load")
            worlds = contents.index("screen_changed screen=worlds")
            game = contents.index("screen_changed screen=game", worlds)
            capture = contents.index("backpack_window_step=4", game)
            assert "quit reason=window saved=true" in contents[capture:], (name, "window did not save")
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            expected_format = 56 if milk or drops else 55
            assert header == f"RUSTCRAFT {expected_format} {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == before
            hotbar = state["hotbar"]
            actual = {
                "buckets_in_hand": (hotbar.get("hotbar_counts", [0])[0] or 1)
                    if hotbar["blocks"][0] == "EmptyBucket" else 0,
                "milk_in_inventory": (
                    sum(hotbar.get(key, []).count("MilkBucket") for key in ("blocks", "storage", "extra_storage"))
                    + sum(stack["count"] for stack in hotbar.get("wide_storage", [])
                          if stack and stack["item"] == "MilkBucket")
                ),
                "milk_drops": sum(item["stack"]["count"] for item in state.get("dropped_items", [])
                                  if item["stack"]["item"] == "MilkBucket"),
                "successful_clicks": contents[game:].count(f"cow_milk survival={str(survival).lower()}"),
            }
            record.update(actual)
            assert tuple(actual.values()) == (buckets, milk, drops, clicks), (name, actual)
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
