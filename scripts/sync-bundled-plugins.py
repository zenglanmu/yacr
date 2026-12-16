#!/usr/bin/env python3
"""Regenerate the bundled plugin manifest from `plugins/*/plugin.json`.

The plugin list must come from the plugins that actually exist in the
repository, not from hardcoded names in Rust or TypeScript. Each plugin
submodule/package declares its own `plugin.json`:

    {"id": "...", "name": "...", "version": "...", "abi": 1,
     "kind": "decoder" | "ui", "entry": "plugin.js", "style?: "plugin.css"}

This script scans those metadata files, validates them, and writes the single
manifest consumed by `cad-ui-core` (`bundled.json`, embedded into the binary).
Run with `--check` to fail when the committed manifest is stale.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGINS_DIR = ROOT / "plugins"
TARGET = ROOT / "crates/cad-ui-core/src/session/plugins/bundled.json"
ID_PATTERN = re.compile(r"^[a-z0-9][a-z0-9_-]{0,63}$")
KINDS = ("decoder", "ui")


def fail(message: str) -> None:
    print(f"sync-bundled-plugins: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_manifest(path: Path) -> dict:
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail(f"{path.relative_to(ROOT)}: {error}")
    if not isinstance(raw, dict):
        fail(f"{path.relative_to(ROOT)}: expected a JSON object")
    plugin_id = raw.get("id")
    if not isinstance(plugin_id, str) or not ID_PATTERN.match(plugin_id):
        fail(f"{path.relative_to(ROOT)}: invalid id {plugin_id!r}")
    name = raw.get("name")
    if not isinstance(name, str) or not name.strip():
        fail(f"{path.relative_to(ROOT)}: name must be a non-empty string")
    version = raw.get("version")
    if not isinstance(version, str) or not version.strip():
        fail(f"{path.relative_to(ROOT)}: version must be a non-empty string")
    abi = raw.get("abi")
    if not isinstance(abi, int) or isinstance(abi, bool) or abi <= 0:
        fail(f"{path.relative_to(ROOT)}: abi must be a positive integer")
    kind = raw.get("kind")
    if kind not in KINDS:
        fail(f"{path.relative_to(ROOT)}: kind must be one of {', '.join(KINDS)}")
    entry = raw.get("entry")
    if not isinstance(entry, str) or not entry.endswith(".js"):
        fail(f"{path.relative_to(ROOT)}: entry must be a .js file name")
    style = raw.get("style")
    if style is not None and (not isinstance(style, str) or not style.endswith(".css")):
        fail(f"{path.relative_to(ROOT)}: style must be a .css file name when present")
    plugin = {
        "id": plugin_id,
        "name": name.strip(),
        "version": version.strip(),
        "abi": abi,
        "kind": kind,
        "entry": entry,
    }
    if style is not None:
        plugin["style"] = style
    return plugin


def collect() -> dict:
    if not PLUGINS_DIR.is_dir():
        fail("plugins/ directory is missing")
    found: dict[str, dict] = {}
    for directory in sorted(PLUGINS_DIR.iterdir()):
        metadata = directory / "plugin.json"
        if not metadata.is_file():
            continue
        plugin = read_manifest(metadata)
        if plugin["id"] in found:
            fail(f"duplicate plugin id {plugin['id']!r}")
        found[plugin["id"]] = plugin
    plugins = [found[key] for key in sorted(found)]
    if not any(plugin["kind"] == "decoder" for plugin in plugins):
        fail("at least one decoder plugin is required")
    return {"version": 1, "plugins": plugins}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when the manifest is stale")
    args = parser.parse_args()
    rendered = json.dumps(collect(), ensure_ascii=False, indent=2) + "\n"
    if args.check:
        try:
            current = TARGET.read_text(encoding="utf-8")
        except OSError as error:
            fail(f"missing generated manifest: {error}")
        if current != rendered:
            fail(f"{TARGET.relative_to(ROOT)} is stale; run scripts/sync-bundled-plugins.py")
        print(f"bundled plugin manifest OK: {TARGET.relative_to(ROOT)}")
        return 0
    TARGET.write_text(rendered, encoding="utf-8")
    print(f"wrote {TARGET.relative_to(ROOT)} ({len(collect()['plugins'])} plugins)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
