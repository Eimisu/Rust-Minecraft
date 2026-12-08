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
mode.add_argument("--descend", action="store_true", help="sample Shift posture and vertical movement in water and flight")
mode.add_argument("--movement", action="store_true", help="sample sprint jumping and water movement")
mode.add_argument("--sneak", action="store_true", help="sample sneaking posture, speed and ledge behavior")
mode.add_argument("--sneak-use", action="store_true", help="compare crouched block use with a held item and an empty hand")
mode.add_argument("--sneak-toggle", action="store_true", help="verify toggle crouch and inventory transitions")
mode.add_argument("--inventory-reference", action="store_true", help="capture in-game item icons")
mode.add_argument("--redstone", action="store_true",
                  help="sample block power and redstone lamp scheduling across a chunk boundary")
mode.add_argument("--redstone-wire", action="store_true",
                  help="sample connected dust across a chunk boundary, steps, loops and restart")
mode.add_argument("--redstone-lever", action="store_true",
                  help="sample lever mounts, lamp power and the wire cross/dot interaction")
mode.add_argument("--redstone-repeater", action="store_true",
                  help="sample repeater delay, direction, locking, pulses and scheduled ticks on restart")
mode.add_argument("--redstone-torch", action="store_true",
                  help="sample torch inversion, output directions and burnout recovery")
mode.add_argument("--redstone-visual", action="store_true",
                  help="capture floor and wall torches, a repeater and a redstone hotbar")
mode.add_argument("--redstone-comparator", action="store_true", help="sample comparator power and mode changes")
mode.add_argument("--chest-signal", action="store_true", help="sample comparator output from a single chest")
mode.add_argument("--chest-menu", action="store_true", help="exercise chest placement, inventory transfer and lid blockage")
mode.add_argument("--chest-drops", action="store_true", help="sample contents dropped by creative chest destruction")
mode.add_argument("--double-chest", action="store_true", help="verify double chest placement, slots and comparator")
mode.add_argument("--dispenser-buckets", action="store_true", help="sample water bucket dispensing and collection")
mode.add_argument("--player-chest-water", action="store_true", help="exercise creative chest placement, opening and bucket use")
mode.add_argument("--chest-flow", action="store_true", help="sample water flow around chests")
mode.add_argument("--waterlogged-chests", action="store_true", help="sample dispenser buckets against single and double chests")
mode.add_argument("--arrow-pickup", action="store_true", help="verify loading, arrow release and player pickup")
mode.add_argument("--arrow-plates", action="store_true", help="sample ordinary arrows and four pressure plate types")
mode.add_argument("--snowballs", action="store_true", help="sample dispenser snowballs, pressure plates and dropper transfer")
mode.add_argument("--survival-mining", action="store_true", help="compare bare-hand mining, loot and placement consumption")
mode.add_argument("--hunger", action="store_true", help="sample hunger, regeneration, starvation and food rules")
mode.add_argument("--furnace-experience", action="store_true", help="verify furnace experience on player take and break")
mode.add_argument("--furnace-hoppers", action="store_true", help="sample furnace and sided hopper transport")
mode.add_argument("--furnace", action="store_true", help="sample normal furnace timing and slots")
mode.add_argument("--crafting", action="store_true", help="compare first survival recipes and pickaxe stats")
mode.add_argument("--wheat", action="store_true", help="compare wheat farming, hoe and bread recipes")
mode.add_argument("--sugar-cane", action="store_true", help="observe cane planting, growth, support, drops and sugar crafting")
mode.add_argument("--nether-wart", action="store_true", help="observe Nether wart growth, drops and soul sand")
mode.add_argument("--fermented-eye", action="store_true", help="check fermented spider eye crafting and brown mushroom loot")
mode.add_argument("--spider", action="store_true", help="measure regular spider dimensions, damage and loot")
mode.add_argument("--blaze", action="store_true", help="measure Blaze attributes, fireball, drops and powder")
mode.add_argument("--flint", action="store_true", help="observe gravel loot, gravity and flint and steel crafting")
mode.add_argument("--lava", action="store_true", help="observe lava and water mixing and obsidian tool eligibility")
mode.add_argument("--diamond", action="store_true", help="observe diamond ore, diamond pickaxe crafting and obsidian drops")
mode.add_argument("--portal", action="store_true", help="observe Nether portal frames and flint and steel use")
mode.add_argument("--portal-travel", action="store_true", help="measure Nether travel, cooldown and independent reopen")
mode.add_argument("--farmland-trample", action="store_true", help="measure farmland changes and crop drops on landing")
mode.add_argument("--bone-meal", action="store_true", help="measure composter timing and bone meal growth")
mode.add_argument("--grass-bone-meal", action="store_true", help="measure grass spreading and growth particles")
mode.add_argument("--oak-loot", action="store_true", help="sample oak and poplar leaves and oak planks")
mode.add_argument("--oak-growth", action="store_true", help="sample oak sapling growth and bone meal")
mode.add_argument("--iron-pickaxe", action="store_true", help="sample iron pickaxe crafting, tool tiers and durability")
mode.add_argument("--deep-world", action="store_true", help="verify deep world limits, mining, crafting and smelting")
mode.add_argument("--deepslate", action="store_true", help="verify deepslate placement axes, furnace and experience")
mode.add_argument("--sky-light", action="store_true", help="sample skylight in a sealed and opened underground shaft")
mode.add_argument("--slab-surface", action="store_true", help="capture isolated slabs with and without block light")
mode.add_argument("--water-sky", action="store_true", help="sample cross-chunk flowing water and skylight")
mode.add_argument("--lamp-light", action="store_true", help="sample lamp and torch light in an underground tunnel")
mode.add_argument("--furnace-light", action="store_true", help="sample regular and blast furnace light during one fuel cycle")
mode.add_argument("--cow", action="store_true", help="observe cow spawn conditions and wheat temptation")
mode.add_argument("--cow-feeding", action="store_true", help="observe cow feeding, breeding and calf growth")
mode.add_argument("--milk-drink", action="store_true", help="observe milk drinking, interruption and status effects")
mode.add_argument("--potion-drink", action="store_true", help="observe brewing, potion drinking, interruption and bottle return")
mode.add_argument("--potion-pose", action="store_true", help="capture idle and drinking poses in both third-person views")
mode.add_argument("--water-bottle", action="store_true", help="observe bottle crafting, water collection, cauldrons and drinking")
mode.add_argument("--brewing-stand", action="store_true", help="observe three-bottle brewing, fuel and checkpoint behavior")
mode.add_argument("--brewing-comparator", action="store_true", help="measure comparator output through a brewing cycle")
mode.add_argument("--brewing-hoppers", action="store_true", help="observe directional hopper transfers at a brewing stand")
mode.add_argument("--blaze-powder-brewing", action="store_true", help="observe Blaze Powder recipes and Strength")
mode.add_argument("--effect-command", action="store_true", help="observe the effect command and status HUD")
mode.add_argument("--effect-layers", action="store_true", help="observe status effect precedence and tick-by-tick restoration")
mode.add_argument("--iron-shears", action="store_true", help="sample iron mining, smelting and shears")
mode.add_argument("--poplar", action="store_true", help="sample yellow poplar drops and sapling growth")
mode.add_argument("--leaves", action="store_true", help="sample leaf distance, decay and waterlogging")
mode.add_argument("--compost-hoppers", action="store_true", help="measure composter hopper and comparator timing")
mode.add_argument("--dispenser-arrows", action="store_true", help="sample arrow launches and button hits")
mode.add_argument("--ejectors", action="store_true", help="sample dropper and dispenser redstone timing")
mode.add_argument("--hopper", action="store_true", help="sample hopper transfers and redstone locking")
mode.add_argument("--buttons", action="store_true", help="sample stone and oak button pulses")
mode.add_argument("--piston-push", action="store_true", help="sample player displacement from piston collisions")
mode.add_argument("--piston-adhesion", action="store_true", help="sample slime and honey piston branches")
mode.add_argument("--pistons", action="store_true", help="sample piston extension, retraction and push limits")
mode.add_argument("--observer", action="store_true", help="sample observer input directions and pulse timings")
mode.add_argument("--plates", action="store_true", help="sample stone, oak and weighted pressure plates")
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
if (args.deep_world or args.deepslate or args.sky_light or args.lamp_light or args.slab_surface or args.potion_pose or args.sugar_cane or args.fermented_eye or args.spider or args.blaze or args.flint or args.lava or args.diamond
        or args.water_sky or args.furnace_light or args.cow or args.cow_feeding or args.milk_drink
        or args.potion_drink or args.water_bottle or args.brewing_stand or args.brewing_comparator or args.brewing_hoppers
        or args.blaze_powder_brewing or args.effect_command or args.effect_layers):
    overrides.update(enableVsync="false", maxFps="60")
