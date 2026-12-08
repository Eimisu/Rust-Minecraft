"""Verify redstone ore harvesting and versioned terrain in the macOS game."""

import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile
import zlib


ROOT = Path(__file__).resolve().parents[2]
ORE_ENTRIES = (
    "assets/minecraft/textures/block/redstone_ore.png",
    "assets/minecraft/textures/particle/generic_0.png",
    "assets/minecraft/blockstates/redstone_ore.json",
    "data/minecraft/loot_table/blocks/redstone_ore.json",
    "data/minecraft/recipe/redstone_from_smelting_redstone_ore.json",
    "data/minecraft/worldgen/configured_feature/ore_redstone.json",
    "data/minecraft/worldgen/placed_feature/ore_redstone.json",
    "data/minecraft/worldgen/placed_feature/ore_redstone_lower.json",
    "net/minecraft/world/level/block/RedStoneOreBlock.class",
)
BLAST_ENTRIES = (
    *(f"data/minecraft/recipe/{name}.json" for name in (
        "blast_furnace", "smooth_stone", "iron_nugget", "iron_ingot_from_nuggets",
        "iron_ingot_from_blasting_iron_ore", "iron_ingot_from_blasting_raw_iron",
        "redstone_from_blasting_redstone_ore", "iron_nugget_from_blasting",
        "iron_ingot_from_smelting_iron_ore", "iron_nugget_from_smelting",
    )),
    *(f"assets/minecraft/textures/block/{name}.png" for name in (
        "blast_furnace_front", "blast_furnace_front_on", "blast_furnace_side", "blast_furnace_top", "smooth_stone",
    )),
    "assets/minecraft/textures/item/iron_nugget.png",
    "assets/minecraft/textures/gui/container/blast_furnace.png",
    "assets/minecraft/textures/gui/sprites/container/blast_furnace/burn_progress.png",
    "assets/minecraft/textures/gui/sprites/container/blast_furnace/lit_progress.png",
)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected_profile():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")}


def fixture(path, *, generator, far_platform=False):
    room = {(x, y, z): "Stone" if y == 44 else "Air"
            for x in range(74, 85) for y in range(44, 50) for z in range(76, 83)}
    if far_platform:
        room.update({(x, y, z): "Stone" if y == 44 else "Air"
                     for x in range(239, 242) for y in range(44, 48) for z in range(239, 242)})
    version = 49 if generator == 5 else 47
    state = {"format": version, "seed": 42, "generator": generator, "edits": sorted(room.items()),
             "pose": {"feet": [76.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"selected": 0, "blocks": ["WoodenPickaxe", "StonePickaxe", "IronPickaxe"] + ["Air"] * 6}}
    data = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {version} {zlib.crc32(data):08x}\n".encode() + data)


def run(binary, output, name, initial, report, scene, *, qualified_scene=False):
    case = output / name
    case.mkdir()
    save = case / "world.json"
    shutil.copyfile(initial, save)
    save.with_suffix(".json.options.json").write_text('{"survival":true,"gui_scale":2}\n')
    env = {key: val for key, val in os.environ.items() if not key.startswith(("DYLD_", "RUSTCRAFT_"))}
    settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_OUTPUT": str(case),
                "RUSTCRAFT_M0_SCENE": scene if qualified_scene else f"survival-pickaxe-{scene}", "RUSTCRAFT_M0_LOG": "1",
                "RUSTCRAFT_M0_SECONDS": "1.5", "RUSTCRAFT_M0_WARMUP": "1.3", "RUSTCRAFT_M0_CAPTURE": "1"}
    data = {"environment": settings, "input_sha256": digest(initial)}
    report["cases"][name] = data
    with (case / "process.log").open("wb") as log:
        with subprocess.Popen([binary], env=env | settings, stdout=log, stderr=subprocess.STDOUT) as process:
            data["pid"] = process.pid
            try:
                data["returncode"] = process.wait(timeout=25)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
    log = (case / "process.log").read_text()
    data.update(log_sha256=digest(case / "process.log"), save_sha256=digest(save))
    assert data["returncode"] == 0 and "world_loaded existing=true recovered=false" in log
    assert "quit reason=benchmark saved=true" in log
    header, body = save.read_bytes().split(b"\n", 1)
    state = json.loads(body)
    assert header == f"RUSTCRAFT {state['format']} {zlib.crc32(body):08x}".encode()
    assert save.with_suffix(".bak").read_bytes() == initial.read_bytes()
    data.update(format=state["format"], generator=state["generator"], frame_sha256=digest(case / "frame.ppm"))
    return log, save, state


