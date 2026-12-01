"""Authority model, paths and readers for `scripts/test-file-associations.py`.

Split out of the entry script so each code file stays under the 500-line bound.
`ROOT` is recomputed from this module's depth (`scripts/lib/test_file_associations/`),
so every carrier path below still resolves to the repository root.
"""
from __future__ import annotations

import json
import re
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


FORMATS = ROOT / "packaging" / "mime" / "formats.json"
DESKTOP = ROOT / "packaging" / "flatpak" / "io.github.zenglanmu.yacr.desktop"
FLATPAK = ROOT / "packaging" / "flatpak" / "io.github.zenglanmu.yacr.yml"
MIME_XML = ROOT / "packaging" / "flatpak" / "io.github.zenglanmu.yacr.mime.xml"
METAINFO = ROOT / "packaging" / "flatpak" / "io.github.zenglanmu.yacr.metainfo.xml"

RUST_PICKERS = {
    "linux": ROOT / "apps" / "app-linux" / "src" / "platform.rs",
    "windows": ROOT / "apps" / "app-windows" / "src" / "platform.rs",
    "macos": ROOT / "apps" / "app-macos" / "src" / "platform.rs",
}
WEB_PICKER = ROOT / "apps" / "desktop-ui" / "src" / "host" / "web-adapter-contract.ts"
APP_WEB_MANIFEST = ROOT / "apps" / "app-web" / "Cargo.toml"
WORKSPACE_MANIFEST = ROOT / "Cargo.toml"

ANDROID_CONF = ROOT / "apps" / "app-android" / "src-tauri" / "tauri.conf.json"
ANDROID_MANIFEST = (
    ROOT
    / "apps"
    / "app-android"
    / "src-tauri"
    / "gen"
    / "android"
    / "app"
    / "src"
    / "main"
    / "AndroidManifest.xml"
)

MACOS_SCRIPT = ROOT / "scripts" / "package-macos-release.sh"
WINDOWS_DOC = ROOT / "docs" / "windows-app.md"

MIME_XML_INSTALL_TARGET = "/app/share/mime/packages/io.github.zenglanmu.yacr.xml"
MIME_XML_NAME = "io.github.zenglanmu.yacr.mime.xml"

# shared-mime-info >= 2.0 already owns these types. Redefining one would override
# the host database for every application, so the Flatpak XML must never do it.
SHIPPED_BY_SHARED_MIME_INFO = ("image/vnd.dwg", "image/vnd.dxf", "model/obj", "model/stl")

# Android object code, NOT the Geomview coloured-OFF variant. Never canonical.
FORBIDDEN_CANONICAL_TYPE = "application/x-coff"
FORBIDDEN_CANONICAL_JSON = json.dumps(FORBIDDEN_CANONICAL_TYPE)

RUST_PICKER_RE = re.compile(
    r"^[ \t]*(?:pub\s+)?const OPEN_EXTENSIONS: &\[&str\] = &\[(.*?)\];",
    re.S | re.M,
)
WEB_PICKER_RE = re.compile(
    r"export const WEB_OPEN_EXTENSIONS: readonly string\[\] = Object\.freeze\(\[(.*?)\]\);",
    re.S,
)
DESKTOP_MIME_RE = re.compile(r"^MimeType=(.*)$", re.M)
MIME_ATTR_RE = re.compile(r'android:mimeType="([^"]*)"')
PATH_PATTERN_RE = re.compile(r'android:pathPattern="([^"]*)"')
PLIST_HEREDOC = 'cat > "${STAGE}/Yacr.app/Contents/Info.plist" <<EOF'
PLIST_EXTENSIONS_ARRAY_RE = re.compile(
    r"<key>CFBundleTypeExtensions</key>\s*<array>(.*?)</array>", re.S
)


class ShapeError(Exception):
    """An input does not have the structure this gate parses."""


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        raise ShapeError("%s: cannot be read (%s)" % (path, exc)) from exc
    except UnicodeDecodeError as exc:
        raise ShapeError("%s: cannot be decoded as UTF-8 (%s)" % (path, exc)) from exc


