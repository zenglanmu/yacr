#!/usr/bin/env python3
"""Reject TCH/Tianzheng reverse-engineering traces in user-facing docs.

Reverse-engineering findings and internal addresses belong in the external
research workspace, not in this repository. This gate scans README.md and every
text file under docs/ for TCH-specific internal hints:

* native vendor class/method symbols (TDb.../THDb.../TEntity.../TLabelStyle/
  TPipeInterface/TWellData/TDuct.../...) and Class::method spellings;
* disassembly toolchain and wording (RVA, Ghidra, VS2012, AcRx, 反编译, 反汇编,
  解编译, vtable/虚表, RTTI);
* serialization/display hooks (dwgInFields, ExplodeOrDraw2d/3d, native Draw*
  entry points);
* internal module names (*.arx, twt_*, tch_kernal-style stems);
* reverse-engineering host paths (MiniCAD, tangent-re, work/audit2, Tch*.h
  headers, installer payload paths);
* object field offsets (+0x...) and function-like hex addresses on lines that
  also mention TCH/Tianzheng/T30/base-14 context.

Deliberately allowed: protocol magic constants (0x59414E44 / 0x59414E52 /
0x59414E45 / 0x59414E53), DWG/entity/block handles used as fixture data
(lines marked handle/句柄/block/unitId/flags/XID), ordinary AutoCAD/command
names such as ObjectARX in the ARX command row, and generic format provenance
wording outside TCH context. The checker only flags the listed TCH reverse
hints; it never treats reverse-engineering provenance of the other importers
(DWG/DGN/SKP/RVT) as a hit.

Usage:

    python3 scripts/check-internal-reference-traces.py [--root DIR] [--include-plugin-docs]

Exit codes: 0 clean, 1 at least one hit, 2 unreadable/undecodable input or bad
arguments. Output is deterministic (path:line: [category] text), sorted by path
and line. Stdlib only, no network, no writes.
"""
from __future__ import annotations

import pathlib
import re
import sys

DEFAULT_ROOT = pathlib.Path(__file__).resolve().parents[1]
TEXT_SUFFIXES = frozenset({
    ".md", ".json", ".txt", ".log", ".tsv", ".py", ".yml", ".yaml", ".toml",
})
MAGIC_CONSTANTS = frozenset({
    "0x59414e44",
    "0x59414e52",
    "0x59414e45",
    "0x59414e53",
})

RULES: list[tuple[str, re.Pattern[str]]] = [
    (
        "native-symbol",
        re.compile(
            r"\b(?:"
            r"TDb[A-Za-z0-9_]*|THDb[A-Za-z0-9_]*|TEntity[A-Za-z0-9_]*|"
            r"TLabelStyle|TPipeInterface|TWellData|TDuct[A-Za-z0-9_]*|"
            r"TgDataEncrypt|TGGi[A-Za-z0-9_]*|AcDbDwgFiler|"
            r"CTch[A-Za-z0-9_]*|Glw[A-Za-z0-9_]*|CMixRoadForJig|TdSpace|"
            r"TEntityFields|TDBWallPatch|FindDwgIn"
            r")\b"
        ),
    ),
    (
        "native-method",
        re.compile(
            r"\b(?:TDb|THDb|TEntity|TLabelStyle|TPipeInterface|TWellData|"
            r"TDuct|TgData|TGGi|AcDbDwgFiler)[A-Za-z0-9_]*::[A-Za-z0-9_]+"
        ),
    ),
    (
        "toolchain",
        re.compile(r"\bRVA\b|\bGhidra\b|\bVS2012\b|\bAcRx\b|\bYacrTchGen\b|反编译|反汇编"),
    ),
    (
        "serialization-hook",
        re.compile(
            r"\bdwg(?:In|Out)Fields\b|\bExplodeOrDraw(?:2|3)d\b|\bRTTI\b|"
            r"\bvtable\b|虚表|解编译|\bGetShowType\b|\bViewTyp\b"
        ),
    ),
    (
        "native-draw-method",
        re.compile(
            r"\bDraw(?:"
            r"PlanView|MainFacadeView|SideElevationView|MainSect|LeftSect|Plan|"
            r"CirclePlan2|CircleMainSect2|CircleLeftSect2|CircleSect0|"
            r"PumpBlock|Mesh|LeaderLineDim|LeaderCircleDim|ArcWin3d|"
            r"BayWindow3d|BanWin|3dBox|3dCover|Frame"
            r")\b"
        ),
    ),
    (
        "module-name",
        re.compile(r"\b[A-Za-z0-9_]+\.arx\b", re.IGNORECASE),
    ),
    (
        "module-name",
        re.compile(
            r"\btwt_[A-Za-z0-9_]+|"
            r"\btch_(?:kernal|pipewire|PipeBase|elevation|siteplan|structure|public|interior|initstart)"
        ),
    ),
    (
        "reverse-host-path",
        re.compile(
            r"\btangent-re\b|sources/rust/MiniCAD|\bMiniCAD\b|work/audit2|"
            r"\bTch[A-Za-z0-9_]*\.h\b|C:\\build\\payload"
        ),
    ),
    (
        "object-offset",
        re.compile(r"\+0x[0-9a-fA-F]{2,}"),
    ),
]

