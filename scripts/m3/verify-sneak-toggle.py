"""Exercise the macOS crouch setting and placement feedback in isolated windows."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from zlib import crc32

from PIL import Image, ImageChops

shared = runpy.run_path(str(Path(__file__).with_name("verify-sneak-use.py")))
ROOT, write_fixture, protected = (shared[name] for name in ("ROOT", "write_fixture", "protected"))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("helper", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("source_manifest", type=Path)
    parser.add_argument("--include-mouse", action="store_true")
    args = parser.parse_args()
    out = args.output.resolve()
    app = args.app.resolve()
    if not out.is_relative_to(ROOT / "dist") or not app.is_relative_to(ROOT / "dist"):
        parser.error("Use a local package and a fresh output directory under dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    save = out / "world.json"
    options = save.with_suffix(".json.options.json")
    environment = {key: value for key, value in os.environ.items()
                   if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
    result = {
        "status": "failed",
        "binary_sha256": digest(binary),
        "helper_sha256": digest(args.helper),
        "reference_sha256": digest(args.reference),
        "source_manifest_sha256": digest(args.source_manifest),
        "verifier_sha256": digest(Path(__file__)),
        "protected_before": protected(),
        "cases": {},
    }

    def launch(mode, capture=False):
        values = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": mode,
                  "DYLD_INSERT_LIBRARIES": str(args.helper.resolve())}
        if capture:
            values.update(BACKPACK_QA_FRAME=str(out / "before.ppm"),
                          BACKPACK_QA_SWING=str(out / "swing.ppm"),
                          BACKPACK_QA_SETTLED=str(out / "settled.ppm"))
        log = out / f"{mode}.log"
        with log.open("wb") as stream:
            process = subprocess.run([binary], env=environment | values, stdout=stream,
                                     stderr=subprocess.STDOUT, timeout=30, check=False)
        record = {"command": [str(binary)], "environment": values, "returncode": process.returncode,
                  "log_sha256": digest(log)}
        result["cases"][mode] = record
        return record, log.read_text()

    def events(log):
        return re.findall(r"(?m)^sneak_qa_step=(\d+)$|^crouch_changed active=(true|false)$", log)

    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        java = json.loads(args.reference.read_bytes())
        assert java["status"] == "passed" and java["real_world_directory_matches"]
        write_fixture(save, "LeverWallWest", "Glass")
        result["fixture_before"] = digest(save)
        options.write_text('{"gui_scale":2}\n')
        settings, log = launch("sneak-toggle-settings")
        saved_settings = json.loads(options.read_bytes())
        settings["checks"] = {
            "settings_navigation": "screen_changed screen=controls" in log and "options_saved" in log,
            "toggle_saved": saved_settings.get("toggle_sneak") is True,
            "window_closed": settings["returncode"] == 0 and "quit reason=window saved=false" in log,
            "world_unchanged": digest(save) == result["fixture_before"],
        }
        toggle, log = launch("sneak-toggle-play", capture=True)
        seen = events(log)
        assert seen, "No crouch or window steps logged"
        placements = re.findall(r"(?m)^break_audio_play id=(\d+) event=block\.glass\.place ", log)
        header, body = save.read_bytes().split(b"\n", 1)
        state = json.loads(body)
        edits = {tuple(point): block for point, block in state["edits"]}
        toggle["checks"] = {
            "toggle_starts_and_stops": seen == [
                ("3", ""), ("", "true"), ("4", ""), ("5", ""), ("6", ""),
                ("7", ""), ("8", ""), ("9", ""), ("", "false"), ("10", ""), ("11", ""),
            ],
            "inventory_opened": "screen_changed screen=inventory" in log,
            "glass_placed_while_crouching_after_reopen": edits.get((78, 46, 79)) == "Glass"
                and edits.get((79, 46, 79)) == "LeverWallWest",
            "placement_audio_rendered": len(placements) == 1
                and f"break_audio_rendered id={placements[0]} " in log,
            "window_saved": toggle["returncode"] == 0 and "quit reason=window saved=true" in log,
            "snapshot_crc": header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode(),
        }
        with (Image.open(out / "before.ppm") as before, Image.open(out / "swing.ppm") as swing,
              Image.open(out / "settled.ppm") as settled):
            assert before.size == swing.size == settled.size
            hand_region = (swing.width // 2, swing.height * 3 // 4, swing.width, swing.height - 46)
            difference = ImageChops.difference(settled.crop(hand_region), swing.crop(hand_region))
            r, g, b = difference.split()
            nonzero = ImageChops.lighter(ImageChops.lighter(r, g), b)
            toggle["hand_region"] = hand_region
            toggle["hand_region_changed_pixels"] = nonzero.width * nonzero.height - nonzero.histogram()[0]
            toggle["checks"]["hand_region_differs_during_placement"] = toggle["hand_region_changed_pixels"] > 0
            before.save(out / "before.png")
            swing.save(out / "swing.png")
            settled.save(out / "settled.png")
        toggle["output_sha256"] = digest(save)
        write_fixture(save, "Stone", "Glass")
        options.write_text('{"gui_scale":2,"muted":true}\n')
        hold, log = launch("sneak-hold-play")
        hold["checks"] = {
            "legacy_defaults_to_hold": events(log) == [
                ("3", ""), ("", "true"), ("4", ""), ("", "false"), ("5", ""), ("6", ""),
                ("7", ""), ("8", ""), ("9", ""), ("", "true"), ("10", ""), ("", "false"), ("11", ""),
            ],
            "placement_audio_muted": "break_audio_muted event=block.glass.place" in log
                and "break_audio_play id=" not in log,
            "window_saved": hold["returncode"] == 0 and "quit reason=window saved=true" in log,
        }
        if args.include_mouse:
            reference_cases = {
                "sneak_toggle_mouse_after_release", "sneak_toggle_mouse_menu_ignores_click",
                "sneak_toggle_mouse_cleared", "sneak_toggle_mouse_after_close",
            }
            passed_cases = {case.split()[1] for case in java["cases"] if case.split()[2] == "passed"}
            assert reference_cases <= passed_cases, "Mouse cases missing from Java reference"
            bindings = saved_settings["bindings"]
            bindings[5] = {"Mouse": 1}
            bindings[9] = "Unbound"
            options.write_text(json.dumps({"gui_scale": 2, "toggle_sneak": True, "bindings": bindings}) + "\n")
            write_fixture(save, "Stone", "Glass")
            mouse_case, log = launch("sneak-mouse-play")
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            mouse_case["checks"] = {
                "mouse_toggle_and_inventory": events(log) == [
                    ("3", ""), ("", "true"), ("4", ""), ("5", ""), ("6", ""), ("7", ""),
                    ("", "false"), ("8", ""), ("", "true"), ("9", ""), ("", "false"), ("10", ""),
                ],
                "inventory_opened": "screen_changed screen=inventory" in log,
                "window_saved": mouse_case["returncode"] == 0 and "quit reason=window saved=true" in log,
                "snapshot_crc": header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode(),
            }
            mouse_case["events"] = events(log)
        if all(all(case["checks"].values()) for case in result["cases"].values()):
            result["status"] = "passed"
    except (AssertionError, KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result.update(status="failed", error="Real RustCraft profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({mode: case.get("checks") for mode, case in result["cases"].items()}, indent=2))
    print(result["status"], result.get("error", ""))
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
