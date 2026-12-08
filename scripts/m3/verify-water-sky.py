"""Compare flowing water and skylight, including a restart while the shaft drains."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from zlib import crc32

from PIL import Image, ImageChops

shared = runpy.run_path(str(Path(__file__).with_name("verify-sky-light.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))
TICKS = [tick for tick in range(56) if tick % 5 <= 1]


def fixture(path):
    edits = {}
    for x in range(78, 82):
        for y in range(55, 61):
            for z in range(84, 87):
                clear = z == 85 and (x == 80 and y >= 56 or x == 79 and y == 60)
                edits[x, y, z] = "Air" if clear else "Stone"
    state = {
        "format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        "pose": {"feet": [80.5, 62., 85.5], "yaw": 3.14, "pitch": -1.46, "flying": True},
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    if not all(path.is_relative_to(ROOT / "dist") for path in (app, out)):
        parser.error("Use a local test package and a fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {
        "status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "java_result_sha256": digest(args.java),
        "script_sha256": digest(Path(__file__)), "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_bytes())
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert java["client_sha256"] == digest(client)
        assert java["log_sha256"] == digest(args.java.with_name("process.log"))
        reference = {
            int(tick): json.loads(levels) for tick, levels in re.findall(
                r"M1_CASE water_sky_(\d+) passed (\[.*\])", "\n".join(java["cases"]))
        }
        assert list(reference) == TICKS
        assert reference[0] == reference[55] == [[-1] * 6, [15] * 6]
        assert reference[26][0] == [-1, 1, 8, 8, 8, 8]
        original = out / "fixture.json"
        fixture(original)
        env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        for phase, ticks, source in (
            ("full", TICKS, original),
            ("checkpoint", [tick for tick in TICKS if tick <= 26], original),
            ("resume", [tick for tick in TICKS if tick > 26], out / "checkpoint/world.json"),
        ):
            case = out / phase
            case.mkdir()
            save = case / "world.json"
            shutil.copyfile(source, save)
            config = {
                "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(case),
                "RUSTCRAFT_M0_SCENE": f"water-sky-{phase}", "RUSTCRAFT_M0_WARMUP": "2",
                "RUSTCRAFT_M0_SECONDS": "6", "RUSTCRAFT_M0_LOG": "1",
            }
            log = case / "process.log"
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=env | config, stdout=stream,
                                         stderr=subprocess.STDOUT, timeout=35, check=False)
            contents = log.read_text()
            rows = re.findall(r"(?m)^M3_WATER_SKY (\d+) (true|false) (\[.*?\]) (\[.*\])$", contents)
            samples = {
                int(tick): {"revised": changed == "true", "rust": [json.loads(water), json.loads(sky)],
                            "java": reference[int(tick)]}
                for tick, changed, water, sky in rows
            }
            result["cases"][phase] = {
                "environment": config, "log_sha256": digest(log), "returncode": process.returncode,
                "input_sha256": digest(source), "output_sha256": digest(save), "samples": samples,
            }
            assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=benchmark saved=true" in contents
            assert list(samples) == ticks
            divergences = {tick: row for tick, row in samples.items() if row["rust"] != row["java"]}
            assert not divergences, divergences
            for tick, row in samples.items():
                if tick > 0 and tick - 1 in reference and reference[tick - 1] != reference[tick]:
                    assert row["revised"], (phase, tick, row)
            header, body = save.read_bytes().split(b"\n", 1)
            assert header == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == digest(source)
            pending = json.loads(body).get("water_work", {}).get("pending", [])
            result["cases"][phase]["pending_water_updates"] = pending
            if phase == "checkpoint":
                assert [[80, 60, 85], 5] in pending
            else:
                assert not pending
        assert digest(out / "full/world.json") == digest(out / "resume/world.json")
        frames = {}
        crops = {}
        for stage in ("dry", "flowing", "drained"):
            frame = out / "full" / f"water-sky-{stage}.ppm"
            with Image.open(frame) as image:
                width, height = image.size
                roi = (width * 43 // 100, height * 42 // 100, width * 53 // 100, height * 72 // 100)
                crop = image.convert("RGB").crop(roi)
                crops[stage] = crop
                image.save(frame.with_suffix(".png"))
            pixels = crop.load()
            blue = 0
            for y in range(crop.height):
                for x in range(crop.width):
                    red, green, blue_channel = pixels[x, y]
                    blue += blue_channel > red + 25 and blue_channel > green + 15
            frames[stage] = {
                "sha256": digest(frame.with_suffix(".png")), "shaft_roi": roi, "blue_pixels": blue,
            }
        result["frames"] = frames
        assert frames["flowing"]["blue_pixels"] > crops["flowing"].width * crops["flowing"].height // 2
        assert frames["dry"]["blue_pixels"] == frames["drained"]["blue_pixels"] == 0
        assert ImageChops.difference(crops["dry"], crops["drained"]).getbbox() is None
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
