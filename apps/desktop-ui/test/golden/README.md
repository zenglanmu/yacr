# Domain chrome golden screenshots

`cad2d.png`, `bim.png`, `concept.png`, `mechanical.png` are **our own** captures of
the four application-domain shells at 1600×1000 CSS px (`apps/desktop-ui` built into
`apps/app-web/dist-ui`). `mechanical-document.png`, `mechanical-menu.png` and
`mechanical-appearance.png` are the mechanical acceptance captures with the real
3D part `test/fixtures/mechanical-box.ymodel` open in an isometric standard view
(the last two with the Insert menu and the Appearances manager selected).
`mechanical-shell.png` is the same view of `test/fixtures/mechanical-shell.ymodel`,
the box after the real exact `SHELL` command (open top, 10% wall).
`mechanical-shell-side.png` shows the selected +X face removed.
`mechanical-extrude-cut.png` is a real circular through-hole cut.
`mechanical-coordinate-dimensions.png` opens
`test/fixtures/mechanical-coordinate-dimensions.dxf`: one slanted LINE with
`H20`/`V15`/`X10`/`Y10`/`X30`/`Y25` glyphs and `1 个图元 · 6 个关系`.
`assembly-mate.png` opens `test/fixtures/assembly-two-components.ymodel`:
the assembly ribbon shows insert component / coincident / parallel / move over
three components (`PART_A`, `PART_B`, `PART_C`); the FeatureManager shows a
distance and a parallel mate, and the mate panel carries the distance field,
apply buttons and one row per mate with a delete control.
`mechanical-weldment-symbol.png` opens the weld-symbol fixture on Sheet1: the
paper annotation `FILLET L40.00 A45` sits at the sheet's top left, while the
FeatureManager shows two structural members, `Weld bead 6.00` and
`Weld symbol 40.00` (plus the 2 × 180.00 cut list). Leaders, arrow sides, symbol
libraries and view attachment remain pending rows.
`mechanical-multibody-rollback.png` opens the two-body rollback fixture: body A
keeps its pocket (cut at order 2) while body B's cut at order 3 is rolled back, so
the tree shows two extrusions plus one `Difference 10.00` and one
`Difference 10.00 · Rolled back`; both bodies remain. Cross-body dependencies and
rollback before a base remain pending rows.
`mechanical-weldment-trim.png` opens the end-trim fixture: the left 5×5 member's
far end is cut at 20° (the right one stays square), the FeatureManager lists two
structural members plus `End trim 20.00`, and the cut list still counts full line
lengths. Profile/near-end/multi trims, automatic member solving and weld symbols
remain pending rows.
`mechanical-weldment-cutlist.png` opens the profile fixture again: the derived
FeatureManager cut list shows `R30x20 1 × 40.00` and `T40x4 2 × 160.00` under a
"Cut list (2)" folder, alongside the open square tubes and the rectangular beam.
End-trim deductions, material/mass columns, list templates and weldment drawings
remain pending rows.
`mechanical-weldment-profile.png` opens the profile fixture: the catalog's
`T40x4` tube builds the two open-ended square-tube members while `R30x20` builds
the solid rectangular beam; the FeatureManager lists three structural members
(40/40/30) and the toolbar carries both the size and profile-name inputs. A
catalog UI editor, end trims, cut lists and weld symbols remain pending rows.
`mechanical-weldment-skew.png` opens the skew fixture: a vertical column, a skewed
member `(60,40,80)` and an X beam all become 5×5 square members, with three
`Structural member 5.00` FeatureManager rows. Profile libraries, end trims and
cut lists remain pending rows.
`mechanical-weldment-transverse.png` opens the transverse fixture: three
axis-aligned lines (X/Y/Z) become three 5×5 members forming a corner frame, and
the FeatureManager lists `Weldments (3)` with three `Structural member 5.00` rows.
Skewed members, profile libraries, end trims and cut lists remain pending rows.
`mechanical-weldment-weld.png` opens the weld fixture: `WELDBEAD 6 40` on the two
vertical members shows the triangular-section bead along their base line, and the
FeatureManager lists the two structural members plus `Weld bead 6.00`; the toolbar
carries member/cap/gusset/weld inputs. Multi-pass beads, start/stop arcs, symbols,
profile libraries, skewed members and cut lists remain pending rows.
`mechanical-weldment-gusset.png` opens the gusset fixture: `GUSSET 40 4` on the
two vertical members shows the triangular plate from the left member at height 40
down to the right base, and the FeatureManager lists the two structural members
plus `Gusset 40.00`; the toolbar carries the member/cap/gusset inputs. End
trimming, weld beads, profile libraries, skewed members and cut lists remain
pending rows.
`mechanical-weldment-endcap.png` opens the end-cap fixture: `ENDCAP 8` closes both
selected members, so the viewport shows 8-unit caps with a visible seam on top of
the 100/80 members and the FeatureManager lists two `Structural member 5.00` and
two `End cap 8.00` rows; the toolbar carries the member and cap inputs. Inset
hollow-profile caps, trimming, gussets and weld beads remain pending rows.
`mechanical-weldment.png` opens the weldment fixture: `STRUCTURALMEMBER 5` on two
vertical lines shows two 5×5 members in the viewport and a "Weldments (2)"
FeatureManager folder with two "Structural member 5.00" rows; the toolbar carries
the member-size field and create button. Gussets, end caps, weld beads, profile
libraries and horizontal/skewed members remain pending rows.
`mechanical-feature-rollback.png` opens the rollback fixture: the real 8 mm
extrusion with its `EXTRUDECUT` rolled back to order 0, so the tree shows
`拉伸 8.00` and `差集 · 已回滚` while the viewport shows the plain extrusion; the
tree toolbar carries the rollback/roll-forward buttons.
`mechanical-feature-cut-rebuild.png` opens the cut-chain fixture: `FEATUREEDIT`
re-ran the downstream cut at 4 mm through the rebuilt 8 mm base, and the tree
shows `差集 4.00` over a shallow pocket.
`mechanical-feature-shell-rebuild.png` opens the shell-chain fixture:
`FEATUREEDIT 1 2` rebuilt a 2 mm wall, shown as `抽壳 2.00` over the open box.
`mechanical-feature-suppress.png` opens
`test/fixtures/mechanical-feature-suppress.ymodel`: two real extrusions (8/12) with
the first suppressed; the tree marks `8.00 · 已抑制`, hides its body, and only
the 12-high body remains on the canvas.
`mechanical-feature-rebuild.png` opens
`test/fixtures/mechanical-feature-rebuild.ymodel`: a real solidcore extrusion
rebuilt from 8 to 18 via `FEATUREEDIT`; the tree shows `18.00` on the Extrude row
and the rebuild toolbar, and the body is 18 high.
`assembly-face-mate.png` opens `test/fixtures/assembly-face-mate.ymodel`: two exact
boxes with a coincident planar-face mate; B rests on A and the mate panel lists
the component pair.
`drawing-bom-rollup.png` opens `test/fixtures/drawing-bom-rollup.ymodel` on
`Sheet3` (3 sheets in the panel): the read-only roll-up table lists
`PART_A 7` / `PART_B 2` with `BOM ROLLUP` in the title block, and the BOM panel
shows the "2 source sheets, read-only" hint with row editing disabled. Derived
columns, extra-column roll-up, per-source quantities and auto-refresh remain
pending rows.
`drawing-bom-template.png` opens the template fixture: after saving `WELD-STD`
from a customized table, resetting and reapplying, the BOM shows
`ITEM | PART NAME | QTY | DESCRIPTION | MATERIAL` with ITEM 24 mm and 4 mm text;
the BOM panel's Templates section lists `WELD-STD` with apply/delete and a
name/save row. Template file import/export remains a pending row.
`drawing-bom-derived.png` opens the derived-column fixture: the BOM table has
`DESCRIPTION`, `MATERIAL`, `WEIGHT` and a read-only `TOTAL` (`QTY × WEIGHT`) column
showing 5.00/0.75/1.20, and the BOM panel prints the same derived values per row.
Arbitrary formulas, automatic mass evaluation and derived widths remain pending
rows.
`drawing-bom-columns.png` opens `test/fixtures/drawing-bom-columns.ymodel`: the
table above the title block has five columns (`ITEM`, `PART NAME`, `QTY`,
`DESCRIPTION`, `MATERIAL`) with `MOUNT BRACKET`/`AL 6061-T6` values; the BOM panel
shows the per-row value inputs, the column definitions (add/delete) and the column
widths. Derived columns, column reordering, template files and roll-ups remain
pending rows.
`drawing-multisheet.png` opens `test/fixtures/drawing-multisheet.ymodel` on
`Sheet2`: the bottom tabs show `Model | Sheet1 | Sheet2`, the Sheets panel lists 2
sheets with Sheet2 active, the title block reads `SHEET TWO`, the note sits at the
sheet's top left and the BOM is Sheet2's own table. Multi-sheet BOM roll-up,
template files and sheet copy/reorder/delete remain pending rows.
`drawing-note.png` opens `test/fixtures/drawing-note.ymodel`: two 3.5 mm paper
notes (`ROUGH MACHINED FINISH`, `UNLESS OTHERWISE SPECIFIED`) at the sheet's top
left, with the Note panel showing X/Y/text fields and Add. Leaders, masks,
symbols and associative attachment remain a pending row.
`drawing-detail.png` opens `test/fixtures/drawing-detail.ymodel`: the left half is
the base view of a 100×60×40 wireframe box, the right half the circular detail
view with the 10×10 top-face rectangle enlarged and the outside segments clipped,
`DETAIL A` labels it and the Sheets panel reports 2 views; the Detail View panel
shows CX/CY/R. Non-circular boundaries, parent-view markers and associative
updates remain a pending row.
`drawing-section.png` opens `test/fixtures/drawing-section.ymodel`: the sheet's
left half is the base view of a real 100×60×40 extrusion, the right half the
100×40 section rectangle with its 45° hatch, `SECTION A-A` labels the view and the
Sheets panel reports 2 views; the Section View panel shows the four model-space
cut coordinates. Hollow/stepped/offset sections and parent-view cut lines remain
a pending row.
`drawing-projected.png` opens `test/fixtures/drawing-projected.ymodel`: the left
sheet half is the 100×60 top view and the right half the 100×40 front view of a
wireframe box, with the sheet frame/title block and “2 views” in the Sheets panel.
`drawing-bom.png` opens `test/fixtures/drawing-bom.ymodel`: the bottom-left
table lists the edited rows `PART_A` 5 and `PART_C` 1 (after `BOMSET 1 QTY 5` and
`BOMDELETE 2` renumbered the remaining rows) under the template headers
`ITEM | PART NAME | QTY`, with the ITEM column widened to 24 mm and 4 mm cell
text. The Bill of Materials panel shows the editable quantity fields with
Apply/Delete and the column-format rows (header/width/text height + Reset). The
`BOM DEMO` title block stays. Extra columns, column reordering and template
files remain a pending row.
`drawing-sheet.png` opens `test/fixtures/drawing-sheet.ymodel` and switches to
`Sheet1`: the sheet frame, view frame, projected rectangle+circle, the editable
title-block text (`ACCEPTANCE PART` / `SHEET 1/1` / `SCALE 1:0.60`) and the
`89.74` linear dimension are real paper geometry; the Title Block & Dimensions
panel shows the three field inputs and coordinate fields, the Sheets panel marks
`Sheet1` active, and unimplemented views/annotations stay pending.
`mechanical-weldment-symbol.png` opens the weld-symbol fixture on Sheet1: the
paper annotation `FILLET L40.00 A45` sits at the sheet's top left, while the
FeatureManager shows two structural members, `Weld bead 6.00` and
`Weld symbol 40.00` (plus the 2 × 180.00 cut list). Leaders, arrow sides, symbol
libraries and view attachment remain pending rows.
`mechanical-multibody-rollback.png` opens the two-body rollback fixture: body A
keeps its pocket (cut at order 2) while body B's cut at order 3 is rolled back, so
the tree shows two extrusions plus one `Difference 10.00` and one
`Difference 10.00 · Rolled back`; both bodies remain. Cross-body dependencies and
rollback before a base remain pending rows.
`mechanical-weldment-trim.png` opens the end-trim fixture: the left 5×5 member's
far end is cut at 20° (the right one stays square), the FeatureManager lists two
structural members plus `End trim 20.00`, and the cut list still counts full line
lengths. Profile/near-end/multi trims, automatic member solving and weld symbols
remain pending rows.
`mechanical-weldment-cutlist.png` opens the profile fixture again: the derived
FeatureManager cut list shows `R30x20 1 × 40.00` and `T40x4 2 × 160.00` under a
"Cut list (2)" folder, alongside the open square tubes and the rectangular beam.
End-trim deductions, material/mass columns, list templates and weldment drawings
remain pending rows.
`mechanical-weldment-profile.png` opens the profile fixture: the catalog's
`T40x4` tube builds the two open-ended square-tube members while `R30x20` builds
the solid rectangular beam; the FeatureManager lists three structural members
(40/40/30) and the toolbar carries both the size and profile-name inputs. A
catalog UI editor, end trims, cut lists and weld symbols remain pending rows.
`mechanical-weldment-skew.png` opens the skew fixture: a vertical column, a skewed
member `(60,40,80)` and an X beam all become 5×5 square members, with three
`Structural member 5.00` FeatureManager rows. Profile libraries, end trims and
cut lists remain pending rows.
`mechanical-weldment-transverse.png` opens the transverse fixture: three
axis-aligned lines (X/Y/Z) become three 5×5 members forming a corner frame, and
the FeatureManager lists `Weldments (3)` with three `Structural member 5.00` rows.
Skewed members, profile libraries, end trims and cut lists remain pending rows.
`mechanical-weldment-weld.png` opens the weld fixture: `WELDBEAD 6 40` on the two
vertical members shows the triangular-section bead along their base line, and the
FeatureManager lists the two structural members plus `Weld bead 6.00`; the toolbar
carries member/cap/gusset/weld inputs. Multi-pass beads, start/stop arcs, symbols,
profile libraries, skewed members and cut lists remain pending rows.
`mechanical-weldment-gusset.png` opens the gusset fixture: `GUSSET 40 4` on the
two vertical members shows the triangular plate from the left member at height 40
down to the right base, and the FeatureManager lists the two structural members
plus `Gusset 40.00`; the toolbar carries the member/cap/gusset inputs. End
trimming, weld beads, profile libraries, skewed members and cut lists remain
pending rows.
`mechanical-weldment-endcap.png` opens the end-cap fixture: `ENDCAP 8` closes both
selected members, so the viewport shows 8-unit caps with a visible seam on top of
the 100/80 members and the FeatureManager lists two `Structural member 5.00` and
two `End cap 8.00` rows; the toolbar carries the member and cap inputs. Inset
hollow-profile caps, trimming, gussets and weld beads remain pending rows.
`mechanical-weldment.png` opens the weldment fixture: `STRUCTURALMEMBER 5` on two
vertical lines shows two 5×5 members in the viewport and a "Weldments (2)"
FeatureManager folder with two "Structural member 5.00" rows; the toolbar carries
the member-size field and create button. Gussets, end caps, weld beads, profile
libraries and horizontal/skewed members remain pending rows.
`mechanical-feature-rollback.png` opens the rollback fixture: the real 8 mm
extrusion with its `EXTRUDECUT` rolled back to order 0, so the tree shows
`拉伸 8.00` and `差集 · 已回滚` while the viewport shows the plain extrusion; the
tree toolbar carries the rollback/roll-forward buttons.
`mechanical-feature-cut-rebuild.png` opens the cut-chain fixture: `FEATUREEDIT`
re-ran the downstream cut at 4 mm through the rebuilt 8 mm base, and the tree
shows `差集 4.00` over a shallow pocket.
`mechanical-feature-shell-rebuild.png` opens the shell-chain fixture:
`FEATUREEDIT 1 2` rebuilt a 2 mm wall, shown as `抽壳 2.00` over the open box.
`drawing-sheet.png` opens `test/fixtures/drawing-sheet.ymodel` and switches to
`Sheet1`: the sheet frame, view frame, projected rectangle+circle, the editable
title-block text (`ACCEPTANCE PART` / `SHEET 1/1` / `SCALE 1:0.60`) and the
`89.74` linear dimension are real paper geometry; the Title Block & Dimensions
panel shows the three field inputs and coordinate fields, the Sheets panel marks
`Sheet1` active, and unimplemented views/annotations stay pending.
`mechanical-feature-history.png` opens
`test/fixtures/mechanical-feature-history.ymodel`: the FeatureManager shows the
applied `extrude` / `boolean_subtract` / `shell` stack (status `applied`) over
the sketch, the 3-solid folder and body `#100`.
`mechanical-configurations.png` opens
`test/fixtures/mechanical-configurations.ymodel` with the ConfigurationManager
tab open and the `Thin` row clicked: the panel marks `Thin` active (2 overrides)
and the bound circle shrinks from radius 20 to 5, proving the configuration was
re-derived, not only listed.
`mechanical-point-coordinates.png` opens
`test/fixtures/mechanical-point-coordinates.dxf`: a LINE plus a POINT with
`X10`/`Y10` and `2 个图元 · 2 个关系`.
`mechanical-exported-constraints.png` opens the exported
`test/fixtures/mechanical-exported-constraints.dxf`; the nine relations survive
the DXF export→import round trip and render the same glyphs.
`mechanical-imported-constraints.png` opens
`test/fixtures/mechanical-imported-constraints.dxf` through the real DXF
connector: the imported `AcDbAssoc2dConstraintGroup` installs length 9, a 90°
angle, radius 2 and six geometric relations into the session, so the
FeatureManager shows `5 个图元 · 9 个关系` with the corresponding glyphs. `mechanical-constraint-sketch.png` re-opens
`test/fixtures/mechanical-constrained-sketch.ymodel` with its persisted
`tables/constraints.json`: the reloaded relation graph renders
H/V/=/parallel/perpendicular/coincident glyphs plus the driving length value,
a 90° angular dimension and a circle's `R2` radius over the solved geometry, and
the FeatureManager shows the `草图1` node with its entity/relation counts.
They are layout evidence only:

