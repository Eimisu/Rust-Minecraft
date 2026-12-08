"""Compare a signed RustCraft window with the local Java 26.3 lamp circuit."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import zlib


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save_data(path):
    header, body = path.read_bytes().split(b"\n", 1)
    data = json.loads(body)
    assert header == f"RUSTCRAFT {data['format']} {zlib.crc32(body):08x}".encode(), path
    return data


def write_fixture(path):
    edits = [
        ([80, 49, 74], "RedstoneLamp"),
        ([81, 49, 74], "RedstoneLamp"),
        ([79, 49, 79], "RedstoneBlock"),
        ([80, 49, 79], "Stone"),
        ([81, 49, 79], "RedstoneLamp"),
        ([79, 49, 84], "RedstoneBlock"),
        ([80, 49, 84], "Glass"),
        ([81, 49, 84], "RedstoneLamp"),
    ]
    data = {
        "format": 7,
        "generator": 1,
        "seed": 42,
        "pose": {"feet": [77.5, 48, 74.5], "yaw": 0, "pitch": 0, "flying": True},
        "edits": sorted(edits),
        "hotbar": {"blocks": ["RedstoneBlock", *["Air"] * 8], "selected": 0},
    }
    body = json.dumps(data, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 7 {zlib.crc32(body):08x}\n".encode() + body)


def write_wire_fixture(path, *, piston=False):
    data = {
        "format": 5, "generator": 1, "seed": 42, "edits": [],
        "pose": {"feet": [81.5, 49, 75.5], "yaw": 1.5707963, "pitch": -0.4, "flying": True},
        "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
    }
    if piston:
        data["pose"] = {"feet": [84.5, 50, 74.9], "yaw": -2.65, "pitch": -0.49, "flying": True}
    body = json.dumps(data, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(body):08x}\n".encode() + body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("java_receipt", type=Path)
    parser.add_argument("source_manifest", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--wire", action="store_true", help="verify the redstone dust circuits")
    mode.add_argument("--lever", action="store_true", help="verify lever and wire shape interactions")
    mode.add_argument("--repeater", action="store_true", help="verify repeater timing and saved ticks")
    mode.add_argument("--torch", action="store_true", help="verify torch timing, burnout and saved cooldown")
    mode.add_argument("--comparator", action="store_true", help="verify analog signals and saved comparator work")
    mode.add_argument("--button", action="store_true", help="verify button pulses and saved release timers")
    mode.add_argument("--ejector", action="store_true", help="verify redstone-triggered dropper and dispenser actions")
    mode.add_argument("--arrow", action="store_true", help="verify dispenser projectiles and independent restarts")
    mode.add_argument("--arrow-plate", action="store_true", help="verify arrows activating pressure plates before and after restart")
    mode.add_argument("--snowball", action="store_true", help="verify dispenser snowballs and a mid-flight restart")
    mode.add_argument("--bucket", action="store_true", help="verify dispenser buckets against a Java timeline")
    mode.add_argument("--waterlogged", action="store_true", help="verify single and double chest waterlogging")
    mode.add_argument("--chest-flow", action="store_true", help="verify water flow around chests")
    mode.add_argument("--adhesion", action="store_true", help="verify slime and honey piston branches")
    mode.add_argument("--piston", action="store_true", help="verify piston movement and independent restarts")
    mode.add_argument("--observer", action="store_true", help="verify directed observer pulses and saved timers")
    mode.add_argument("--plate", action="store_true", help="verify pressure plate outputs and saved release timers")
    mode.add_argument("--hopper", action="store_true", help="verify hopper transport and saved cooldown")
    mode.add_argument("--chest", action="store_true", help="verify chest fullness signals and saved contents")
    parser.add_argument("--legacy-chest-flow-save", type=Path, help="also replay a v26 chest-flow checkpoint")
    args = parser.parse_args()
    if args.legacy_chest_flow_save and not args.chest_flow:
        parser.error("--legacy-chest-flow-save requires --chest-flow")
    root = Path(__file__).resolve().parents[2]
    output = args.output.resolve()
    if not output.is_relative_to(root / "dist"):
        parser.error("Use a fresh directory below dist")
    output.mkdir()
    binary = args.app.resolve() / "Contents/MacOS/rustcraft"
    live_profile = Path.home() / "Library/Application Support/RustCraft"
    protected = [live_profile / "world.json", live_profile / "world.bak"]
    protected_before = {path.name: digest(path) if path.exists() else None for path in protected}
    receipt = {"status": "failed", "cases": {}, "protected_before": protected_before}
    receipt["binary_sha256"] = digest(binary)
    receipt["command"] = [
        "python3", str(Path(__file__).resolve()), str(args.app), str(output),
        str(args.java_receipt), str(args.source_manifest),
    ]
    try:
        receipt["source_manifest_sha256"] = digest(args.source_manifest)
        receipt["driver_sha256"] = digest(Path(__file__))
        java = json.loads(args.java_receipt.read_text())
        assert java["status"] == "passed", "Java reference failed"
        processes = [java["first_process"]]
        if not (args.torch or args.comparator or args.chest or args.hopper or args.button or args.plate or args.observer or args.piston or args.adhesion or args.ejector or args.bucket or args.waterlogged or args.chest_flow or args.arrow or args.arrow_plate or args.snowball):
            assert java["restart_process"]["status"] == "passed", "Java restart failed"
            processes.append(java["restart_process"])
        for process in processes:
            assert digest(args.java_receipt.with_name(process["log"])) == process["log_sha256"]
        receipt["java_receipt_sha256"] = digest(args.java_receipt)
        fixture = output / "fixture.json"
        category = next((name for name in ("snowball", "arrow_plate", "arrow", "chest_flow", "waterlogged", "bucket", "ejector", "adhesion", "piston", "observer", "plate", "button", "hopper", "chest", "comparator", "torch", "repeater", "lever", "wire") if getattr(args, name)),
                        "redstone")
        if category == "redstone":
            write_fixture(fixture)
        else:
            write_wire_fixture(fixture, piston=args.piston or args.adhesion)

        def run(scene, seed, expected, *, replay=None):
            directory = output / scene
            directory.mkdir()
            world = directory / "world.json"
            shutil.copyfile(seed, world)
            environment = {key: value for key, value in os.environ.items()
                           if not key.startswith("RUSTCRAFT_")}
            overrides = {
                "RUSTCRAFT_SAVE": str(world), "RUSTCRAFT_M0_OUTPUT": str(directory),
                "RUSTCRAFT_M0_SCENE": f"{category}-{replay or scene}",
                "RUSTCRAFT_M0_LOG": "1",
                "RUSTCRAFT_M0_WARMUP": "2", "RUSTCRAFT_M0_SECONDS": "2",
                "RUSTCRAFT_M0_CAPTURE": "1",
            }
            if args.torch:
                overrides["RUSTCRAFT_M0_SECONDS"] = {"circuit": "11", "checkpoint": "3", "resume": "9"}[scene]
            if args.arrow_plate or args.snowball:
                overrides["RUSTCRAFT_M0_SECONDS"] = "3"
            case = {"input_sha256": digest(seed), "environment": overrides}
            receipt["cases"][scene] = case
            log = directory / "process.log"
            with log.open("wb") as stream:
                process = subprocess.Popen([binary], env=environment | overrides,
                                           stdout=stream, stderr=subprocess.STDOUT, cwd=root)
                case["pid"] = process.pid
                try:
                    case["returncode"] = process.wait(timeout=40 if args.torch else 25)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    raise
            contents = log.read_text()
            case["log_sha256"] = digest(log)
            if args.chest_flow or args.waterlogged or args.bucket or args.ejector or args.arrow or args.arrow_plate or args.snowball:
                tag = "M3_CHESTFLOW" if args.chest_flow else f"M3_{category.upper()}"
                samples = {tick: values.split() for tick, values in
                           re.findall(rf"(?m)^{tag} (\d+) (.+)$", contents)}
            elif args.adhesion:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_ADHESION (\d+) (.+)$", contents)}
            elif args.piston:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_PISTON (\d+) (.+)$", contents)}
            elif args.observer:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_OBSERVER (\d+) (.+)$", contents)}
            elif args.plate:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_PLATE (\d+) (.+)$", contents)}
            elif args.button:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_BUTTON (\d+) (.+)$", contents)}
            elif args.hopper:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_HOPPER (\d+) (.+)$", contents)}
            elif args.chest:
                samples = {tick: list(map(int, values.split())) for tick, values in
                           re.findall(r"(?m)^M3_CHEST (\d+) (.+)$", contents)}
            elif args.comparator:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_COMPARATOR (\d+) (.+)$", contents)}
            elif args.torch:
                samples = {tick: values.split() for tick, values in
                           re.findall(r"(?m)^M3_TORCH (\d+) (.+)$", contents)}
            elif args.repeater:
                phase = "run" if scene == "circuit" else "resume"
                samples = {tick: values.split() for tick, values in
                           re.findall(rf"(?m)^M3_REPEATER {phase} (\d+) (.+)$", contents)}
            elif args.wire or args.lever:
                samples = {name: values.split() for name, values in
                           re.findall(r"(?m)^M3_(?:LEVER|WIRE) (\w+) (.+)$", contents)}
            else:
                samples = [(int(tick), int(mask)) for tick, mask in
                           re.findall(r"(?m)^redstone_sample tick=(\d+) mask=(\d+)$", contents)]
            case.update(samples=samples, expected=expected)
            assert case["returncode"] == 0 and samples == expected, (scene, samples)
            assert "world_loaded existing=true recovered=false" in contents, scene
            assert "quit reason=benchmark saved=true" in contents, scene
            assert "benchmark_capture_failed" not in contents, scene
            case["frame_sha256"] = digest(directory / "frame.ppm")
            if args.adhesion and scene == "circuit":
                case["motion_frames"] = {"piston-moving.ppm": digest(directory / "piston-moving.ppm")}
            if args.piston and scene == "circuit":
                case["motion_frames"] = {name: digest(directory / name) for name in (
                    "piston-resting.ppm", "piston-moving.ppm", "piston-extended.ppm", "piston-retracting.ppm"
                )}
            case["output_sha256"] = digest(world)
            case["edits"] = re.findall(r"(?m)^redstone_edit (.+)$", contents)
            if args.repeater and scene == "circuit":
                assert "repeater_edit [79, 49, 72] RepeaterWest1\n" in contents
                assert "repeater_cycle [1, 2, 3, 4, 1]" in contents
            if args.torch and scene == "circuit":
                assert "torch_edit [79, 49, 73] RedstoneTorch\n" in contents
                assert "torch_edit [79, 49, 79] RedstoneWallTorchEast\n" in contents
            if args.comparator and scene == "circuit":
                assert "comparator_edit [79, 49, 73] ComparatorWest\n" in contents
            if args.wire and scene == "circuit":
                assert "wire_interaction point=[81, 49, 78] block=Air" in contents
                assert "wire_interaction point=[81, 49, 78] block=RedstoneDust\n" in contents
            case["status"] = "passed"
            return world

        if args.snowball:
            receipt["command"].append("--snowball")
            reference = java["snowball_samples"]
            assert sorted(map(int, reference)) == list(range(27))
            assert reference["5"] == ["1,0,0,0,false,0", "1,0,0,15,true,0", "1,0,0,1,true,0",
                                       "1,0,0,1,true,0", "1,1,0,0,false,0", "1,0,0,0,false,1"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 5})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 28 and len(snapshot["snowballs"]) == 1
            assert len(snapshot["plate_ticks"]) == 3 and len(snapshot["ejector_ticks"]) == 3
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 5})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.arrow_plate:
            receipt["command"].append("--arrow-plate")
            reference = java["arrow_plate_samples"]
            assert sorted(map(int, reference)) == list(range(27))
            off = "0,false"
            assert all(row[lane] == off for row in reference.values() for lane in (0, 1, 2, 3, 6, 9))
            assert [reference["8"][lane] for lane in (4, 5, 7, 8, 10, 11)] == [
                "15,true", "15,true", "1,true", "1,true", "1,true", "1,true",
            ]
            assert reference["26"] == [off] * 12
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 8})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 27
            lodged_z = {arrow["lodged"][2] for arrow in snapshot["arrows"]
                        if arrow["lodged"] and arrow["lodged"][0] == 79}
            assert lodged_z == {83, 95, 107, 119}
            assert len(snapshot["plate_ticks"]) == 6
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 8})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.arrow:
            receipt["command"].append("--arrow")
            reference = java["arrow_samples"]
            assert sorted(map(int, reference)) == list(range(15))
            assert reference["5"] == ["1,1,0,false,0", "1,1,1,true,0", "1,1,1,false,0", "1,0,0,false,1"]
            assert reference["9"][1] == "0,2,2,true,0"
            circuit = run("circuit", fixture, reference)
            for phase, cutoff in (("pending", 3), ("in-flight", 5)):
                checkpoint = run(phase, fixture, {tick: row for tick, row in reference.items() if int(tick) <= cutoff})
                snapshot = save_data(checkpoint)
                assert snapshot["format"] == 27
                expected_delays = [2] * 4 if cutoff == 3 else [4]
                assert [tick["remaining"] for tick in snapshot["ejector_ticks"]] == expected_delays
                arrows = snapshot.get("arrows", [])
                assert len(arrows) == (0 if cutoff == 3 else 3)
                if arrows:
                    assert sum(arrow["lodged"] is None for arrow in arrows) == 1
                    assert sorted(arrow["lodged"] for arrow in arrows if arrow["lodged"]) == [
                        [79, 47, 91], [79, 47, 97],
                    ]
                    assert all(abs(arrow["position"][1] - 48.05) < 0.002 for arrow in arrows if arrow["lodged"])
                resumed = run(f"resume-{phase}", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= cutoff})
                assert resumed.read_bytes() == circuit.read_bytes()
                assert receipt["cases"][phase]["pid"] != receipt["cases"][f"resume-{phase}"]["pid"]
        elif args.chest_flow:
            receipt["command"].append("--chest-flow")
            reference = java["chest_flow_samples"]
            assert sorted(map(int, reference)) == list(range(27))
            dry = "false,-1,-1,64"
            assert reference["5"] == ["true,-1,-1,64", "true,-1,-1,64", dry, dry]
            assert reference["10"] == ["true,1,-1,64", "true,-1,8,64", dry, dry]
            assert reference["15"] == ["true,1,-1,64", "true,1,8,64", dry, dry]
            assert reference["23"] == [dry] * 4
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture,
                             {tick: row for tick, row in reference.items() if int(tick) <= 12})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 26
            water = snapshot["water_work"]
            assert water["tick"] == 0
            assert water["pending"] == [[[80, 48, 87], 3], [[80, 49, 77], 3],
                                        [[80, 49, 87], 3], [[81, 49, 77], 3]]
            receipt["cases"]["checkpoint"]["water_work"] = water
            expected = {tick: row for tick, row in reference.items() if int(tick) >= 12}
            resumed = run("resume", checkpoint, expected)
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
            if args.legacy_chest_flow_save:
                legacy = args.legacy_chest_flow_save.resolve()
                receipt["command"].extend(["--legacy-chest-flow-save", str(legacy)])
                legacy_snapshot = save_data(legacy)
                legacy_water = legacy_snapshot["water_work"]
                assert legacy_snapshot["format"] == 26 and legacy_water["tick"] > 0
                assert [[point, due - legacy_water["tick"]] for point, due in legacy_water["pending"]] == water["pending"]
                legacy_resumed = run("legacy-resume", legacy, expected, replay="resume")
                receipt["cases"]["legacy-resume"]["input_water_work"] = legacy_water
                assert legacy_resumed.read_bytes() == circuit.read_bytes()
                assert legacy_resumed.with_name("world.bak").read_bytes() == legacy.read_bytes()
        elif args.waterlogged:
            receipt["command"].append("--waterlogged")
            reference = java["waterlogged_samples"]
            assert sorted(map(int, reference)) == list(range(15))
            assert reference["5"] == ["true,north,single,64,false,0,bucket,1,1",
                                      "true,north,left,64,false,1728,bucket,8,8"]
            assert reference["13"] == ["false,north,single,64,false,0,water_bucket,1,1",
                                       "false,north,left,64,false,1728,water_bucket,8,8"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 11})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 26
            edits = {tuple(point): block for point, block in snapshot["edits"]}
            assert edits[80, 49, 79] == "WaterloggedChest"
            assert edits[80, 49, 87] == "WaterloggedChestNorthLeft"
            assert edits[81, 49, 87] == "ChestNorthRight"
            assert snapshot["ejector_ticks"] == [
                {"point": [79, 49, z], "remaining": 2} for z in (79, 87)
            ]
            assert snapshot["comparator_outputs"] == [
                {"point": [80, 49, 77], "level": 1},
                {"point": [80, 49, 85], "level": 8},
            ]
            assert [sum(stack["count"] for stack in chest["slots"] if stack)
                    for chest in snapshot["chests"]] == [64, 64, 1728]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 11})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
            assert not save_data(resumed).get("ejector_ticks")
        elif args.bucket:
            receipt["command"].append("--bucket")
            reference = java["bucket_samples"]
            assert sorted(map(int, reference)) == list(range(15))
            assert all(len(row) == 9 for row in reference.values())
            assert reference["4"][6:] == [
                "water:0,9,18:0,0:0", "water:1,1,1:0,0:0", "water:1,1,0:1,0:0",
            ]
            assert reference["5"][6:] == [
                "air:-1,9,17:0,1:0", "water:1,0,0:0,0:1", "water:0,1,1:0,0:0",
            ]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 3})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 26
            assert snapshot["ejector_ticks"] == [
                {"point": [79, 49, z], "remaining": 2} for z in range(76, 125, 6)
            ]
            assert [entry["slots"][4] for entry in snapshot["ejectors"]] == [
                {"item": item, "count": quantity} for item, quantity in
                [("Water", 1), ("Water", 1), ("Water", 1), ("EmptyBucket", 2), ("EmptyBucket", 1),
                 ("Water", 1), ("EmptyBucket", 2), ("EmptyBucket", 1), ("Water", 1)]
            ]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 3})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert not save_data(resumed).get("ejector_ticks")
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
            converted = run("converted", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 5})
            converted_snapshot = save_data(converted)
            assert converted_snapshot["format"] == 26
            assert not converted_snapshot.get("ejector_ticks")
            full_dispenser = next(entry for entry in converted_snapshot["ejectors"] if entry["point"] == [79, 49, 112])
            assert sorted(stack["count"] for stack in full_dispenser["slots"] if stack["item"] == "EmptyBucket") == [1] + [2] * 8
            after_conversion = run("resume-converted", converted, {tick: row for tick, row in reference.items() if int(tick) >= 5})
            assert after_conversion.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["converted"]["pid"] != receipt["cases"]["resume-converted"]["pid"]
        elif args.ejector:
            receipt["command"].append("--ejector")
            reference = java["ejector_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 3})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 23
            assert snapshot["ejector_ticks"] == [
                {"point": [79, 49, 79], "remaining": 2},
                {"point": [79, 49, 83], "remaining": 2},
                {"point": [79, 49, 87], "remaining": 2},
                {"point": [79, 49, 91], "remaining": 2},
            ]
            assert [entry["point"] for entry in snapshot["ejectors"]] == [
                [79, 49, z] for z in (79, 83, 87, 91)
            ]
            for entry in snapshot["ejectors"]:
                assert entry["slots"][4] == {"item": "Stone", "count": 3}
                assert sum(slot is not None for slot in entry["slots"]) == 1
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 3})
            assert resumed.read_bytes() == circuit.read_bytes()
            completed = save_data(resumed)
            full_chest = next(entry for entry in completed["chests"] if entry["point"] == [80, 49, 87])
            assert full_chest["slots"] == [{"item": "Stone", "count": 64}] * 27
            assert not completed.get("ejector_ticks")
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.piston or args.adhesion:
            mode_name = "adhesion" if args.adhesion else "piston"
            receipt["command"].append(f"--{mode_name}")
            reference = java[f"{mode_name}_samples"]
            circuit = run("circuit", fixture, reference)
            for phase, resume, cutoff, extending, count in (
                ("extending", "resume-extension", 2, True, 4),
                ("retracting", "resume-retraction", 7 if args.adhesion else 9, False, 4 if args.adhesion else 3),
            ):
                checkpoint = run(phase, fixture, {tick: row for tick, row in reference.items() if int(tick) <= cutoff})
                snapshot = save_data(checkpoint)
                assert snapshot["format"] == (22 if args.adhesion else 21)
                motions = snapshot["piston_motions"]
                assert len(motions) == count and all(
                    motion["extending"] == extending and motion["remaining"] == 2 for motion in motions
                ), motions
                if args.adhesion:
                    assert any(
                        payload in ("SlimeBlock", "HoneyBlock")
                        for motion in motions for _, payload in motion["cells"]
                    )
                    assert any(
                        cell[2] != motion["base"][2]
                        for motion in motions for cell, _ in motion["cells"]
                    )
                resumed = run(resume, checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= cutoff})
                assert resumed.read_bytes() == circuit.read_bytes()
                assert receipt["cases"][phase]["pid"] != receipt["cases"][resume]["pid"]
        elif args.observer:
            receipt["command"].append("--observer")
            reference = java["observer_samples"]
            circuit = run("circuit", fixture, reference)
            for phase, cutoff, remaining in (("pending", 4, 1), ("active", 5, 2)):
                checkpoint = run(phase, fixture, {tick: row for tick, row in reference.items() if int(tick) <= cutoff})
                snapshot = save_data(checkpoint)
                assert snapshot["format"] == 20
                assert snapshot["observer_ticks"] == [
                    {"point": [79, 49, 85], "remaining": remaining},
                    {"point": [80, 49, 79], "remaining": remaining},
                ]
                resumed = run(f"resume-{phase}", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= cutoff})
                assert resumed.read_bytes() == circuit.read_bytes()
                assert receipt["cases"][phase]["pid"] != receipt["cases"][f"resume-{phase}"]["pid"]
        elif args.plate:
            receipt["command"].append("--plate")
            reference = java["plate_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 8})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 19
            assert snapshot["plate_ticks"] == [
                {"point": [79, 49, 79], "remaining": 13},
                {"point": [79, 49, 87], "remaining": 3},
                {"point": [79, 49, 91], "remaining": 3},
            ]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 8})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.button:
            receipt["command"].append("--button")
            reference = java["button_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 12})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 18
            assert snapshot["button_ticks"] == [
                {"point": [79, 49, 79], "remaining": 8},
                {"point": [79, 49, 83], "remaining": 18},
                {"point": [79, 49, 87], "remaining": 8},
            ]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 12})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.hopper:
            receipt["command"].append("--hopper")
            reference = {row[0]: list(row[1:]) for row in java["hopper_samples"]}
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 12})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 17
            assert snapshot["hoppers"] == [
                {"point": [79, 49, 79], "slots": [{"item": "Stone", "count": 1}, None, None, None, None],
                 "cooldown": 5}]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 12})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.chest:
            receipt["command"].append("--chest")
            reference = java["chest_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 13})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 13
            chest_points = [[77, 49, 79], [78, 49, 73]]
            slots = [{"item": "Stone", "count": 64}] * 26 + [{"item": "Stone", "count": 63}]
            assert snapshot["chests"] == [{"point": point, "slots": slots} for point in chest_points]
            assert sorted((work["point"], work["remaining"]) for work in snapshot["repeater_ticks"]) == [
                ([79, 49, 73], 2), ([79, 49, 79], 2)]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 13})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
            final_slots = [None] * 26 + [{"item": "Water", "count": 1}]
            assert save_data(resumed)["chests"] == [{"point": point, "slots": final_slots} for point in chest_points]
        elif args.comparator:
            receipt["command"].append("--comparator")
            reference = java["comparator_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {tick: row for tick, row in reference.items() if int(tick) <= 21})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 12
            assert snapshot["comparator_outputs"] == [{"point": [79, 49, 73], "level": 2}]
            assert snapshot["repeater_ticks"] == [{"point": [79, 49, 73], "remaining": 1, "priority": 3}]
            resumed = run("resume", checkpoint, {tick: row for tick, row in reference.items() if int(tick) >= 21})
            assert resumed.read_bytes() == circuit.read_bytes()
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.torch:
            receipt["command"].append("--torch")
            reference = java["torch_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = run("checkpoint", fixture, {key: value for key, value in reference.items() if int(key) <= 40})
            snapshot = save_data(checkpoint)
            assert snapshot["format"] == 11
            pending = next(item for item in snapshot["torch_work"] if item["point"] == [79, 49, 86])
            assert pending["remaining"] == 151 and len(pending["off_ages"]) == 8, pending
            reopened = run("resume", checkpoint, {key: value for key, value in reference.items() if int(key) >= 40})
            assert save_data(reopened) == save_data(circuit)
            assert receipt["cases"]["checkpoint"]["pid"] != receipt["cases"]["resume"]["pid"]
        elif args.repeater:
            receipt["command"].append("--repeater")
            reference = java["repeater_samples"]
            circuit = run("circuit", fixture, reference)
            checkpoint = save_data(circuit)
            assert checkpoint["format"] == 10
            assert checkpoint["repeater_ticks"] == [{"point": [79, 49, 81], "remaining": 8, "priority": 2}]
            startup = java["repeater_startup_ticks"]
            resumed = {}
            for tick in range(9):
                state = reference["25"].copy()
                if tick == 8:
                    state[3] = "4:true:false:true"
                if tick >= startup:
                    assert state == java["repeater_resume"][str(tick - startup)], (startup, tick)
                resumed[str(tick)] = state
            receipt["java_startup_ticks"] = startup
            reopened = run("reopen", circuit, resumed)
            assert not save_data(reopened).get("repeater_ticks")
            assert receipt["cases"]["circuit"]["pid"] != receipt["cases"]["reopen"]["pid"]
        elif args.lever:
            receipt["command"].append("--lever")
            reference = java["lever_samples"]
            circuit = run("circuit", fixture, reference)
            reopened = run("reopen", circuit, {
                "reopened": reference["checkpoint"], "dot_reopened": reference["dot_elapsed"],
            })
            assert save_data(circuit)["format"] == 9
            assert digest(circuit) == digest(reopened)
            assert receipt["cases"]["circuit"]["pid"] != receipt["cases"]["reopen"]["pid"]
        elif args.wire:
            receipt["command"].append("--wire")
            reference = java["wire_samples"]
            circuit = run("circuit", fixture, reference)
            reopened = run("reopen", circuit, {"reopened": reference["dual"]})
            assert save_data(circuit)["format"] == 8
            assert digest(circuit) == digest(reopened)
            assert receipt["cases"]["circuit"]["pid"] != receipt["cases"]["reopen"]["pid"]
        else:
            reference = {(phase, tick): mask for phase, tick, mask in java["redstone_samples"]}
            placed = run("place", fixture, [(1, reference["decay", 0])])
            assert receipt["cases"]["place"]["edits"] == [
                "[79, 49, 74] RedstoneBlock", "[80, 49, 74] LitRedstoneLamp",
            ]
            powered = run("powered", placed, [(1, reference["decay", 0])])
            assert digest(powered) == digest(placed)
            decayed = run("decay", powered, [(tick, reference["decay", tick]) for tick in range(1, 6)])
            assert receipt["cases"]["decay"]["edits"] == [
                "[79, 49, 74] Air", "[80, 49, 74] RedstoneLamp",
            ]
            assert receipt["cases"]["powered"]["frame_sha256"] != receipt["cases"]["decay"]["frame_sha256"]
            pulse = run("pulse", powered, [(tick, reference["repower", tick]) for tick in range(1, 6)])
            assert digest(pulse) == digest(powered)
            pending = run("pending", powered, [(tick, reference["decay", tick]) for tick in (1, 2)])
            assert save_data(pending)["lamp_ticks"] == [{"point": [80, 49, 74], "remaining": 2}]
            resumed = run("resume", pending, [(tick, reference["decay", tick + 2]) for tick in (1, 2)])
            assert digest(resumed) == digest(decayed)
            assert "lamp_ticks" not in save_data(resumed)
            assert len({case["pid"] for case in receipt["cases"].values()}) == 6
        receipt["status"] = "passed"
    except (AssertionError, KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        receipt["error"] = str(error)
    finally:
        receipt["protected_after"] = {
            path.name: digest(path) if path.exists() else None for path in protected
        }
        if receipt["protected_after"] != protected_before:
            receipt.update(status="failed", error="The real Rust profile hash changed during testing")
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(receipt["status"], receipt.get("error", ""))
    return receipt["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
