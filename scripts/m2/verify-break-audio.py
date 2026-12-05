"""Replay signed macOS break sounds with the matching local Java 26.3 assets."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import zlib


ROOT = Path(__file__).resolve().parents[2]
BENCHMARK = ROOT / "scripts/benchmark-macos.py"
execute = runpy.run_path(str(BENCHMARK))["execute"]


def digest(path, algorithm="sha256"):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, algorithm).hexdigest()


def assets(metadata):
    release = json.loads(metadata.read_bytes())
    asset_index = release["assetIndex"]
    directory = Path.home() / "Downloads/.minecraft/assets"
    index_path = directory / "indexes" / f'{asset_index["id"]}.json'
    if digest(index_path, "sha1") != asset_index["sha1"]:
        raise ValueError("Java asset index does not match verified version metadata")
    index = json.loads(index_path.read_bytes())["objects"]

    def asset(key):
        entry = index[key]
        path = directory / "objects" / entry["hash"][:2] / entry["hash"]
        if path.stat().st_size != entry["size"] or digest(path, "sha1") != entry["hash"]:
            raise ValueError(f"Java asset mismatch: {key}")
        return path, {"file": str(path), "sha256": digest(path), "index_sha1": entry["hash"],
                      "size": entry["size"], "version": release["id"]}

    sounds_path, definition = asset("minecraft/sounds.json")
    sounds = json.loads(sounds_path.read_bytes())
    names = ("stone", "grass", "gravel", "sand", "wood", "poplar_leaves", "red_shrub",
             "shelf_mushroom", "wool", "glass")
    events, records = {}, {}
    for name in names:
        event = f"block.{name}.break"
        variants = sounds[event]["sounds"]
        events[event] = [variant if isinstance(variant, str) else variant["name"] for variant in variants]
        for sample in events[event]:
            key = f"minecraft/sounds/{sample}.ogg"
            records[key] = asset(key)[1]
    return events, {"metadata_sha256": digest(metadata), "index_file": str(index_path),
                    "index_sha256": digest(index_path), "index_source": asset_index["url"],
                    "sound_definitions": definition, "clips": records}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("java_result", type=Path)
    parser.add_argument("java_metadata", type=Path)
    args = parser.parse_args()
    if not args.output.resolve().is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory inside dist")
    args.output.mkdir()
    subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(args.app)], check=True)
    binary = (args.app / "Contents/MacOS/rustcraft").resolve(strict=True)
    result = {
        "status": "failed", "binary_sha256": digest(binary), "source_sha256": digest(args.source_manifest),
        "java_result_sha256": digest(args.java_result), "script_sha256": digest(Path(__file__)),
    }
    try:
        java = json.loads(args.java_result.read_bytes())
        if java["status"] != "passed" or java["metadata_sha256"] != digest(args.java_metadata):
            raise ValueError("A passing Java audio run with the same metadata is required")
        events, receipt = assets(args.java_metadata)
        (args.output / "assets.json").write_text(json.dumps(receipt, indent=2) + "\n")
        stone, glass = (79, 46, 79), (77, 46, 77)
        payload = json.dumps({
            "format": 5, "seed": 42, "generator": 1,
            "pose": {"feet": [77.5, 45, 79.5], "yaw": 0, "pitch": 0, "flying": True},
            "hotbar": {"blocks": ["Air"] * 9, "selected": 0},
            "edits": [[stone, "Stone"], [glass, "Glass"]],
        }, separators=(",", ":")).encode()
        fixture = args.output / "fixture.json"
        fixture.write_bytes(f"RUSTCRAFT 5 {zlib.crc32(payload):08x}\n".encode() + payload)
        fixture_hash = digest(fixture)
        replay = args.output / "replay"
        if not execute(binary, replay, "break-audio", 4, 2, fixture, check_gpu=True,
                       expected_edits={stone: "Air", glass: "Air"}):
            raise ValueError("Packaged replay or persisted block edits failed")
        log_path = replay / "process.log"
        log = log_path.read_text()
        observed = re.findall(r"^break_audio_play id=(\d+) event=(\S+) sample=(\S+) "
                              r"pitch=([\d.]+) gain=([\d.]+) point=(.+)$", log, re.MULTILINE)
        result.update(observed=observed, replay_log_sha256=digest(log_path))
        ticks = re.findall(r"^audio_fixture_attack tick=(\d+)$", log, re.MULTILINE)
        if ticks != ["11", "31", "56"] or len(observed) != 2 or "break_audio_device" not in log:
            raise ValueError(f"Expected three attacks, two sound events and an output device: {ticks}")
        for index, (sound_id, event, sample, pitch, gain, point) in enumerate(observed):
            material, position = (("stone", stone), ("glass", glass))[index]
            java_case = next((case for case in java["cases"] if
                              case.startswith(f"M1_CASE audio_{material}_event passed ")), "")
            loaded = f"break_audio_loaded event={event} variants={len(events[event])}"
            render = re.search(rf"^break_audio_rendered id={sound_id} position_ms=(\d+)$", log, re.MULTILINE)
            if (event != f"block.{material}.break" or f"minecraft:{event}," not in java_case
                    or sample not in events[event] or (float(pitch), float(gain)) != (0.8, 1.0)
                    or json.loads(point) != list(position) or loaded not in log
                    or render is None or int(render[1]) <= 0 or f"break_audio_finished id={sound_id}" not in log):
                raise ValueError(f"Sound or Core Audio playback did not match the baseline: {observed[index]}")
        if re.search(r"^break_audio_(?:invalid|.*unavailable)", log, re.MULTILINE):
            raise ValueError("Local sound assets or output reported errors")
        reopen = args.output / "reopen"
        save = replay / "world.json"
        if not execute(binary, reopen, "static", 3, 2, save, check_gpu=True):
            raise ValueError("Independent save reopen failed")
        if fixture_hash != digest(fixture) or digest(save) != digest(reopen / "world.json"):
            raise ValueError("Fixture or reloaded save changed")
        result.update(status="passed", fixture_sha256=fixture_hash, save_sha256=digest(save),
                      reopen_sha256=digest(reopen / "world.json"), attacks=ticks,
                      asset_manifest_sha256=digest(args.output / "assets.json"))
    except (OSError, ValueError, KeyError) as error:
        result["error"] = str(error)
    (args.output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return int(result["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
