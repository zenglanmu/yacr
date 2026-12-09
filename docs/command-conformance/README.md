# Command conformance: official-document verification

This directory is a **behaviour-level** verification lane for commands. It is not
another command inventory. `docs/autocad-2026-command-coverage.md` answers “does
the name exist and what is its declared boundary?”; this lane answers “does the
observable command flow match the official command reference?”.

The first specs were `LINE` and `CIRCLE`. The framework is deliberately
data-driven so more commands can be added without writing another browser
harness.

## What is verified

Every requirement is a runnable check with four parts:

1. an official Autodesk help URL and a short quote/paraphrase of the clause;
2. a declarative `check` (prompt text, option keyword, coordinate entry, live
   cursor coordinate, preview colour, option effect, creation mode, ...);
3. a fresh `NEW` document for each requirement;
4. a `pass`/`fail`/`blocked` result plus the observed state and evidence files.

The runner drives the **production chrome**: `#cad-command` for typed lines,
Playwright's real mouse for CAD picks, and the session's own `shell_status()` /
`probe_input` lane. It never calls a session API to manufacture a result.

## Screenshot contract

Screenshots are `page.screenshot({clip: #cad-canvas})`, decoded back inside the
page with `createImageBitmap`. That is the same contract as
`scripts/web-ui-smoke.cjs` and `scripts/canvas-pixels.cjs`: the page's own
composited output, not a system screenshot tool, not the desktop framebuffer, not
`grim`/`gnome-screenshot`/`x11grab`.

A preview check captures two frames (pointer on the first pick, then pointer on
the second pick), excludes small disks around both pointer positions, and judges
the pixels that changed. The crosshair/snap markers cannot be mistaken for the
preview. The report records the mean RGB and the share of red pixels, so “preview
exists but is magenta” and “no preview” are different findings.

The native Wayland `cad_capture_full` path is the other project capture contract,
but it has no automated pointer lane. **This harness does not run native Wayland,
Windows, macOS, Android or a real GPU.** A web-carrier result is web-carrier
evidence only.

The near-cursor coordinate check reads **visible DOM text** near the pointer
(outside the status bar and command region). A dynamic-input HUD drawn only into
the CAD canvas would not be measurable by that check; adding it requires a new
measurement kind (for example a screenshot region + OCR, or a stable DOM
attribute) rather than weakening this one.

## Status semantics

| Status | Meaning |
| --- | --- |
| `PASS` | The observed behaviour matched the requirement in this run. |
| `FAIL` | The harness measured the behaviour and it contradicted the requirement. This is a real gap. |
| `BLOCKED` | The harness could not measure (browser/page failure). Not a pass, not a gap claim. |

Exit codes: `0` every selected requirement passed, `1` at least one measured gap,
`2` the harness could not run or a measurement was blocked.

## Run

```bash
# Browser bundle (once)
bash scripts/build-web-ui.sh

# Playwright is intentionally not a repository dependency
(cd /tmp/opencode/pw && npm i playwright@1.64.1)

NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --specs LINE,CIRCLE --verbose \
  --evidence /tmp/opencode/yacr-command-conformance

# Recheck one requirement while fixing it
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --requirement line.preview.red --verbose

# Regenerate the checked-in status page after an intentional run
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --update-status

# Full 981-name smoke catalog (router + chrome-local; ~5-8 min)
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --catalog-only --update-status

# Batch the catalog (offset/limit) or filter by declared status
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --catalog-only --status complete --limit 100
```

`--list` loads and validates the specs without Playwright. The static contract
test is `python3 scripts/test-command-conformance.py`.

## Spec shape

```json
{
  "id": "LINE",
  "displayName": "LINE",
  "official": {
    "url": "https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F",
    "title": "LINE（命令）",
    "retrieved": "2026-12-09"
  },
  "requirements": [
    {
      "id": "line.preview.red",
      "title": "The LINE preview is red",
      "doc": "The official figure shows the in-progress segment in red.",
      "check": { "kind": "preview-color", "command": "LINE", "requireRed": true }
    }
  ]
}
```

`doc` is the clause the requirement is accountable to. `check` is the one
measurement; a requirement that cannot be measured is `BLOCKED`, never silently
omitted. `--list` validates the same object without launching a browser.

## Add a command

1. Copy an existing spec in `specs/` and set `id`, `displayName`, `official` and
   `requirements`.
2. For each official clause add one requirement: a stable `id`, a one-sentence
   `title`, the clause as `doc`, and one `check`.
3. Use only the check kinds listed in `scripts/lib/command-conformance/config.cjs`
   (`CHECK_KINDS`); add a new kind there and in `checks.cjs` only when the
   official behaviour needs a measurement the existing kinds cannot express.
