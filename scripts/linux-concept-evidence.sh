#!/usr/bin/env bash
# Run the Linux client's concept-domain evidence sequence against a real SKP.
#
# This is the **Linux-client** counterpart of the browser case: it launches the
# real `yacr` binary (native Wayland or X11/XWayland, decided by the host), opens
# the operator-provided `house.skp`, and lets `YACR_PROBE_CAD_SCRIPT_FILE`
# execute `scripts/lib/linux-concept/sequence.js` inside the real WebView. The
# script switches the domain, draws two Follow Me bodies with synthetic DOM
# pointer events, selects rows through `cad_outliner`, runs `UNION`, and stashes
# the real `cad_status`/`cad_outliner` results; this wrapper gates on the host's
# logged read-back. It also clicks one source face of a swept body, runs `ERASE`,
# reads the reduced triangle count back, and `UNDO`s it; a third body with a
# collinear two-segment PLINE path then erases the coplanar shared edge and reads
# the merged face count back before its own `UNDO`.
#
# What it proves: the Linux host opens the SKP, the concept DOM/tool/command
# lanes reach the same session, Follow Me creates meshes, the Eraser removes one
# mesh face (and undo restores it), and Union settles to one body. What it does
# NOT prove: a real OS mouse (the pointer events are synthetic
# DOM events on `.native-input`), pixel/golden, performance, SketchUp/Trimble
# semantics, or a committed/redistributable SKP (see fixtures/skp/SOURCE.md).
#
# Usage:
#   bash scripts/linux-concept-evidence.sh [--binary PATH] [--skp PATH]
#                                          [--fonts DIR] [--out DIR]
#                                          [--timeout SECONDS] [--at SECONDS]
#                                          [--readback SECONDS]
#                                          [--sequence concept|inference|sticky|materials|shadows|components]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
binary="$root/target/release/yacr"
skp=""
fonts="$root/fonts"
out=""
timeout_seconds=150
at_seconds=15
readback_seconds=60
sequence=concept

usage() {
  sed -n '2,29p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --binary) binary="$2"; shift 2 ;;
    --skp) skp="$2"; shift 2 ;;
    --fonts) fonts="$2"; shift 2 ;;
    --out) out="$2"; shift 2 ;;
    --timeout) timeout_seconds="$2"; shift 2 ;;
    --at) at_seconds="$2"; shift 2 ;;
    --readback) readback_seconds="$2"; shift 2 ;;
    --sequence) sequence="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "linux-concept-evidence: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

fail() { echo "linux-concept-evidence: FAIL: $*" >&2; exit 1; }

# The concept/inference/sticky/materials/shadows sequences use the operator's
# local house.skp; the components sequence builds its own block from a committed
# synthetic DWG so it needs no local SKP.
if [[ -z "$skp" ]]; then
  if [[ "$sequence" == "components" ]]; then
    skp="$root/fixtures/dwg/synthetic-four-lines.dwg"
  else
    skp="$root/fixtures/skp/house.skp"
  fi
fi

[[ -x "$binary" ]] || fail "binary not found/executable: $binary (build it with --features tauri/custom-protocol)"
[[ -f "$skp" ]] || fail "SKP/DWG not found: $skp (the committed fixtures intentionally contain none; see fixtures/skp/SOURCE.md)"
[[ -f "$fonts/fonts.json" ]] || fail "font package not found: $fonts/fonts.json"
[[ "$timeout_seconds" =~ ^[0-9]+$ ]] && (( timeout_seconds > 30 )) || fail "--timeout must be an integer > 30"
[[ "$at_seconds" =~ ^[0-9]+$ ]] && (( at_seconds >= 1 )) || fail "--at must be a positive integer"
[[ "$readback_seconds" =~ ^[0-9]+$ ]] && (( readback_seconds >= 2 )) || fail "--readback must be >= 2"
if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
  fail "no display session: set WAYLAND_DISPLAY+XDG_RUNTIME_DIR or DISPLAY"
fi

if [[ -z "$out" ]]; then
  out="$(mktemp -d "${TMPDIR:-/tmp}/yacr-linux-concept.XXXXXX")"
fi
mkdir -p "$out"
log="$out/host.log"
case "$sequence" in
  concept) script="$root/scripts/lib/linux-concept/sequence.js" ;;
  inference) script="$root/scripts/lib/linux-concept/inference.js" ;;
  sticky) script="$root/scripts/lib/linux-concept/sticky.js" ;;
  materials) script="$root/scripts/lib/linux-concept/materials.js" ;;
  shadows) script="$root/scripts/lib/linux-concept/shadows.js" ;;
  components) script="$root/scripts/lib/linux-concept/components.js" ;;
  *) fail "unknown --sequence: $sequence (concept|inference|sticky|materials|shadows|components)" ;;
