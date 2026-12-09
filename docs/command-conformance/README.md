# Command conformance: official-document verification

This directory is a **behaviour-level** verification lane for commands. It is not
another command inventory. `docs/autocad-2026-command-coverage.md` answers “does
the name exist and what is its declared boundary?”; this lane answers “does the
observable command flow match the official command reference?”.

The first two specs are `LINE` and `CIRCLE`. The framework is deliberately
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

Baseline on the `dom-canvas` web carrier (2026-12-09): **973 smoke rows, 966 PASS,
7 FAIL, 0 BLOCKED** (plus the eight deep specs below). The seven measured gaps are:

| Command | Declared | Measured |
| --- | --- | --- |
| `EDITTIME` | 部分实现 | `RuntimeError: unreachable` — the wasm session dies. |
| `JULIAN` | 完整实现 | `RuntimeError: unreachable` — the wasm session dies. |
| `TIME` | 部分实现 | `RuntimeError: unreachable` — the wasm session dies. |
| `SAVE` | 部分实现 | `RuntimeError: unreachable` through `shell_command`; the host save gate may intercept the UI path, but the shared API is not panic-safe. |
| `QSAVE` | 部分实现 | same `SAVE` path. |
| `SAVEAS` | 部分实现 | same `SAVE` path. |
| `OPTIONS` | 已实现 | No exact completion row; Enter would submit `-INPUTSEARCHOPTIONS`. The Options dialog is reachable from chrome, not from the typed word. |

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

| Command | Native result | Key gaps |
| --- | --- | --- |
| `DIMLINEAR` | **PASS 4/4** | none |
| `RECTANG` | PARTIAL 3/4 | no “specify first corner” prompt |
| `ARC` | PARTIAL 3/4 | no “specify start point” prompt |
| `PLINE` | PARTIAL 3/5 | no start/next point prompt |
| `LINE` | PARTIAL 3/6 | no first-point prompt; typed `#4.0,6.75` does not add a point; preview red check fails |
| `CIRCLE` | PARTIAL 4/9 | no centre prompt/methods; typed radius is swallowed |
| `ERASE` | **PASS 2/2** | pre-selected line erased, selection empty |
| `MOVE` | **PASS 3/3** | pre-selected line moved, start row changed |

The native LINE preview capture measured **266 magenta pixels and 0 red pixels**
(mean RGB ≈ `(165,128,171)`), matching the web finding. The full run, logs and
PNG evidence are in `native-status.md/json`.

## Current coverage and baseline (2026-12-09)

Deep behaviour specs: **LINE**, **CIRCLE**, **RECTANG**, **ARC**, **PLINE**,
**DIMLINEAR**, **ERASE**, **MOVE**. Baseline: **LINE 3/12**, **CIRCLE 7/12**,
**RECTANG 3/4**, **ARC 3/5**, **PLINE 3/5**, **DIMLINEAR 5/5**, **ERASE 1/1**,
**MOVE 1/1**; no blocked measurements. The
checked-in `status.md` is the authoritative web result and `native-status.md` is
the native Wayland result.

### LINE

- **No first/next-point prompt.** The status bar shows `Line / 0 points`, not
  “Specify first point” / “Specify next point”.
- **No dynamic input.** There is no coordinate label near the crosshair.
- **Manual coordinates are swallowed.** Typing `#4.0,6.75` or `4.0,6.75` while
  LINE is capturing does not add a point and does not produce a visible refusal;
  the capture stays at zero points. The command-line and dynamic-input forms
  (`x,y` / `@x,y` and `#x,y` / `x,y`) both fail.
- **Close/Undo are not routed to the active capture.** `C` is interpreted as
  another command (`cal.unsupported`), and `U` as another command
  (`ucs.unsupported`); the LINE point count and entity count do not change.
- **The preview exists but is magenta.** The measured mean colour is
  approximately `(178, 113, 169)` with a red share of `0`; the official LINE
  reference shows a red preview.
- **The status-bar coordinate readout works after a pointer-down**, but stays
  `—, —` on hover without one. This is why the status-bar and near-cursor checks
  are separate.

### CIRCLE

- **No centre prompt.** The active prompt does not say “Specify center point”.
- **The prompt does not advertise the other methods.** It does not name `3P`,
  `2P` or `Ttr`.
- **The methods exist but only as separate commands.** `CIRCLE 3P`, `CIRCLE 2P`
  and `CIRCLE D` create circles correctly; typing `3P` / `2P` at the active
  `CIRCLE` prompt also starts those modes.
- **`Ttr` is missing.** Typing it at the prompt does not start a tangent mode.
- **No Diameter option at the radius prompt.**
- **A typed radius is swallowed.** After picking the centre, typing `2.5` does
  not create the circle; the capture stays at one point.
- **The live circle preview exists.** The preview check passes; its colour is
  not asserted here because the official CIRCLE page does not state the LINE
  preview's red colour.

## Relationship to the coverage document

`docs/autocad-2026-command-coverage.md` remains the single inventory of command
names and their declared implementation boundaries. This directory adds the
official-reference behaviour checks and their run results. Neither document
authorises an “AutoCAD compatible” claim: a `PASS` here means the named
requirements passed on the `dom-canvas` web carrier under software rasterisation
in that run.
