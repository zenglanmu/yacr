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

# A `--specs` run with `--update-status` merges just those rows and drops rows
# whose spec file was deleted; a full run (no `--specs`) rewrites the whole file.
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --specs LAYOUT --update-status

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

A `workflow` measurement aims its pointer either at the documented `clicks`
fractions or, when the target is too small to hit reliably, at the entity's own
production selection rows (`clickEntityRow: "position"`, optional
`clickEntityHeightRow: "height"`). The row-derived form runs a production
`SELECTALL`, converts the entity's **world** position with the click-time
`#cad-canvas` rect and the live `cad_status.camera`, and then issues a real
Playwright pointer click. It never calls a selection API to perform the edit, and
it still asserts the creation/edit effect the requirement names.

### `official.url` hygiene

`official.url` must be a **live** Autodesk 2024 page, not a plausible-looking
identifier:

* **Official command** (the name exists in `catalog.json`): link the command page
  `https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-<real>.htm`
  and set `official.title` to the page title it actually returns. Swapping
  `CHS`/`ENU` in the same GUID yields the other locale. Express tools keep their
  own page title (`LAYOUTMERGE (Express Tool)`), dash-prefixed commands keep the
  dash (`-LAYER`, `-DIMSTYLE`).
* **Project-invented command** (`BOM*`, `DRAW*`, `LEVEL*`, `DATUM*`,
  `SECTIONVIEW`, `DETAILVIEW`, `MAKEDRAWING`, `NEWSHEET`, …): Autodesk publishes
  no page, so point at the official command index
  `https://help.autodesk.com/view/ACD/2024/CHS/?page=commands` — the same value
  as `OFFICIAL_INDEX` in `scripts/build-command-conformance-catalog.py` — and say
  so in `official.title`. Never invent a GUID for such a command.
* Verify before committing: `curl -s -o /dev/null -w '%{http_code}' <url>` must
  print `200`. The `?guid=` viewer form answers `200` even for a nonexistent
  GUID, so it is not a validity check; only
  `cloudhelp/2024/<CHS|ENU>/AutoCAD-Core/files/GUID-….htm` proves the page
  exists. Placeholder shapes (`GUID-…111111-1111-2222-3333-444444444444`) are
  always 404.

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

Baseline on the `dom-canvas` web carrier (2026-12-10): **796 smoke rows, 796 PASS,
0 FAIL, 0 BLOCKED** (the 207 deep specs below are excluded from the smoke). The
earlier 973-row baseline was superseded when the deep set grew from 8 to 207.

A catalog PASS is a route check, never a behavioural acceptance. The deep specs
are the only place where prompts/coordinates/previews/options are asserted.

## Native Wayland lane

The native lane uses the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver in
the real Tauri/WebKitGTK `native-below` host:

```bash
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
  node scripts/command-conformance-native.cjs --update-status

# `--specs` + `--update-status` merges just those scenarios; no `--specs`
# rewrites (and prunes) the whole native status file.
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
  node scripts/command-conformance-native.cjs --specs LAYOUT --update-status \
  --evidence /tmp/opencode/yacr-native-layout --at 10 --readback 10 --timeout 40
```

- It launches `target/release/yacr --open fixtures/dwg/synthetic-four-lines.dwg`
  under `GDK_BACKEND=wayland`. There is no X11/XWayland fallback: without
  `WAYLAND_DISPLAY`/`XDG_RUNTIME_DIR` it exits 2.
- The scenario is JavaScript evaluated in the real main webview. Commands are
  typed into the production `#cad-command`; clicks/moves are `PointerEvent`
  dispatches on `.native-input`; every assertion reads the host's own
  `cad_status`. This is **synthetic IPC/DOM input, not a real OS mouse**.
- Typed text/values use the session's own `cad_set_tool_text` / `cad_tool_value`
  wire commands (`session` step); no direct session mutation.
- Visual checks use the native `cad_capture_full` PNG (`YACR_PROBE_CAPTURE_FULL`),
  decoded by `scripts/lib/command-conformance/png.cjs`; no system screenshot tool.
- A crashed/absent session is `BLOCKED`; the page/app is restarted per scenario.

