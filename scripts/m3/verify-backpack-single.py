"""Verify all backpack rows, crafting, and cursor tracking in isolated macOS windows."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import zlib

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def protected():
    profile = Path.home() / "Library/Application Support/RustCraft"
    return {name: digest(profile / name) for name in ("world.json", "world.bak")}


def fixture(path, *, creative=False, station=None):
    grid = {(x, y, z): "Stone" if y == 44 else "Air"
            for x in range(74, 83) for z in range(76, 83) for y in range(44, 50)}
    state = {"format": 14, "generator": 1, "seed": 42, "edits": sorted(grid.items()),
             "pose": {"feet": [76.5, 45., 79.5], "yaw": 0., "pitch": 0., "flying": False},
             "hotbar": {"selected": 0, "blocks": ["Air"] * 9,
                        "storage": ["PoplarLog"] + ["Air"] * 26}}
    if not creative:
        state["hotbar"].update(extra_storage=["Air"] * 26 + ["Stone"], extra_counts=[0] * 26 + [12])
    if station:
        grid[80, 45, 79] = station
        if station == "ChestWestRight":
            grid[80, 45, 80] = "ChestWestLeft"
        state.update(format=48, edits=sorted(grid.items()))
        state["pose"]["pitch"] = -0.29
        state["hotbar"]["wide_storage"] = [None] * 11 + [
            {"item": "IronPickaxe", "count": 1, "damage": 22},
        ]
    body = json.dumps(state, separators=(",", ":")).encode()
    path.write_bytes(f"RUSTCRAFT {state['format']} {zlib.crc32(body):08x}\n".encode() + body)


def run(binary, library, output, case, initial, record, backup=None):
    folder = output / case
    folder.mkdir()
    save = folder / "world.json"
    shutil.copyfile(initial, save)
    if backup is not None:
        shutil.copyfile(backup, save.with_name("world.bak"))
        record["backup_sha256"] = digest(backup)
    survival = not case.startswith("creative")
    save.with_suffix(".json.options.json").write_text(json.dumps({"survival": survival, "gui_scale": 2}))
    env = {name: value for name, value in os.environ.items()
           if not name.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
    settings = {"RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": case,
                "DYLD_INSERT_LIBRARIES": str(library)}
    photo = case.startswith("look-")
    if photo:
        settings.update(RUSTCRAFT_M0_SCENE="visual-inventory", RUSTCRAFT_M0_OUTPUT=str(folder),
                        RUSTCRAFT_M0_SECONDS="4.0", RUSTCRAFT_M0_WARMUP="1.4", RUSTCRAFT_M0_CAPTURE="1")
    elif case in ("workbench-extension", "chest-extension", "double-chest-extension", "hotkeys", "blast-furnace"):
        settings["BACKPACK_QA_FRAME"] = str(folder / "window.ppm")
    log = folder / "process.log"
    record.update(environment=settings, input_sha256=digest(initial))
    with log.open("wb") as stream, subprocess.Popen([binary], env=env | settings,
                                                    stdout=stream, stderr=subprocess.STDOUT) as process:
        record["pid"] = process.pid
        try:
            record["returncode"] = process.wait(timeout=25)
        except subprocess.TimeoutExpired:
            process.kill()
            raise
    contents = log.read_text()
    record.update(log_sha256=digest(log), output_sha256=digest(save))
    recovered = str(backup is not None).lower()
    assert record["returncode"] == 0 and f"world_loaded existing=true recovered={recovered}" in contents
    reason = "benchmark" if photo else "window"
    assert f"quit reason={reason} saved=true" in contents
    if photo:
        assert f"backpack_preview_pointer mode={case}" in contents
        return Image.open(folder / "frame.ppm").convert("RGB")
    screen = ("crafting_table" if case == "workbench-extension" else "chest" if "chest" in case or case == "blast-furnace"
              else "game" if case == "hotkeys" else "inventory")
    assert f"screen_changed screen={screen}" in contents
    if case == "hotkeys":
        values = [int(line.rsplit("=", 1)[1]) for line in contents.splitlines()
                  if line.startswith("hotbar_selected slot=")]
        assert values == [*range(2, 11), 1, 10], values
        record["selected_slots"] = values
    assert save.with_name("world.bak").read_bytes() == (backup or initial).read_bytes()
    header, payload = save.read_bytes().split(b"\n", 1)
    state = json.loads(payload)
    record["format"] = state["format"]
    assert header == f"RUSTCRAFT {state['format']} {zlib.crc32(payload):08x}".encode()
    inventory = state["hotbar"]
    assert not inventory.get("carried") and not inventory.get("crafting")
    return save, inventory


def verify_frames(left, right, search, ghost, front, output):
    assert left.size == right.size == search.size == ghost.size == front.size
    width, height = left.size
    scale = max(1, min(2, width // 320, height // 240))
    catalog_x = ((width + scale - 1) // scale - 445) // 2
    x = catalog_x + 225
    y = ((height + scale - 1) // scale - 269) // 2 + 22
    point = lambda dx, dy: ((x + dx) * scale, (y + dy) * scale)
    rim, light, shade = (36, 40, 47), (234, 238, 242), (99, 105, 117)
    slot_fill, well = (128, 134, 145), (63, 68, 77)
    face = (191, 195, 201)
    assert left.getpixel(point(4, 1)) == light
    assert left.getpixel(point(218, 40)) == shade
    assert left.getpixel(point(4, 4)) == face

    def bevel(x, y):
        assert left.getpixel(point(x + 5, y)) == rim
        assert left.getpixel(point(x, y + 5)) == rim
        assert left.getpixel(point(x + 5, y + 17)) == light
        assert left.getpixel(point(x + 17, y + 5)) == light

    for row in range(6):
        for col in range(11):
            bevel(11 + col * 18, 104 + row * 18)
    for col in range(10):
        bevel(20 + col * 18, 225)
    for row in range(2):
        for col in range(2):
            bevel(90 + col * 18, 33 + row * 18)
    bevel(149, 42)
    box = (*point(12, 12), *point(76, 83))
    a, b = left.crop(box), right.crop(box)
    changed = sum(pixel != (0, 0, 0) for pixel in ImageChops.difference(a, b).get_flattened_data())
    assert changed > 75 * scale * scale
    for avatar in (a, b):
        assert sum(g > 85 and g > r * 1.3 and b > r * 1.3 for r, g, b in avatar.get_flattened_data()) > 40 * scale * scale
    neutral = front.crop(box)
    backdrop = Image.new("RGB", neutral.size, (24, 28, 35))
    neutral_bounds = ImageChops.difference(neutral, backdrop).getbbox()
    assert neutral_bounds is not None
    _, top, _, bottom = neutral_bounds

    def silhouette_width(y):
        return sum(neutral.getpixel((x, y)) != (24, 28, 35) for x in range(neutral.width))

    # The skin also paints an exposed collar. Use the shoulder silhouette,
    # which expands from the 8px head to the torso and both arms.
    head_width = silhouette_width(top + 4 * scale)
    shoulder = next(y for y in range(top, bottom) if silhouette_width(y) > 1.5 * head_width)
    head_ratio = (shoulder - top) / (bottom - top)
    assert 0.22 <= head_ratio <= 0.29, (top, shoulder, bottom, head_ratio)

    def catalog_pixel(image, dx, dy):
        return image.getpixel(((catalog_x + dx) * scale, (y + dy) * scale))

    assert catalog_pixel(left, 13, -21) == light                       # Raised tab.
    assert catalog_pixel(left, 27, -8) == shade
    assert catalog_pixel(search, 30, 24) == rim                        # Recessed search.
    assert catalog_pixel(search, 30, 41) == light
    for column in range(10):
        assert catalog_pixel(left, 12 + column * 20, 49) == rim
        assert catalog_pixel(left, 12 + column * 20, 68) == light
    # The last 20-pixel-wide cell ends before the catalog frame inset.
    assert catalog_pixel(search, 207, 55) == well
    assert catalog_pixel(search, 208, 55) == well
    assert catalog_pixel(search, 212, 55) == face
    category = left.crop(((catalog_x + 8) * scale, (y + 8) * scale,
                          (catalog_x + 36) * scale, (y + 24) * scale))
    assert any(max(pixel) < 100 for pixel in category.get_flattened_data())
    # "iro" matches six base-game entries, including the nugget and deepslate ore.
    for column in range(6):
        assert catalog_pixel(search, 9 + column * 20, 50) == slot_fill
    assert catalog_pixel(search, 9 + 6 * 20, 50) == well
    template = (*point(91, 34), *point(107, 50))
    assert ImageChops.difference(right.crop(template), ghost.crop(template)).getbbox()
    output_slot = (*point(150, 43), *point(166, 59))
    assert ImageChops.difference(right.crop(output_slot), ghost.crop(output_slot)).getbbox()
    ghost.save(output / "recipe-preview.png")
    search.save(output / "catalog-search.png")
    left.save(output / "backpack-left.png")
    right.save(output / "backpack-right.png")
    front.save(output / "avatar-front.png")
    pair = Image.new("RGB", (a.width * 2, a.height))
    pair.paste(a, (0, 0))
    pair.paste(b, (a.width, 0))
    pair.save(output / "avatar-pointer-comparison.png")
    return {"dimensions": left.size, "gui_scale": scale, "storage_slots": 66, "hotbar_slots": 10,
            "hotbar_side_inset": 9,
            "crafting_input_slots": 4, "catalog_columns": 10, "catalog_slot_pitch": 20,
            "avatar_changed_pixels": changed,
            "avatar_front_head_height_ratio": head_ratio,
            "bevels": {"recessed_slots": 81, "raised_panel": True, "raised_tab": True, "recessed_search": True},
            "screenshots": {name: digest(output / name) for name in
                            ("backpack-left.png", "backpack-right.png", "avatar-pointer-comparison.png",
                             "avatar-front.png", "catalog-search.png", "recipe-preview.png")}}


def verify_container_frame(folder, *, double, workbench):
    image = Image.open(folder / "window.ppm").convert("RGB")
    width, height = image.size
    scale = 2
    x = (width // scale - 176) // 2
    y = (height // scale - (276 if double else 220 if workbench else 222)) // 2
    extra = 54 if double else -1 if workbench else 0
    rim, light = (36, 40, 47), (234, 238, 242)

    def pixel(dx, dy):
        return image.getpixel(((x + dx) * scale, (y + dy) * scale))

    for row in range(6):
        for col in range(11):
            assert pixel(-6 + 18 * col, 84 + extra + 18 * row) == rim
            assert pixel(-6 + 18 * col, 101 + extra + 18 * row) == light
    for col in range(10):
        assert pixel(3 + 18 * col, 196 + extra) == rim
        assert pixel(3 + 18 * col, 213 + extra) == light
    path = folder / "window.png"
    image.save(path)
    return {"dimensions": image.size, "storage_columns": 11, "storage_rows": 6, "hotbar_slots": 10,
            "shared_center_px": (x + 88) * scale, "hotbar_side_inset": 9,
            "screenshot_sha256": digest(path)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path)
    parser.add_argument("helper", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--containers-only", action="store_true", help="check workbench and both chest sizes")
    args = parser.parse_args()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "dist"):
        parser.error("Use a fresh output directory under dist")
    output.mkdir()
    launcher = args.app.resolve()
    binary = launcher / "Contents/MacOS/rustcraft"
    helper = args.helper.resolve()
    before = protected()
    summary = {"status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
               "script_sha256": digest(Path(__file__)), "helper_sha256": digest(helper),
               "protected_before": before, "cases": {}}
    try:
        subprocess.run(["codesign", "--verify", "--strict", launcher], check=True)
        initial, creative = output / "fixture.json", output / "creative-fixture.json"
        fixture(initial)
        fixture(creative, creative=True)

        def verify(case, source, backup=None):
            return run(binary, helper, output, case, source, summary["cases"].setdefault(case, {}), backup)

        for case, station in (("workbench-extension", "CraftingTable"), ("chest-extension", "Chest"),
                              ("double-chest-extension", "ChestWestRight")):
            source = output / f"{case}-fixture.json"
            fixture(source, station=station)
            _, bag = verify(case, source)
            assert "wide_storage" not in bag and bag["blocks"][9] == "IronPickaxe"
            assert bag["hotbar_damage"][9] == 22
            summary["cases"][case]["visual"] = verify_container_frame(
                output / case, double=case.startswith("double"), workbench=station == "CraftingTable",
            )
        if args.containers_only:
            assert before == protected()
            summary["status"] = "passed"
            return

        saved, bag = verify("move-and-craft", initial)
        assert bag.get("storage", ["Air"] * 27)[0] == "Air"
        assert "extra_storage" not in bag
        assert bag["wide_storage"][-1] == {"item": "PoplarPlanks", "count": 4}
        assert summary["cases"]["move-and-craft"]["format"] == 48
        assert bag["blocks"][8] == "Stone" and bag["hotbar_counts"][8] == 12
        _, bag = verify("reopen", saved)
        assert "wide_storage" not in bag
        assert bag["blocks"][8:10] == ["Stone", "PoplarPlanks"] and bag["hotbar_counts"][8:10] == [12, 4]
        damaged = output / "damaged-copy.json"
        damaged.write_bytes(saved.read_bytes()[:-1] + b"!")
        _, restored = verify("reopen-backup", damaged, backup=saved)
        assert restored == bag
        _, bag = verify("creative", creative)
        assert bag["storage"][0] == "PoplarLog"
        assert bag["wide_storage"][0] == {"item": "IronPickaxe", "count": 1}
        for case, source in (("creative-unplaced", creative), ("survival-search", initial),
                             ("ghost-no-pickup", initial)):
            _, bag = verify(case, source)
            assert bag == json.loads(source.read_bytes().split(b"\n", 1)[1])["hotbar"]
        _, bag = verify("auto-fill", creative)
        assert bag.get("storage", ["Air"] * 27)[0] == "Air"
        assert bag["wide_storage"][-1] == {"item": "PoplarPlanks", "count": 4}
        hotkeys_save, bag = verify("hotkeys", initial)
        hotkeys_state = json.loads(hotkeys_save.read_bytes().split(b"\n", 1)[1])
        expected_format = 55 if hotkeys_state.get("cows") else 48
        assert bag["selected"] == 9 and hotkeys_state["format"] == expected_format
        hotbar = Image.open(output / "hotkeys/window.ppm").convert("RGB")
        hotbar.save(output / "hotbar.png")
        summary["hotbar_screenshot_sha256"] = digest(output / "hotbar.png")
        summary["visual"] = verify_frames(verify("look-left", initial), verify("look-right", initial),
                                          verify("look-search", initial), verify("look-ghost", initial),
                                          verify("look-front", initial), output)
        assert len({case["pid"] for case in summary["cases"].values()}) == 17
        assert before == protected()
        summary["status"] = "passed"
    except Exception as error:
        summary["error"] = repr(error)
        raise
    finally:
        summary["protected_after"] = protected()
        (output / "result.json").write_text(json.dumps(summary, indent=2) + "\n")


if __name__ == "__main__":
    main()
