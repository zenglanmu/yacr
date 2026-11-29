"""Canonical-authority and in-app picker checks for `scripts/test-file-associations.py`.

Split out of the entry script so each code file stays under the 500-line bound.
These are the same pure functions the entry script calls, in the same order.
"""
from __future__ import annotations

import re

from .model import (
    APP_WEB_MANIFEST,
    FORBIDDEN_CANONICAL_JSON,
    FORBIDDEN_CANONICAL_TYPE,
    RUST_PICKERS,
    RUST_PICKER_RE,
    ShapeError,
    WEB_PICKER,
    WEB_PICKER_RE,
    WORKSPACE_MANIFEST,
    Canonical,
    read_text,
    read_toml,
    rel,
)


# ---------------------------------------------------------------------------
# canonical sanity
# ---------------------------------------------------------------------------
def check_canonical(canonical: Canonical) -> list[str]:
    problems: list[str] = []
    known = set()

    for extension in canonical.extensions:
        if not extension:
            problems.append("[canonical] empty extension in `extensions`")
            continue
        if extension in known:
            problems.append("[canonical] duplicate extension %r" % extension)
        known.add(extension)
        if extension != extension.lower():
            problems.append("[canonical] extension %r must be lowercase" % extension)
        if extension.startswith("."):
            problems.append("[canonical] extension %r must not start with a dot" % extension)

    # `webOpenExtensions` is the browser picker policy, not an OS association: it
    # is dot-free and lowercase like the canonical list, and it must be a subset
    # of it -- a page cannot advertise a format the authority does not associate.
    if not canonical.web_open_extensions:
        problems.append("[canonical] `webOpenExtensions` must not be empty")
    web_known: set[str] = set()
    for extension in canonical.web_open_extensions:
        if not extension:
            problems.append("[canonical] empty extension in `webOpenExtensions`")
            continue
        if extension in web_known:
            problems.append(
                "[canonical] duplicate extension %r in `webOpenExtensions`" % extension
            )
        web_known.add(extension)
        if extension != extension.lower():
            problems.append(
                "[canonical] webOpenExtensions extension %r must be lowercase" % extension
            )
        if extension.startswith("."):
            problems.append(
                "[canonical] webOpenExtensions extension %r must not start with a dot"
                % extension
            )
        if extension not in known:
            problems.append(
                "[canonical] webOpenExtensions member %r is not in `extensions`"
                % extension
            )

    types: list[str] = []
    covered: set[str] = set()
    for entry in canonical.mime_types:
        mime_type = entry["type"]
        if mime_type in types:
            problems.append("[canonical] duplicate mime type %r" % mime_type)
        types.append(mime_type)
        if not entry["extensions"]:
            problems.append("[canonical] mime type %r lists no extensions" % mime_type)
        for extension in entry["extensions"]:
            covered.add(extension)
            if extension not in known:
                problems.append(
                    "[canonical] mime type %r references %r, which is not in `extensions`"
                    % (mime_type, extension)
                )
    for extension in canonical.extensions:
        if extension not in covered:
            problems.append(
                "[canonical] extension %r has no mime type in `mimeTypes`" % extension
            )

    type_set = set(types)
    for entry in canonical.shared_mime_info:
        if entry["type"] not in type_set:
            problems.append(
                "[canonical] sharedMimeInfo type %r is not advertised in `mimeTypes`"
                % entry["type"]
            )
        for glob in entry["globs"]:
            match = re.fullmatch(r"\*\.([^.]+)", glob)
            if match is None:
                problems.append(
                    "[canonical] sharedMimeInfo type %r has a non-glob pattern %r"
                    % (entry["type"], glob)
                )
            elif match.group(1).lower() not in known:
                problems.append(
                    "[canonical] sharedMimeInfo type %r globs an undeclared extension %r"
                    % (entry["type"], glob)
                )

    # `application/x-coff` is Windows object code in shared-mime-info >= 2.5. The
    # `$comment` prose names it to explain the exclusion, so only the JSON string
    # literal (a declaration) and the parsed structures are rejected.
    if FORBIDDEN_CANONICAL_JSON in canonical.text:
        problems.append("[canonical] %r must never be declared" % FORBIDDEN_CANONICAL_TYPE)
    for entry in canonical.shared_mime_info:
        aliases = entry.get("aliases", [])
        if entry["type"] == FORBIDDEN_CANONICAL_TYPE or FORBIDDEN_CANONICAL_TYPE in aliases:
            problems.append(
                "[canonical] sharedMimeInfo must not declare/alias %r"
                % FORBIDDEN_CANONICAL_TYPE
            )
    return problems


# ---------------------------------------------------------------------------
# in-app pickers
# ---------------------------------------------------------------------------
def rust_picker_extensions(label: str, path: Path) -> list[str]:
    text = read_text(path)
    matches = RUST_PICKER_RE.findall(text)
    if len(matches) != 1:
        raise ShapeError(
            "%s: expected exactly one `const OPEN_EXTENSIONS: &[&str]` array, found %d"
            % (path, len(matches))
        )
    return re.findall(r'"([^"]*)"', matches[0])


def web_picker_extensions(path: Path) -> list[str]:
    text = read_text(path)
    match = WEB_PICKER_RE.search(text)
    if match is None:
        raise ShapeError(
            "%s: cannot find `export const WEB_OPEN_EXTENSIONS: readonly string[]`" % path
        )
    return re.findall(r"'([^']*)'", match.group(1))