esac

echo "[linux-concept] binary=$binary"
echo "[linux-concept] skp=$skp"
echo "[linux-concept] out=$out"
echo "[linux-concept] synthetic DOM pointer events, NOT a real OS mouse"

set +e
YACR_PROBE_CAD_SCRIPT_FILE="$script" \
YACR_PROBE_CAD_SCRIPT_AT="$at_seconds" \
YACR_PROBE_CAD_SCRIPT_READBACK="$readback_seconds" \
YACR_PROBE_CAD_LOG=1 \
YACR_PROBE_NO_MAXIMIZE=1 \
  timeout --signal=INT "$timeout_seconds" "$binary" --open "$skp" --fonts-dir "$fonts" \
  >"$log" 2>&1
status=$?
set -e

if ! grep -q "cad script: enabled" "$log"; then
  echo "--- host log tail ---" >&2
  tail -40 "$log" >&2
  fail "the cad-script driver never started (see $log)"
fi
if ! grep -q "readback=${readback_seconds}s" "$log"; then
  echo "--- host log tail ---" >&2
  tail -40 "$log" >&2
  fail "this binary does not report the requested read-back delay; rebuild app-linux with the current evidence driver"
fi

python3 - "$log" "$sequence" <<'PY'
import json
import pathlib
import sys

log = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8", errors="replace").splitlines()
marker = "window.__yacr_cad_script -> "
lines = [line.split(marker, 1)[1] for line in log if marker in line]
if not lines:
    print("linux-concept-evidence: FAIL: no cad-script read-back line", file=sys.stderr)
    sys.exit(1)
try:
    data = json.loads(lines[-1])
except json.JSONDecodeError as error:
    print(f"linux-concept-evidence: FAIL: read-back is not JSON: {error}", file=sys.stderr)
    print(lines[-1][:1000], file=sys.stderr)
    sys.exit(1)

seq = sys.argv[2] if len(sys.argv) > 2 else "concept"
if seq == "inference":
    problems = []
    if data.get("failed"):
        problems.append(f"script failed: {data['failed']}")
    if not data.get("ok"):
        problems.append("script ok=false")
    print("linux-concept: base=" + json.dumps(data.get("base") or {}, ensure_ascii=False))
    print("linux-concept: steps=" + json.dumps(data.get("steps") or [], ensure_ascii=False))
    print("linux-concept: inference=" + json.dumps(data.get("faceInference") or {}, ensure_ascii=False))
    print("linux-concept: vertexSnap=" + json.dumps(data.get("vertexSnapOk"), ensure_ascii=False))
    if problems:
        for problem in problems:
            print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
        sys.exit(1)
    print("linux-concept-evidence: PASS (house.skp -> concept -> FollowMe -> face inference/vertex snap)")
    sys.exit(0)
if seq == "materials":
    problems = []
    if data.get("failed"):
        problems.append(f"script failed: {data['failed']}")
    if not data.get("ok"):
        problems.append("script ok=false")
    print("linux-concept: base=" + json.dumps(data.get("base") or {}, ensure_ascii=False))
    print("linux-concept: textures=" + json.dumps(data.get("textures") or {}, ensure_ascii=False))
    print("linux-concept: steps=" + json.dumps(data.get("steps") or [], ensure_ascii=False))
    print("linux-concept: target=" + json.dumps(data.get("target") or {}, ensure_ascii=False))
    print("linux-concept: paint=" + json.dumps(data.get("paint") or {}, ensure_ascii=False))
    print("linux-concept: textureSet=" + json.dumps(data.get("textureSet") or {}, ensure_ascii=False))
    print("linux-concept: textureClear=" + json.dumps(data.get("textureClear") or {}, ensure_ascii=False))
    print("linux-concept: textureRestored=" + json.dumps(data.get("textureRestored") or {}, ensure_ascii=False))
    if problems:
        for problem in problems:
            print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
        sys.exit(1)
    print("linux-concept-evidence: PASS (house.skp -> cad_textures -> PAINT -> MATERIAL TEXTURE set/clear)")
    sys.exit(0)
