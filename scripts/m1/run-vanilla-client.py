"""Launch the locally verified Mojang client in an isolated M1 fixture."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import time

root = Path(__file__).resolve().parents[2]
source = Path(__file__).with_name("VanillaClientCases.java").resolve()
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
mode = parser.add_mutually_exclusive_group()
mode.add_argument("--benchmark-seconds", type=int, choices=range(12, 121), metavar="12..120")
mode.add_argument("--mouse-callbacks", action="store_true",
                  help="replay the reach and occupancy clicks through MouseHandler.onButton")
mode.add_argument("--sdl-mouse-events", action="store_true",
                  help="replay the reach and occupancy clicks through the client's native SDL queue")
mode.add_argument("--window-mouse", action="store_true",
                  help="wait for real window clicks and verify reach and occupancy")
mode.add_argument("--palette", action="store_true",
                  help="include palette placements through the client's game interaction API")
mode.add_argument("--block-edges", action="store_true",
                  help="observe sand losing its support and creative bedrock breaking")
mode.add_argument("--pick-block", action="store_true",
                  help="verify creative middle-click hotbar selection")
mode.add_argument("--shelf-growth", action="store_true",
                  help="observe shelf mushroom random ticks and bone meal in the running client")
mode.add_argument("--shelf-collision", action="store_true",
                  help="compare horizontal player motion at and above a shelf mushroom cap")
mode.add_argument("--creative-swing", action="store_true",
                  help="observe creative-mode swing timing, immediate block removal, and air swings")
mode.add_argument("--break-particles", action="store_true",
                  help="observe the original client's stone break fragments and air misses")
mode.add_argument("--break-audio", action="store_true",
                  help="observe the original client's creative break sounds and air misses")
mode.add_argument("--hand-reference", action="store_true",
                  help="capture the stationary right-hand empty and stone-equipped views")
mode.add_argument("--ground-jump", action="store_true",
                  help="sample the running client's ground jump once per tick")
parser.add_argument("--window-host", type=Path,
                    help="optional macOS app executable loading the locally verified Java runtime")
parser.add_argument("--benchmark-layout", type=Path, help="shared static benchmark layout in TSV format")
args = parser.parse_args()
if args.window_host and not args.window_mouse:
    parser.error("--window-host requires --window-mouse")
if args.benchmark_layout and not args.benchmark_seconds:
    parser.error("--benchmark-layout requires --benchmark-seconds")
out = args.output.resolve()
dist = root / "dist"
if not out.is_relative_to(dist):
    raise ValueError("Use a fresh output directory under the project's dist directory")
out.mkdir(parents=True)
evidence_source = out / "source"
evidence_source.mkdir()
shutil.copyfile(source, evidence_source / source.name)
shutil.copyfile(Path(__file__), evidence_source / Path(__file__).name)
source = evidence_source / source.name
game = out / "game"
fixture_root = dist / "m1-vanilla-boot.dEKOrY/game"
fixture = fixture_root / "saves/RustCraft-M1"
base = Path.home() / "Downloads/.minecraft"
java = Path.home() / ("Library/Application Support/hmcl/java/macos-arm64/mojang-java-runtime-epsilon/"
                      "jre.bundle/Contents/Home/bin/java")
release = base / "versions/26.3"
client = release / "26.3.jar"
metadata = dist / "m1-java-resources.E40Q2T/26.3.json"
version = json.loads(metadata.read_bytes())


def digest(path, kind="sha256"):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, kind).hexdigest()


def manifest(directory):
    if not directory.exists():
        return None
    return {str(path.relative_to(directory)): digest(path)
            for path in sorted(directory.rglob("*")) if path.is_file() and path.name != "session.lock"}


java_host = args.window_host.resolve(strict=True) if args.window_host else java
if args.window_host:
    for name in ("lib", "conf"):
        if manifest(java_host.parents[1] / name) != manifest(java.parents[1] / name):
            raise ValueError(f"Window host {name} does not match the local Java runtime")
assert digest(client, "sha1") == version["downloads"]["client"]["sha1"]
libraries = []
for entry in version["libraries"]:
    rules = entry.get("rules", [])
    if rules and {"action": "allow", "os": {"name": "osx"}} not in rules:
        continue
    if entry["name"].endswith((":natives-macos", ":osx-x86_64")):
        continue
    artifact = entry["downloads"]["artifact"]
    path = base / "libraries" / artifact["path"]
    assert path.stat().st_size == artifact["size"] and digest(path, "sha1") == artifact["sha1"], path
    libraries.append(path)
assert len(libraries) == 67
fixture_before = manifest(fixture)
primary_before = manifest(base / "saves")
world = game / "saves/RustCraft-M1"
shutil.copytree(fixture, world, ignore=shutil.ignore_patterns("session.lock"))
world_before = manifest(world)
assert fixture_before == world_before
options = (fixture_root / "options.txt").read_text()
overrides = {"pauseOnLostFocus": "false"}
if args.block_edges or args.pick_block or args.ground_jump:
    # This fixture measures block states and also runs when the Mac display sleeps.
    overrides.update(enableVsync="false", maxFps="60")
if args.break_audio:
    overrides.update(soundCategory_master="1.0", soundCategory_block="1.0")
if args.hand_reference:
    overrides.update(vignette="true")
if args.benchmark_seconds:
    overrides.update(renderDistance="4", simulationDistance="5", enableVsync="true", fov="-0.3",
                     maxFps="60", fullscreen="false")
options_lines = dict(line.split(":", 1) for line in options.splitlines() if ":" in line)
options_lines.update(overrides)
options_path = game / "options.txt"
options_path.write_text("".join(f"{key}:{value}\n" for key, value in options_lines.items()))
options_sha256 = digest(options_path)
natives = release / "natives-macos-arm64"
benchmark_args = [f"-Drustcraft.m1.benchmarkSeconds={args.benchmark_seconds}"] if args.benchmark_seconds else []
if args.benchmark_layout:
    layout = evidence_source / "layout.tsv"
    shutil.copyfile(args.benchmark_layout, layout)
    benchmark_args.append(f"-Drustcraft.m1.benchmarkLayout={layout}")
mouse_args = ["-Drustcraft.m1.mouseCallbacks=true"] if args.mouse_callbacks else []
sdl_args = ["-Drustcraft.m1.sdlMouseEvents=true"] if args.sdl_mouse_events else []
window_args = ["-Drustcraft.m1.windowMouse=true"] if args.window_mouse else []
palette_args = ["-Drustcraft.m1.paletteCases=true"] if args.palette else []
edge_args = ["-Drustcraft.m1.blockEdges=true"] if args.block_edges else []
pick_args = ["-Drustcraft.m1.pickBlock=true"] if args.pick_block else []
shelf_args = ["-Drustcraft.m1.shelfGrowth=true"] if args.shelf_growth else []
shelf_collision_args = ["-Drustcraft.m1.shelfCollision=true"] if args.shelf_collision else []
creative_swing_args = ["-Drustcraft.m1.creativeSwing=true"] if args.creative_swing else []
break_particles_args = ["-Drustcraft.m1.breakParticles=true"] if args.break_particles else []
break_audio_args = ["-Drustcraft.m1.breakAudio=true"] if args.break_audio else []
hand_reference_args = ["-Drustcraft.m1.handReference=true"] if args.hand_reference else []
ground_jump_args = ["-Drustcraft.m1.groundJump=true"] if args.ground_jump else []
width, height = ("570", "360") if args.benchmark_seconds or args.hand_reference else ("854", "480")
vm_args = [
    str(java_host), "-Xmx2048M", "-XstartOnFirstThread", "--enable-native-access=ALL-UNNAMED",
    f"-Dminecraft.client.jar={client}", f"-Djava.library.path={natives / 'java'}",
    f"-Dorg.lwjgl.system.SharedLibraryExtractPath={out / 'natives/lwjgl'}",
    f"-Djna.tmpdir={out / 'natives/jna'}", "-Duser.language=en",
    *benchmark_args, *mouse_args, *sdl_args, *window_args, *palette_args, *edge_args, *pick_args, *shelf_args,
    *shelf_collision_args, *creative_swing_args, *break_particles_args, *break_audio_args,
    *hand_reference_args, *ground_jump_args,
]
client_args = [
    "-cp", ":".join(str(path) for path in (client, *libraries)), str(source),
    "--username", "RustCraftM1QA", "--accessToken", "0", "--gameDir", str(game),
    "--assetsDir", str(base / "assets"), "--assetIndex", version["assetIndex"]["id"],
    "--version", "26.3", "--versionType", "M1 local test", "--quickPlaySingleplayer", "RustCraft-M1",
    "--disableMultiplayer", "--disableChat", "--width", width, "--height", height,
]
command = vm_args + client_args
log = out / "process.log"


def measure_process(stream):
    probe_script = root / "experiments/render/benchmark.py"
    sample = runpy.run_path(str(probe_script))["ps_sample"]
    with subprocess.Popen(command, cwd=out, stdout=stream, stderr=subprocess.STDOUT) as child:
        start = time.monotonic()
        next_sample = 0
        try:
            with (out / "process.csv").open("w", newline="") as samples:
                writer = csv.writer(samples)
                writer.writerow(("elapsed_s", "cpu_ns", "rss_bytes"))
                while child.poll() is None:
                    elapsed = time.monotonic() - start
                    if elapsed > args.benchmark_seconds + 100:
                        raise TimeoutError("Java benchmark exceeded its process timeout")
                    current_log = log.read_text(errors="replace")
                    if "M1_BENCHMARK_START" in current_log and "M1_BENCHMARK_END" not in current_log:
                        if elapsed >= next_sample:
                            reading = sample(child.pid)
                            if reading is not None:
                                writer.writerow((elapsed, *reading))
                            next_sample = elapsed + 1
                    time.sleep(.1)
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
        return child.returncode


def launch(argv, log_path, benchmark=False):
    receipt = {"argv": argv, "returncode": None, "error": None, "log": log_path.name}
    try:
        with log_path.open("wb") as stream:
            if benchmark:
                receipt["returncode"] = measure_process(stream)
            else:
                with subprocess.Popen(argv, cwd=out, stdout=stream, stderr=subprocess.STDOUT) as child:
                    receipt["pid"] = child.pid
                    try:
                        receipt["returncode"] = child.wait(timeout=480 if args.window_mouse else 120)
                    except subprocess.TimeoutExpired:
                        child.kill()
                        receipt["returncode"] = child.wait()
                        raise
    except (OSError, subprocess.SubprocessError) as problem:
        receipt["error"] = str(problem)
    contents = log_path.read_text(errors="replace")
    failure = re.search(r"M1_FAILED (.+)", contents)
    if receipt["error"] is None and failure:
        receipt["error"] = failure[1]
    receipt["cases"] = [line[line.index("M1_CASE "):] for line in contents.splitlines() if "M1_CASE " in line]
    receipt["log_sha256"] = digest(log_path)
    receipt["status"] = "passed" if (
        receipt["returncode"] == 0 and receipt["error"] is None and "M1_FINISHED" in contents
    ) else "failed"
    return receipt, contents


first, contents = launch(command, log, bool(args.benchmark_seconds))
mouse_callbacks = re.findall(r"M1_MOUSE_CALLBACK (\S+)", contents)
sdl_mouse_events = re.findall(r"M1_SDL_MOUSE_EVENT (\S+)", contents)
window_mouse = re.findall(r"M1_WINDOW_BUTTON (\S+)", contents)
world_after_first_exit = manifest(world)
expected = [
    "creative_pick_inside_4_99", "creative_pick_outside_5_01", "pick_fixture_ready",
    "pick_north_edge_inside", "pick_north_edge_outside", "pick_south_edge_inside", "pick_south_edge_outside",
    "pick_top_edge_inside", "pick_top_edge_outside", "pick_distance_inside", "pick_distance_outside",
    "action_distance_inside_hit", "action_reachable_glass_placed", "attack_distance_inside_hit",
    "action_reachable_stone_broken", "action_distance_outside_miss",
    "action_unreachable_glass_not_placed", "action_unreachable_stone_retained",
    "occupied_target_hit",
    "occupied_glass_rejected", "narrow_gap_target_hit", "narrow_gap_glass_placed",
    "clear_target_hit", "same_chunk_glass_placed", "glass_occludes_stone",
    "same_chunk_glass_broken", "stone_remained", "poplar_target_hit",
    "poplar_placed_on_west_face", "poplar_axis_x",
    "poplar_target_y", "poplar_face_y", "poplar_placed_y", "poplar_axis_y",
    "poplar_target_z", "poplar_face_z", "poplar_placed_z", "poplar_axis_z",
    "shelf_support_hit", "shelf_placed", "shelf_age_and_facing",
    "cross_chunk_support_hit", "cross_chunk_glass_placed",
    "round_trip_chunks_loaded", "round_trip_client_evicted", "round_trip_server_evicted",
    "round_trip_chunks_reloaded", "round_trip_states_restored",
    "round_trip_glass_hit", "round_trip_glass_broken", "shelf_support_hit_from_east",
    "shelf_support_broken", "shelf_removed_without_support",
    *[f"shrub_{substrate}_{step}"
      for substrate in ("stone", "sand", "grass_block")
      for step in ("ready", "hit", "placement_result", "after_placement")],
    "shrub_dirt_ready", "shrub_dirt_hit", "shrub_placed", "shrub_collision",
    "shrub_support_broken", "shrub_removed_without_support",
    "stone_wall_ready", "stone_wall_collision", "glass_wall_ready", "glass_wall_collision",
    "water_support_hit", "water_bucket_placed", "water_source_level_0",
    "water_flows_down", "water_below_is_flowing", "water_spreads_sideways_on_stone",
    "water_sideways_is_flowing",
    "restart_checkpoint_hit", "restart_checkpoint_cross_chunk_glass",
    "checkpoint_states_before_exit", "checkpoint_player_before_exit",
]
palette = ("grass_block", "dirt", "sand", "poplar_planks", "yellow_poplar_leaves", "cobblestone",
           "cyan_wool", "orange_concrete", "bricks", "sea_lantern")
if args.sdl_mouse_events or args.palette:
    palette_cases = []
    for block in palette:
        prefix = f"palette_{block}"
        palette_cases.extend((f"{prefix}_support_hit", f"{prefix}_placed"))
        if block == "yellow_poplar_leaves":
            palette_cases.append(f"{prefix}_persistent")
        palette_cases.extend((f"{prefix}_placed_hit", f"{prefix}_broken"))
    checkpoint = expected.index("restart_checkpoint_hit")
    expected[checkpoint:checkpoint] = palette_cases


def matches_cases(run, names):
    return [line.split(maxsplit=3)[1:3] for line in run["cases"]] == [[name, "passed"] for name in names]


passed = first["status"] == "passed"
error = first["error"]
measurements = None
restart = {"status": "not_executed"}
if args.benchmark_seconds:
    try:
        summarize = runpy.run_path(str(root / "scripts/benchmark-macos.py"))["summarize"]
        config = re.search(r"M1_BENCHMARK_CONFIG (.+)", contents)
        completion = re.search(r"M1_BENCHMARK_COMPLETE frames=(\d+)", contents)
        if config is None or completion is None:
            raise ValueError("Java benchmark did not report configuration and completion")
        measurements = summarize(out)
        measurements.update(frame_clock="Minecraft client frame loop via its built-in frame duration logger",
                            configuration=config[1], frames_sha256=digest(out / "frames.csv"),
                            process_sha256=digest(out / "process.csv"))
        if args.benchmark_layout:
            layout_marker = re.search(r"M1_BENCHMARK_LAYOUT cells=(\d+) sha256=([\da-f]{64})", contents)
            poses = dict(re.findall(r"M1_BENCHMARK_POSE (before|after) ([^\n]+)", contents))
            if (layout_marker is None or layout_marker[2] != digest(layout)
                    or int(layout_marker[1]) != len(layout.read_text().splitlines())
                    or len(poses) != 2 or poses["before"] != poses["after"]):
                raise ValueError("Shared layout or stationary camera failed validation")
            measurements.update(layout_sha256=layout_marker[2], layout_cells=int(layout_marker[1]),
                                camera=[float(value) for value in poses["before"].split()],
                                capture_sha256=digest(out / "frame.png"))
        if (measurements["frames"] != int(completion[1])
                or measurements["frame_interval_sum_s"] < args.benchmark_seconds - .5
                or measurements["process_window_seconds"] < args.benchmark_seconds - 2
                or "width=1140 height=720 vsync=true" not in config[1]
                or "paused=false" not in config[1]):
            raise ValueError("Java benchmark samples or framebuffer settings failed validation")
    except (OSError, ValueError, ArithmeticError) as problem:
        passed = False
        error = str(problem)
elif args.window_mouse:
    scenarios = ("place_4_99", "break_4_99", "place_5_01", "break_5_01", "occupied_place", "narrow_gap_place")
    expected_window_cases = [f"{case}_{check}" for case in scenarios for check in ("ray", "state")]
    passed = passed and matches_cases(first, expected_window_cases) and window_mouse == list(scenarios)
    if not passed and error is None:
        error = "Window actions or state checks did not match the expected cases"
elif args.block_edges:
    edge_cases = [
        "sand_support_ready", "sand_placement_target", "sand_supported",
        "sand_original_cell_empty", "sand_landed_one_cell_lower", "sand_landing_floor_retained",
        "sand_shelf_attached", "sand_shelf_removed", "sand_shelf_support_landed",
        "bedrock_ready", "bedrock_creative_hit", "bedrock_creative_broken",
    ]
    passed = passed and matches_cases(first, edge_cases)
    if not passed and error is None:
        error = "Block edge observations did not match the expected cases"
elif args.pick_block:
    pick_cases = []
    for scenario, extra in (("existing", ()), ("empty", ()), ("full", ("previous_item_preserved",)),
                            ("stored", ("swapped",)), ("packed", ("replaced",))):
        pick_cases.extend(f"pick_{scenario}_{step}" for step in
                          ("ray", "default_binding", "callback", "slot", *extra))
    passed = passed and matches_cases(first, pick_cases)
    if not passed and error is None:
        error = "Creative pick-block observations did not match the expected cases"
elif args.shelf_growth:
    shelf_cases = [f"shelf_growth_{step}" for step in (
        "support_hit", "placed", "initial_state", "no_random_tick", "bone_meal_hit",
        "bone_meal_applied", "mature_state", "mature_hit", "mature_unchanged",
    )]
    passed = passed and matches_cases(first, shelf_cases)
    if not passed and error is None:
        error = "Shelf mushroom growth observations did not match the expected cases"
elif args.shelf_collision:
    collision_cases = [f"shelf_collision_{step}" for step in (
        "fixture_ready", "support_hit", "placed", "facing", "cap_blocks", "above_cap_clears",
    )]
    passed = passed and matches_cases(first, collision_cases)
    if not passed and error is None:
        error = "Shelf mushroom collision observations did not match the expected cases"
elif args.creative_swing:
    passed = passed and matches_cases(first, [
        "swing_fixture_stone_hit", "swing_removed_locally_on_attack", "swing_hit_duration",
        "swing_server_removed_stone", "swing_fixture_air_miss", "swing_miss_duration", "swing_frame_phase",
    ])
    if not passed and error is None:
        error = "Creative swing observations did not match the expected cases"
elif args.break_particles:
    passed = passed and matches_cases(first, [
        "debris_stone_hit", "debris_stone_count", "debris_stone_lifetime", "debris_stone_removed",
        "debris_stone_expired", "debris_air_miss", "debris_air_count",
    ])
    if not passed and error is None:
        error = "Block destruction particles did not match the expected cases"
elif args.break_audio:
    passed = passed and matches_cases(first, [
        "audio_materials", "audio_stone_hit", "audio_stone_event", "audio_stone_removed",
        "audio_glass_ready", "audio_glass_hit", "audio_glass_event", "audio_glass_removed",
        "audio_air_miss", "audio_air_event",
    ])
    if not passed and error is None:
        error = "Block destruction sounds did not match the expected cases"
elif args.ground_jump:
    jumps = {name: [] for name in ("tap", "held", "ceiling")}
    for name, tick, height, grounded in re.findall(
            r"(?m)^M1_JUMP (\w+) (\d+) (-?[\d.]+) (true|false)$", contents):
        jumps[name].append({"tick": int(tick), "height": float(height), "grounded": grounded == "true"})
    passed = passed and matches_cases(first, [f"jump_{name}_ground_mode" for name in jumps])
    for samples in jumps.values():
        passed = (passed and [sample["tick"] for sample in samples] == list(range(33))
                  and samples[0]["height"] == 0 and samples[0]["grounded"]
                  and samples[1]["height"] > 0 and not samples[1]["grounded"])
    if not passed and error is None:
        error = "Ground jump samples did not match the fixture or tick count"
elif args.hand_reference:
    passed = passed and matches_cases(first, [
        "hand_empty", "hand_empty_light", "hand_stone_light", "hand_stone", "hand_empty_south",
        "hand_stone_south",
    ])
    if not passed and error is None:
        error = "Failed to capture the right-hand reference poses"
else:
    passed = passed and matches_cases(first, expected)
    expected_mouse = ["key.use", "key.attack", "key.use", "key.attack", "key.use", "key.use"]
    if args.mouse_callbacks and mouse_callbacks != expected_mouse:
        passed = False
        error = error or "Mouse callbacks did not report the expected press and release sequence"
    if args.sdl_mouse_events and sdl_mouse_events != expected_mouse + ["key.use", "key.attack"] * len(palette):
        passed = False
        error = error or "SDL mouse events did not report the expected press and release sequence"
    if passed:
        restart_command = vm_args + ["-Drustcraft.m1.verifyRestart=true"] + client_args
        restart, _ = launch(restart_command, out / "restart.log")
        expected_restart = ["checkpoint_states_after_restart", "checkpoint_player_after_restart",
                            "restart_checkpoint_glass_hit"]
        passed = (
            restart["status"] == "passed" and matches_cases(restart, expected_restart)
            and restart["pid"] != first["pid"] and world_after_first_exit != world_before
        )
        if not passed:
            restart["status"] = "failed"
            error = restart["error"] or "Restart receipt did not match the expected cases"
    elif error is None:
        error = "Behavior receipt did not match the expected cases"
fixture_match = fixture_before == manifest(fixture)
primary_match = primary_before == manifest(base / "saves")
passed = passed and fixture_match and primary_match
record = {
    "status": "passed" if passed else "failed", "returncode": first["returncode"], "error": error,
    "command": command, "client_sha256": digest(client), "java_sha256": digest(java),
    "window_host_sha256": digest(java_host) if args.window_host else None,
    "metadata_sha256": digest(metadata), "harness_sha256": digest(source),
    "launcher_sha256": digest(Path(__file__)), "verified_classpath_libraries": len(libraries),
    "device": subprocess.check_output(["sysctl", "-n", "machdep.cpu.brand_string"], text=True).strip(),
    "macos": subprocess.check_output(["sw_vers", "-productVersion"], text=True).strip(),
    "fixture_sha256_before": fixture_before, "source_fixture_matches": fixture_match,
    "real_world_directory_matches": primary_match,
    "test_world_sha256_before": world_before, "test_world_sha256_after_first_exit": world_after_first_exit,
    "test_world_sha256_after": manifest(world),
    "launcher_command": ["python3", __file__, str(out)] + (
        ["--benchmark-seconds", str(args.benchmark_seconds)] if args.benchmark_seconds else
        ["--mouse-callbacks"] if args.mouse_callbacks else
        ["--sdl-mouse-events"] if args.sdl_mouse_events else
        ["--window-mouse"] if args.window_mouse else
        ["--block-edges"] if args.block_edges else
        ["--pick-block"] if args.pick_block else
        ["--shelf-growth"] if args.shelf_growth else
        ["--shelf-collision"] if args.shelf_collision else
        ["--creative-swing"] if args.creative_swing else
        ["--break-particles"] if args.break_particles else
        ["--break-audio"] if args.break_audio else
        ["--ground-jump"] if args.ground_jump else
        ["--hand-reference"] if args.hand_reference else
        ["--palette"] if args.palette else []) + (
        ["--window-host", str(java_host)] if args.window_host else []) + (
        ["--benchmark-layout", str(args.benchmark_layout.resolve())] if args.benchmark_layout else []),
    "options_sha256_before": options_sha256, "options_sha256_after": digest(options_path),
    "cases": first["cases"], "first_process": first, "restart_process": restart,
    "mouse_callbacks": mouse_callbacks,
    "sdl_mouse_events": sdl_mouse_events,
    "window_mouse": window_mouse,
    "measurements": measurements, "log_sha256": first["log_sha256"],
}
if args.ground_jump:
    record["jump_samples"] = jumps
if args.hand_reference and passed:
    record["frame_sha256"] = {
        name: digest(out / f"{name}.png")
        for name in ("empty", "empty-light", "stone-light", "stone", "empty-south", "stone-south")
    }
(out / "result.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps({key: record[key] for key in ("status", "returncode", "error", "cases", "measurements")}, indent=2))
raise SystemExit(not passed)
