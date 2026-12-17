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

Optional local reference comparison (licensed captures must stay outside the repo):
  python3 scripts/autocad-ui-baseline.py --dark dark.png \
    --reference /tmp/opencode/reference/autocad-dark.png \
    --reference-spec /tmp/opencode/reference/regions.json

The reference spec carries normalised `regions` boxes (dominant/mean colour,
dominant share, top-3 palette tolerance) and `boundaries` (normalised y with
tolerance and minimum row-contrast for a visible band transition). See
`docs/autocad-ui-reference-baseline.md` for the schema and licence boundary.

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
    from PIL import Image, ImageStat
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



def _normalised_box(size: tuple[int, int], box: list[float]) -> tuple[int, int, int, int]:
    """Clamp a normalised [x0, y0, x1, y1] box into pixel bounds."""
    if not isinstance(box, (list, tuple)) or len(box) != 4:
        raise ValueError(f"region box must be [x0, y0, x1, y1], got {box!r}")
    w, h = size
    values = [float(v) for v in box]
    if any(v < 0.0 or v > 1.0 for v in values):
        raise ValueError(f"region box values must be normalised 0..1, got {box!r}")
    x0, y0, x1, y1 = values
    px = (int(round(x0 * w)), int(round(y0 * h)), int(round(x1 * w)), int(round(y1 * h)))
    px = (max(0, px[0]), max(0, px[1]), min(w, px[2]), min(h, px[3]))
    if px[2] <= px[0] or px[3] <= px[1]:
        raise ValueError(f"region box is empty after scaling: {box!r} -> {px!r}")
    return px


def _top_palette(image: Image.Image, box: tuple[int, int, int, int], limit: int = 3) -> list[tuple[int, int, int]]:
    crop = image.crop(box).convert("RGB")
    counts = Counter(image_pixels(crop))
    palette = [color for color, _ in counts.most_common(limit)]
    if not palette:
        palette = [(0, 0, 0)]
    while len(palette) < limit:
        palette.append(palette[-1])
    return palette


