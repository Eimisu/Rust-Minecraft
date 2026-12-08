"""Exercise new-world mode selection through the packaged macOS window."""

import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from zlib import crc32

from PIL import Image

shared = runpy.run_path(str(Path(__file__).with_name("verify-sneak-use.py")))
ROOT, digest, protected = (shared[name] for name in ("ROOT", "digest", "protected"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("app", "helper", "output", "manifest"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    app, out = args.app.resolve(), args.output.resolve()
    assert app.is_relative_to(ROOT / "dist") and out.is_relative_to(ROOT / "dist")
    out.mkdir()
    binary = app / "Contents/MacOS/rustcraft"
    result = {
        "status": "failed", "command": sys.argv, "binary_sha256": digest(binary),
        "source_manifest_sha256": digest(args.manifest), "helper_sha256": digest(args.helper),
        "script_sha256": digest(Path(__file__)), "protected_before": protected(), "cases": {},
    }
    try:
        subprocess.run(["codesign", "--verify", "--strict", app], check=True)
        env = {key: value for key, value in os.environ.items()
               if not key.startswith(("RUSTCRAFT_", "DYLD_", "BACKPACK_QA_"))}
        for name in ("cancel", "survival", "survival-reopen", "creative", "creative-reopen"):
            case = out / name
            case.mkdir()
            save, log = case / "world.json", case / "process.log"
            settings = case / "world.json.options.json"
            reopen = name.endswith("-reopen")
            survival = name.startswith("survival")
            if reopen:
                original = out / name.removesuffix("-reopen")
                save.write_bytes((original / save.name).read_bytes())
                settings.write_bytes((original / settings.name).read_bytes())
            else:
                # Opposite prior setting confirms selection takes effect at creation.
                settings.write_text(json.dumps({"gui_scale": 2, "survival": not survival}))
            before = digest(save) if reopen else None
            settings_before = digest(settings)
            config = {
                "RUSTCRAFT_SAVE": str(save), "RUSTCRAFT_M0_LOG": "1", "BACKPACK_QA_MODE": f"world-mode-{name}",
                "DYLD_INSERT_LIBRARIES": str(args.helper.resolve()), "BACKPACK_QA_LOG": str(log),
                "BACKPACK_QA_FRAME": str(case / "frame.ppm"), "BACKPACK_QA_REST_FRAME": str(case / "menu.ppm"),
            }
            with log.open("wb") as stream:
                child = subprocess.run([binary], env=env | config, stdout=stream, stderr=subprocess.STDOUT, timeout=40)
            contents = log.read_text()
            receipt = {"returncode": child.returncode, "log_sha256": digest(log),
                       "input_save_sha256": before, "input_options_sha256": settings_before}
            result["cases"][name] = receipt
            assert child.returncode == 0
            assert f"world_loaded existing={str(reopen).lower()} recovered=false" in contents
            assert "screen_changed screen=worlds" in contents
            for stage in ("menu", "frame"):
                with Image.open(case / f"{stage}.ppm") as image:
                    image.save(case / f"{stage}.png")
                receipt[f"{stage}_sha256"] = digest(case / f"{stage}.png")
            if name == "cancel":
                assert "game_entered" not in contents and "screen_changed screen=title" in contents
                assert "quit reason=window saved=false" in contents and not save.exists()
                assert digest(settings) == settings_before
                continue
            assert f"game_entered survival={str(survival).lower()} created={str(not reopen).lower()}" in contents
            assert "quit reason=window saved=true" in contents
            assert "options_save_failed:" not in contents
            assert contents.count("jump_pressed y=") == (0 if reopen else 2)
            assert ("flight_toggle" in contents) == (not reopen and not survival)
            assert json.loads(settings.read_bytes())["survival"] is survival
            header, body = save.read_bytes().split(b"\n", 1)
            state = json.loads(body)
            assert header == f"RUSTCRAFT {state['format']} {crc32(body):08x}".encode()
            assert state["pose"]["flying"] is (not survival)
            blocks = state["hotbar"]["blocks"]
            assert all(block == "Air" for block in blocks) is survival
            if reopen:
                assert digest(save.with_suffix(".bak")) == before
            receipt.update(mode="survival" if survival else "creative", flying=state["pose"]["flying"],
                           hotbar=blocks, output_save_sha256=digest(save), output_options_sha256=digest(settings))
        result["status"] = "passed"
    except Exception as error:
        result["error"] = repr(error)
        raise
    finally:
        result["protected_after"] = protected()
        if result["protected_after"] != result["protected_before"]:
            result["status"] = "failed"
        (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        assert result["protected_after"] == result["protected_before"]


if __name__ == "__main__":
    main()
