"""Per-carrier checks for `scripts/test-file-associations.py`.

Split out of the entry script so each code file stays under the 500-line bound.
Linux (`.desktop`/Flatpak/shared-mime-info/metainfo), Android (conf + committed
manifest), macOS (`Info.plist` heredoc) and the Windows honest boundary live here.
"""
from __future__ import annotations

import re

from .canonical_checks import describe_set_drift
from .model import (
    ANDROID_CONF,
    ANDROID_MANIFEST,
    DESKTOP,
    DESKTOP_MIME_RE,
    FLATPAK,
    FORMATS,
    MACOS_SCRIPT,
    METAINFO,
    MIME_ATTR_RE,
    MIME_XML,
    MIME_XML_INSTALL_TARGET,
    MIME_XML_NAME,
    PATH_PATTERN_RE,
    PLIST_EXTENSIONS_ARRAY_RE,
    PLIST_HEREDOC,
    SHIPPED_BY_SHARED_MIME_INFO,
    WINDOWS_DOC,
    Canonical,
    ShapeError,
    local_name,
    read_json,
    read_text,
    read_xml,
    rel,
)


# ---------------------------------------------------------------------------
# Linux: .desktop, Flatpak manifest, shared-mime-info XML, AppStream metainfo
# ---------------------------------------------------------------------------
def check_linux(canonical: Canonical) -> list[str]:
    problems: list[str] = []

    text = read_text(DESKTOP)
    match = DESKTOP_MIME_RE.search(text)
    if match is None:
        raise ShapeError("%s: no `MimeType=` line" % DESKTOP)
    raw = match.group(1).strip()
    if not raw.endswith(";"):
        problems.append("[linux] %s: `MimeType=` must end with ';'" % rel(DESKTOP))
    declared = [item for item in raw.split(";") if item]
    if set(declared) != set(canonical.types) or len(declared) != len(set(declared)):
        problems.append(
            "[linux] %s: `MimeType=` must equal the canonical mime-type set: %s"
            % (rel(DESKTOP), describe_set_drift(declared, canonical.types))
        )

    manifest = read_text(FLATPAK)
    install_re = re.compile(
        r"install\s+-\S+\s+%s\s+%s"
        % (re.escape(MIME_XML_NAME), re.escape(MIME_XML_INSTALL_TARGET))
    )
    if install_re.search(manifest) is None:
        problems.append(
            "[linux] %s: must install %s at %s"
            % (rel(FLATPAK), MIME_XML_NAME, MIME_XML_INSTALL_TARGET)
        )
    source_re = re.compile(r"^[ \t]*path:[ \t]*%s[ \t]*$" % re.escape(MIME_XML_NAME), re.M)
    if source_re.search(manifest) is None:
        problems.append(
            "[linux] %s: must list %s under `sources:`" % (rel(FLATPAK), MIME_XML_NAME)
        )

    root = read_xml(MIME_XML)
    defined: dict[str, list[str]] = {}
    aliases: set[str] = set()
    for element in root:
        if local_name(element.tag) != "mime-type":
            continue
        mime_type = element.get("type")
        if not mime_type:
            raise ShapeError("%s: a <mime-type> has no `type` attribute" % MIME_XML)
        if mime_type in defined:
            problems.append("[linux] %s: duplicate <mime-type %r>" % (rel(MIME_XML), mime_type))
        defined[mime_type] = [
            child.get("pattern", "")
            for child in element
            if local_name(child.tag) == "glob"
        ]
        aliases.update(
            child.get("type", "")
            for child in element
            if local_name(child.tag) == "alias"
        )
    wanted = {entry["type"]: entry["globs"] for entry in canonical.shared_mime_info}
    for mime_type, globs in wanted.items():
        if mime_type not in defined:
            problems.append(
                "[linux] %s: missing <mime-type %r> (declared in sharedMimeInfo)"
                % (rel(MIME_XML), mime_type)
            )
            continue
        absent = [glob for glob in globs if glob not in defined[mime_type]]
        unexpected = [glob for glob in defined[mime_type] if glob not in globs]
        if absent:
            problems.append(
                "[linux] %s: <mime-type %r> is missing globs %s"
                % (rel(MIME_XML), mime_type, absent)
            )
        if unexpected:
            problems.append(
                "[linux] %s: <mime-type %r> declares globs not in sharedMimeInfo: %s"
                % (rel(MIME_XML), mime_type, unexpected)
            )
    for mime_type in defined:
        if mime_type not in wanted:
            problems.append(
                "[linux] %s: defines %r, which is not in sharedMimeInfo"
                % (rel(MIME_XML), mime_type)
            )
    for mime_type in SHIPPED_BY_SHARED_MIME_INFO:
        if mime_type in defined or mime_type in aliases:
            problems.append(
                "[linux] %s: must not redefine %r (shared-mime-info already ships it)"
                % (rel(MIME_XML), mime_type)
            )

    root = read_xml(METAINFO)
    provided = {
        (element.text or "").strip()
        for element in root.iter()
        if local_name(element.tag) == "mediatype"
    }
    absent = [mime_type for mime_type in canonical.types if mime_type not in provided]
    if absent:
        problems.append(
            "[linux] %s: <provides>/<mediatype> misses %s"
            % (rel(METAINFO), absent)
        )
    return problems