def describe_set_drift(declared: list[str], expected: list[str]) -> str:
    declared_set, expected_set = set(declared), set(expected)
    parts = []
    missing = [item for item in expected if item not in declared_set]
    extra = [item for item in declared if item not in expected_set]
    if missing:
        parts.append("missing %s" % missing)
    if extra:
        parts.append("extra %s" % extra)
    duplicates = sorted({item for item in declared if declared.count(item) > 1})
    if duplicates:
        parts.append("duplicated %s" % duplicates)
    return "; ".join(parts)


def check_pickers(canonical: Canonical) -> list[str]:
    problems: list[str] = []
    for label, path in RUST_PICKERS.items():
        declared = rust_picker_extensions(label, path)
        if declared == canonical.extensions:
            continue
        drift = describe_set_drift(declared, canonical.extensions)
        if set(declared) == set(canonical.extensions) and not drift:
            problems.append(
                "[picker:%s] %s OPEN_EXTENSIONS must keep the canonical display order "
                "(declared %s, expected %s)"
                % (label, rel(path), declared, canonical.extensions)
            )
        else:
            problems.append(
                "[picker:%s] %s OPEN_EXTENSIONS drifts from packaging/mime/formats.json: %s"
                % (label, rel(path), drift)
            )

    declared = web_picker_extensions(WEB_PICKER)
    expected = ["." + extension for extension in canonical.web_open_extensions]
    if set(declared) != set(expected) or len(declared) != len(set(declared)):
        problems.append(
            "[picker:web] %s WEB_OPEN_EXTENSIONS must equal `webOpenExtensions` in "
            "packaging/mime/formats.json (the DWG/DXF-only wasm bundle): %s"
            % (rel(WEB_PICKER), describe_set_drift(declared, expected))
        )
    return problems


def check_web_wasm_bundle() -> list[str]:
    """The Rust half of the browser picker contract.

    ``WEB_OPEN_EXTENSIONS`` only *says* DWG/DXF; this checks the bundle is really
    compiled that way. ``cad-app`` carries the connector crates behind
    ``formats-*`` features, so a ``cad-app`` edge that leaves ``default-features``
    on (or names a ``formats-*`` feature) re-links every importer into the wasm
    module and the page's narrowed picker becomes a lie.
    """
    problems: list[str] = []
    manifest = read_toml(APP_WEB_MANIFEST)
    dependencies = manifest.get("dependencies")
    if not isinstance(dependencies, dict):
        raise ShapeError("%s: missing the `[dependencies]` table" % APP_WEB_MANIFEST)
    edge = dependencies.get("cad-app")
    if not isinstance(edge, dict):
        raise ShapeError(
            "%s: missing the `cad-app` dependency (expected a table declaring "
            "`default-features = false`)" % APP_WEB_MANIFEST
        )

    # Cargo ignores a member's `default-features = false` when the
    # `[workspace.dependencies]` entry omits the key -- the member's value is
    # silently dropped and the default features stay on (verified against a
    # scratch workspace) -- so resolve what Cargo actually does instead of
    # trusting the edge text.
    declared_default = edge.get("default-features")
    inherited_from: str | None = None
    if edge.get("workspace") is True:
        workspace = read_toml(WORKSPACE_MANIFEST).get("workspace")
        if not isinstance(workspace, dict):
            raise ShapeError("%s: missing the `[workspace]` table" % WORKSPACE_MANIFEST)
        workspace_deps = workspace.get("dependencies")
        if not isinstance(workspace_deps, dict):
            raise ShapeError(
                "%s: missing `[workspace.dependencies]`" % WORKSPACE_MANIFEST
            )
        workspace_edge = workspace_deps.get("cad-app")
        if not isinstance(workspace_edge, dict):
            raise ShapeError(
                "%s: `[workspace.dependencies]` declares no `cad-app` table"
                % WORKSPACE_MANIFEST
            )
        workspace_default = workspace_edge.get("default-features")
        if declared_default is not None and workspace_default is None:
            problems.append(
                "[web-bundle] %s: `[workspace.dependencies] cad-app` must declare "
                "`default-features = false`; because it omits the key, Cargo drops "
                "app-web's `default-features = false` and the bundle links every "
                "format (native carriers then opt in with `default-features = true`)"
                % rel(WORKSPACE_MANIFEST)
            )
            effective_default = True
        elif declared_default is not None:
            effective_default = declared_default
            inherited_from = rel(WORKSPACE_MANIFEST)
        else:
            effective_default = workspace_default
            inherited_from = rel(WORKSPACE_MANIFEST)
    else:
        effective_default = declared_default

    if effective_default is not False:
        problems.append(
            "[web-bundle] %s: the `cad-app` edge must declare "
            "`default-features = false`%s; with defaults on, every `formats-*` "
            "feature is re-enabled and the wasm bundle regains all connectors"
            % (
                rel(APP_WEB_MANIFEST),
                " (read through `[workspace.dependencies]` in %s)" % inherited_from
                if inherited_from
                else "",
            )
        )

    features = edge.get("features", [])
    if not isinstance(features, list):
        raise ShapeError(
            "%s: the `cad-app` edge `features` must be a list" % APP_WEB_MANIFEST
        )
    enabled = [
        feature
        for feature in features
        if isinstance(feature, str) and feature.startswith("formats-")
    ]
    if enabled:
        problems.append(
            "[web-bundle] %s: the `cad-app` edge enables %s, but the browser "
            "bundle is DWG/DXF only (see `webOpenExtensions`); no `formats-*` "
            "feature may be named here" % (rel(APP_WEB_MANIFEST), enabled)
        )
    return problems