TCH_CONTEXT = re.compile(
    r"\bTCH\b|\bTCH_|天正|[Tt]ianzheng|\bT30\b|\bT20\b|\bTDb|\bTHDb|"
    r"base[- ]?14|\bvendor\b"
)
REVERSE_WORDING = re.compile(r"逆向|reverse[- ]engineer", re.IGNORECASE)
HEX_ADDRESS = re.compile(r"\b0x[0-9a-fA-F]{4,}\b")
ALLOWED_HEX_CONTEXT = re.compile(
    r"handle|句柄|block(?:2d|3d)?|unitId|flags|mask|掩码|XID|xid",
    re.IGNORECASE,
)


def candidate_paths(root: pathlib.Path, include_plugin_docs: bool) -> list[pathlib.Path]:
    paths: list[pathlib.Path] = []
    readme = root / "README.md"
    if readme.is_file():
        paths.append(readme)
    docs = root / "docs"
    if docs.is_dir():
        paths.extend(
            path
            for path in docs.rglob("*")
            if path.is_file() and path.suffix.lower() in TEXT_SUFFIXES
        )
    if include_plugin_docs:
        plugin = root / "plugins" / "tch"
        plugin_docs = plugin / "docs"
        if plugin_docs.is_dir():
            paths.extend(
                path
                for path in plugin_docs.rglob("*")
                if path.is_file() and path.suffix.lower() in TEXT_SUFFIXES
            )
        plugin_readme = plugin / "README.md"
        if plugin_readme.is_file():
            paths.append(plugin_readme)
    return sorted(set(paths), key=lambda path: str(path.relative_to(root)))


def line_is_hex_address_trace(line: str) -> bool:
    if not TCH_CONTEXT.search(line) or ALLOWED_HEX_CONTEXT.search(line):
        return False
    for match in HEX_ADDRESS.finditer(line):
        if match.group(0).lower() not in MAGIC_CONSTANTS:
            return True
    return False


def check(root: pathlib.Path, include_plugin_docs: bool) -> int:
    files = candidate_paths(root, include_plugin_docs)
    hits: list[tuple[str, int, str, str]] = []
    errors: list[str] = []
    for path in files:
        rel = str(path.relative_to(root))
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError) as error:
            errors.append(f"{rel}: cannot be read as UTF-8: {error}")
            continue
        for line_number, line in enumerate(text.splitlines(), 1):
            category: str | None = None
            for name, pattern in RULES:
                if pattern.search(line):
                    category = name
                    break
            if category is None and TCH_CONTEXT.search(line) and REVERSE_WORDING.search(line):
                category = "reverse-wording"
            if category is None and line_is_hex_address_trace(line):
                category = "hex-address"
            if category is not None:
                hits.append((rel, line_number, category, line.strip()))
    if hits or errors:
        hits.sort(key=lambda hit: (hit[0], hit[1], hit[2]))
        for rel, line_number, category, text in hits:
            print(f"{rel}:{line_number}: [{category}] {text}")
        for message in sorted(errors):
            print(message)
        summary = f"internal-reference-traces FAILED: {len(hits)} hit(s) in {len(files)} file(s)"
        if errors:
            summary += f", {len(errors)} unreadable file(s)"
        print(summary)
        return 1
    print(f"internal-reference-traces PASS: {len(files)} file(s), 0 hits")
    return 0


def main(argv: list[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    root = DEFAULT_ROOT
    include_plugin_docs = False
    index = 0
    while index < len(args):
        arg = args[index]
        if arg == "--root" and index + 1 < len(args):
            root = pathlib.Path(args[index + 1])
            index += 2
        elif arg == "--include-plugin-docs":
            include_plugin_docs = True
            index += 1
        else:
            print(f"internal-reference-traces FAILED: unknown argument {arg!r}", file=sys.stderr)
            return 2
    return check(root.resolve(), include_plugin_docs)


if __name__ == "__main__":
    sys.exit(main())