if (args.block_edges or args.pick_block or args.ground_jump or args.movement or args.descend or args.sneak or args.sneak_use or args.sneak_toggle or args.redstone or args.arrow_plates or args.snowballs or args.survival_mining or args.crafting or args.wheat or args.farmland_trample or args.bone_meal or args.grass_bone_meal or args.oak_loot or args.oak_growth or args.iron_shears or args.iron_pickaxe or args.poplar or args.leaves or args.compost_hoppers or args.furnace or args.furnace_hoppers or args.furnace_experience or args.hunger
        or args.redstone_wire or args.redstone_lever or args.redstone_repeater or args.redstone_torch
        or args.redstone_visual or args.redstone_comparator or args.chest_signal or args.chest_menu or args.chest_drops or args.double_chest or args.hopper or args.ejectors or args.dispenser_arrows or args.arrow_pickup or args.dispenser_buckets or args.waterlogged_chests or args.chest_flow or args.player_chest_water or args.buttons or args.plates or args.observer or args.pistons or args.piston_push or args.piston_adhesion):
    # This fixture measures block states and also runs when the Mac display sleeps.
    overrides.update(enableVsync="false", maxFps="60")
if args.break_audio:
    overrides.update(soundCategory_master="1.0", soundCategory_block="1.0")
if args.hand_reference:
    overrides.update(vignette="true")
if args.inventory_reference or args.chest_menu or args.double_chest:
    overrides.update(guiScale="2", enableVsync="false", maxFps="60")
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
movement_args = (["-Drustcraft.m1.movement=true"] if args.movement else
                 ["-Drustcraft.m3.descend=true"] if args.descend else [])
sneak_args = (["-Drustcraft.m1.sneak=true"] if args.sneak else
              ["-Drustcraft.m3.sneakUse=true"] if args.sneak_use else
              ["-Drustcraft.m3.sneakToggle=true"] if args.sneak_toggle else [])
inventory_reference_args = ["-Drustcraft.m1.inventoryReference=true"] if args.inventory_reference else []
redstone_args = ["-Drustcraft.m3.redstone=true"] if args.redstone else []
wire_args = ["-Drustcraft.m3.redstoneWire=true"] if args.redstone_wire else []
lever_args = ["-Drustcraft.m3.redstoneLever=true"] if args.redstone_lever else []
repeater_args = ["-Drustcraft.m3.repeater=true"] if args.redstone_repeater else []
torch_args = ["-Drustcraft.m3.torch=true"] if args.redstone_torch else []
visual_args = ["-Drustcraft.m3.redstoneVisual=true"] if args.redstone_visual else []
comparator_args = ["-Drustcraft.m3.comparator=true"] if args.redstone_comparator else []
chest_args = (["-Drustcraft.m3.chest=true"] if args.chest_signal else
              ["-Drustcraft.m3.chestMenu=true"] if args.chest_menu else
              ["-Drustcraft.m3.chestDrops=true"] if args.chest_drops else
              ["-Drustcraft.m3.doubleChest=true"] if args.double_chest else
              ["-Drustcraft.m3.hopper=true"] if args.hopper else
              ["-Drustcraft.m3.ejectors=true"] if args.ejectors else
              ["-Drustcraft.m3.dispenserArrows=true"] if args.dispenser_arrows else
              ["-Drustcraft.m3.arrowPickup=true"] if args.arrow_pickup else
              ["-Drustcraft.m3.arrowPlates=true"] if args.arrow_plates else
              ["-Drustcraft.m3.snowballs=true"] if args.snowballs else
              ["-Drustcraft.m3.survivalMining=true"] if args.survival_mining else
              ["-Drustcraft.m3.crafting=true"] if args.crafting else
              ["-Drustcraft.m3.wheat=true"] if args.wheat else
              ["-Drustcraft.m3.sugarCane=true"] if args.sugar_cane else
              ["-Drustcraft.m3.netherWart=true"] if args.nether_wart else
              ["-Drustcraft.m3.fermentedEye=true"] if args.fermented_eye else
              ["-Drustcraft.m3.spider=true"] if args.spider else
              ["-Drustcraft.m3.blaze=true"] if args.blaze else
              ["-Drustcraft.m3.flint=true"] if args.flint else
              ["-Drustcraft.m3.lava=true"] if args.lava else
              ["-Drustcraft.m3.diamond=true"] if args.diamond else
              ["-Drustcraft.m3.portal=true"] if args.portal else
              ["-Drustcraft.m3.portalTravel=true"] if args.portal_travel else
              ["-Drustcraft.m3.farmlandTrample=true"] if args.farmland_trample else
              ["-Drustcraft.m3.boneMeal=true"] if args.bone_meal else
              ["-Drustcraft.m3.grassBoneMeal=true"] if args.grass_bone_meal else
              ["-Drustcraft.m3.oakLoot=true"] if args.oak_loot else
              ["-Drustcraft.m3.oakGrowth=true"] if args.oak_growth else
              ["-Drustcraft.m3.ironShears=true"] if args.iron_shears else
              ["-Drustcraft.m3.ironPickaxe=true"] if args.iron_pickaxe else
              ["-Drustcraft.m3.deepWorld=true"] if args.deep_world else
              ["-Drustcraft.m3.deepslate=true"] if args.deepslate else
              ["-Drustcraft.m3.skyLight=true"] if args.sky_light else
              ["-Drustcraft.m3.slabSurface=true"] if args.slab_surface else
              ["-Drustcraft.m3.waterSky=true"] if args.water_sky else
              ["-Drustcraft.m3.lampLight=true"] if args.lamp_light else
              ["-Drustcraft.m3.furnaceLight=true"] if args.furnace_light else
              ["-Drustcraft.m3.cow=true"] if args.cow else
              ["-Drustcraft.m3.cowFeeding=true"] if args.cow_feeding else
              ["-Drustcraft.m3.milkDrink=true"] if args.milk_drink else
              ["-Drustcraft.m3.potionDrink=true"] if args.potion_drink else
              ["-Drustcraft.m3.potionPose=true"] if args.potion_pose else
              ["-Drustcraft.m3.waterBottle=true"] if args.water_bottle else
              ["-Drustcraft.m3.brewingStand=true"] if args.brewing_stand else
              ["-Drustcraft.m3.brewingComparator=true"] if args.brewing_comparator else
              ["-Drustcraft.m3.brewingHoppers=true"] if args.brewing_hoppers else
              ["-Drustcraft.m3.blazePowderBrewing=true"] if args.blaze_powder_brewing else
              ["-Drustcraft.m3.effectCommand=true"] if args.effect_command else
              ["-Drustcraft.m3.effectLayers=true"] if args.effect_layers else
              ["-Drustcraft.m3.poplar=true"] if args.poplar else
              ["-Drustcraft.m3.leaves=true"] if args.leaves else
              ["-Drustcraft.m3.compostHoppers=true"] if args.compost_hoppers else
              ["-Drustcraft.m3.hunger=true"] if args.hunger else
              ["-Drustcraft.m3.furnaceExperience=true"] if args.furnace_experience else
              ["-Drustcraft.m3.furnaceHoppers=true"] if args.furnace_hoppers else
              ["-Drustcraft.m3.furnace=true"] if args.furnace else
              ["-Drustcraft.m3.dispenserBuckets=true"] if args.dispenser_buckets else
              ["-Drustcraft.m3.waterloggedChests=true"] if args.waterlogged_chests else
              ["-Drustcraft.m3.chestFlow=true"] if args.chest_flow else
              ["-Drustcraft.m3.playerChestWater=true"] if args.player_chest_water else
              ["-Drustcraft.m3.buttons=true"] if args.buttons else
              ["-Drustcraft.m3.plates=true"] if args.plates else
              ["-Drustcraft.m3.observer=true"] if args.observer else
              ["-Drustcraft.m3.pistons=true"] if args.pistons else
              ["-Drustcraft.m3.pistonPush=true"] if args.piston_push else
              ["-Drustcraft.m3.adhesion=true"] if args.piston_adhesion else [])
