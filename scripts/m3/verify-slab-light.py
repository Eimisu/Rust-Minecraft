"""Compare both light layers at cross-chunk slab seams in the packaged game."""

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
PAIRS = ("bottom_bottom", "bottom_top", "top_bottom", "top_top", "bottom_bottom_again")


def write_fixture(path):
    edits = {}
    for y in (-18, -25):
        for x in range(77, 83):
            for block_y in range(y - 2, y + 2):
                for z in range(84, 87):
                    edits[x, block_y, z] = "Stone"
        edits[81, y, 85] = "Air"
    for y in range(-18, 81):
        edits[78, y, 85] = "Air"
    edits[77, -25, 85] = "RedstoneBlock"
    edits[78, -25, 85] = "LitRedstoneLamp"
    edits[81, -26, 85] = "Air"
    state = {
        "format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
        # Aim at the fixed stone sidewall next to the changing slab seam.
        "pose": {"feet": [81.5, -26., 85.5], "yaw": 2.2, "pitch": 0., "flying": False},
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
    parser.add_argument("--reopen", type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    if not all(path.is_relative_to(ROOT / "dist") for path in (app, out)):
        parser.error("Use a local test package and fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    save = out / "world.json"
    if args.reopen:
        reopened = args.reopen.resolve(strict=True)
        if not reopened.is_relative_to(ROOT / "dist"):
            parser.error("Use a prior isolated world under dist")
        shutil.copyfile(reopened, save)
    else:
        write_fixture(save)
    config = {
        "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(out),
        "RUSTCRAFT_M0_SCENE": "slab-light", "RUSTCRAFT_M0_WARMUP": "2",
        "RUSTCRAFT_M0_SECONDS": "4", "RUSTCRAFT_M0_LOG": "1",
    }
    result = {
        "status": "failed", "command": sys.argv, "environment": config, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "java_result_sha256": digest(args.java),
        "script_sha256": digest(Path(__file__)), "protected_before": protected(),
        "fixture_sha256": digest(save), "pairs": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_bytes())
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert java["client_sha256"] == digest(client)
        assert java["log_sha256"] == digest(args.java.with_name("process.log"))
        reference = {
            name: json.loads(levels) for name, levels in re.findall(
                r"M1_CASE slab_light_(\w+) passed (\[.*\])", "\n".join(java["cases"]))
        }
        reference[PAIRS[-1]] = reference[PAIRS[0]]
        env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        log = out / "process.log"
        with log.open("wb") as stream:
            process = subprocess.run([binary], env=env | config, stdout=stream,
                                     stderr=subprocess.STDOUT, timeout=35, check=False)
        contents = log.read_text()
        result.update(returncode=process.returncode, log_sha256=digest(log))
        assert process.returncode == 0 and "world_loaded existing=true recovered=false" in contents
        assert "quit reason=benchmark saved=true" in contents
        rows = re.findall(r"(?m)^M3_SLAB_LIGHT (\d+) (true|false) (\[.*\])$", contents)
        assert [int(stage) for stage, *_ in rows] == list(range(len(PAIRS)))
        for (_, changed, levels), name in zip(rows, PAIRS):
            result["pairs"][name] = {
                "rust": json.loads(levels), "java": reference[name], "neighbor_revision_changed": changed == "true",
            }
        assert all(pair["rust"] == pair["java"] for pair in result["pairs"].values()), result["pairs"]
        assert all(result["pairs"][name]["neighbor_revision_changed"] for name in PAIRS[1:])
        frames = {}
        for name in ("open", "sealed", "reopened"):
            source = out / f"slab-{name}.ppm"
            png = source.with_suffix(".png")
            with Image.open(source) as image:
                width, height = image.size
                center = image.convert("L").crop(
                    (width * 45 // 100, height * 40 // 100, width * 55 // 100, height * 49 // 100)
                )
                luma = sum(level * count for level, count in enumerate(center.histogram())) / (center.width * center.height)
                image.save(png)
            frames[name] = {"mean_center_luminance": luma, "sha256": digest(png)}
        result["frames"] = frames
        assert frames["open"]["mean_center_luminance"] > 2 * frames["sealed"]["mean_center_luminance"]
        assert abs(frames["reopened"]["mean_center_luminance"] - frames["open"]["mean_center_luminance"]) < 2.
        header, body = save.read_bytes().split(b"\n", 1)
        assert header == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
        state = json.loads(body)
        edits = {tuple(point): block for point, block in state["edits"]}
        assert all(edits[x, y, 85] == "PoplarSlab" for x in (79, 80) for y in (-18, -25))
        assert edits[78, -25, 85] == "LitRedstoneLamp"
        backup = save.with_suffix(".bak")
        assert digest(backup) == result["fixture_sha256"]
        if args.reopen:
            assert digest(save) == result["fixture_sha256"]
        result.update(status="passed", output_sha256=digest(save), backup_sha256=digest(backup))
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != result["protected_before"]:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