4. Run the spec. A failing requirement is a finding; do not weaken it to make it
   pass. Record the boundary in the requirement's `doc` if the official reference
   is silent or the check is intentionally scoped (for example “TTR starts the
   method; tangency geometry is not asserted”).
5. Regenerate `status.md` and commit the spec, the status report and the harness
   change together.

## Full command catalog (981 names)

`docs/command-conformance/catalog.json` is generated from
`docs/autocad-2026-command-coverage.md` and the frontend's local-selector tables.
Every official name has one smoke profile:

- `router-smoke` (the 932 names that reach the shared router): the runner calls the
  session's own `shell_command` after `CANCEL` + `NEW`. `{"accepted":true}` or a
  session-side named refusal proves the name is routed; a
  `unsupported CAD command:` refusal is a gap.
- `chrome-smoke` (47 chrome-local selectors): the runner types the word through
  `#cad-command`, requires its exact completion row, records the surface/alerts,
  and reloads the page so a selector that hides the command line cannot poison the
  next command.
- Commands that panic the wasm session are recorded as `session-crash` and the
  page is reloaded before the next command, so one crash cannot cascade.

Regenerate the catalog after the coverage document or local-selector table changes:

```bash
python3 scripts/build-command-conformance-catalog.py
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --catalog-only --update-status
```

Baseline on the `dom-canvas` web carrier (2026-12-09): **973 smoke rows, 973 PASS,
0 FAIL, 0 BLOCKED** (plus the eight deep specs below). The previously measured
gaps are closed: the wasm clock/save panic (`EDITTIME`, `JULIAN`, `TIME`, `SAVE`,
`QSAVE`, `SAVEAS`) was a `std::time::SystemTime` call on `wasm32-unknown-unknown`,
now routed through `web-time`; `OPTIONS` has an exact chrome-local completion row.

A catalog PASS is a route check, never a behavioural acceptance. The deep specs
are the only place where prompts/coordinates/previews/options are asserted.

## Native Wayland lane

The native lane uses the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver in
the real Tauri/WebKitGTK `native-below` host:

```bash
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
  node scripts/command-conformance-native.cjs --update-status
```

- It launches `target/release/yacr --open fixtures/dwg/synthetic-four-lines.dwg`
  under `GDK_BACKEND=wayland`. There is no X11/XWayland fallback: without
  `WAYLAND_DISPLAY`/`XDG_RUNTIME_DIR` it exits 2.
- The scenario is JavaScript evaluated in the real main webview. Commands are
  typed into the production `#cad-command`; clicks/moves are `PointerEvent`
  dispatches on `.native-input`; every assertion reads the host's own
  `cad_status`. This is **synthetic IPC/DOM input, not a real OS mouse**.
- Visual checks use the native `cad_capture_full` PNG (`YACR_PROBE_CAPTURE_FULL`),
  decoded by `scripts/lib/command-conformance/png.cjs`; no system screenshot tool.
- A crashed/absent session is `BLOCKED`; the page/app is restarted per scenario.

Baseline (2026-12-09, native Wayland, Quadro P620 Vulkan, fixture
`synthetic-four-lines.dwg`):

| Command | Native result | Notes |
| --- | --- | --- |
| `DIMLINEAR` | **PASS 4/4** | prompts and creation |
| `RECTANG` | **PASS 4/4** | first/other-corner prompts, creation |
| `ARC` | **PASS 4/4** | start/second prompts, creation |
| `PLINE` | **PASS 5/5** | start/next prompts, creation |
| `LINE` | **PASS 6/6** | first/next prompts, typed `#4.0,6.75`, red preview |
| `CIRCLE` | **PASS 9/9** | centre/method prompts, 3P, typed radius |
| `ERASE` | **PASS 2/2** | pre-selected line erased, selection empty |
| `MOVE` | **PASS 3/3** | pre-selected line moved, start row changed |

The native LINE preview capture is red (`redShare` above the 0.55 threshold; the
antialiased pink edges count as red, not magenta). The full run, logs and PNG
evidence are in `native-status.md/json`.

## Current coverage and baseline (2026-12-09)

Deep behaviour specs: **LINE**, **CIRCLE**, **RECTANG**, **ARC**, **PLINE**,
**DIMLINEAR**, **ERASE**, **MOVE**. Web baseline: **LINE 12/12**, **CIRCLE
12/12**, **RECTANG 4/4**, **ARC 5/5**, **PLINE 5/5**, **DIMLINEAR 5/5**,
**ERASE 1/1**, **MOVE 1/1**; native baseline is the table above. No blocked
measurements. The checked-in `status.md` is the authoritative web result and
`native-status.md` is the native Wayland result.