def expected_ticks(progress):
    increment = ctypes.c_float(progress).value
    total, ticks = 0.0, 1
    while total < 1.0:
        total = ctypes.c_float(total + increment).value
        ticks += 1
    return ticks


def verify_glow(binary, output, initial, report, java):
    reference = {
        "lit_on_attack", "unlit_after_random_tick", "sneak_step", "normal_step",
        "empty_hand_use", "use_allows_placement",
    }
    assert all(any(line.startswith(f"M1_CASE redstone_ore_{name} passed ")
                   for line in java["cases"]) for name in reference)
    log, checkpoint, state = run(
        binary, output, "glow-checkpoint", initial, report, "ore-glow-checkpoint",
    )
    for expectation in ("empty_use=LitRedstoneOre", "place=LitRedstoneOre adjacent=Cobble",
                        "sneak_step=RedstoneOre", "step=LitRedstoneOre"):
        assert f"M3_ORE_GLOW {expectation}\n" in log
    sparks = int(re.search(r"M3_ORE_GLOW attack=LitRedstoneOre sparks=(\d+)", log)[1])
    assert sparks == 6
    assert state["format"] == 50
    assert [[79, 46, 79], "LitRedstoneOre"] in state["edits"]
    assert state["hotbar"]["blocks"][3] == "Air"
    report["cases"]["glow-checkpoint"]["exposed_face_sparks"] = sparks
    _, _, dark = run(binary, output, "glow-dark", initial, report, "ore-glow-dark")
    assert [[79, 46, 79], "RedstoneOre"] in dark["edits"]

    def decay(name, save, phase):
        log, _, state = run(binary, output, name, save, report, phase)
        start = int(re.search(r"M3_ORE_GLOW before_decay=LitRedstoneOre clock=(\d+)", log)[1])
        far_clock, far_ticks, alive, feet = re.search(
            r"M3_ORE_GLOW far=LitRedstoneOre clock=(\d+) ticks=(\d+) alive=(\w+) feet=(\[[^\n]+\])", log,
        ).groups()
        far_clock, far_ticks = int(far_clock), int(far_ticks)
        far_feet = json.loads(feet)
        report["cases"][name].update(initial_clock=start, far_clock=far_clock, far_ticks=far_ticks,
                                     far_alive=alive == "true", far_feet=far_feet)
        assert alive == "true" and far_feet == [240.5, 45., 240.5]
        assert far_ticks == 4096 and far_clock == start + far_ticks
        clock, ticks = map(int, re.search(r"M3_ORE_GLOW decay=RedstoneOre clock=(\d+) elapsed=(\d+)", log).groups())
        assert ticks > 0 and [[79, 46, 79], "RedstoneOre"] in state["edits"]
        assert clock == far_clock + ticks
        report["cases"][name].update(extinction_clock=clock, elapsed_near_ticks=ticks)
        return clock, ticks

    assert decay("glow-continuous", initial, "ore-glow-continuous") == decay(
        "glow-reopened", checkpoint, "ore-glow-resume",
    )

    from PIL import Image
    lit_image = Image.open(output / "glow-checkpoint/frame.ppm").convert("RGB")
    dark_image = Image.open(output / "glow-dark/frame.ppm").convert("RGB")
    assert lit_image.size == dark_image.size
    width, height = lit_image.size
    def red_sparks(image):
        return sum(r >= 170 and g <= 66 and b <= 58
                   for r, g, b in image.crop((width // 2 - 120, height // 2 - 100,
                                              width // 2 + 120, height // 2 + 130)).get_flattened_data())
    lit_pixels, dark_pixels = red_sparks(lit_image), red_sparks(dark_image)
    assert lit_pixels > dark_pixels
    lit_image.save(output / "redstone-ore-lit.png")
    dark_image.save(output / "redstone-ore-unlit.png")
    report["visual"] = {"red_pixels": {"lit": lit_pixels, "unlit": dark_pixels},
                        "sha256": {name: digest(output / name)
                                   for name in ("redstone-ore-lit.png", "redstone-ore-unlit.png")}}


def verify_block_light(binary, output, initial, report, java):
    expected = {}
    for stage in ("air", "stone", "glass", "unlit"):
        values = []
        for kind in ("", "dynamic_"):
            prefix = f"M1_CASE ore_block_light_{kind}{stage} passed "
            line, = [line for line in java["cases"] if line.startswith(prefix)]
            values.append(json.loads(line.removeprefix(prefix)))
        assert values[0] == values[1], (stage, values)
        expected[stage] = values[1]
    report["java"]["dynamic_block_light_levels"] = expected

    frames = {}
    for phase in ("lit", "dark"):
        name = f"light-{phase}"
        log, save, state = run(binary, output, name, initial, report, f"ore-light-{phase}")
        rows = {stage: list(map(int, (source, adjacent, distant)))
                for stage, source, adjacent, distant in re.findall(
                    r"^M3_ORE_LIGHT (\w+) (\d+) (\d+) (\d+)$", log, re.M)}
        assert rows == expected
        assert state["format"] == (50 if phase == "lit" else 49)
        report["cases"][name]["levels"] = rows
        if phase == "lit":
            log, _, _ = run(binary, output, "light-reopened", save, report, "ore-light-reopen")
            line = " ".join(map(str, expected["air"]))
            assert f"M3_ORE_LIGHT reopen {line}\n" in log
        frames[phase] = output / name / "frame.ppm"

    from PIL import Image
    lit = Image.open(frames["lit"]).convert("RGB")
    dark = Image.open(frames["dark"]).convert("RGB")
    assert lit.size == dark.size
    width, height = lit.size
    box = (width // 2, height // 2 - 150, width // 2 + 230, height // 2 + 90)
    brighter_gray_pixels = sum(
        r1 == g1 == b1 and r0 == g0 == b0 and r1 >= r0 + 2
        for (r1, g1, b1), (r0, g0, b0) in zip(
            lit.crop(box).get_flattened_data(), dark.crop(box).get_flattened_data(),
        )
    )
    assert brighter_gray_pixels > 100, brighter_gray_pixels
    report["block_light_visual"] = {"brighter_gray_pixels": brighter_gray_pixels}
    for phase, image in (("lit", lit), ("dark", dark)):
        path = output / f"block-light-{phase}.png"
        image.save(path)
        report["block_light_visual"][path.name] = digest(path)


def verify_smelting(binary, output, initial, report, java):
    expected = []
    samples = [(f"smelt_{tick}", f"tick={tick}") for tick in (199, 200, 1999, 2000)]
    samples += [("smelt_collect", "take=1"), ("smelt_no_duplicate", "take=2")]
    for name, event in samples:
        prefix = f"M1_CASE redstone_ore_{name} passed "
        line, = [line for line in java["cases"] if line.startswith(prefix)]
        expected.append(f"M3_ORE_SMELT {event} {line.removeprefix(prefix)}")

    def experiment(name, source, match):
        log, save, state = run(binary, output, f"smelt-{name}", source, report, f"ore-smelt-{name}")
        observed = [line for line in log.splitlines() if line.startswith("M3_ORE_SMELT ")]
        assert observed == match, (observed, match)
        report["cases"][f"smelt-{name}"]["measurements"] = observed
        return save, state

    continuous, state = experiment("continuous", initial, expected)
    checkpoint, before = experiment("checkpoint", initial, expected[:3])
    assert before["format"] == 51
    assert before["furnaces"][0]["smelted_redstone"] == 9
    assert before["furnaces"][0]["cook_progress"] == 199
    reopened, after = experiment("resume", checkpoint, expected[3:])
    assert "smelted_redstone" not in after["furnaces"][0]
    assert after["experience_orbs"][0]["points"] == 7
    assert after == state and reopened.read_bytes() == continuous.read_bytes()
    report["smelting_reopen_byte_match"] = True


def verify_blast(binary, output, initial, report, java, java_output):
    reference = (java_output / "process.log").read_text()
    expected = re.findall(r"\bM3_BLAST (\d+ \d+ [^\n]+)$", reference, re.M)
    assert len(expected) == 119
    assert "M1_CASE craft_blast_furnace_recipe passed blast_furnace:1" in java["cases"]
    samples = []
    for name in ("blast_furnace_collect", "blast_furnace_no_duplicate"):
        prefix = f"M1_CASE {name} passed "
        line, = [line for line in java["cases"] if line.startswith(prefix)]
        samples.append(line.removeprefix(prefix))
    save = initial
    final = None
    for phase in ("full", "checkpoint", "resume"):
        name = f"blast-{phase}"
        log, saved, state = run(binary, output, name, save, report, name)
        assert state["format"] == 52
        if phase != "resume":
            assert "M3_BLAST_CRAFT Some(ItemStack { item: BlastFurnace, count: 1, damage: 0 })" in log
        expect = [row for row in expected if phase == "full" or (
            int(row.split()[0]) <= 799 if phase == "checkpoint" else int(row.split()[0]) >= 799
        )]
        rows = re.findall(r"^M3_BLAST (\d+ \d+ [^\n]+)$", log, re.M)
        assert len(rows) == len(expect), (phase, len(rows), len(expect))
        for actual, vanilla in zip(rows, expect, strict=True):
            assert actual == vanilla, (phase, actual, vanilla)
        report["cases"][name]["samples"] = rows
        if phase == "checkpoint":
            furnace, = [f for f in state["furnaces"] if f["point"] == [79, 46, 75]]
            assert furnace["cook_progress"] == 99 and furnace["burn_remaining"] == 2
            assert furnace["slots"][2]["count"] == 7
            save = saved
        else:
            collected = re.findall(r"^M3_BLAST_COLLECT \d+ ([^\n]+)$", log, re.M)
            assert collected == samples
            report["cases"][name]["collection"] = collected
            if phase == "full":
                final = saved.read_bytes()
            else:
                assert saved.read_bytes() == final
    report["blast_reopen_byte_match"] = True
    report["java"]["blast_sample_log_sha256"] = digest(java_output / "process.log")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_client", type=Path)
    parser.add_argument("--glow", action="store_true")
    parser.add_argument("--smelt", action="store_true")
    parser.add_argument("--light", action="store_true")
    parser.add_argument("--blast", action="store_true")
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output path under dist")
    output.mkdir()
    app = args.app.resolve()
    binary = app / "Contents/MacOS/rustcraft"
    report = {"status": "failed", "command": sys.argv, "cases": {}, "binary_sha256": digest(binary),
              "script_sha256": digest(Path(__file__)), "protected_before": protected_profile()}
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.java_result.read_text())
        assert java["status"] == "passed" and java["client_sha256"] == digest(args.java_client)
        assert java["log_sha256"] == digest(args.java_result.with_name("process.log"))
        assert java["real_world_directory_matches"] and java["source_fixture_matches"]
        with ZipFile(args.java_client) as archive:
            entries = set(archive.namelist())
            reference = ORE_ENTRIES + (BLAST_ENTRIES if args.blast else ())
            assert not args.blast or set(BLAST_ENTRIES) <= entries
            report["java"] = {"source": str(args.java_client), "version": "26.3",
                              "client_sha256": java["client_sha256"], "case_receipt_sha256": digest(args.java_result),
                              "entries": {path: hashlib.sha256(archive.read(path)).hexdigest()
                                          for path in reference if path in entries},
                              "missing_entries": [path for path in reference if path not in entries]}
        old, new = output / "generator4.json", output / "generator5.json"
        fixture(old, generator=4)
        fixture(new, generator=5)
        log, _, saved = run(binary, output, "mining", new, report, "redstone-ore")
        rows = [list(map(int, match)) for match in re.findall(r"^M3_REDSTONE_ORE_MINE (\d+) (\d+) (\d+) (\d+) (\d+)$", log, re.M)]
        assert len(rows) == 3
        for tier, (slot, ticks, drops, xp, damage) in enumerate(rows, 1):
            line, = [line for line in java["cases"]
                     if line.startswith(f"M1_CASE pickaxe_{tier}_redstone_ore passed ")]
            progress = float(re.search(r"progress=([\d.]+)", line)[1])
            assert (slot, ticks, damage) == (tier - 1, expected_ticks(progress), 1)
            assert (4 <= drops <= 5 and 1 <= xp <= 5) if tier == 3 else (drops, xp) == (0, 0)
        report["cases"]["mining"]["samples"] = rows
        assert saved["hotbar"]["hotbar_damage"][:3] == [1, 1, 1]
        assert saved["generator"] == 5 and saved["format"] == 49

        unchanged, _, old_state = run(binary, output, "old-terrain", old, report, "ore-terrain")
        assert "M3_REDSTONE_ORE_TERRAIN generator=4 ore=0\n" in unchanged
        assert old_state["generator"] == 4 and old_state["format"] == 47
        first, first_save, _ = run(binary, output, "new-terrain", new, report, "ore-terrain")
        second, _, reopened = run(binary, output, "reopened-terrain", first_save, report, "ore-terrain")
        counts = [int(re.search(r"M3_REDSTONE_ORE_TERRAIN generator=5 ore=(\d+)", log)[1])
                  for log in (first, second)]
        assert counts[0] == counts[1] > 0 and reopened["generator"] == 5 and reopened["format"] == 49
        report["ore_counts"] = counts
        if args.glow:
            glow = output / "glow-generator5.json"
            fixture(glow, generator=5, far_platform=True)
            verify_glow(binary, output, glow, report, java)
        if args.smelt:
            verify_smelting(binary, output, new, report, java)
        if args.light:
            verify_block_light(binary, output, new, report, java)
        if args.blast:
            verify_blast(binary, output, new, report, java, args.java_result.parent)
        assert report["protected_before"] == protected_profile()
        report["status"] = "passed"
    except Exception as error:
        report["error"] = repr(error)
        raise
    finally:
        report["protected_after"] = protected_profile()
        (output / "result.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