- software Chromium (`chrome-headless-shell`, no GPU), not GPU/pixel/performance
  acceptance;
- the reference applications' manual screenshots are **not** stored here (copyright);
  the structural transcriptions live in `apps/desktop-ui/test/fixtures/`
  (`autocad-2024-drafting.json`, `revit-2024-bim.json`, `sketchup-2024-concept.json`,
  `solidworks-2024-mechanical.json`);
- **`bim.png` and `concept.png` were regenerated** with the wired BIM ribbon and
  concept domain in this round (document-less baselines);
- `mechanical.png` now records the SolidWorks-style shell (menu bar, CommandManager,
  one-manager FeatureManager tray, heads-up view toolbar). To capture the profile
  **with a real 3D part**, use the acceptance mode, which opens one fixture and
  never compares or rewrites the document-less baselines:

  ```bash
  node scripts/ui-golden.cjs --url http://127.0.0.1:8090/ --out /tmp/mechanical \
    --open apps/desktop-ui/test/fixtures/mechanical-box.ymodel \
    --view isometric --background '#8ea3b8' --menu 3 --manager 3
  ```

  Use `--open apps/desktop-ui/test/fixtures/mechanical-shell.ymodel` for
  `mechanical-shell.png` (real `SHELLBOX`), or
  `--open apps/desktop-ui/test/fixtures/mechanical-shell-side.ymodel` for
  `mechanical-shell-side.png` (per-face `SHELLBOX`), or
  `--open apps/desktop-ui/test/fixtures/mechanical-cutbox.ymodel` for
  `mechanical-extrude-cut.png` (real `EXTRUDECUT`), or
  `--open apps/desktop-ui/test/fixtures/mechanical-constrained-sketch.ymodel --tab 2`
  for `mechanical-constraint-sketch.png` (the shared solver).

  `mechanical-box.ymodel` is the real one-body fixture described in
  `../fixtures/README.md`. `--background` writes the **user's** `backgroundModel`
  setting before the shot; `#8ea3b8` stays below the renderer's light-background
  threshold so shaded faces keep their normal lighting. `--menu` opens the Insert
  menu, `--manager` selects the Appearances manager, and `--view` sends the typed
  standard view. The screenshot records those settings, not mechanical-domain
  defaults.
- a diff means "the rendered chrome changed", not "the app is broken".

Update / verify:

```bash
bash scripts/build-web-ui.sh                       # Vite + wasm (fonts may need network)
python3 scripts/serve-web.py --directory apps/app-web/dist-ui --port 8090 &
node scripts/ui-golden.cjs --url http://127.0.0.1:8090/ --update   # rewrite baselines
node scripts/ui-golden.cjs --url http://127.0.0.1:8090/            # compare
```

Requires a Chromium build: `CHROME_BIN`, or the newest Playwright
`chromium_headless_shell` under `~/.cache/ms-playwright`. The script speaks CDP
directly (no Playwright dependency). CI wiring is **not done** yet; the font
package stage of `build-web-ui.sh` needs network.