# ---------------------------------------------------------------------------
# Android: bundle.fileAssociations + the committed generated manifest
# ---------------------------------------------------------------------------
def check_android(canonical: Canonical) -> list[str]:
    problems: list[str] = []
    document, _ = read_json(ANDROID_CONF)
    if not isinstance(document, dict):
        raise ShapeError("%s: top level must be an object" % ANDROID_CONF)
    bundle = document.get("bundle")
    if not isinstance(bundle, dict):
        raise ShapeError("%s: missing `bundle` object" % ANDROID_CONF)
    associations = bundle.get("fileAssociations")
    if not isinstance(associations, list):
        raise ShapeError("%s: missing `bundle.fileAssociations` list" % ANDROID_CONF)

    by_type: dict[str, list[str]] = {}
    ordered: list[dict] = []
    for index, association in enumerate(associations):
        if not isinstance(association, dict):
            raise ShapeError("%s: fileAssociations[%d] must be an object" % (ANDROID_CONF, index))
        mime_type = association.get("mimeType")
        extensions = association.get("ext")
        if not isinstance(mime_type, str) or not isinstance(extensions, list) or not all(
            isinstance(item, str) for item in extensions
        ):
            raise ShapeError(
                "%s: fileAssociations[%d] needs a string `mimeType` and an `ext` list "
                "of strings" % (ANDROID_CONF, index)
            )
        ordered.append(association)
        actions = association.get("androidIntentActionFilters")
        if not isinstance(actions, list) or "view" not in actions:
            problems.append(
                "[android] %s: fileAssociations[%d] (%s) needs "
                "`androidIntentActionFilters: ['view']`"
                % (rel(ANDROID_CONF), index, mime_type)
            )
        if mime_type in by_type:
            problems.append(
                "[android] %s: mimeType %r is declared twice"
                % (rel(ANDROID_CONF), mime_type)
            )
        by_type[mime_type] = extensions

    for mime_type in canonical.types:
        expected = canonical.extensions_for(mime_type)
        if mime_type not in by_type:
            problems.append(
                "[android] %s: missing fileAssociation for %r"
                % (rel(ANDROID_CONF), mime_type)
            )
            continue
        declared = by_type[mime_type]
        if set(declared) != set(expected) or len(declared) != len(set(declared)):
            problems.append(
                "[android] %s: %r must list exactly %s: %s"
                % (
                    rel(ANDROID_CONF),
                    mime_type,
                    expected,
                    describe_set_drift(declared, expected),
                )
            )

    allowed = set(canonical.types) | set(canonical.android_extra)
    for mime_type in by_type:
        if mime_type not in allowed:
            problems.append(
                "[android] %s: stale mimeType %r (not canonical, not in "
                "`androidExtraMimeTypes`)" % (rel(ANDROID_CONF), mime_type)
            )

    union = {extension for extensions in by_type.values() for extension in extensions}
    if union != set(canonical.extensions):
        problems.append(
            "[android] %s: the union of association extensions must be the canonical "
            "set: %s"
            % (rel(ANDROID_CONF), describe_set_drift(sorted(union), canonical.extensions))
        )

    for extra in canonical.android_extra:
        if extra not in by_type:
            problems.append(
                "[android] %s: missing the %r association (declared in "
                "`androidExtraMimeTypes`)" % (rel(ANDROID_CONF), extra)
            )
            continue
        declared = by_type[extra]
        if set(declared) != set(canonical.extensions) or len(declared) != len(
            set(canonical.extensions)
        ):
            problems.append(
                "[android] %s: %r must cover all canonical extensions: %s"
                % (
                    rel(ANDROID_CONF),
                    extra,
                    describe_set_drift(declared, canonical.extensions),
                )
            )

    # The generated manifest is committed: tauri-build only rewrites it during a
    # real Android build, so a stale block ships silently. Compare it with the
    # conf, not with a hand-written expectation.
    manifest = read_text(ANDROID_MANIFEST)
    patterns = set(PATH_PATTERN_RE.findall(manifest))
    for extension in canonical.extensions:
        expected = ".*\\\\." + extension
        if expected not in patterns:
            problems.append(
                "[android] %s: missing `android:pathPattern=%r` (stale generated "
                "file-association block?)" % (rel(ANDROID_MANIFEST), expected)
            )
    manifest_types = set(MIME_ATTR_RE.findall(manifest))
    conf_types = set(by_type)
    for mime_type in sorted(conf_types - manifest_types):
        problems.append(
            "[android] %s: missing `android:mimeType=%r` from "
            "bundle.fileAssociations" % (rel(ANDROID_MANIFEST), mime_type)
        )
    for mime_type in sorted(manifest_types - conf_types):
        problems.append(
            "[android] %s: `android:mimeType=%r` is stale (not in "
            "bundle.fileAssociations)" % (rel(ANDROID_MANIFEST), mime_type)
        )
    return problems