Native baseline (2026-12-10, Wayland, Quadro P620 Vulkan, fixture
`synthetic-four-lines.dwg`): **117 scenarios, 117 PASS, 0 PARTIAL, 0 BLOCKED**.

All native scenarios now pass. The former `ELLIPSE`/`POINT`/`SPLINE`
prompt-text gaps are fixed by the named step prompts (the same catalog copy the
web lane reads).

The full run and PNG evidence are in `native-status.json`. The 90 specs
outside this native set are **web-lane only** for now.

## Current coverage and baseline (2026-12-10)

**Deep behaviour specs: 207 commands.**

- Draw/create: `LINE`, `CIRCLE`, `ARC`, `RECTANG`, `PLINE`, `POLYGON`,
  `ELLIPSE`, `POINT`, `SPLINE`, `XLINE`, `RAY`, `HATCH`, `DONUT`, `WIPEOUT`,
  `SOLID`, `MLEADER`, `MLINE`, `QLEADER`, `LEADER`, `BOUNDARY`, `SPLINEDIT`
- 3D primitives: `BOX`, `CYLINDER`, `CONE`, `SPHERE`, `TORUS`, `WEDGE`
- Annotation: `TEXT`, `MTEXT`, `DIMALIGNED`, `DIMLINEAR`, `DIMORDINATE`,
  `DIMANGULAR`, `DIMRADIUS`, `DIMDIAMETER`, `DIMCENTER`
- Modify/array: `ERASE`, `MOVE`, `COPY`, `ROTATE`, `SCALE`, `MIRROR`, `OFFSET`,
  `ALIGN`, `STRETCH`, `BREAK`, `BREAKATPOINT`, `TRIM`, `EXTEND`, `FILLET`,
  `CHAMFER`, `JOIN`, `EXPLODE`, `ARRAYRECT`, `ARRAYPOLAR`, `ARRAYPATH`, `DIVIDE`,
  `PEDIT`, `MATCHPROP`, `DIMBASELINE`, `DIMCONTINUE`, `LENGTHEN`, `CHPROP`,
  `SCALETEXT`, `TEXTEDIT`, `HATCHEDIT`, `DIMROTATED`, `DIMEDIT`, `DIMTEDIT`,
  `MLEADEREDIT`, `DIMSPACE`, `DIMOVERRIDE`, `GROUP`, `UNGROUP`, `QDIM`, `TSCALE`,
  `SELECTSIMILAR`, `OVERKILL`, `TXT2MTXT`, `TCASE`, `TEXTFIT`, `TEXTMASK`,
  `TEXTUNMASK`, `SSX`, `FLATTEN`, `GETSEL`, `TORIENT`, `TJUST`, `QSELECT`,
  `FILTER`, `MLEADERCOLLECT`, `JUSTIFYTEXT`, `TEXTALIGN`, `GRID`, `ORTHO`,
  `PAN`, `VIEW`, `ZOOM`, `SNAP`, `ARRAY`, `MINSERT`, `TOLERANCE`, `TCIRCLE`,
  `TCOUNT`, `TXTEXP`, `TABLE`, `LAYOUT`, `MVIEW`, `GRADIENT`, `SETBYLAYER`,
  `CENTERMARK`, `CENTERLINE`, `DIMREASSOC`, `TABLEDIT`, `MATCHCELL`, `NEWVIEW`,
  `ATTDEF`, `ATTEDIT`, `LAYOFF`, `LAYFRZ`, `LAYLCK`, `LAYULK`, `LAYCUR`,
  `LAYERSTATE`, `LAYDEL`, `LAYMCH`, `LAYMRG`, `BOMSET`, `BOMDELETE`,
  `BOMCOLUMN`, `BOMTEMPLATE`, `LAYISO`, `LAYMCUR`, `LAYTHW`, `LAYERP`,
  `BOMDERIVED`, `BOMTEMPLATESAVE`, `LEVEL`, `LEVELEDIT`, `GEOMCONSTRAINT`,
  `DIMCONSTRAINT`, `UNITS`, `-LAYER`, `LAYWALK`, `LAYON`, `NEWSHEET`,
  `DATUMPLANE`, `DATUMAXIS`, `MAKEDRAWING`, `DRAWNOTE`, `DRAWTITLE`, `DRAWDIM`,
  `DRAWVIEW`, `DRAWMODELITEMS`, `DETAILVIEW`, `SECTIONVIEW`, `SETVAR`,
  `RENAME`, `PURGE`, `PSPACE`, `MSPACE`, `GROUPEDIT`, `-GROUP`,
  `LAYOUTMERGE`, `VSCURRENT`, `LAYOUTWIZARD`, `DIMSTYLE`, `-DIMSTYLE`,
  `TABLESTYLE`, `CHSPACE`, `VPORTS`, `MVSETUP`, `PLOTSTYLE`,
  `PLOTTERMANAGER`, `STYLESMANAGER`, `UCS`, `UCSMAN`, `FIELD`, `REGION`,
  `PREVIEW`, `PUBLISH`, `WBLOCK`, `XATTACH`, `XBIND`, `LAYTRANS`,
  `CONVERTPSTYLES`, `DIMARC`, `DIMINSPECT`, `3DALIGN`, `3DARRAY`, `3DFACE`,
  `3DPOLY`, `ACISIN`, `ACISOUT`, `ATTACH`, `ATTEXT`, `DGNATTACH`, `DIMEX`,
  `DIMIM`, `DIMJOGGED`, `DWFATTACH`, `HYPERLINK`, `MESH`, `PDFATTACH`,
  `PDFIMPORT`