if seq == "shadows":
    problems = []
    if data.get("failed"):
        problems.append(f"script failed: {data['failed']}")
    if not data.get("ok"):
        problems.append("script ok=false")
    print("linux-concept: base=" + json.dumps(data.get("base") or {}, ensure_ascii=False))
    print("linux-concept: steps=" + json.dumps(data.get("steps") or [], ensure_ascii=False))
    for name in ("before", "castOn", "shadingOff", "castOff", "final"):
        print("linux-concept: " + name + "=" + json.dumps(data.get(name) or {}, ensure_ascii=False))
    if problems:
        for problem in problems:
            print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
        sys.exit(1)
    print("linux-concept-evidence: PASS (house.skp -> SHADOWS CAST ON/OFF -> cad_display)")
    sys.exit(0)
if seq == "components":
    problems = []
    if data.get("failed"):
        problems.append(f"script failed: {data['failed']}")
    if not data.get("ok"):
        problems.append("script ok=false")
    print("linux-concept: base=" + json.dumps(data.get("base") or {}, ensure_ascii=False))
    print("linux-concept: steps=" + json.dumps(data.get("steps") or [], ensure_ascii=False))
    for name in ("twoInstances", "makeUnique", "undo", "redo", "insertNewName", "end"):
        print("linux-concept: " + name + "=" + json.dumps(data.get(name) or {}, ensure_ascii=False))
    make_unique = data.get("makeUnique") or {}
    if make_unique.get("blocksBefore") is None or make_unique.get("blocksAfter") is None:
        problems.append("MAKEUNIQUE block rows missing")
    elif len(make_unique["blocksAfter"]) != len(make_unique["blocksBefore"]) + 1:
        problems.append(
            f"MAKEUNIQUE block count {len(make_unique['blocksBefore'])}->{len(make_unique['blocksAfter'])} is not +1")
    if not make_unique.get("newName"):
        problems.append("MAKEUNIQUE produced no new block name")
    if not make_unique.get("originalPresent"):
        problems.append("MAKEUNIQUE removed the original block definition")
    if not make_unique.get("originalStillHasOneInstance"):
        problems.append("the other reference did not stay on the original definition")
    if not make_unique.get("uniqueInstanceOnNewDefinition"):
        problems.append("the selected reference did not move to the clone")
    undo = data.get("undo") or {}
    if not undo.get("originalRestored") or not undo.get("cloneGone"):
        problems.append(f"UNDO did not restore the old block table: {json.dumps(undo, ensure_ascii=False)}")
    if undo.get("sourceInstances") != 2:
        problems.append(f"UNDO left {undo.get('sourceInstances')!r} original instances, expected 2")
    insert_new = data.get("insertNewName") or {}
    if len(insert_new.get("instances") or []) != 2:
        problems.append(f"INSERT of the derived name did not add a reference: {json.dumps(insert_new, ensure_ascii=False)}")
    if problems:
        for problem in problems:
            print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
        sys.exit(1)
    print("linux-concept-evidence: PASS (synthetic-four-lines.dwg -> BLOCK/INSERT x2 -> MAKEUNIQUE -> UNDO/REDO -> INSERT unique)")
    sys.exit(0)
if seq == "sticky":
    problems = []
    if data.get("failed"):
        problems.append(f"script failed: {data['failed']}")
    if not data.get("ok"):
        problems.append("script ok=false")
    print("linux-concept: base=" + json.dumps(data.get("base") or {}, ensure_ascii=False))
    print("linux-concept: steps=" + json.dumps(data.get("steps") or [], ensure_ascii=False))
    print("linux-concept: sticky=" + json.dumps(data.get("sticky") or {}, ensure_ascii=False))
    if problems:
        for problem in problems:
            print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
        sys.exit(1)
    print("linux-concept-evidence: PASS (house.skp -> concept -> crossing LINE splits the crossed LINE)")
    sys.exit(0)
base = data.get("base") or {}
union = data.get("union") or {}
steps = data.get("steps") or []
problems = []
if data.get("failed"):
    problems.append(f"script failed: {data['failed']}")
if base.get("label") is None:
    problems.append("no document label")
if data.get("domain") != "concept":
    problems.append(f"domain is {data.get('domain')!r}, not 'concept'")
if data.get("meshSelection") != 2:
    problems.append(f"mesh selection is {data.get('meshSelection')!r}, expected 2")
if not data.get("ok"):
    problems.append("script ok=false")
if union.get("before") is None or union.get("after") is None:
    problems.append("union counts missing")
elif union["after"] != union["before"] - 1:
    problems.append(f"union count {union['before']}->{union['after']} is not -1")
pair = union.get("pair") or []
if len(pair) != 2 or pair[0] == pair[1]:
    problems.append(f"union operands are {pair!r}, expected two distinct mesh ids")
