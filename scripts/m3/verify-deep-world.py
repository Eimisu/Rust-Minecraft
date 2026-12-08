"""Compare underground gameplay and isolated saves with Java 26.3."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib

from hashlib import sha256


shared = runpy.run_path(str(Path(__file__).with_name("verify-redstone-ore.py")))
ROOT, digest, protected, run, expected_ticks = (
    shared[name] for name in ("ROOT", "digest", "protected_profile", "run", "expected_ticks")
)


def fixture(path, generator):
    floor = -19 if generator == 6 else 44
    edits = [([x, y, z], "Stone" if y == floor else "Air")
             for x in range(-4, 6) for y in range(floor, floor + 6) for z in range(-3, 4)]
    if generator == 6:
        edits += [([-1, 319, 0], "Glass"), ([0, -63, 0], "Wool")]
    version = 53 if generator == 6 else 52
    state = {
        "format": version, "seed": 42, "generator": generator, "edits": sorted(edits),
        "pose": {"feet": [-1.5, floor + 1., .5], "yaw": 0., "pitch": 0., "flying": False},
        "hotbar": {"selected": 0, "blocks": ["WoodenPickaxe", "StonePickaxe", "IronPickaxe"] + ["Air"] * 6},
    }
    if generator == 5:
        point = [1, 45, 1]
        state["edits"] = [(cell, "BlastFurnace" if cell == point else block) for cell, block in state["edits"]]
        state["furnaces"] = [{"point": point, "slots": [None, None, {"item": "IronIngot", "count": 1}],
                              "burn_remaining": 0, "burn_total": 0, "cook_progress": 0}]
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {version} {zlib.crc32(body):08x}\n".encode() + body)


def java_reference(record, receipt_path):
    receipt = json.loads(receipt_path.read_bytes())
    jar_path = Path.home() / "Downloads/.minecraft/versions/26.3/26.3.jar"
    assert receipt["status"] == "passed" and receipt["source_fixture_matches"]
    assert receipt["real_world_directory_matches"] and digest(jar_path) == receipt["client_sha256"]
    assert digest(receipt_path.with_name("process.log")) == receipt["log_sha256"]
    data = {}
    for row in receipt["cases"]:
        _, name, status, observation = row.split(" ", 3)
        assert status == "passed" and name not in data
        data[name] = observation
    paths = [
        "worldgen/noise_settings/overworld.json", "tags/item/stone_tool_materials.json",
        "tags/item/stone_crafting_materials.json",
        *(f"recipe/{name}.json" for name in ("stone_pickaxe", "furnace",
            "iron_ingot_from_smelting_deepslate_iron_ore", "redstone_from_blasting_deepslate_redstone_ore")),
        *(f"loot_table/blocks/{name}.json" for name in ("deepslate", "cobbled_deepslate",
            "deepslate_iron_ore", "deepslate_redstone_ore")),
    ]
    with ZipFile(jar_path) as jar:
        entries = {path: sha256(jar.read(path)).hexdigest()
                   for path in (f"data/minecraft/{suffix}" for suffix in paths)}
    record["java"] = {"version": "26.3", "client_sha256": digest(jar_path),
                      "receipt_sha256": digest(receipt_path), "entries": entries}
    return data


def probe_snapshot(package, output, source, *, corrupt_primary=False):
    output.mkdir()
    save = output / "world.json"
    backup = output / "world.bak"
    shutil.copyfile(source, save)
    shutil.copyfile(source, backup)
    before_damage = {path.name: digest(path) for path in (save, backup)}
    if corrupt_primary:
        original = save.read_bytes()
        save.write_bytes(original[:-1] + b"!")
    before = {path.name: digest(path) for path in (save, backup)}
    subprocess.run(["codesign", "--verify", "--strict", package], check=True)
    binary = package / "Contents/MacOS/rustcraft"
    env = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTCRAFT_", "DYLD_"))}
    settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(output),
                "RUSTCRAFT_M0_SCENE": "static" if corrupt_primary else "inventory-title",
                "RUSTCRAFT_M0_SECONDS": "0.5",
                "RUSTCRAFT_M0_WARMUP": "0.4", "RUSTCRAFT_M0_LOG": "1"}
    log = output / "process.log"
    with log.open("wb") as stream:
        process = subprocess.run([binary], env=env | settings, stdout=stream,
                                 stderr=subprocess.STDOUT, timeout=25, check=False)
    text = log.read_text()
    quarantine = save.with_suffix(".corrupt")
    return {"binary_sha256": digest(binary), "environment": settings, "returncode": process.returncode,
            "before_damage": before_damage, "before": before,
            "after": {path.name: digest(path) for path in (save, backup)},
            "quarantined_sha256": digest(quarantine) if quarantine.exists() else None,
            "unsupported": "unsupported save version" in text,
            "recovered": "world_loaded existing=true recovered=true" in text,
            "saved": "quit reason=benchmark saved=true" in text, "log_sha256": digest(log)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("old_app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("source_manifest", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist") or any(
        not app.resolve().is_relative_to(ROOT / "dist") for app in (args.app, args.old_app)
    ):
        parser.error("Use local packages and a fresh output path under dist")
    out.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
              "source_manifest_sha256": digest(args.source_manifest), "script_sha256": digest(Path(__file__)),
              "protected_before": protected(), "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", args.app.resolve()], check=True)
        java = java_reference(report, args.reference)
        current, previous = out / "fixture-v53.json", out / "fixture-v52.json"
        fixture(current, 6)
        fixture(previous, 5)
        full = out / "full/world.json"
        resumed = out / "resume/world.json"
        for phase, initial in (("full", current), ("checkpoint", current),
                               ("resume", out / "checkpoint/world.json"), ("legacy", previous)):
            log, _, state = run(binary, out, phase, initial, report, "deep-" + phase)
            case = report["cases"][phase]
            if phase == "legacy":
                assert "M3_DEEP_BOUNDS 0 55 Bedrock Air Air" in log and case["generator"] == 5
                assert case["format"] == 52 and state["pose"]["feet"][1] == 45
                assert state["furnaces"] == json.loads(initial.read_bytes().split(b"\n", 1)[1])["furnaces"]
                continue
            low, high = java["deep_world_bounds"].split()
            assert f"M3_DEEP_BOUNDS {low} {high} Bedrock Air Air" in log
            assert case["format"] == 53 and case["generator"] == 6
            assert state["pose"]["feet"] == [-1.5, -18., 0.5]
            edits = {tuple(point): block for point, block in state["edits"]}
            assert (edits[(-1, 319, 0)], edits[(0, -63, 0)]) == ("Glass", "Wool")
            assert edits[(1, -17, 0)] == "Air"
            if phase == "checkpoint":
                contents = {tuple(furnace["point"]): furnace for furnace in state["furnaces"]}
                assert contents[(1, -16, 1)]["cook_progress"] == 199
                assert contents[(2, -17, 1)]["cook_progress"] == 99
            case["mining"] = [list(map(int, values)) for values in re.findall(
                r"(?m)^M3_DEEP_MINE (\d+) (\d+) true (\d+) (\d+) (\d+) (\d+)$", log)]
            if phase != "resume":
                assert [row[:2] for row in case["mining"]] == [[tier, block] for tier in range(3) for block in range(4)]
                for tier, block, ticks, drops, xp, damage in case["mining"]:
                    progress, minimum, maximum, _ = java[f"deep_mine_{tier}_{block}"].split()
                    assert ticks == expected_ticks(float(progress)), (tier, block, ticks, progress)
                    assert int(minimum) <= drops <= int(maximum) and damage == block + 1
                    assert 1 <= xp <= 5 if (tier, block) == (2, 3) else xp == 0
                assert "M3_DEEP_CRAFT 0 Some(StonePickaxe) true 0" in log
                assert "M3_DEEP_CRAFT 1 Some(Furnace) true 0" in log
            ticks = {"full": (99, 100, 199, 200, 399, 400), "checkpoint": (99, 100, 199),
                     "resume": (200, 399, 400)}[phase]
            case["furnace_samples"] = re.findall(r"(?m)^M3_DEEP_SMELT (\d+) (\d+) (\w+) (\d+)$", log)
            expected = []
            for tick in ticks:
                for lane, output in enumerate(("IronIngot", "RedstoneDust")):
                    count = java[f"deep_smelt_{tick}_{lane}"]
                    expected.append((str(tick), str(lane), "Air" if count == "0" else output, count))
            assert case["furnace_samples"] == expected
        assert full.read_bytes() == resumed.read_bytes()
        report["continuous_matches_resume"] = True
        recovery = probe_snapshot(args.app.resolve(), out / "recovery", full, corrupt_primary=True)
        report["recovery"] = recovery
        assert recovery["returncode"] == 0 and recovery["recovered"] and recovery["saved"]
        assert recovery["before_damage"] == recovery["after"]
        assert recovery["before"]["world.json"] == recovery["quarantined_sha256"]
        old = probe_snapshot(args.old_app.resolve(), out / "old-reader", full)
        report["old_reader"] = old
        assert old["returncode"] == 0 and old["unsupported"] and old["before"] == old["after"]
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected()
        if report["protected_before"] != report["protected_after"]:
            report.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    return report["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