- Blocks: `BLOCK`, `INSERT`

**Web baseline: 207 full PASS, 0 PARTIAL, 0 BLOCKED.** The two former partials are
now measured end-to-end:

| Command | Web result | What changed |
| --- | --- | --- |
| `DIMANGULAR` | PASS 3/3 | the first prompt advertises `Arc`/`Circle`/`Line`/vertex, and the host derives the three-point form from a +Z arc/circle pick (arc: centre/start/end, then the location; circle: centre/first endpoint, then the second endpoint and the location). Folded polylines and off-plane curves are named refusals. |
| `TEXTEDIT` | PASS 2/2 | the workflow no longer guesses a canvas fraction: it reads the TEXT entity's production selection `position`/`height`, converts that world point with the click-time canvas rect/camera, and issues the real pointer click there before submitting `New`. This was a measurement-aim bug, not a product pick gap. |

`ATTDEF` now passes on a blank document: `New` installs the documented
`STANDARD` text style (`StyleId(0)`) in the blank STYLE table, so the write-path
reference resolves. Before that fix the check failed with
`Invariant("entity ... attribute definition references missing style StyleId(0)")`.
The regression test is
`attdef_writes_on_a_blank_document_that_carries_the_standard_style` in
`crates/cad-app/src/tests/attribute_commands/ref_of.rs`.

The checked-in `status.md` is the authoritative web result and
`native-status.md` is the native Wayland result.

### What the LINE spec measures

- The first/next-point prompts, Close/Undo on the next-point prompt, exact
  absolute/relative coordinate entry, a live near-cursor coordinate overlay, the
  status-bar readout, and a red preview.
- `C` closes the captured chain back to its first point and commits it; `U` drops
  the most recent segment and keeps the capture live. Both are routed to the
  active capture before command admission.
- A LINE capture is a continuous chain (at least two points, more accepted until
  Enter); a two-point open capture is still one LINE entity, and a longer/closed
  capture commits one LINE per segment in one transaction.

### What the CIRCLE spec measures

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
remain **NOT RUN**. A web/native `PASS` here is not an AutoCAD-compatibility
claim.

### 3D primitive boundary

The 3D primitives (`BOX`/`CYLINDER`/`CONE`/`SPHERE`/`TORUS`/`WEDGE`) take a
structured `CommandPayload` (`Points`/`Solid`) at the command layer. The chrome
command line does not carry that payload, so their specs use `payload-required`:
they assert the stable `<name>.requires_points` refusal and an unchanged drawing.
They are **carrier-boundary checks, not creation checks**; creation remains
covered by the existing Rust/kernel contract tests, not this lane.

