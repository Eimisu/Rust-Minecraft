"""Measure the title and menu from signed macOS window captures."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import runpy
import subprocess

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sneak-use.py")))
ROOT, write_fixture, protected = (shared[name] for name in ("ROOT", "write_fixture", "protected"))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def measure(frame, scale):
    width, height = frame.size
    pixels = frame.load()
    x0 = width // 2 - 100 * scale
    x1 = x0 + 200 * scale
    black_rows = {
        y for y in range(int(height * .25), int(height * .9))
        if sum(pixels[x, y] == (0, 0, 0) for x in range(x0, x1)) >= .96 * (x1 - x0)
    }
    menu_rows = [y for y in sorted(black_rows)
                 if all(y + offset * scale in black_rows for offset in (24, 48, 96))
                 and y + 116 * scale - 1 in black_rows]
    if not menu_rows:
        raise ValueError("Could not identify the first and last button outlines")
    first = menu_rows[0]
    last = first + 116 * scale - 1

    logo_points = [
        (x, y) for y in range(first)
        for x in range(x0 - 10 * scale, x1 + 10 * scale)
        if pixels[x, y] == (242, 234, 225)
    ]
    if len(logo_points) < 100:
        raise ValueError("Title glyphs missing")
    logo_left = min(x for x, _ in logo_points)
    logo_right = max(x for x, _ in logo_points) + 1
    logo_top = min(y for _, y in logo_points)
    subtitle_pixels = sum(
        pixels[x, y] == (255, 169, 111)
        for y in range(logo_top, first)
        for x in range(x0 + 50 * scale, x1 - 50 * scale)
    )
    outline = [x for x in range(x0 - 2 * scale, x1 + 2 * scale)
               if pixels[x, first] == (0, 0, 0)]
    menu_left, menu_right = outline[0], outline[-1] + 1
    return {
        "viewport": [width, height], "gui_scale": scale,
        "title_top": logo_top, "first_button_top": first, "last_button_bottom": last + 1,
        "vertical_offset": (logo_top + last + 1 - height) / 2,
        "title_horizontal_offset": (logo_left + logo_right - width) / 2,
        "button_horizontal_offset": (menu_left + menu_right - width) / 2,
        "subtitle_pixels": subtitle_pixels,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("helper", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    if not out.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    out.mkdir()
    result = {"status": "failed", "helper_sha256": digest(args.helper), "cases": {},
              "protected_before": protected()}
    base_env = {key: value for key, value in os.environ.items()
                if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_", "TITLE_QA_"))}
    try:
        for app in (args.baseline, args.candidate):
            subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        for name, app, mode, settings, scale in (
            ("before-native", args.baseline, "native", {"gui_scale": 2}, 2),
            ("after-native", args.candidate, "native", {"gui_scale": 2}, 2),
            ("after-startup", args.candidate, "startup", {"gui_scale": 3, "fullscreen": True}, 3),
            ("after-window", args.candidate, "window", {"gui_scale": 2}, 2),
        ):
            case = out / name
            case.mkdir()
            save = case / "world.json"
            write_fixture(save, "Stone", "Glass")
            before = digest(save)
            options = case / "world.json.options.json"
            options.write_text(json.dumps(settings) + "\n")
            options_before = digest(options)
            binary = app.resolve() / "Contents/MacOS/rustcraft"
            values = {
                "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1",
                "BACKPACK_QA_MODE": f"title-center-{mode}", "TITLE_QA_GUI_SCALE": str(scale),
                "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_FRAME": str(case / "frame.ppm"),
            }
            log = case / "process.log"
            with log.open("wb") as stream:
                process = subprocess.run([binary], env=base_env | values, stdout=stream,
                                         stderr=subprocess.STDOUT, timeout=20, check=False)
            run_log = log.read_text()
            record = {"command": [str(binary)], "environment": values, "binary_sha256": digest(binary),
                      "log_sha256": digest(log), "initial_settings": settings}
            result["cases"][name] = record
            with Image.open(case / "frame.ppm") as raw:
                frame = raw.convert("RGB")
                metrics = measure(frame, scale)
                frame.save(case / "frame.png")
            native = re.search(r"title_qa_fullscreen=(\d) width=(\d+) height=(\d+)", run_log)
            assert native, run_log
            centered = abs(metrics["vertical_offset"]) <= scale
            clicked = "screen_changed screen=worlds" in run_log
            record.update(metrics=metrics, frame_sha256=digest(case / "frame.png"), checks={
                "native_state": (native[1] == "1") == (mode != "window")
                    and (mode != "native" or "title_qa_before_fullscreen=0" in run_log),
                "viewport": list(map(int, native.groups()[1:])) == metrics["viewport"],
                "center_and_hit_target": (not centered and not clicked) if name == "before-native"
                    else clicked and (centered if mode != "window" else
                                      metrics["first_button_top"] == (-(metrics["viewport"][1] // -scale) // 4 + 48) * scale),
                "horizontal_alignment": abs(metrics["title_horizontal_offset"]) <= (
                    4 * scale if mode == "window" or name == "before-native" else scale)
                    and abs(metrics["button_horizontal_offset"]) <= 2 * scale,
                "edition_label": metrics["subtitle_pixels"] > 50,
                "normal_exit_preserved_fixture": process.returncode == 0 and "quit reason=window saved=false" in run_log
                    and digest(save) == before and digest(options) == options_before,
            })
            print(name, metrics, record["checks"], flush=True)
        if all(all(case["checks"].values()) for case in result["cases"].values()):
            result["status"] = "passed"
    except (AssertionError, KeyError, OSError, ValueError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    finally:
        result["protected_after"] = protected()
        if result["protected_before"] != result["protected_after"]:
            result.update(status="failed", error="Real profile hashes changed")
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(result["status"], result.get("error", ""))
    return result["status"] != "passed"


if __name__ == "__main__":
    raise SystemExit(main())