def read_json(path: Path) -> tuple[object, str]:
    text = read_text(path)
    try:
        return json.loads(text), text
    except json.JSONDecodeError as exc:
        raise ShapeError("%s: invalid JSON (%s)" % (path, exc)) from exc


def read_toml(path: Path) -> dict:
    text = read_text(path)
    try:
        document = tomllib.loads(text)
    except tomllib.TOMLDecodeError as exc:
        raise ShapeError("%s: invalid TOML (%s)" % (path, exc)) from exc
    if not isinstance(document, dict):
        raise ShapeError("%s: top level must be a table" % path)
    return document


def read_xml(path: Path) -> ET.Element:
    try:
        return ET.parse(path).getroot()
    except OSError as exc:
        raise ShapeError("%s: cannot be read (%s)" % (path, exc)) from exc
    except ET.ParseError as exc:
        raise ShapeError("%s: invalid XML (%s)" % (path, exc)) from exc


def local_name(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def rel(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


class Canonical:
    """The parsed authority plus the raw text (for JSON-literal checks)."""

    def __init__(self, extensions: list[str], mime_types: list[dict],
                 shared_mime_info: list[dict], android_extra: list[str],
                 web_open_extensions: list[str], text: str) -> None:
        self.extensions = extensions
        self.mime_types = mime_types
        self.shared_mime_info = shared_mime_info
        self.android_extra = android_extra
        self.web_open_extensions = web_open_extensions
        self.text = text

    @property
    def types(self) -> list[str]:
        return [entry["type"] for entry in self.mime_types]

    def extensions_for(self, mime_type: str) -> list[str]:
        for entry in self.mime_types:
            if entry["type"] == mime_type:
                return entry["extensions"]
        return []


def load_canonical() -> Canonical:
    document, text = read_json(FORMATS)
    if not isinstance(document, dict):
        raise ShapeError("%s: top level must be an object" % FORMATS)
    extensions = document.get("extensions")
    mime_types = document.get("mimeTypes")
    shared = document.get("sharedMimeInfo")
    android_extra = document.get("androidExtraMimeTypes", [])
    web_open_extensions = document.get("webOpenExtensions")
    if not isinstance(extensions, list) or not all(isinstance(item, str) for item in extensions):
        raise ShapeError("%s: `extensions` must be a list of strings" % FORMATS)
    if not isinstance(web_open_extensions, list) or not all(
        isinstance(item, str) for item in web_open_extensions
    ):
        raise ShapeError(
            "%s: `webOpenExtensions` must be a list of strings (the browser "
            "carrier's picker policy)" % FORMATS
        )
    if not isinstance(mime_types, list):
        raise ShapeError("%s: `mimeTypes` must be a list" % FORMATS)
    if not isinstance(shared, list):
        raise ShapeError("%s: `sharedMimeInfo` must be a list" % FORMATS)
    if not isinstance(android_extra, list) or not all(
        isinstance(item, str) for item in android_extra
    ):
        raise ShapeError("%s: `androidExtraMimeTypes` must be a list of strings" % FORMATS)
    for index, entry in enumerate(mime_types):
        if not isinstance(entry, dict) or not isinstance(entry.get("type"), str):
            raise ShapeError("%s: mimeTypes[%d].type must be a string" % (FORMATS, index))
        if not isinstance(entry.get("extensions"), list) or not all(
            isinstance(item, str) for item in entry["extensions"]
        ):
            raise ShapeError(
                "%s: mimeTypes[%d].extensions must be a list of strings" % (FORMATS, index)
            )
    for index, entry in enumerate(shared):
        if not isinstance(entry, dict) or not isinstance(entry.get("type"), str):
            raise ShapeError("%s: sharedMimeInfo[%d].type must be a string" % (FORMATS, index))
        if not isinstance(entry.get("globs"), list) or not all(
            isinstance(item, str) for item in entry["globs"]
        ):
            raise ShapeError(
                "%s: sharedMimeInfo[%d].globs must be a list of strings" % (FORMATS, index)
            )
    return Canonical(extensions, mime_types, shared, android_extra, web_open_extensions, text)