### Unobservable commands (explicit boundary)

`DRAWORDER` was exercised while authoring this batch, but the current
`cad_status` projection does not expose draw order and the observed
`draw_order` value stayed `0`, so it is **not counted as a deep check**.
`VPOINT` and `-VPOINT 1,1,1` also left `view.eye` unchanged in this projection
and are not counted.
`TEXTALIGN` and `JUSTIFYTEXT` are now measured through the canvas render diff
instead of a status row and are part of the deep set.
`ATTDEF` was a failing deep check until the blank document started
carrying the `STANDARD` text style; it now passes, and the blank-database fix is
pinned by a Rust regression test.
Layer commands are measured through the session's own `cad_layers` read
(`expectLayers` on the web lane, `layerEquals` on the native lane), not through
a screenshot: `LAYOFF`/`LAYFRZ` assert the honored `visible` flag and the
`overridden` marker, `LAYLCK`/`LAYULK` assert `locked`, `LAYCUR` asserts the
selection row's `layer`, and `LAYERSTATE` saves a real `off` table row, mutates
it, and restores it. `LAYISO` asserts the selected layer stays visible while the
other entity layer is hidden; `LAYMCUR` asserts the current-layer flag moved;
`LAYTHW` thaws a frozen layer; `LAYERP` pops the override `LAYOFF` left behind. `ATTEDIT` is web-only because its observable effect is the
rendered attribute text (canvas diff); `DIMOVERRIDE` now also asserts a canvas
change so the override is not only an entity-count no-op.
The drawing-BOM edits are measured through `cad_status.drawingBom`:
`BOMSET 1 QTY 5` changes a row quantity, `BOMDELETE 1` removes a row and
renumbers the rest, `BOMCOLUMN ADD` adds a document column, `BOMDERIVED ADD` adds a
QTY-derived column, `BOMTEMPLATESAVE` stores a named template, and
`BOMTEMPLATE HEADER ITEM NUMBER` rewrites the header. `LEVEL`/`LEVELEDIT` assert
the `cad_status.levels` row (name/elevation); `GEOMCONSTRAINT HORIZONTAL` and
`DIMCONSTRAINT 100` assert `constraintCount`. `UNITS LENGTH SCIENTIFIC` and
`UNITS ANGLE RADIANS 2` assert the `cad_status.units` block, and the `VIEW`
spec now also covers `VIEW DELETE` and `VIEW RESTORE` (camera scale returns to
the saved value after `ZOOM 2`); `NEWVIEW` covers both the name and `WINDOW`
forms. `-GROUP CREATE` is measured through `cad_status.groups` on web and native,
and `GROUP DELETE` drops the named group; `LAYOUTMERGE L1 L2` folds the source
layout into the target and leaves one `layouts` row. `VSCURRENT WIREFRAME`
asserts a real `visualStyle` change (SHADED→WIREFRAME) on web and native;
`LAYOUTWIZARD W1` creates a named paper layout (`layouts` length 1).
`CadStatus` gained an additive `dimStyle` key; `DIMSTYLE NEW/RENAME/SET` and
`-DIMSTYLE SET` assert the real current-style name (Standard→D1→D2→D1) on web
and native. `TABLESTYLE T1` is observed through the selected table's existing
`style_name` row (Standard→T1), so no new wire read was needed. `CHSPACE` moves a
selected model line into paper space and asserts the selection `space` row
becomes `paper(1)` on web and native. `VPORTS 2 2` creates a 2×2 paper viewport
grid and asserts `layouts.0.viewportCount = 4`; `MVSETUP 2 2 1:100` asserts the
same count with a scaled grid. `APERTURE <n>` is **not** counted: the set form
is documented as unimplemented, but the run changes neither
`cad_settings.apertureSize` nor emits a named refusal, so it is a silent no-op
and remains explicit debt. `PLOTSTYLE`, `PLOTTERMANAGER`, `STYLESMANAGER`, `UCS`, `UCSMAN`, `FIELD`,
`REGION`, `PREVIEW`, `PUBLISH`, `WBLOCK`, `XATTACH`, `XBIND`, `LAYTRANS`,
`CONVERTPSTYLES`, `DIMARC`, `DIMINSPECT`, `3DALIGN`, `3DARRAY`, `3DFACE`,
`3DPOLY`, `ACISIN`, `ACISOUT`, `ATTACH`, `ATTEXT`, `DGNATTACH`, `DIMEX`, `DIMIM`,
`DIMJOGGED`, `DWFATTACH`, `HYPERLINK`, `MESH`, `PDFATTACH` and `PDFIMPORT` are
**named-boundary** checks: each run must refuse with its stable `*.unsupported`
code, not fabricate the model. `TEXTFIT` was
measured against the wrong field: the command writes the text **width factor**,
not the height, so the spec now asserts the rendered canvas change instead of a
height row. `TEXTEDIT` starts through the session (no completion row); the native lane
picks the text and edits it to `New` end-to-end, while the web pointer pick never
registers, so the web lane stays PARTIAL 1/2 with that explicit carrier gap. The `-LAYER` spec covers NEW, SET,
COLOR, LWEIGHT, PLOT and RENAME against `cad_layers`, including the renamed
layer's preserved colour/lineweight/plot flags. `LAYWALK` shows the named layer
and hides the rest, `LAYON` clears the `LAYOFF` override, and `NEWSHEET` appends
one A4 sheet. The `LAYOUT` spec now also covers RENAME, COPY, DELETE and SET.
`DATUMPLANE`/`DATUMAXIS` assert the created reference layer and entity count;
`MAKEDRAWING` asserts the sheet layout; `DRAWNOTE`/`DRAWTITLE`/`DRAWDIM`/
`DRAWVIEW`/`DRAWMODELITEMS` assert the new paper entities and title/viewport
status. `DETAILVIEW` adds a detail layer and a second viewport; `SECTIONVIEW` is a
named boundary check (`drawing.section_body`) because a chrome-run document has
no solid body to section. `SETVAR` writes `SNAPUNIT`/`SNAP`/`ORTHO`/`GRID` and
asserts the `cad_status` fields (`snapSpacing`, `snapGridEnabled`, `orthoEnabled`,
`gridEnabled`). `RENAME` asserts a layer rename via `cad_layers` and a block
rename via `cad_status.blocks`; `PURGE LAYER` removes an unused layer and
`PURGE BLOCK` removes an unused definition after its INSERT reference is erased
(select the INSERT entity, not the block member; the earlier residual row was
the un-erased reference, not a purge defect). `PSPACE`/`MSPACE` assert a real
`activeSpace` transition (model↔paper), not just the final kind. `GROUPEDIT`
ADD/REMOVE/RENAME assert the `cad_status.groups` row (RENAME is web-only for
now); the command reads the current selection as its input (the typed id is the
fallback), so each case selects the target entity before running. The drawing-sheet/mechanical/weldment typed selectors were missing from
`ARGUMENT_SELECTORS` (same gate gap as the BOM/constraint forms); the gate now
admits them. The typed constraint selectors were
missing from `ARGUMENT_SELECTORS` (the same admission gap as the BOM edits); the
gate now admits them. The wire gate did not
admit the typed BOM selectors, so the BOM panel's own command strings were
refused with `unsupported CAD command`; the selectors are now in
`ARGUMENT_SELECTORS`. The BOM specs stay **web-lane only** until the native
read-back reliably observes an edit applied after the command.
`DIMREASSOC` is counted as a **guard** deep check: the build clears the stored
text override on selected dimensions, but the web carrier cannot render the
restored measured text after the override (the post-commit text-shaping sync
fails without a staged font package), so the restore itself is **not observable
as a canvas diff**. The run measures the documented non-dimension refusal by name
(`dimreassoc.not_dimension`) and the unchanged entity count.

## Relationship to the coverage document

`docs/autocad-2026-command-coverage.md` remains the single inventory of command
names and their declared implementation boundaries. This directory adds the
official-reference behaviour checks and their run results. Neither document
authorises an "AutoCAD compatible" claim: a `PASS` here means the named
requirements passed on the `dom-canvas` web carrier under software rasterisation
in that run.