# ---------------------------------------------------------------------------
# macOS: the CFBundleDocumentTypes heredoc
# ---------------------------------------------------------------------------
def macos_document_type_extensions(path: Path) -> list[str]:
    text = read_text(path)
    start = text.find(PLIST_HEREDOC)
    if start == -1:
        raise ShapeError("%s: cannot find the Info.plist heredoc" % path)
    end = text.find("\nEOF\n", start)
    if end == -1:
        raise ShapeError("%s: cannot find the end of the Info.plist heredoc" % path)
    block = text[start:end]
    if "<key>CFBundleDocumentTypes</key>" not in block:
        return []
    return [
        extension
        for array in PLIST_EXTENSIONS_ARRAY_RE.findall(block)
        for extension in re.findall(r"<string>([^<]+)</string>", array)
    ]


def check_macos(canonical: Canonical) -> list[str]:
    problems: list[str] = []
    declared = macos_document_type_extensions(MACOS_SCRIPT)
    for extension in canonical.extensions:
        if extension not in declared:
            problems.append(
                "[macos] %s: CFBundleDocumentTypes misses %r"
                % (rel(MACOS_SCRIPT), extension)
            )
    for extension in sorted(set(declared)):
        if declared.count(extension) > 1:
            problems.append(
                "[macos] %s: CFBundleDocumentTypes declares %r more than once"
                % (rel(MACOS_SCRIPT), extension)
            )
    return problems


# ---------------------------------------------------------------------------
# Windows: the honest boundary, not an association
# ---------------------------------------------------------------------------
def check_windows(canonical: Canonical) -> list[str]:
    text = read_text(WINDOWS_DOC)
    problems: list[str] = []
    marker = "NOT IMPLEMENTED"
    if marker not in text:
        return [
            "[windows] %s: must state that registry file associations are %s"
            % (rel(WINDOWS_DOC), marker)
        ]
    # A stray "NOT IMPLEMENTED" elsewhere in the document does not count: the
    # statement must be *about* registry file associations.
    about_associations = False
    for match in re.finditer(re.escape(marker), text):
        window = text[max(0, match.start() - 600): match.start() + 600]
        if re.search(r"注册表|registry", window) and re.search(
            r"文件关联|file association", window, re.I
        ):
            about_associations = True
            break
    if not about_associations:
        problems.append(
            "[windows] %s: the %s statement must be about registry file associations"
            % (rel(WINDOWS_DOC), marker)
        )
    if "no installer" not in text:
        problems.append(
            "[windows] %s: must state that the release has no installer (registry "
            "associations need one)" % rel(WINDOWS_DOC)
        )
    if rel(FORMATS) not in text:
        problems.append(
            "[windows] %s: must cross-reference %s" % (rel(WINDOWS_DOC), rel(FORMATS))
        )
    return problems
