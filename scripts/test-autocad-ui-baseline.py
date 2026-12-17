#!/usr/bin/env python3
"""Self-test for ``autocad-ui-baseline.py`` using a synthetic full-chrome frame.

It proves the checker's band geometry, dominant-colour comparison and command
field detection accept the documented chrome and reject a scrambled band. It is
a script self-test, not screenshot evidence.
"""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "autocad-ui-baseline.py"
FIXTURE = ROOT / "apps/desktop-ui" / "test" / "fixtures" / "autocad-ui-layout.json"


def synthetic_frame(theme: str, fixture: dict, mutate: str | None = None) -> Image.Image:
    geometry = fixture["geometry"]
    width, height = 400, 620
    titlebar = geometry["titlebarHeightPx"]
    ribbon_bar = geometry["ribbonBarHeightPx"]
    ribbon = geometry["ribbonHeightPx"]
    doctabs = geometry["docTabsHeightPx"]
    layout_tabs = geometry["layoutTabsHeightPx"]
    statusbar = geometry["statusbarHeightPx"]
    command_band = geometry["commandRowHeightPx"] + 10
    if theme == "dark":
        colors = {"chrome": "#3b4453", "chrome2": "#333c48", "chrome3": "#2b333f", "field": "#2c3540"}
        canvas = fixture["backgrounds"]["dark"]
    else:
        colors = {"chrome": "#eef2f7", "chrome2": "#e4e9f1", "chrome3": "#d8dfe9", "field": "#ffffff"}
        canvas = fixture["backgrounds"]["light"]
    image = Image.new("RGB", (width, height), canvas)
    draw = ImageDraw.Draw(image)
    y_tabs = titlebar
    y_ribbon = y_tabs + ribbon_bar
    y_docs = y_ribbon + ribbon + 1
    y_workspace = y_docs + doctabs
    y_status = height - statusbar
    y_command = y_status - command_band
    y_layout = y_command - layout_tabs
    draw.rectangle([0, 0, width - 1, titlebar - 1], fill=colors["chrome2"])
    draw.rectangle([0, y_tabs, width - 1, y_ribbon - 1], fill=colors["chrome2"])
    draw.rectangle([0, y_ribbon, width - 1, y_ribbon + ribbon - 1], fill=colors["chrome"])
    if mutate == "ribbon-red":
        # Cover the exact interior slice the baseline checker samples.
        start = y_ribbon + ribbon // 3
        draw.rectangle([0, start, width - 1, start + ribbon // 3 - 1], fill="#ff0000")
    draw.rectangle([0, y_docs, width - 1, y_docs + doctabs - 1], fill=colors["chrome2"])
    draw.rectangle([0, y_layout, width - 1, y_layout + layout_tabs - 1], fill=colors["chrome3"])
    draw.rectangle([0, y_command, width - 1, y_status - 1], fill=colors["field"])
    draw.rectangle([0, y_status, width - 1, height - 1], fill=colors["chrome3"])
    if mutate == "titlebar-red":
        draw.rectangle([0, 0, width - 1, titlebar - 1], fill="#ff0000")
    return image


def run(png: Path, theme: str, extra: list[str] | None = None) -> subprocess.CompletedProcess[str]:
    command = [sys.executable, str(SCRIPT), "--png", str(png), "--theme", theme, "--fixture", str(FIXTURE)]
    if extra:
        command.extend(extra)
    return subprocess.run(command, capture_output=True, text=True)


def main() -> int:
    fixture = json.loads(FIXTURE.read_text())
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for theme in ("dark", "light"):
            good = root / f"good-{theme}.png"
            synthetic_frame(theme, fixture).save(good)
            result = run(good, theme)
            assert result.returncode == 0, f"{theme} good frame failed:\n{result.stdout}\n{result.stderr}"
            assert f"autocad-ui-baseline: {theme} PASS" in result.stdout
        bad = root / "bad-dark.png"
        synthetic_frame("dark", fixture, mutate="ribbon-red").save(bad)
        result = run(bad, "dark")
        assert result.returncode == 1, f"mutated frame must fail:\n{result.stdout}\n{result.stderr}"
        assert "FAIL dark/band-dominant-ribbon-band" in result.stdout, result.stdout

        # Optional reference mode: a synthetic local reference + normalised
        # regions/boundaries spec. It stands in for a licensed capture kept
        # outside the repo; the checker only needs the image + spec paths.
        reference = root / "reference-dark.png"
        synthetic_frame("dark", fixture).save(reference)
        spec = {
            "regions": [
                {"name": "titlebar", "box": [0.0, 0.0, 1.0, 0.047]},
                {"name": "workspace", "box": [0.1, 0.35, 0.9, 0.8]},
                {"name": "statusbar", "box": [0.0, 0.97, 1.0, 0.995]},
            ],
            "boundaries": [
                {"name": "ribbon-document-tabs", "y": 149 / 620, "tolerance": 0.01, "minContrast": 4},
                {"name": "workspace-layout-tabs", "y": 532 / 620, "tolerance": 0.01, "minContrast": 4},
            ],
        }
        spec_path = root / "reference-spec.json"
        spec_path.write_text(json.dumps(spec))
        good_dark = root / "good-dark.png"
        result = run(good_dark, "dark", [
            "--reference", str(reference), "--reference-spec", str(spec_path),
        ])
        assert result.returncode == 0, f"reference comparison must pass:\n{result.stdout}\n{result.stderr}"
        assert "PASS dark/reference-region-titlebar-dominant" in result.stdout
        assert "PASS dark/reference-region-workspace-palette" in result.stdout
        assert "PASS dark/reference-boundary-ribbon-document-tabs" in result.stdout

        # A different reference titlebar colour must fail the reference region
        # check while the self-baseline still passes.
        reference_bad = root / "reference-dark-bad.png"
        synthetic_frame("dark", fixture, mutate="titlebar-red").save(reference_bad)
        result = run(good_dark, "dark", [
            "--reference", str(reference_bad), "--reference-spec", str(spec_path),
        ])
        assert result.returncode == 1, f"changed reference region must fail:\n{result.stdout}\n{result.stderr}"
        assert "FAIL dark/reference-region-titlebar-dominant" in result.stdout, result.stdout
        assert "PASS dark/band-dominant-titlebar" in result.stdout, result.stdout

        # A boundary expected inside a flat band (no contrast) must fail the
        # spacing check.
        flat_spec = {"regions": spec["regions"], "boundaries": [
            {"name": "flat-band", "y": 0.10, "tolerance": 0.005, "minContrast": 4},
        ]}
        flat_spec_path = root / "flat-spec.json"
        flat_spec_path.write_text(json.dumps(flat_spec))
        result = run(good_dark, "dark", [
            "--reference", str(reference), "--reference-spec", str(flat_spec_path),
        ])
        assert result.returncode == 1, f"flat boundary must fail:\n{result.stdout}\n{result.stderr}"
        assert "FAIL dark/reference-boundary-flat-band" in result.stdout, result.stdout
    print("autocad-ui-baseline self-test OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