### What the LINE spec now measures

- The first/next-point prompts, Close/Undo on the next-point prompt, exact
  absolute/relative coordinate entry, a live near-cursor coordinate overlay, the
  status-bar readout, and a red preview.
- `C` closes the captured chain back to its first point and commits it; `U` drops
  the most recent segment and keeps the capture live. Both are routed to the
  active capture before command admission.
- A LINE capture is a continuous chain (at least two points, more accepted until
  Enter); a two-point open capture is still one LINE entity, and a longer/closed
  capture commits one LINE per segment in one transaction.

### What the CIRCLE spec now measures

- The centre prompt advertises `3P`, `2P` and `Ttr`; the radius prompt advertises
  `Diameter`.
- `3P`, `2P`, `D` and `Ttr` start their own captures. `Ttr` is a real
  tangent-tangent-radius capture: two LINE picks and a typed radius, solved from
  the two offset-line intersections. Other TTR participant pairs (circles, arcs,
  splines, non-`+Z` or parallel lines) and a missing/zero radius are named
  refusals, not fake circles.
- A typed radius after the centre pick completes the circle (the value lane sets
  the parameter and confirms in one owner-thread step).

### Evidence boundary

These are behaviour results on the `dom-canvas` web carrier under software
rasterisation and on the Linux Wayland `native-below` host with synthetic
DOM/IPC input. Windows/macOS/Android and real GPU/pixel/performance acceptance
remain **NOT RUN**.

## Pending deep specs (authored, NOT RUN)

The following specs were added from the AutoCAD 2024 CHS command reference and
are **authored only**. No acceptance run has been performed for them: they have
no `status.md`/`native-status.md` row, and `catalog.json` still reflects the
eight accepted deep specs. A written spec is not evidence.

- Draw: `POLYGON`, `ELLIPSE`, `POINT`, `SPLINE`, `XLINE`, `RAY`
- Annotation: `TEXT`, `MTEXT`, `DIMALIGNED`, `DIMORDINATE`, `DIMANGULAR`,
  `DIMRADIUS`, `DIMDIAMETER`, `DIMCENTER`
- Modify: `COPY`, `ROTATE`, `SCALE`, `MIRROR`, `OFFSET`

They use the existing declarative check kinds. The modify specs reuse the
`selection-command` transform branches (`copied`, `rotated`, `scaled`,
`mirrored`, `offset`). Native scenarios were authored for all 19 as well, using
the generic `YACR_PROBE_CAD_SCRIPT_FILE` command/click/key/assert steps; they are
**NOT RUN** too.

A second authored batch covers the remaining interactive families:

- Draw/annotation: `HATCH`, `DONUT`, `BOX`, `CYLINDER`, `CONE`, `SPHERE`,
  `TORUS`, `WEDGE`
- Modify/array: `ARRAYRECT`, `ARRAYPOLAR`, `TRIM`, `EXTEND`, `FILLET`,
  `CHAMFER`
- Blocks: `BLOCK`, `INSERT`

`HATCH`, the arrays, the corner commands and the block commands use the new
`workflow` check kind: setup geometry and the command still run through
`#cad-command` and real pointer picks, and the typed parameters/text use the
session's own `cad_set_tool_parameter` / `cad_set_tool_text` wire channel.
`DONUT` uses its declared typed command line.

The 3D primitives (`BOX`/`CYLINDER`/`CONE`/`SPHERE`/`TORUS`/`WEDGE`) take a
structured `CommandPayload` (`Points`/`Solid`) at the command layer. The chrome
command line does not carry that payload, so their specs use `payload-required`:
they assert the stable `<name>.requires_points` refusal and an unchanged drawing.
They are **carrier-boundary checks, not creation checks**; creation remains
covered by the existing Rust/kernel contract tests, not this lane. The second
batch is web-lane only: it has no native scenarios yet.

When acceptance is requested, run the web lane first, then the native lane, then
regenerate the catalog:

```bash
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --update-status
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
  node scripts/command-conformance-native.cjs --update-status
python3 scripts/build-command-conformance-catalog.py
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --catalog-only --update-status
```

## Relationship to the coverage document

`docs/autocad-2026-command-coverage.md` remains the single inventory of command
names and their declared implementation boundaries. This directory adds the
official-reference behaviour checks and their run results. Neither document
authorises an “AutoCAD compatible” claim: a `PASS` here means the named
requirements passed on the `dom-canvas` web carrier under software rasterisation
in that run.
