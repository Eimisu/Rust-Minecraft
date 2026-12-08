"""Check furnace lighting against Java and verify a saved burn in a separate process."""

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

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sky-light.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))
TICKS = (0, 1, 25, 50, 51, 100, 101)
PLACES = ((77, -25, 85), (77, -25, 89))


def fixture(path):
    edits = {}
    furnaces = []
    for point, block in zip(PLACES, ("FurnaceEast", "BlastFurnaceEast")):
        x, y, z = point
        for block_x in range(x - 1, x + 9):
            for block_y in range(y - 2, y + 2):
                for block_z in range(z - 1, z + 2):
                    interior = x < block_x < x + 8 and y - 2 < block_y <= y and block_z == z
                    edits[block_x, block_y, block_z] = "Air" if interior else "Stone"
        edits[point] = block
        furnaces.append({
            "point": point,
            "slots": [{"item": "RawIron", "count": 1}, {"item": "Stick", "count": 1}, None],
            "burn_remaining": 0, "burn_total": 0, "cook_progress": 0,
        })
    state = {
        "format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()), "furnaces": furnaces,
        "pose": {"feet": [83.5, -26., 85.5], "yaw": 3.14159265, "pitch": -.02, "flying": False},
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
    }
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def capture(case, stage):
    source = case / f"furnace-light-{stage}.ppm"
    png = source.with_suffix(".png")
    with Image.open(source) as image:
        width, height = image.size
        bounds = (width // 4, height // 3, width * 2 // 5, height * 2 // 3)
        crop = image.convert("L").crop(bounds)
        mean = sum(level * count for level, count in enumerate(crop.histogram())) / (crop.width * crop.height)
        image.save(png)
    return {"roi_pixels": bounds, "mean_luminance": mean, "sha256": digest(png)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    if not all(path.is_relative_to(ROOT / "dist") for path in (app, out)):
        parser.error("Use a local candidate and a fresh output directory under dist")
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
                r"M1_CASE furnace_light_(\d+) passed (\[.*\])", "\n".join(java["cases"]))
        }
        assert tuple(reference) == TICKS
        assert reference[0] == reference[101] == [[0] * 5, [0] * 5]
        assert reference[1] == [[1, 13, 12, 10, 7]] * 2
        assert reference[51] == [[1, 13, 12, 10, 7], [0] * 5]
        original = out / "fixture.json"
        fixture(original)
        env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        for phase, ticks, source in (
            ("full", TICKS, original), ("checkpoint", TICKS[:3], original),
            ("resume", TICKS[2:], out / "checkpoint/world.json"),
        ):
            case = out / phase
            case.mkdir()
            save = case / "world.json"
            shutil.copyfile(source, save)
            config = {
                "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(case),
                "RUSTCRAFT_M0_SCENE": f"furnace-light-{phase}", "RUSTCRAFT_M0_WARMUP": "2",
                "RUSTCRAFT_M0_SECONDS": "4", "RUSTCRAFT_M0_LOG": "1",
            }
            log = case / "process.log"
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=env | config, stdout=stream,
                                         stderr=subprocess.STDOUT, timeout=35, check=False)
            contents = log.read_text()
            rows = re.findall(r"(?m)^M3_FURNACE_LIGHT (\d+) (true|false) (\[.*\])$", contents)
            samples = {
                int(tick): {"revised": changed == "true", "rust": json.loads(lights), "java": reference[int(tick)]}
                for tick, changed, lights in rows
            }
            record = {
                "environment": config, "log_sha256": digest(log), "returncode": process.returncode,
                "input_sha256": digest(source), "output_sha256": digest(save), "samples": samples,
            }
            result["cases"][phase] = record
            assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
            assert "quit reason=benchmark saved=true" in contents
            assert tuple(samples) == ticks
            assert all(row["rust"] == row["java"] for row in samples.values()), samples
            assert [tick for tick, row in samples.items() if row["revised"]] == [
                tick for tick in ticks if tick in (1, 51, 101)
            ]
            header, body = save.read_bytes().split(b"\n", 1)
            assert header == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
            assert digest(save.with_suffix(".bak")) == digest(source)
            record["burn_remaining"] = [entry["burn_remaining"] for entry in json.loads(body)["furnaces"]]
            assert record["burn_remaining"] == ([76, 26] if phase == "checkpoint" else [0, 0])
        assert digest(out / "full/world.json") == digest(out / "resume/world.json")
        frames = {stage: capture(out / "full", stage) for stage in ("dark", "burning", "spent")}
        frames["restored"] = capture(out / "resume", "restored")
        result["frames"] = frames
        means = {name: frame["mean_luminance"] for name, frame in frames.items()}
        assert min(means["burning"], means["restored"]) > 2 * max(means["dark"], means["spent"]), means
        assert abs(means["burning"] - means["restored"]) < 2, means
        assert abs(means["dark"] - means["spent"]) < 2, means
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
