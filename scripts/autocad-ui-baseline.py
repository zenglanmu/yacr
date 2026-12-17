#!/usr/bin/env python3
"""Restricted layout/pixel baseline for the AutoCAD-style desktop chrome.

This compares a real `cad_capture_full` screenshot against the repository's
own measured evidence fixture (`apps/desktop-ui/test/fixtures/autocad-ui-layout.json`):
region order and heights, dominant chrome colours per band, the canvas fill and
the command-line field. It is a **self-consistency baseline**, not a pixel diff
against licensed AutoCAD screenshots: the fixture is our documented translation
of AutoCAD 2024 desktop anatomy into this chrome.

Usage:
  python3 scripts/autocad-ui-baseline.py --png shot-dark.png --theme dark
  python3 scripts/autocad-ui-baseline.py --dark shot-dark.png --light shot-light.png
  python3 scripts/autocad-ui-baseline.py --dark dark.png --json report.json

Exit codes: 0 all selected images pass, 1 a baseline check failed, 2 bad input
or missing Pillow.
"""
from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

try:
    from PIL import Image
except ImportError:  # pragma: no cover - environment guard
    print("autocad-ui-baseline: Pillow is required (python3 -m pip install pillow)", file=sys.stderr)
    sys.exit(2)

ROOT = Path(__file__).resolve().parent.parent
FIXTURE = ROOT / "apps/desktop-ui/test/fixtures/autocad-ui-layout.json"

# The fixture keys that carry CSS tokens per theme.
COLOR_KEYS = {
    "dark": {
        "canvas": "canvas", "chrome": "chrome", "chrome2": "chrome2", "chrome3": "chrome3",
        "field": "field", "text": "text", "accent": "accent", "on": "on",
    },
    "light": {
        "canvas": "canvas", "chrome": "chrome", "chrome2": "chrome2", "chrome3": "chrome3",
        "field": "field", "text": "text", "accent": "accent", "on": None,
    },
}


def hex_rgb(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    return (int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16))


def theme_tokens(fixture: dict, theme: str) -> dict[str, tuple[int, int, int]]:
    """Resolve the fixture colours for one theme.

    The fixture stores the dark values it locks plus a light subset; the light
    block's field/canvas come from the CSS token pair when the fixture does not
    carry them. Keys absent from the fixture are reported as missing inputs
    rather than guessed.
    """
    base = fixture.get("colorsDark" if theme == "dark" else "colorsLight", {})
    tokens = {}
    for name, key in COLOR_KEYS[theme].items():
        if key is None:
            continue
        value = base.get(key)
        if value is None:
            # Light fixture keeps the subset; the remaining tokens are the same
            # documented chrome tokens in the stylesheet and are supplied by the
            # callers below only when the fixture names them.
            tokens[name] = None
        else:
            tokens[name] = hex_rgb(value)
    return tokens


def image_pixels(image: Image.Image):
    # Pillow 14 removes getdata; use the new accessor when present so the
    # script runs warning-free on both generations.
    accessor = getattr(image, "get_flattened_data", None)
    return accessor() if accessor is not None else image.getdata()


def dominant_color(image: Image.Image, box: tuple[int, int, int, int]) -> tuple[tuple[int, int, int], float]:
    crop = image.crop(box).convert("RGB")
    counts = Counter(image_pixels(crop))
    color, count = counts.most_common(1)[0]
    total = crop.width * crop.height
    return color, count / total if total else 0.0


def color_distance(a: tuple[int, int, int], b: tuple[int, int, int]) -> int:
    return max(abs(x - y) for x, y in zip(a, b))