if not union.get("operandsGone"):
    problems.append("union left one of its selected operands in the outliner")
new_row_ids = union.get("newRowIds") or []
if len(new_row_ids) != 1:
    problems.append(f"union produced {len(new_row_ids)} new mesh row(s), expected 1")
if not union.get("resultId"):
    problems.append("union result row id missing")
if union.get("error"):
    problems.append(f"union error: {union['error']}")

print("linux-concept: base=" + json.dumps(base, ensure_ascii=False))
print("linux-concept: steps=" + json.dumps(steps, ensure_ascii=False))
print("linux-concept: union=" + json.dumps(union, ensure_ascii=False))
print("linux-concept: erase=" + json.dumps(data.get("eraseFace") or {}, ensure_ascii=False))
print("linux-concept: edge=" + json.dumps(data.get("edgeErase") or {}, ensure_ascii=False))
print("linux-concept: split=" + json.dumps(data.get("faceSplit") or {}, ensure_ascii=False))
print("linux-concept: loop=" + json.dumps(data.get("loopFace") or {}, ensure_ascii=False))
print("linux-concept: paint=" + json.dumps(data.get("loopPaint") or {}, ensure_ascii=False))
erase = data.get("eraseFace") or {}
if not data.get("eraseOk"):
    problems.append(f"eraser face check failed: {json.dumps(erase, ensure_ascii=False)}")
if erase.get("trianglesBefore") is None or erase.get("trianglesAfter") is None:
    problems.append("eraser triangle counts missing")
elif erase["trianglesAfter"] != erase["trianglesBefore"] - 2:
    problems.append(
        f"eraser removed {erase['trianglesBefore'] - erase['trianglesAfter']} triangles, expected a 2-triangle face")
elif not erase.get("cleared"):
    problems.append("eraser did not clear the dead face selection")
elif erase.get("trianglesRestored") != erase["trianglesBefore"]:
    problems.append(f"UNDO left {erase.get('trianglesRestored')} triangles, expected {erase['trianglesBefore']}")
edge = data.get("edgeErase") or {}
if not data.get("edgeEraseOk"):
    problems.append(f"eraser edge merge failed: {json.dumps(edge, ensure_ascii=False)}")
if edge.get("facesBefore") is None or edge.get("facesAfter") is None:
    problems.append("eraser edge face counts missing")
elif edge["facesAfter"] != edge["facesBefore"] - 1:
    problems.append(
        f"edge merge left {edge['facesAfter']} faces, expected {edge['facesBefore'] - 1}")
elif edge.get("trianglesAfter") != edge.get("trianglesBefore"):
    problems.append("edge merge changed the triangle count")
elif edge.get("facesRestored") != edge["facesBefore"]:
    problems.append(f"UNDO left {edge.get('facesRestored')} faces, expected {edge['facesBefore']}")
split = data.get("faceSplit") or {}
if not data.get("faceSplitOk"):
    problems.append(f"LINE face split failed: {json.dumps(split, ensure_ascii=False)}")
if split.get("facesBefore") is None or split.get("facesAfter") is None:
    problems.append("LINE split face counts missing")
elif split["facesAfter"] != split["facesBefore"] + 1:
    problems.append(
        f"LINE split left {split['facesAfter']} faces, expected {split['facesBefore'] + 1}")
elif not split.get("trianglesAfter", 0) > split.get("trianglesBefore", 0):
    problems.append("LINE split did not add the boundary triangles")
loop = data.get("loopFace") or {}
if not data.get("loopFaceOk"):
    problems.append(f"closed LINE loop did not create one face: {json.dumps(loop, ensure_ascii=False)}")
elif loop.get("faces") != 1 or loop.get("triangles") != 1:
    problems.append(f"loop face is {loop.get('faces')} face(s) / {loop.get('triangles')} triangle(s), expected 1/1")
paint = data.get("loopPaint") or {}
if not data.get("loopPaintOk"):
    problems.append(f"loop face was not paintable: {json.dumps(paint, ensure_ascii=False)}")
if problems:
    for problem in problems:
        print(f"linux-concept-evidence: FAIL: {problem}", file=sys.stderr)
    sys.exit(1)
print("linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> LINE split/loop face+paint -> ERASE face/edge + UNDO -> Union)")
PY
parse_status=$?
if (( parse_status != 0 )); then
  echo "--- host log tail ---" >&2
  tail -60 "$log" >&2
  exit 1
fi

echo "linux-concept-evidence: note: synthetic DOM input, not an OS mouse; no pixel/performance claim"