if args.redstone_visual:
    options_lines.update(guiScale="2", fov="-0.3", entityShadows="false", vignette="false")
    options_path.write_text("".join(f"{key}:{value}\n" for key, value in options_lines.items()))
    options_sha256 = digest(options_path)
width, height = ("570", "360") if args.benchmark_seconds or args.hand_reference or args.inventory_reference else ("854", "480")
vm_args = [
    str(java_host), "-Xmx2048M", "-XstartOnFirstThread", "--enable-native-access=ALL-UNNAMED",
    f"-Dminecraft.client.jar={client}", f"-Djava.library.path={natives / 'java'}",
    f"-Dorg.lwjgl.system.SharedLibraryExtractPath={out / 'natives/lwjgl'}",
    f"-Djna.tmpdir={out / 'natives/jna'}", "-Duser.language=en",
    *benchmark_args, *mouse_args, *sdl_args, *window_args, *palette_args, *edge_args, *pick_args, *shelf_args,
    *shelf_collision_args, *creative_swing_args, *break_particles_args, *break_audio_args,
    *hand_reference_args, *ground_jump_args, *movement_args, *sneak_args, *inventory_reference_args,
    *redstone_args, *wire_args, *lever_args, *repeater_args, *torch_args, *visual_args, *comparator_args, *chest_args,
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
elif args.sneak_use:
    passed = passed and matches_cases(first, [
        f"sneak_use_{name}{suffix}"
        for name in ("lever_held", "lever_empty", "chest_held", "chest_empty")
        for suffix in (("_ray", "_placed", "") if name.endswith("held") else ("_ray", ""))
    ])
    if not passed and error is None:
        error = "Sneaking block interaction observations did not match the expected cases"
elif args.sneak_toggle:
    passed = passed and matches_cases(first, [
        "sneak_toggle_default_hold", "sneak_toggle_after_release",
        "sneak_toggle_menu_releases_binding", "sneak_toggle_restored",
        "sneak_toggle_second_press_stands",
        "sneak_toggle_mouse_after_release", "sneak_toggle_mouse_menu_ignores_click",
        "sneak_toggle_mouse_cleared", "sneak_toggle_mouse_after_close",
    ])
    if not passed and error is None:
        error = "Sneaking toggle observations did not match the expected cases"
elif args.sneak:
    sneak = {name: [] for name in (
        "walk", "hold", "edge", "ceiling", "step_walk", "step_sneak", "step_low", "step_blocked", "step_full",
        "step_diagonal", "corner_diagonal",
    )}
    for name, tick, x, y, eye, body, crouch, sprint, z in re.findall(
            r"(?m)^M3_SNEAK (\w+) (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) ([\d.]+) (true|false) (true|false) (-?[\d.]+)$",
            contents):
        sneak[name].append({"tick": int(tick), "x": float(x), "y": float(y), "z": float(z), "eye": float(eye),
                            "body": float(body), "crouching": crouch == "true", "sprinting": sprint == "true"})
    passed = passed and matches_cases(first, [f"sneak_{name}" for name in sneak])
    passed = passed and all([sample["tick"] for sample in run] == list(range(75)) for run in sneak.values())
    if not passed and error is None:
        error = "Sneak samples did not cover all scenarios and ticks"
elif args.descend:
    descend_samples = {name: [] for name in (
        "shallow_shift", "deep_shift", "flight_shift", "flight_ground", "flight_ceiling",
    )}
    for name, tick, x, y, eye, crouch, flying in re.findall(
            r"(?m)^M3_DESCEND (\w+) (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) (true|false) (true|false)$",
            contents):
        descend_samples[name].append({"tick": int(tick), "x": float(x), "y": float(y), "eye": float(eye),
                                      "crouching": crouch == "true", "flying": flying == "true"})
    swim_samples = {name: [] for name in (
        "swim", "crawl", "surface_look", "surface_jump", "bank_open", "bank_low", "bank_entry",
    )}
    for name, tick, x, y, eye, body, pose, swimming, eye_wet in re.findall(
            r"(?m)^M3_SWIM (\w+) (\d+) (-?[\d.]+) (-?[\d.]+) ([\d.]+) ([\d.]+) (\w+) (true|false) (true|false)$",
            contents):
        swim_samples[name].append({"tick": int(tick), "x": float(x), "y": float(y), "eye": float(eye),
                                   "body": float(body), "pose": pose, "swimming": swimming == "true",
                                   "eye_wet": eye_wet == "true"})
    passed = passed and matches_cases(first, [f"movement_{name}" for name in descend_samples]
                                     + [f"movement_tunnel_{name}" for name in swim_samples])
    passed = passed and all([sample["tick"] for sample in run] == list(range(25))
                            for run in descend_samples.values())
    passed = passed and all([sample["tick"] for sample in run] == list(range(60))
                            for run in swim_samples.values())
    if not passed and error is None:
        error = "Shift movement samples did not match the scenarios"
elif args.movement:
    movement = {name: [] for name in ("sprint", "wade", "rise", "sink", "surface")}
    for name, tick, x, y, sprint in re.findall(
            r"(?m)^M1_MOVE (\w+) (\d+) (-?[\d.]+) (-?[\d.]+) (true|false)$", contents):
        movement[name].append({"tick": int(tick), "x": float(x), "y": float(y), "sprint": sprint == "true"})
    passed = passed and matches_cases(first, [f"movement_{name}" for name in movement])
    passed = passed and all([sample["tick"] for sample in run] == list(range(25))
                            for run in movement.values())
    if not passed and error is None:
        error = "Movement samples did not match the scenarios"
elif args.redstone:
    redstone = [(phase, int(tick), int(mask)) for phase, tick, mask in re.findall(
        r"(?m)\bM3_REDSTONE (decay|repower) (\d+) (\d+)$", contents)]
    expected_redstone = [("decay", tick, 1 if tick < 4 else 0) for tick in range(6)]
    expected_redstone += [("repower", tick, 1) for tick in range(1, 6)]
    passed = passed and redstone == expected_redstone and matches_cases(first, [
        "redstone_power_on", *(f"redstone_{phase}_{tick}" for phase, tick, _ in expected_redstone),
    ])
    if passed:
        restart, _ = launch(vm_args + ["-Drustcraft.m3.redstoneRestart=true"] + client_args,
                            out / "restart.log")
        passed = (restart["status"] == "passed" and matches_cases(restart, ["redstone_reopened"])
                  and restart["pid"] != first["pid"] and world_after_first_exit != world_before)
    if not passed and error is None:
        error = restart.get("error") or "Redstone ticks or independent reopen failed"
elif args.redstone_wire:
    def wire_samples(log):
        return {name: values.split() for name, values in re.findall(r"\bM3_WIRE (\w+) (.+)", log)}

    wire = wire_samples(contents)
    names = [
        "line", "line_side", "line_relay", "broken", "broken_lamps", "dual", "ring",
        "ring_removed", "step", "step_top", "step_blocked", "step_blocked_top", "unsupported",
    ]
    passed = passed and list(wire) == names and matches_cases(first, ["wire_sampled"])
    if passed:
        restart, restart_contents = launch(vm_args + ["-Drustcraft.m3.redstoneRestart=true"] + client_args,
                                          out / "restart.log")
        reopened = wire_samples(restart_contents)
        passed = (restart["status"] == "passed" and matches_cases(restart, ["wire_reopened"])
                  and reopened == {"reopened": wire["dual"]}
                  and restart["pid"] != first["pid"] and world_after_first_exit != world_before)
    if not passed and error is None:
        error = restart.get("error") or "Redstone wire scenarios or independent reopen failed"
elif args.redstone_lever:
    def interaction_samples(log):
        return {name: values.split() for name, values in re.findall(r"\bM3_(?:LEVER|WIRE) (\w+) (.+)", log)}

    lever = interaction_samples(contents)
    passed = (passed and matches_cases(first, ["lever_sampled"])
              and list(lever) == ["off", "on", "unsupported", "elapsed", "checkpoint", "cross", "dot", "dot_elapsed"])
    if passed:
        restart, restart_contents = launch(vm_args + ["-Drustcraft.m3.redstoneRestart=true"] + client_args,
                                          out / "restart.log")
        passed = (restart["status"] == "passed" and matches_cases(restart, ["lever_reopened"])
                  and interaction_samples(restart_contents) == {
                      "reopened": lever["checkpoint"], "dot_reopened": lever["dot_elapsed"],
                  }
                  and restart["pid"] != first["pid"] and world_after_first_exit != world_before)
    if not passed and error is None:
        error = restart.get("error") or "Lever or wire interaction samples did not match on restart"
elif args.redstone_repeater:
    def repeater_samples(log, phase):
        return {tick: values.split() for tick, values in re.findall(
            rf"(?m)\bM3_REPEATER {phase} (\d+) (.+)$", log)}

    repeater = repeater_samples(contents, "run")
    repeater_resume = {}
    repeater_startup_ticks = None
    passed = (passed and matches_cases(first, ["repeater_cycle", "repeater_sampled"])
              and list(repeater) == [str(tick) for tick in range(26)])
    if passed:
        restart, restart_contents = launch(vm_args + ["-Drustcraft.m3.redstoneRestart=true"] + client_args,
                                          out / "restart.log")
        repeater_resume = repeater_samples(restart_contents, "resume")
        save_time = re.search(r"\bM3_REPEATER_TIME saved (\d+)", contents)
        open_time = re.search(r"\bM3_REPEATER_TIME resume (\d+)", restart_contents)
        if save_time and open_time:
            repeater_startup_ticks = int(open_time[1]) - int(save_time[1])
        passed = (restart["status"] == "passed" and matches_cases(restart, ["repeater_resumed"])
                  and list(repeater_resume) == [str(tick) for tick in range(9)]
                  and repeater_startup_ticks is not None and repeater_startup_ticks >= 0
                  and restart["pid"] != first["pid"] and world_after_first_exit != world_before)
    if not passed and error is None:
        error = restart.get("error") or "Repeater timeline or restart samples were incomplete"
elif args.redstone_torch:
    torch = {tick: values.split() for tick, values in re.findall(r"(?m)\bM3_TORCH (\d+) (.+)$", contents)}
    passed = passed and matches_cases(first, ["torch_sampled"]) and list(torch) == [
        str(tick) for tick in range(197)]
    if not passed and error is None:
        error = "Redstone torch timeline was incomplete"
elif args.redstone_comparator:
    comparator = {tick: values.split() for tick, values in re.findall(
        r"(?m)\bM3_COMPARATOR (\d+) (.+)$", contents)}
    passed = passed and matches_cases(first, ["comparator_sampled"]) and list(comparator) == [
        str(tick) for tick in range(27)]
    if not passed and error is None:
        error = "Comparator timeline was incomplete"
elif args.piston_push:
    piston_push = re.findall(r"(?m)\bM3_PISTON_PUSH (\w+) (\d+) (.+)$", contents)
    expected = [(scene, str(tick)) for scene in ("east", "wall", "up", "side", "pull") for tick in range(12)]
    passed = passed and matches_cases(first, ["piston_push_sampled"]) and [row[:2] for row in piston_push] == expected
    if not passed and error is None:
        error = "Piston player collision timeline did not complete"
elif args.piston_adhesion:
    adhesion = re.findall(r"(?m)\bM3_ADHESION (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["adhesion_sampled"]) and [int(tick) for tick, _ in adhesion] == list(range(11))
    if not passed and error is None:
        error = "Piston adhesion timeline did not complete"
elif args.pistons:
    pistons = re.findall(r"(?m)\bM3_PISTON (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["pistons_sampled"]) and [int(row[0]) for row in pistons] == list(range(15))
    if not passed and error is None:
        error = "Piston timeline did not complete"
elif args.observer:
    observers = re.findall(r"(?m)\bM3_OBSERVER (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["observer_sampled"]) and [int(row[0]) for row in observers] == list(range(21))
    if not passed and error is None:
        error = "Observer timeline did not complete"
elif args.plates:
    plates = re.findall(r"(?m)\bM3_PLATE (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["plates_sampled"]) and [int(row[0]) for row in plates] == list(range(29))
    if not passed and error is None:
        error = "Pressure plate timeline did not complete"
elif args.buttons:
    buttons = re.findall(r"(?m)\bM3_BUTTON (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["buttons_sampled"]) and [int(row[0]) for row in buttons] == list(range(36))
    if not passed and error is None:
        error = "Button pulse timeline did not complete"
elif args.dispenser_buckets:
    buckets = re.findall(r"(?m)\bM3_BUCKET (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["dispenser_buckets_sampled"]) and [int(tick) for tick, _ in buckets] == list(range(15))
    if not passed and error is None:
        error = "Dispenser bucket timeline did not complete"
elif args.player_chest_water:
    passed = passed and matches_cases(first, [
        "player_chest_water_support_hit", "player_chest_in_water", "player_chest_water_placed",
        "player_chest_water_open", "player_chest_water_drained", "player_chest_water_creative_inventory",
        "player_chest_water_refill_hit", "player_chest_water_sneak_pour",
        "player_chest_water_pour_keeps_chest_dry",
    ])
    if not passed and error is None:
        error = "Player chest water interaction did not complete"
elif args.chest_flow:
    chest_flow = re.findall(r"(?m)\bM3_CHESTFLOW (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["chest_flow_sampled"]) and [int(tick) for tick, _ in chest_flow] == list(range(27))
    if not passed and error is None:
        error = "Chest flow timeline did not complete"
elif args.waterlogged_chests:
    waterlogged = re.findall(r"(?m)\bM3_WATERLOGGED (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["waterlogged_chests_sampled"]) and [int(tick) for tick, _ in waterlogged] == list(range(15))
    if not passed and error is None:
        error = "Waterlogged chest timeline did not complete"
elif args.arrow_pickup:
    arrow_release = re.findall(r"(?m)\bM3_ARROW_RELEASE (\d+) (.+)$", contents)
    passed = (passed and matches_cases(first, ["arrow_dispenser_visible", "arrow_dispenser_hit", "arrow_loaded_via_menu",
              "arrow_wall_lodged", "arrow_recovered_via_player"])
              and [int(tick) for tick, _ in arrow_release] == list(range(13)))
    if not passed and error is None:
        error = "Arrow release and pickup did not complete"
elif args.compost_hoppers:
    compost_hopper_rows = re.findall(r"(?m)\bM3_COMPOST_HOPPERS (\d+) (\d+) (\d+) (\d+) (.+)$", contents)
    sampled_ticks = [0, 1, 2, 3, 8, 9, 10, 11, 12, 16, 19, 20, 21, 22, 23, 24, 25, 26, 28, 32, 36]
    passed = (passed and matches_cases(first, ["compost_hopper_timeline"])
              and [(int(tick), int(lane)) for tick, lane, *_ in compost_hopper_rows]
              == [(tick, lane) for tick in sampled_ticks for lane in range(5)])
    if not passed and error is None:
        error = "Composter hopper measurements did not complete"
elif args.leaves:
    passed = passed and matches_cases(first, [
        "leaves_dry_placement", "leaves_wet_placement", "leaves_supported",
        "leaves_decay", "leaves_persistent", "leaves_water_retained", "leaves_branch_recovered",
    ])
    if not passed and error is None:
        error = "Leaf measurements did not complete"
elif args.cow:
    passed = passed and matches_cases(first, ["cow_spawn_floor", "cow_shape", "cow_wheat_approach",
        "cow_milk_1", "cow_milk_3", "cow_milk_full", "cow_milk_creative", "cow_milk_baby"])
    passed = passed and (out / "cow.png").is_file()
    if not passed and error is None:
        error = "Cow observations or capture are missing"
elif args.cow_feeding:
    passed = passed and matches_cases(first, ["cow_feed_survival", "cow_feed_repeat", "cow_feed_creative",
        "cow_breeding", "cow_calf_age", "cow_feed_cooldown", "cow_feed_calf"])
    if not passed and error is None:
        error = "Cow feeding or breeding observations are missing"
elif args.milk_drink:
    passed = passed and matches_cases(first, ["milk_start", "milk_before_finish", "milk_release",
        "milk_survival_start", "milk_survival_finish", "milk_creative_start", "milk_creative_finish", "milk_sound_ticks"])
    if not passed and error is None:
        error = "Milk drinking observations are missing"
elif args.potion_drink:
    passed = passed and matches_cases(first, ["potion_brew_pending", "potion_brew_awkward", "potion_brew_swiftness",
        "potion_full_hunger_start", "potion_pending", "potion_interruption", "potion_survival_finish", "potion_creative_finish"])
    if not passed and error is None:
        error = "Potion brewing or drinking observations are missing"
elif args.potion_pose:
    filenames = [f"potion-{view}-{pose}.png" for view in ("back", "front") for pose in ("rest", "raised")]
    passed = passed and matches_cases(first, ["potion_pose_back", "potion_pose_front"])
    passed = passed and all((out / name).is_file() for name in filenames)
    if not passed and error is None:
        error = "Third-person potion observations or captures are missing"
elif args.water_bottle:
    passed = passed and matches_cases(first, ["craft_glass_bottle", "bottle_single_source", "bottle_stack_source",
        "bottle_full_inventory", "bottle_rejects_flowing", "bottle_waterlogged_source", "bottle_creative_source",
        "bottle_cauldron_draw", "bottle_cauldron_pour", "bottle_cauldron_full", "bottle_drink_water"])
    if not passed and error is None:
        error = "Water bottle observations are missing"
elif args.brewing_stand:
    passed = passed and matches_cases(first, ["brew_start", "brew_checkpoint", "brew_three", "brew_cancel", "brew_restart", "brew_slowness"])
    if not passed and error is None:
        error = "Brewing stand observations are missing"
elif args.brewing_comparator:
    passed = passed and matches_cases(first, ["brew_analog_empty", "brew_analog_empty_bottle", "brew_analog_one_potion",
        "brew_analog_three_potions", "brew_analog_full", "brew_analog_ignores_stored_fuel", "brew_analog_completion"])
    if not passed and error is None:
        error = "Brewing comparator observations are missing"
elif args.brewing_hoppers:
    passed = passed and matches_cases(first, ["brew_hopper_top", "brew_hopper_side", "brew_hopper_fuel",
        "brew_hopper_bottom", "brew_hopper_bottom_ingredient_protected", "brew_hopper_bottom_insert", "brew_hopper_top_powder"])
    if not passed and error is None:
        error = "Brewing hopper observations are missing"
elif args.blaze_powder_brewing:
    passed = passed and matches_cases(first, ["blaze_powder_brew_start", "blaze_powder_mixed_brew",
        "blaze_powder_mundane_drink", "blaze_powder_strength_drink"])
    if not passed and error is None:
        error = "Blaze Powder brewing observations are missing"
elif args.effect_command:
    passed = passed and matches_cases(first, ["effect_permission", "effect_defaults", "effect_hidden",
        "effect_bounds", "effect_clear_single", "effect_infinite", "effect_clear_all"])
    passed = passed and (out / "effect-hud.png").is_file()
    if not passed and error is None:
        error = "Effect command observations or capture are missing"
elif args.effect_layers:
    passed = passed and matches_cases(first, ["layer_override", "layer_last_strong_tick", "layer_restore",
        "layer_weaker_queued", "layer_third_restored", "layer_same_level_extend", "layer_covered_expired",
        "layer_equal_duration", "layer_restore_infinite"])
    if not passed and error is None:
        error = "Effect layer observations are missing"
elif args.furnace_light:
    passed = passed and matches_cases(first, [f"furnace_light_{tick}" for tick in (0, 1, 25, 50, 51, 100, 101)])
    if not passed and error is None:
        error = "Furnace light observations did not complete"
elif args.lamp_light:
    passed = passed and matches_cases(first, [
        f"lamp_light_{stage}" for stage in ("dark", "lamp", "stone", "glass", "both", "torch", "off")])
    if not passed and error is None:
        error = "Lamp and torch observations did not match the expected cases"
elif args.sky_light:
    passed = passed and matches_cases(first,
        [f"sky_light_{stage}" for stage in ("sealed", "open", "glass", "resealed")]
        + [f"sky_material_{material}" for material in ("bottom_slab", "top_slab", "double_slab", "leaves", "water")]
        + [f"slab_light_{pair}" for pair in ("bottom_bottom", "bottom_top", "top_bottom", "top_top")])
    if not passed and error is None:
        error = "Sky light observations did not match the expected cases"
elif args.water_sky:
    ticks = [tick for tick in range(56) if tick % 5 <= 1]
    passed = passed and matches_cases(first, [f"water_sky_{tick}" for tick in ticks])
    if not passed and error is None:
        error = "Water and skylight observations did not complete"
elif args.slab_surface:
    slab_frames = tuple(f"{name}.png" for name in ("bottom_dark", "bottom_lit", "bottom_dark_again", "top_lit", "top_dark"))
    passed = passed and matches_cases(first, [f"slab_surface_{Path(name).stem}" for name in slab_frames])
    passed = passed and all((out / name).is_file() for name in slab_frames)
    if not passed and error is None:
        error = "Slab surface observations or captures are missing"
elif args.deepslate:
    passed = passed and matches_cases(first,
        [f"deepslate_axis_{face}" for face in ("east", "west", "up", "down", "south", "north")]
        + [f"deepslate_cook_{tick}_{lane}" for tick in (199, 200, 1999, 2000) for lane in range(2)]
        + ["deepslate_take_first", "deepslate_take_second"])
    if not passed and error is None:
        error = "Deepslate observations did not match the expected cases"
elif args.deep_world:
    passed = passed and matches_cases(first, ["deep_world_bounds", "deep_world_floor"]
        + [f"deep_mine_{tier}_{block}" for tier in range(3) for block in range(4)]
        + ["craft_deep_pickaxe", "craft_deep_furnace"]
        + [f"deep_smelt_{tick}_{lane}" for tick in (99, 100, 199, 200, 399, 400) for lane in range(2)])
    if not passed and error is None:
        error = "Deep world observations did not match the expected cases"
elif args.iron_pickaxe:
    blast_rows = re.findall(r"(?m)\bM3_BLAST (\d+) (\d+) (true|false) (.+)$", contents)
    passed = passed and matches_cases(first, ["craft_iron_pickaxe", "redstone_ore_lit_on_attack", "redstone_ore_unlit_after_random_tick",
        "redstone_ore_sneak_step", "redstone_ore_normal_step", "redstone_ore_empty_hand_use",
        "redstone_ore_use_allows_placement", *(
        name for tier in range(1, 4) for name in [
            *(f"pickaxe_{tier}_{block}" for block in ("stone", "iron_ore", "redstone_block", "redstone_ore")),
            f"redstone_ore_xp_{tier}",
        ]
    ), "iron_pickaxe_last_use", *(f"redstone_ore_smelt_{tick}" for tick in (199, 200, 1999, 2000)),
        "redstone_ore_smelt_collect", "redstone_ore_smelt_no_duplicate",
        *(f"ore_block_light_{kind}{stage}" for kind in ("", "dynamic_")
          for stage in ("air", "stone", "glass", "unlit")), "craft_blast_furnace_recipe",
        "blast_furnace_collect", "blast_furnace_no_duplicate"])
    blast_ticks = [1, 49, 50, 99, 100, 101, 199, 200, 201, 799, 800, 801, 1599, 1600, 1601, 1999, 2000]
    passed = passed and [(int(tick), int(lane)) for tick, lane, *_ in blast_rows] == [
        (tick, lane) for tick in blast_ticks for lane in range(7)
    ]
    if not passed and error is None:
        error = "Iron pickaxe measurements did not complete"
elif args.iron_shears:
    passed = passed and matches_cases(first, [
        "iron_wood_pick", "iron_stone_pick", "iron_smelt_199", "iron_smelt_200",
        "iron_smelt_399", "iron_smelt_400", "craft_shears", "craft_shears_mirror",
        "shears_oak_leaves", "shears_yellow_poplar_leaves",
        "shears_orange_poplar_leaves", "shears_red_poplar_leaves",
    ])
    if not passed and error is None:
        error = "Iron and shears measurements did not complete"
elif args.poplar:
    passed = passed and matches_cases(first, [
        "poplar_bare_hand_loot", "poplar_shears", "craft_poplar_planks",
        "poplar_sapling_placed", "poplar_sapling_blocked", "poplar_sapling_tree", "poplar_canopy_colors",
    ])
    if not passed and error is None:
        error = "Poplar measurements did not complete"
elif args.oak_growth:
    passed = passed and matches_cases(first, [
        "oak_growth_placed", "oak_growth_blocked", "oak_growth_tree",
        "oak_growth_random_stage", "oak_growth_random_tree",
    ])
    if not passed and error is None:
        error = "Oak sapling growth measurements did not complete"
elif args.oak_loot:
    passed = passed and matches_cases(first, [
        "oak_bare_hand_loot", "oak_shears", "oak_poplar_no_apple", "craft_oak_planks",
    ])
    if not passed and error is None:
        error = "Oak and poplar loot measurements did not complete"
elif args.grass_bone_meal:
    passed = passed and matches_cases(first, [
        "grass_meal_blocked", "grass_meal_growth", "grass_meal_tall", "grass_meal_particles",
    ])
    if not passed and error is None:
        error = "Grass bone meal measurements did not complete"
elif args.bone_meal:
    passed = passed and matches_cases(first, [
        "craft_bone_meal", "craft_poplar_slab", "craft_composter", "compost_refuses_stone",
        "compost_seed_first", "compost_seed_layers", "compost_waiting", "bone_meal_wheat",
        "bone_meal_mature", "compost_tick_19", "compost_tick_20", "compost_extract",
    ])
    if not passed and error is None:
        error = "Composter and bone meal measurements did not complete"
elif args.farmland_trample:
    passed = passed and matches_cases(first, [f"trample_{case}" for case in
        ("short", "jump_range", "high", "no_damage", "creative", "mature")])
    if not passed and error is None:
        error = "Farmland landing measurements did not complete"
elif args.sugar_cane:
    passed = passed and matches_cases(first, ["cane_dry_rejected", "cane_plant", "cane_age", "cane_grow",
        "cane_height", "cane_loot", "cane_bone_meal", "cane_support_lost", "craft_cane_sugar"])
    if not passed and error is None:
        error = "Sugar cane observations did not complete"
elif args.fermented_eye:
    passed = passed and matches_cases(first, ["craft_fermented_eye_first", "craft_fermented_eye_permuted",
        "fermented_eye_reject_red_mushroom", "fermented_eye_reject_air", "fermented_eye_reject_sugar",
        "brown_mushroom_loot"])
    if not passed and error is None:
        error = "Fermented spider eye observations did not complete"
elif args.blaze:
    passed = passed and matches_cases(first, ["blaze_attributes", "blaze_elemental",
        "blaze_loot_environment", "blaze_loot_player", "craft_blaze_powder", "blaze_fireball_damage"])
    if not passed and error is None:
        error = "Blaze behavior observations did not complete"
elif args.spider:
    passed = passed and matches_cases(first, ["spider_dimensions", "spider_melee", "spider_loot_environment", "spider_loot_player"])
    if not passed and error is None:
        error = "Spider observations did not complete"
elif args.flint:
    passed = passed and matches_cases(first, ["gravel_loot_hand", "gravel_loot_shovel",
        "craft_flint_steel_first", "craft_flint_steel_permuted", "flint_steel_extras_rejected",
        "flint_steel_durability", "gravel_fell", "gravel_landed"])
    if not passed and error is None:
        error = "Gravel and flint observations did not complete"
elif args.lava:
    passed = passed and matches_cases(first, ["obsidian_tools", "lava_source_side", "lava_source_top",
        "lava_flow_side", "lava_falls_into_water", "lava_above_stone_retained"])
    if not passed and error is None:
        error = "Lava mixing observations did not complete"
elif args.diamond:
    passed = passed and matches_cases(first, ["craft_diamond_pickaxe", "diamond_stone_diamond_ore",
        "diamond_iron_diamond_ore", "diamond_iron_deepslate_diamond_ore", "diamond_iron_obsidian",
        "diamond_diamond_obsidian", "diamond_last_use"])
    if not passed and error is None:
        error = "Diamond mining observations did not complete"
elif args.portal:
    passed = passed and matches_cases(first, ["portal_x", "portal_optional_corner", "portal_break",
        "portal_z", "portal_small", "portal_maximum", "portal_too_wide", "portal_last_use"])
    if not passed and error is None:
        error = "Portal observations did not complete"
elif args.portal_travel:
    passed = passed and matches_cases(first, [
        "travel_lit", "travel_no_prior_destination", "travel_survival_wait", "travel_survival_arrival",
        "travel_cooldown_inside", "travel_cooldown_expired", "travel_creative_return",
        "travel_existing_destination", "travel_search_nether", "travel_search_overworld",
    ])
    if passed:
        restart, _ = launch(vm_args + ["-Drustcraft.m3.portalTravelRestart=true"] + client_args,
                            out / "restart.log")
        passed = (restart["status"] == "passed" and matches_cases(restart, ["travel_reopened"])
                  and restart["pid"] != first["pid"] and world_after_first_exit != world_before)
    if not passed and error is None:
        error = restart.get("error") or "Nether travel observations or independent reopen did not complete"
elif args.nether_wart:
    passed = passed and matches_cases(first, [
        "wart_wrong_floor", "wart_plant", "wart_growth", "wart_young_loot", "wart_mature_loot",
        "wart_no_bone_meal", "wart_soul_sand_physics", "wart_lost_support",
    ])
    if not passed and error is None:
        error = "Nether wart behavior measurements did not complete"
elif args.wheat:
    passed = passed and matches_cases(first, [
        "wheat_till", "wheat_plant", "wheat_hydrate", "wheat_dry_planted",
        "wheat_young_loot", "wheat_growth", "wheat_mature_loot", "wheat_empty_dry",
        "craft_wood_hoe", "craft_bread",
    ])
    if not passed and error is None:
        error = "Wheat behavior measurements did not complete"
elif args.hunger:
    hunger_rows = re.findall(r"(?m)\bM3_HUNGER (\w+) (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) (\d+)$", contents)
    passed = passed and len(hunger_rows) == 21 and matches_cases(first, [
        "food_stats_bread", "food_consumed_bread", "food_stats_apple",
        "food_consumed_apple", "food_full_rejected", "food_particles_bread", "food_particles_apple",
    ])
    if not passed and error is None:
        error = "Hunger and food measurements did not complete"
elif args.furnace_experience:
    passed = passed and matches_cases(first, [
        "furnace_xp_nine_automatic_products", "furnace_xp_no_automatic_payment",
        "furnace_xp_partial_take", "furnace_xp_no_duplicate_payment",
        "furnace_xp_manual_after_automation", "furnace_xp_ten_automatic_products",
        "furnace_xp_break_payment",
    ])
    if not passed and error is None:
        error = "Furnace experience oracle did not pass"
elif args.furnace_hoppers:
    furnace_hopper_rows = re.findall(r"(?m)\bM3_FURNACE_HOPPERS (\d+) (\d+) (true|false) (.+)$", contents)
    blast_hopper_rows = re.findall(r"(?m)\bM3_BLAST_HOPPERS (\d+) (\d+) (true|false) (\d+) (.+)$", contents)
    furnace_hopper_ticks = [0, 1, 2, 8, 9, 10, 16, 17, 18, 24, 25, 26, 99, 199, 200, 201, 202, 210, 211, 219]
    blast_hopper_ticks = [0, 1, 2, 3, 4, 8, 9, 10, 11, 16, 17, 18, 19, 26, 97, 98, 99, 100,
                          101, 102, 103, 108, 109, 110, 111, 198, 199, 200, 201, 202, 203, 208, 209, 210, 211, 219]
    passed = (passed and matches_cases(first, ["furnace_hopper_timeline", "blast_hopper_timeline"])
              and [(int(tick), int(lane)) for tick, lane, _, _ in furnace_hopper_rows]
              == [(tick, lane) for tick in furnace_hopper_ticks for lane in range(6)]
              and [(int(tick), int(lane)) for tick, lane, *_ in blast_hopper_rows]
              == [(tick, lane) for tick in blast_hopper_ticks for lane in range(6)])
    if not passed and error is None:
        error = "Furnace and hopper timeline did not complete"
elif args.furnace:
    furnace_rows = re.findall(r"(?m)\bM3_FURNACE (\d+) (\d+) (true|false) (.+)$", contents)
    furnace_ticks = [0, 1, 100, 199, 200, 201, 299, 300, 301, 399, 400, 401]
    passed = (passed and matches_cases(first, ["furnace_timeline"])
              and [(int(tick), int(lane)) for tick, lane, _, _ in furnace_rows]
              == [(tick, lane) for tick in furnace_ticks for lane in range(4)])
    if not passed and error is None:
        error = "Furnace timeline did not complete"
elif args.crafting:
    crafting_tools = re.findall(r"(?m)\bM3_CRAFT_TOOL (\w+) (\d+) ([\d.]+) (true|false)$", contents)
    passed = (passed and matches_cases(first, ["craft_planks", "craft_sticks", "craft_table",
                                              "craft_wood_pickaxe", "craft_stone_pickaxe"])
              and [row[0] for row in crafting_tools] == ["wooden_pickaxe", "stone_pickaxe"])
    if not passed and error is None:
        error = "Crafting and pickaxe reference did not complete"
elif args.survival_mining:
    mining = re.findall(r"(?m)\bM3_SURVIVAL_MINE (\w+) (\d+) ([\d.]+) (\S+)$", contents)
    blocks = ["dirt", "grass_block", "sand", "poplar_log", "stone", "glass"]
    names = [f"mining_{check}_{block}" for block in blocks for check in ("ready", "hit", "removed")]
    passed = (passed and matches_cases(first, names + ["survival_place_hit", "survival_dirt_placed",
                                                      "survival_place_consumed"])
              and [row[0] for row in mining] == blocks)
    if not passed and error is None:
        error = "Survival mining or placement did not complete"
elif args.snowballs:
    snowballs = re.findall(r"(?m)\bM3_SNOWBALL (\d+) (.+)$", contents)
    passed = (passed and matches_cases(first, ["snowballs_sampled"])
              and [int(tick) for tick, _ in snowballs] == list(range(27))
              and all(len(row.split()) == 6 for _, row in snowballs))
    if not passed and error is None:
        error = "Snowball timeline did not complete"
elif args.arrow_plates:
    arrow_plates = re.findall(r"(?m)\bM3_ARROW_PLATE (\d+) (.+)$", contents)
    passed = (passed and matches_cases(first, ["arrow_plates_sampled"])
              and [int(tick) for tick, _ in arrow_plates] == list(range(27))
              and all(len(row.split()) == 12 for _, row in arrow_plates))
    if not passed and error is None:
        error = "Arrow and pressure plate timeline did not complete"
elif args.dispenser_arrows:
    arrows = re.findall(r"(?m)\bM3_ARROW (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["dispenser_arrows_sampled"]) and [int(tick) for tick, _ in arrows] == list(range(15))
    if not passed and error is None:
        error = "Dispenser arrow timeline did not complete"
elif args.ejectors:
    ejectors = re.findall(r"(?m)\bM3_EJECTOR (\d+) (.+)$", contents)
    passed = passed and matches_cases(first, ["ejectors_sampled"]) and [int(tick) for tick, _ in ejectors] == list(range(20))
    if not passed and error is None:
        error = "Dispenser and dropper timeline did not complete"
elif args.hopper:
    hopper = re.findall(r"(?m)\bM3_HOPPER (\d+) (\d+) (\d+) (\d+) (true|false)", contents)
    passed = passed and matches_cases(first, ["hopper_sampled"]) and [int(row[0]) for row in hopper] == list(range(36))
    if not passed and error is None:
        error = "Hopper transfer timeline did not complete"
elif args.double_chest:
    passed = passed and matches_cases(first, [
        "double_first_support", "double_second_support", "double_pair", "double_signal",
        "double_open_hit", "double_slot_order", "double_blocked", "double_blocked_signal", "double_split",
    ]) and (out / "double-chest.png").is_file()
    if not passed and error is None:
        error = "Double chest case did not complete"
elif args.chest_drops:
    passed = passed and matches_cases(first, [
        "chest_drop_support_hit", "chest_drop_hit", "chest_drop_contents", "chest_drop_totals_after_pickup", "chest_drop_pickup",
    ])
    if not passed and error is None:
        error = "Chest drop or pickup did not complete"
elif args.chest_menu:
    passed = passed and matches_cases(first, [
        "chest_support_hit", "chest_placed_west", "chest_hit", "chest_opened", "chest_menu_split",
        "chest_menu_return", "chest_menu_blocked",
    ]) and (out / "chest.png").is_file()
    if not passed and error is None:
        error = "Chest interactions or screenshot did not complete"
elif args.chest_signal:
    chest = {tick: list(map(int, values.split())) for tick, values in re.findall(
        r"(?m)\bM3_CHEST (\d+) (.+)$", contents)}
    passed = passed and matches_cases(first, ["chest_signal_sampled"]) and list(chest) == [
        str(tick) for tick in range(28)] and all(len(values) == 6 for values in chest.values())
    if not passed and error is None:
        error = "Chest signal timeline was incomplete"
elif args.redstone_visual:
    passed = passed and matches_cases(first, [f"redstone_visual_{name}" for name in ("floor", "wall", "repeater")])
    if not passed and error is None:
        error = "Redstone picture capture failed"
elif args.inventory_reference:
    passed = passed and matches_cases(first, ["inventory_hotbar_0", "inventory_hotbar_1", "inventory_creative"])
    if not passed and error is None:
        error = "The inventory references did not capture all three screens"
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
        ["--movement"] if args.movement else
        ["--descend"] if args.descend else
        ["--sneak"] if args.sneak else
        ["--sneak-use"] if args.sneak_use else
        ["--sneak-toggle"] if args.sneak_toggle else
        ["--redstone"] if args.redstone else
        ["--redstone-wire"] if args.redstone_wire else
        ["--redstone-lever"] if args.redstone_lever else
        ["--redstone-repeater"] if args.redstone_repeater else
        ["--redstone-torch"] if args.redstone_torch else
        ["--redstone-visual"] if args.redstone_visual else
        ["--redstone-comparator"] if args.redstone_comparator else
        ["--chest-signal"] if args.chest_signal else
        ["--chest-menu"] if args.chest_menu else
        ["--chest-drops"] if args.chest_drops else
        ["--double-chest"] if args.double_chest else
        ["--hopper"] if args.hopper else
        ["--ejectors"] if args.ejectors else
        ["--dispenser-arrows"] if args.dispenser_arrows else
        ["--arrow-pickup"] if args.arrow_pickup else
        ["--arrow-plates"] if args.arrow_plates else
        ["--snowballs"] if args.snowballs else
        ["--survival-mining"] if args.survival_mining else
        ["--crafting"] if args.crafting else
        ["--wheat"] if args.wheat else
        ["--sugar-cane"] if args.sugar_cane else
        ["--nether-wart"] if args.nether_wart else
        ["--fermented-eye"] if args.fermented_eye else
        ["--spider"] if args.spider else
        ["--blaze"] if args.blaze else
        ["--flint"] if args.flint else
        ["--lava"] if args.lava else
        ["--diamond"] if args.diamond else
        ["--portal"] if args.portal else
        ["--portal-travel"] if args.portal_travel else
        ["--farmland-trample"] if args.farmland_trample else
        ["--bone-meal"] if args.bone_meal else
        ["--grass-bone-meal"] if args.grass_bone_meal else
        ["--oak-loot"] if args.oak_loot else
        ["--iron-shears"] if args.iron_shears else
        ["--iron-pickaxe"] if args.iron_pickaxe else
        ["--deep-world"] if args.deep_world else
        ["--deepslate"] if args.deepslate else
        ["--sky-light"] if args.sky_light else
        ["--slab-surface"] if args.slab_surface else
        ["--water-sky"] if args.water_sky else
        ["--lamp-light"] if args.lamp_light else
        ["--furnace-light"] if args.furnace_light else
        ["--cow"] if args.cow else
        ["--cow-feeding"] if args.cow_feeding else
        ["--milk-drink"] if args.milk_drink else
        ["--potion-drink"] if args.potion_drink else
        ["--potion-pose"] if args.potion_pose else
        ["--water-bottle"] if args.water_bottle else
        ["--brewing-stand"] if args.brewing_stand else
        ["--brewing-comparator"] if args.brewing_comparator else
        ["--brewing-hoppers"] if args.brewing_hoppers else
        ["--blaze-powder-brewing"] if args.blaze_powder_brewing else
        ["--effect-command"] if args.effect_command else
        ["--effect-layers"] if args.effect_layers else
        ["--poplar"] if args.poplar else
        ["--oak-growth"] if args.oak_growth else
        ["--leaves"] if args.leaves else
        ["--compost-hoppers"] if args.compost_hoppers else
        ["--hunger"] if args.hunger else
        ["--furnace-experience"] if args.furnace_experience else
        ["--furnace-hoppers"] if args.furnace_hoppers else
        ["--furnace"] if args.furnace else
        ["--dispenser-buckets"] if args.dispenser_buckets else
        ["--waterlogged-chests"] if args.waterlogged_chests else
        ["--chest-flow"] if args.chest_flow else
        ["--player-chest-water"] if args.player_chest_water else
        ["--buttons"] if args.buttons else
        ["--plates"] if args.plates else
        ["--observer"] if args.observer else
        ["--pistons"] if args.pistons else
        ["--piston-adhesion"] if args.piston_adhesion else
        ["--piston-push"] if args.piston_push else
        ["--inventory-reference"] if args.inventory_reference else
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
if args.potion_pose:
    record["captures_sha256"] = {name: digest(out / name) for name in filenames if (out / name).is_file()}
if args.ground_jump:
    record["jump_samples"] = jumps
if args.movement:
    record["movement_samples"] = movement
if args.descend:
    record["descend_samples"] = descend_samples
    record["swim_samples"] = swim_samples
if args.sneak:
    record["sneak_samples"] = sneak
if args.redstone:
    record["redstone_samples"] = redstone
if args.redstone_wire:
    record["wire_samples"] = wire
if args.redstone_lever:
    record["lever_samples"] = lever
if args.redstone_repeater:
    record["repeater_samples"] = repeater
    record["repeater_resume"] = repeater_resume
    record["repeater_startup_ticks"] = repeater_startup_ticks
if args.redstone_torch:
    record["torch_samples"] = torch
if args.redstone_comparator:
    record["comparator_samples"] = comparator
if args.chest_drops:
    natural = re.search(r"\bM3_CHEST_NATURAL_DROPS (\d+)", contents)
    record["natural_entity_count"] = int(natural[1]) if natural else None
    record["pickup_uses_positive_control"] = record["natural_entity_count"] == 0
if args.slab_surface and passed:
    record["frame_sha256"] = {name: digest(out / name) for name in slab_frames}
if args.chest_menu and passed:
    record["frame_sha256"] = {"chest.png": digest(out / "chest.png")}
if args.chest_signal:
    record["chest_samples"] = chest
if args.piston_push:
    record["piston_push_samples"] = [[scene, int(tick), *map(float, xyz.split())] for scene, tick, xyz in piston_push]
if args.piston_adhesion:
    record["adhesion_samples"] = {tick: values.split() for tick, values in adhesion}
if args.pistons:
    record["piston_samples"] = {tick: values.split() for tick, values in pistons}
if args.observer:
    record["observer_samples"] = {tick: values.split() for tick, values in observers}
if args.plates:
    record["plate_samples"] = {tick: values.split() for tick, values in plates}
if args.buttons:
    record["button_samples"] = {tick: values.split() for tick, values in buttons}
if args.dispenser_buckets:
    record["bucket_samples"] = {tick: row.split() for tick, row in buckets}
if args.chest_flow:
    record["chest_flow_samples"] = {tick: row.split() for tick, row in chest_flow}
if args.waterlogged_chests:
    record["waterlogged_samples"] = {tick: row.split() for tick, row in waterlogged}
if args.arrow_pickup:
    record["arrow_release_samples"] = {tick: list(map(float, row.split())) for tick, row in arrow_release}
if args.arrow_plates:
    record["arrow_plate_samples"] = {tick: row.split() for tick, row in arrow_plates}
if args.snowballs:
    record["snowball_samples"] = {tick: row.split() for tick, row in snowballs}
if args.survival_mining:
    record["survival_mining"] = {block: {"ticks": int(ticks), "step": float(step), "drops": drops}
                                  for block, ticks, step, drops in mining}
if args.hunger:
    record["hunger_samples"] = [
        {"scenario": name, "tick": int(tick), "food": int(food), "saturation": float(saturation),
         "exhaustion": float(exhaustion), "health": float(health), "timer": int(timer)}
        for name, tick, food, saturation, exhaustion, health, timer in hunger_rows
    ]
if args.compost_hoppers:
    record["compost_hopper_timeline"] = [
        {"tick": int(tick), "lane": int(lane), "level": int(level), "comparator": int(signal), "slots": stacks.split()}
        for tick, lane, level, signal, stacks in compost_hopper_rows
    ]
if args.furnace_hoppers:
    record["furnace_hopper_timeline"] = [
        {"tick": int(tick), "lane": int(lane), "lit": lit == "true", "slots": stacks.split()}
        for tick, lane, lit, stacks in furnace_hopper_rows
    ]
    record["blast_hopper_timeline"] = [
        {"tick": int(tick), "lane": int(lane), "lit": lit == "true", "comparator": int(signal), "slots": stacks.split()}
        for tick, lane, lit, signal, stacks in blast_hopper_rows
    ]
if args.furnace:
    record["furnace_timeline"] = [
        {"tick": int(tick), "lane": int(lane), "lit": lit == "true", "slots": stacks.split()}
        for tick, lane, lit, stacks in furnace_rows
    ]
if args.crafting:
    record["crafting_tools"] = {item: {"durability": int(damage), "stone_speed": float(speed), "can_harvest": harvest == "true"}
                                for item, damage, speed, harvest in crafting_tools}
if args.dispenser_arrows:
    record["arrow_samples"] = {tick: row.split() for tick, row in arrows}
if args.ejectors:
    record["ejector_samples"] = {tick: row.split() for tick, row in ejectors}
if args.hopper:
    record["hopper_samples"] = hopper
if args.double_chest and passed:
    record["frame_sha256"] = {"double-chest.png": digest(out / "double-chest.png")}
if args.redstone_visual and passed:
    record["frame_sha256"] = {name: digest(out / name) for name in ("floor.png", "wall.png", "repeater.png")}
if args.inventory_reference and passed:
    record["frame_sha256"] = {name: digest(out / name) for name in ("hotbar-0.png", "hotbar-1.png", "creative.png")}
if args.hand_reference and passed:
    record["frame_sha256"] = {
        name: digest(out / f"{name}.png")
        for name in ("empty", "empty-light", "stone-light", "stone", "empty-south", "stone-south")
    }
(out / "result.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps({key: record[key] for key in ("status", "returncode", "error", "cases", "measurements")}, indent=2))
raise SystemExit(not passed)
