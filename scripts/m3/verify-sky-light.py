"""Compare cave skylight with Java 26.3 and capture the rendered changes."""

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

shared = runpy.run_path(str(Path(__file__).with_name("verify-redstone-ore.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected_profile"))
STAGES = ("sealed", "open", "glass", "resealed")
MATERIALS = ("bottom_slab", "top_slab", "double_slab", "leaves", "water", "bottom_slab_again")


def fixture(path):
    edits = {}
    for y in range(-19, 61):
        for x in range(78, 84):
            for z in range(78, 81):
                open_cell = z == 79 and (x == 79 and -18 <= y < 60 or 80 <= x <= 82 and y == -18)
                edits[x, y, z] = "Air" if open_cell else "Stone"
    for y in (-17, -16):
        edits[82, y, 79] = "Air"
    state = {"format": 53, "seed": 42, "generator": 6, "edits": sorted(edits.items()),
             "pose": {"feet": [82.5, -18., 79.5], "yaw": 3.14159265, "pitch": -.65, "flying": False},
             "hotbar": {"blocks": ["Air"] * 9, "selected": 0}}
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 53 {crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--reopen", type=Path, help="load the sealed output of a prior run")
    parser.add_argument("--materials", action="store_true", help="compare partial blocks and attenuating materials")
    args = parser.parse_args()
    out = args.output.resolve()
    app = args.app.resolve()
    if not out.is_relative_to(ROOT / "dist") or not app.is_relative_to(ROOT / "dist"):
        parser.error("Use the local app and a fresh diagnostics directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    save = out / "world.json"
    backup = save.with_suffix(".bak")
    if args.reopen:
        reopened = args.reopen.resolve(strict=True)
        if not reopened.is_relative_to(ROOT / "dist"):
            parser.error("Reopen a sealed test save under dist")
        shutil.copyfile(reopened, save)
    else:
        fixture(save)
    scene = "sky-material" if args.materials else "sky-light"
    stages_to_read = MATERIALS if args.materials else STAGES
    prefix = "sky_material_" if args.materials else "sky_light_"
    marker = "M3_SKY_MATERIAL" if args.materials else "M3_SKY_LIGHT"
    env = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(out),
           "RUSTCRAFT_M0_SCENE": scene, "RUSTCRAFT_M0_WARMUP": "2",
           "RUSTCRAFT_M0_SECONDS": "4" if args.materials else "3", "RUSTCRAFT_M0_LOG": "1"}
    result = {"status": "failed", "command": sys.argv, "environment": env, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.manifest), "java_result_sha256": digest(args.java),
              "script_sha256": digest(Path(__file__)), "protected_before": protected(),
              "fixture_sha256": digest(save), "stages": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java.read_bytes())
        client = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
        assert java["status"] == "passed" and java["real_world_directory_matches"] and java["source_fixture_matches"]
        assert java["client_sha256"] == digest(client)
        assert java["log_sha256"] == digest(args.java.with_name("process.log"))
        expected = {row.split()[1].removeprefix(prefix): json.loads(row.split(" passed ", 1)[1])
                    for row in java["cases"] if row.startswith(f"M1_CASE {prefix}")}
        if args.materials:
            expected["bottom_slab_again"] = expected["bottom_slab"]
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
        log = out / "process.log"
        with log.open("wb") as stream:
            process = subprocess.run([binary], env=environment | env, stdout=stream,
                                     stderr=subprocess.STDOUT, timeout=35, check=False)
        text = log.read_text()
        result.update(returncode=process.returncode, log_sha256=digest(log))
        assert process.returncode == 0 and "world_loaded existing=true recovered=false" in text
        assert "quit reason=benchmark saved=true" in text
        values = re.findall(rf"(?m)^{marker} (\d+) (true|false) (\[.*\])$", text)
        assert [int(index) for index, *_ in values] == list(range(len(stages_to_read)))
        for index, changed, levels in values:
            stage = stages_to_read[int(index)]
            record = {"levels": json.loads(levels), "expected_levels": expected[stage],
                      "neighbor_revision_changed": changed == "true"}
            result["stages"][stage] = record
            if stage not in {"double_slab", "bottom_slab_again"}:
                frame = out / f"sky-{stage.replace('_', '-')}.ppm"
                frame_png = frame.with_suffix(".png")
                with Image.open(frame) as image:
                    width, height = image.size
                    crop = image.convert("L").crop((width * 3 // 8, height // 4, width * 5 // 8, height * 3 // 4))
                    counts = crop.histogram()
                    brightness = sum(level * count for level, count in enumerate(counts)) / crop.width / crop.height
                    image.save(frame_png)
                record.update(mean_viewport_luminance=brightness, frame_sha256=digest(frame_png))
            assert json.loads(levels) == expected[stage]
        stages = result["stages"]
        if args.materials:
            assert all(stages[stage]["neighbor_revision_changed"] for stage in MATERIALS[1:] if stage != "water")
            brightness = [stages[stage]["mean_viewport_luminance"]
                          for stage in ("bottom_slab", "top_slab", "leaves", "water")]
            assert max(brightness) - min(brightness) < 2.
        else:
            assert stages["open"]["neighbor_revision_changed"] and stages["resealed"]["neighbor_revision_changed"]
            brightness = {stage: data["mean_viewport_luminance"] for stage, data in stages.items()}
            assert min(brightness["open"], brightness["glass"]) > 2 * max(brightness["sealed"], brightness["resealed"])
            assert abs(brightness["sealed"] - brightness["resealed"]) < 2.
        head, body = save.read_bytes().split(b"\n", 1)
        state = json.loads(body)
        assert head == f"RUSTCRAFT 53 {crc32(body):08x}".encode()
        assert state["pose"]["feet"] == [82.5, -18., 79.5]
        assert [[79, 60, 79], "PoplarSlab" if args.materials else "Stone"] in state["edits"]
        assert digest(backup) == result["fixture_sha256"]
        if args.reopen:
            assert result["fixture_sha256"] == digest(save)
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