def check_image(png: Path, theme: str, fixture: dict, max_delta: int) -> dict:
    geometry = fixture["geometry"]
    # The light fixture carries only the subset that the static contract locks;
    # the full light surface values are the documented light tokens from
    # `apps/desktop-ui/src/style.css` (also asserted by the styles test).
    light_full = {
        "canvas": "#f7f9fc", "chrome": "#eef2f7", "chrome2": "#e4e9f1",
        "chrome3": "#d8dfe9", "field": "#ffffff",
    }
    dark_full = {
        "canvas": "#212830", "chrome": "#3b4453", "chrome2": "#333c48",
        "chrome3": "#2b333f", "field": "#2c3540",
    }
    tokens = {name: hex_rgb(value) for name, value in (dark_full if theme == "dark" else light_full).items()}
    # The fixture is authoritative where it names a value; it must agree with
    # the static baseline before any screenshot is judged against it.
    fixture_colors = fixture.get("colorsDark" if theme == "dark" else "colorsLight", {})
    for key in ("canvas", "chrome", "chrome2", "chrome3"):
        if key in fixture_colors and fixture_colors[key].lower() != f"#{tokens[key][0]:02x}{tokens[key][1]:02x}{tokens[key][2]:02x}":
            raise ValueError(f"fixture colour {key} disagrees with the documented {theme} token")

    image = Image.open(png).convert("RGB")
    width, height = image.size
    titlebar = geometry["titlebarHeightPx"]
    ribbon_bar = geometry["ribbonBarHeightPx"]
    ribbon = geometry["ribbonHeightPx"]
    doctabs = geometry["docTabsHeightPx"]
    layout_tabs = geometry.get("layoutTabsHeightPx", 26)
    statusbar = geometry.get("statusbarHeightPx", 26)
    command_band = geometry["commandRowHeightPx"] + 10  # 26px field + 1 border + 9 padding

    # Vertical bands, top to bottom, matching the CSS region stack. One pixel
    # borders separate the ribbon band from the document tabs.
    y_tabs = titlebar
    y_ribbon = y_tabs + ribbon_bar
    y_docs = y_ribbon + ribbon + 1
    y_workspace = y_docs + doctabs
    y_status = height - statusbar
    y_command = y_status - command_band
    y_layout = y_command - layout_tabs

    min_height = y_workspace + layout_tabs + 40
    checks = []

    def add(check_id: str, ok: bool, observed: dict) -> None:
        checks.append({"id": check_id, "ok": bool(ok), "observed": observed})

    add("viewport-is-a-full-chrome-frame", height >= min_height and width >= 320,
        {"width": width, "height": height, "minimumHeight": min_height})

    # Every band's interior must be dominated by its own chrome token.
    bands = [
        ("titlebar", y_tabs, titlebar, "chrome2"),
        ("ribbon-tabs", y_tabs + 6, ribbon_bar - 6, "chrome2"),
        ("ribbon-band", y_ribbon + ribbon // 3, ribbon // 3, "chrome"),
        ("document-tabs", y_docs, doctabs - 1, "chrome2"),
        ("layout-tabs", y_layout, layout_tabs - 1, "chrome3"),
        ("statusbar", y_status, statusbar - 1, "chrome3"),
    ]
    band_observed = {}
    for name, start, span, token in bands:
        box = (0, start, width, start + span)
        color, ratio = dominant_color(image, box)
        expected = tokens[token]
        ok = color_distance(color, expected) <= max_delta and ratio >= 0.35
        band_observed[name] = {"dominant": list(color), "ratio": round(ratio, 3), "expected": list(expected)}
        add(f"band-dominant-{name}", ok, band_observed[name])

    # Workspace interior: the dominant colour is the drawing canvas (the
    # renderer's own clear colour, never a DOM paint). The fixture's
    # `backgrounds` block records the model-space clear colour the capture
    # preference uses (the light chrome `--canvas` token is informational ink,
    # not the native surface fill).
    ws_box = (0, y_workspace + 8, width, y_layout - 4)
    color, ratio = dominant_color(image, ws_box)
    backgrounds = fixture.get("backgrounds", {})
    expected = hex_rgb(backgrounds[theme]) if theme in backgrounds else tokens["canvas"]
    add("workspace-dominant-canvas", color_distance(color, expected) <= max_delta and ratio >= 0.30,
        {"dominant": list(color), "ratio": round(ratio, 3), "expected": list(expected)})

    # Command-line field: the input well is present at its documented height.
    cmd_box = (0, y_command, width, y_status)
    counts = Counter(image_pixels(image.crop(cmd_box)))
    field_count = 0
    for (r, g, b), count in counts.items():
        if color_distance((r, g, b), tokens["field"]) <= max_delta:
            field_count += count
    add("command-field-present", field_count >= width * 12,
        {"matchingPixels": field_count, "expected": list(tokens["field"]), "boxHeight": command_band})

    # Geometry relations: no overlap/inversion between the bottom bands.
    add("band-heights-ordered", 0 < y_tabs < y_ribbon < y_docs < y_workspace <= y_layout < y_command < y_status < height,
        {"yTabs": y_tabs, "yRibbon": y_ribbon, "yDocs": y_docs, "yWorkspace": y_workspace,
         "yLayout": y_layout, "yCommand": y_command, "yStatus": y_status})

    return {
        "theme": theme,
        "png": str(png),
        "width": width,
        "height": height,
        "checks": checks,
        "pass": all(check["ok"] for check in checks),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Compare a full-chrome capture against the AutoCAD anatomy fixture.")
    parser.add_argument("--png", help="one screenshot to check (requires --theme)")
    parser.add_argument("--theme", choices=("dark", "light"), help="theme of --png")
    parser.add_argument("--dark", help="dark-theme screenshot to check")
    parser.add_argument("--light", help="light-theme screenshot to check")
    parser.add_argument("--fixture", default=str(FIXTURE), help="layout fixture JSON")
    parser.add_argument("--max-delta", type=int, default=3, help="per-channel dominant-colour tolerance (default 3)")
    parser.add_argument("--json", help="write the full report JSON here")
    args = parser.parse_args()

    targets = []
    if args.png:
        if not args.theme:
            parser.error("--png needs --theme")
        targets.append((Path(args.png), args.theme))
    if args.dark:
        targets.append((Path(args.dark), "dark"))
    if args.light:
        targets.append((Path(args.light), "light"))
    if not targets:
        parser.error("provide --png with --theme, or --dark/--light")

    fixture = json.loads(Path(args.fixture).read_text())
    results = []
    failed = 0
    for path, theme in targets:
        if not path.is_file():
            print(f"FAIL {path}: file not found", file=sys.stderr)
            return 2
        try:
            result = check_image(path, theme, fixture, args.max_delta)
        except ValueError as error:
            print(f"FAIL {path}: {error}", file=sys.stderr)
            return 2
        results.append(result)
        for check in result["checks"]:
            state = "PASS" if check["ok"] else "FAIL"
            print(f"{state} {theme}/{check['id']}" + ("" if check["ok"] else f" observed={json.dumps(check['observed'])}"))
        if not result["pass"]:
            failed += 1
        print(f"autocad-ui-baseline: {theme} {'PASS' if result['pass'] else 'FAIL'} {path} ({result['width']}x{result['height']})")

    report = {
        "kind": "autocad-ui-baseline",
        "boundary": "restricted layout/dominant-colour baseline against the project's own AutoCAD-anatomy fixture; not a licensed AutoCAD screenshot pixel diff",
        "fixture": args.fixture,
        "maxDelta": args.max_delta,
        "results": results,
    }
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=2) + "\n")
    print(f"autocad-ui-baseline: {len(targets) - failed}/{len(targets)} screenshots passed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