def _row_profile(image: Image.Image) -> list[tuple[float, float, float]]:
    """Average RGB per row over a sparse, full-width column sample."""
    rgb = image.convert("RGB")
    w, h = rgb.size
    pixels = rgb.load()
    step = max(1, w // 64)
    xs = list(range(0, w, step))
    profile = []
    for y in range(h):
        r = g = b = 0
        for x in xs:
            pr, pg, pb = pixels[x, y]
            r += pr
            g += pg
            b += pb
        n = len(xs)
        profile.append((r / n, g / n, b / n))
    return profile


def _boundary_contrast(profile: list[tuple[float, float, float]], y_ratio: float, tolerance: float) -> tuple[int, float]:
    """Strongest adjacent-row colour jump within a normalised boundary window."""
    h = len(profile)
    centre = int(round(y_ratio * h))
    radius = max(1, int(round(tolerance * h)))
    start = max(0, centre - radius)
    end = min(h - 2, centre + radius)
    if end < start:
        return centre, 0.0
    best_y = start
    best = 0.0
    for y in range(start, end + 1):
        contrast = max(abs(a - b) for a, b in zip(profile[y], profile[y + 1]))
        if contrast > best:
            best = contrast
            best_y = y
    return best_y, best


def check_reference(target_path: Path, target: Image.Image, reference: Image.Image, spec: dict) -> dict:
    """Restricted region/palette/boundary comparison against a local reference.

    The reference image is supplied by the caller (for a licensed AutoCAD
    screenshot it must stay outside the repository). Normalised boxes let the
    two frames have different resolutions while comparing the same chrome
    regions; tolerances are explicit so this never claims exact pixel equality.
    """
    checks = []

    def add(check_id: str, ok: bool, observed: dict) -> None:
        checks.append({"id": check_id, "ok": bool(ok), "observed": observed})

    regions = spec.get("regions")
    if not isinstance(regions, list) or not regions:
        raise ValueError("reference spec needs a non-empty 'regions' list")
    target_profile = None
    reference_profile = None
    for index, region in enumerate(regions):
        if not isinstance(region, dict):
            raise ValueError(f"reference region #{index} is not an object")
        name = str(region.get("name") or f"region-{index}")
        box = region.get("box")
        target_box = _normalised_box(target.size, box)
        reference_box = _normalised_box(reference.size, box)
        color_tol = int(region.get("colorTolerance", 12))
        mean_tol = int(region.get("meanTolerance", 18))
        share_tol = float(region.get("shareTolerance", 0.25))
        palette_tol = int(region.get("paletteTolerance", 24))

        t_color, t_share = dominant_color(target, target_box)
        r_color, r_share = dominant_color(reference, reference_box)
        add(f"reference-region-{name}-dominant",
            color_distance(t_color, r_color) <= color_tol,
            {"target": list(t_color), "reference": list(r_color), "delta": color_distance(t_color, r_color), "tolerance": color_tol})

        t_mean = ImageStat.Stat(target.crop(target_box).convert("RGB")).mean
        r_mean = ImageStat.Stat(reference.crop(reference_box).convert("RGB")).mean
        mean_delta = max(abs(a - b) for a, b in zip(t_mean, r_mean))
        add(f"reference-region-{name}-mean",
            mean_delta <= mean_tol,
            {"target": [round(v, 2) for v in t_mean], "reference": [round(v, 2) for v in r_mean],
             "delta": round(mean_delta, 2), "tolerance": mean_tol})

        share_delta = abs(t_share - r_share)
        add(f"reference-region-{name}-share",
            share_delta <= share_tol,
            {"target": round(t_share, 3), "reference": round(r_share, 3), "delta": round(share_delta, 3), "tolerance": share_tol})

        t_palette = _top_palette(target, target_box)
        r_palette = _top_palette(reference, reference_box)
        palette_delta = max(color_distance(a, b) for a, b in zip(t_palette, r_palette))
        add(f"reference-region-{name}-palette",
            palette_delta <= palette_tol,
            {"targetTop": [list(c) for c in t_palette], "referenceTop": [list(c) for c in r_palette],
             "maxDelta": palette_delta, "tolerance": palette_tol})

    boundaries = spec.get("boundaries", [])
    if not isinstance(boundaries, list):
        raise ValueError("reference spec 'boundaries' must be a list")
    for index, boundary in enumerate(boundaries):
        if not isinstance(boundary, dict):
            raise ValueError(f"reference boundary #{index} is not an object")
        name = str(boundary.get("name") or f"boundary-{index}")
        y_ratio = float(boundary.get("y", 0.0))
        tolerance = float(boundary.get("tolerance", 0.01))
        min_contrast = float(boundary.get("minContrast", 4.0))
        if not 0.0 <= y_ratio <= 1.0 or tolerance <= 0.0:
            raise ValueError(f"invalid boundary spec for {name}: y={y_ratio}, tolerance={tolerance}")
        if target_profile is None:
            target_profile = _row_profile(target)
        if reference_profile is None:
            reference_profile = _row_profile(reference)
        t_y, t_contrast = _boundary_contrast(target_profile, y_ratio, tolerance)
        r_y, r_contrast = _boundary_contrast(reference_profile, y_ratio, tolerance)
        add(f"reference-boundary-{name}",
            t_contrast >= min_contrast and r_contrast >= min_contrast,
            {"targetY": round(t_y / target.height, 4), "targetContrast": round(t_contrast, 2),
             "referenceY": round(r_y / reference.height, 4), "referenceContrast": round(r_contrast, 2),
             "expectedY": y_ratio, "tolerance": tolerance, "minContrast": min_contrast})

    return {
        "target": str(target_path),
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
    parser.add_argument("--reference", help="local reference screenshot (e.g. a licensed capture kept outside the repo)")
    parser.add_argument("--reference-spec", help="JSON regions/boundaries spec for --reference")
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
    if bool(args.reference) != bool(args.reference_spec):
        parser.error("--reference and --reference-spec must be provided together")

    fixture = json.loads(Path(args.fixture).read_text())
    reference_image = None
    reference_spec = None
    if args.reference:
        reference_path = Path(args.reference)
        if not reference_path.is_file():
            print(f"FAIL {reference_path}: reference screenshot not found", file=sys.stderr)
            return 2
        spec_path = Path(args.reference_spec)
        if not spec_path.is_file():
            print(f"FAIL {spec_path}: reference spec not found", file=sys.stderr)
            return 2
        reference_image = Image.open(reference_path).convert("RGB")
        try:
            reference_spec = json.loads(spec_path.read_text())
        except json.JSONDecodeError as error:
            print(f"FAIL {spec_path}: invalid reference spec JSON: {error}", file=sys.stderr)
            return 2
    reference_results = []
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
        target_image = Image.open(path).convert("RGB")
        reference_result = None
        if reference_image is not None and reference_spec is not None:
            try:
                reference_result = check_reference(path, target_image, reference_image, reference_spec)
            except (ValueError, TypeError, KeyError) as error:
                print(f"FAIL {path}: reference comparison failed: {error}", file=sys.stderr)
                return 2
            reference_results.append(reference_result)
            for check in reference_result["checks"]:
                state = "PASS" if check["ok"] else "FAIL"
                print(f"{state} {theme}/{check['id']}" + ("" if check["ok"] else f" observed={json.dumps(check['observed'])}"))
            result["reference"] = reference_result
        passed = result["pass"] and (reference_result is None or reference_result["pass"])
        if not passed:
            failed += 1
        print(f"autocad-ui-baseline: {theme} {'PASS' if passed else 'FAIL'} {path} ({result['width']}x{result['height']})")

    report = {
        "kind": "autocad-ui-baseline",
        "boundary": "restricted layout/dominant-colour baseline against the project's own AutoCAD-anatomy fixture; not a licensed AutoCAD screenshot pixel diff",
        "fixture": args.fixture,
        "maxDelta": args.max_delta,
        "reference": None if not args.reference else {
            "path": args.reference,
            "spec": args.reference_spec,
            "note": "optional local reference comparison; licensed captures must stay outside the repository",
            "results": reference_results,
        },
        "results": results,
    }
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=2) + "\n")
    print(f"autocad-ui-baseline: {len(targets) - failed}/{len(targets)} screenshots passed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
