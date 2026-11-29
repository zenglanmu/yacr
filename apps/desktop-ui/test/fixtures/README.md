# Frontend acceptance fixtures

`mechanical-box.ymodel`, `mechanical-shell.ymodel`, `mechanical-shell-side.ymodel`,
`mechanical-cutbox.ymodel` and `mechanical-constrained-sketch.ymodel` are **test
fixtures**, not reference files: native `.ymodel` v2 archives. The first four
contain one exact solid box body (80 × 60 × 40 at the origin): the base box,
`SHELLBOX` (10% wall, open top), `SHELLBOX` with the selected +X face removed,
and `EXTRUDECUT` (a 15-radius circular through-hole). The last is four lines
solved into a rectangle by the shared `cad-constraint` solver through the
`GEOMCONSTRAINT` commands, plus one driving length (`DIMCONSTRAINT`, value 9),
a 90° angular dimension (`DIMCONSTRAINT ANGULAR 90`) and a CIRCLE with a
driving radius (`DIMCONSTRAINT RADIUS 2`); its `tables/constraints.json` (minor
33) round-trips the relation graph, which the screenshot re-opens and renders as
glyphs (`9`, `90°`, `R2`). All were
created by driving the real `HostController` (with the pinned `SolidCoreModeler`
where a solid is involved) and encoding the snapshot through `ZipDocumentStore`.
They exist so the mechanical-domain acceptance run can show a populated
FeatureManager tree and a real 3D viewport (`scripts/ui-golden.cjs --open ...
--view isometric`). They are not SolidWorks screenshots and carry no performance
or kernel evidence.

`mechanical-imported-constraints.dxf` is the same constrained sketch in DXF
form: four LINEs, one CIRCLE and an `AcDbAssoc2dConstraintGroup` carrying line
length 9, a 90° angle, radius 2, horizontal/vertical/parallel/perpendicular/
equal-length and a coincident point pair. It was written by acadrust's real DXF writer
from that object graph, so opening it exercises the connector's
`AcDbAssoc2dConstraintGroup` → `tables/constraints.json` import path rather than
the saved `.ymodel`. It is a synthetic constraint graph, not a vendor sample.

`mechanical-exported-constraints.dxf` is produced by importing the previous DXF
through the real connector and writing it back with `export_with_constraints`;
opening it must show the same nine relations (`9`/`90°`/`R2` + six geometric).

`mechanical-coordinate-dimensions.dxf` is one slanted LINE plus `HDIST=20`,
`VDIST=15`, start coordinates `COORDX=10`/`COORDY=10` and end coordinates
`COORDXEND=30`/`COORDYEND=25`, written by the same acadrust object graph; it
exercises the axis/start/end coordinate dimension import and glyphs.

`mechanical-point-coordinates.dxf` is one LINE plus a POINT entity with
`COORDXPOINT=10`/`COORDYPOINT=10`, exercising POINT-entity coordinate import.

`assembly-two-components.ymodel` is a bounded assembly fixture: three block
components (`PART_A` rectangle at the origin, `PART_B` circle 6 units away,
`PART_C` rectangle at `12,3`), one distance mate (`30-31`, value 6) and one
parallel mate (`30-32`). It exercises `tables/mates.json`/minor 37, the
multi-mate re-solve and the assembly FeatureManager + mate panel.

`mechanical-weldment-symbol.ymodel` holds the two members + weld bead + a
`MAKEDRAWING` sheet + `WELDSYMBOL FILLET 40 45`: the symbol row persists in
`tables/weldment-symbols.json` (minor 53) and Sheet1 carries the paper text
`FILLET L40.00 A45`.
`mechanical-multibody-rollback.ymodel` holds two independent 8 mm extrusions; A
is cut at order 2 and B at order 3, then `ROLLBACK 2` keeps A's pocket and rolls
B back to its plain extrusion (`tables/feature-rollback.json` per-target rows,
minor 52).
`mechanical-weldment-trim.ymodel` holds the two vertical members with `ENDTRIM 20`
on the first: its far end is cut at 20°, the member row stores `end_trim` and the
tree shows an "End trim 20.00" node.
`mechanical-weldment-cutlist` reuses `mechanical-weldment-profile.ymodel`: the
derived cut list is `T40x4` 2 × 160 and `R30x20` 1 × 40.
`mechanical-weldment-profile.ymodel` defines catalog profiles `T40x4` (tube
40×4) and `R30x20` (rectangle 30×20); the Z/X members use the tube and the Y
member the rectangle (`tables/weldment-profiles.json`, minor 48), with member rows
recording their profile name.
`mechanical-weldment-skew.ymodel` holds a Z column, a skewed line
`(0,0,0)→(60,40,80)` and an X beam; `STRUCTURALMEMBER 5` turns all three into
square members, including the skewed one.
`mechanical-weldment-transverse.ymodel` holds three axis-aligned lines (X 60,
Y 40, Z 100 from the origin); `STRUCTURALMEMBER 5` turns all three into square
members, forming a corner frame.
`mechanical-weldment-weld.ymodel` holds the two vertical members plus
`WELDBEAD 6 40`: a triangular fillet bead along the base line between them
(`tables/weldment-welds.json`, minor 47), with a "Weld bead 6.00" row.
`mechanical-weldment-gusset.ymodel` holds the two vertical members plus
`GUSSET 40 4`: a triangular plate from the left member at height 40 to the right
member base (`tables/weldment-gussets.json`, minor 46), with a "Gusset 40.00"
FeatureManager row.
`mechanical-weldment-endcap.ymodel` holds the same two vertical members plus
`ENDCAP 8` on both: two 8-unit solid caps sit on the member tops
(`tables/weldment-features.json`, minor 45) and the tree shows the end-cap rows.
`mechanical-weldment.ymodel` holds two vertical lines (z 0–100 / 0–80) plus a
horizontal one; selecting the vertical pair and running `STRUCTURALMEMBER 5`
creates two square-section bodies (`tables/weldment.json`, minor 44) and the
FeatureManager "Weldments / Structural member" rows.
`mechanical-feature-rollback.ymodel` holds a real 8 mm extrusion and an
`EXTRUDECUT`, then `ROLLBACK 0`: the body is the plain extrusion while the cut
row stays in the history/tree as `rolled_back`
(`tables/feature-rollback.json`, minor 42).
`mechanical-feature-cut-rebuild.ymodel` holds a real extrusion and an
`EXTRUDECUT` rebuilt to 4 mm; `mechanical-feature-shell-rebuild.ymodel` holds an
extrusion and a shell rebuilt to a 2 mm wall.
`mechanical-feature-suppress.ymodel` holds two real extrusions (8 and 12) with the
first suppressed: its history row has `suppressed: true`, its body is fully
transparent, and the tree filters the suppressed body.
`mechanical-feature-rebuild.ymodel` holds a 100×60 rectangle extruded 8 with the
real solidcore modeler and then rebuilt to 18 through `FEATUREEDIT 0 18`; the
applied history row carries `value: 18`.
`assembly-face-mate.ymodel` holds two exact box bodies and one coincident mate
between A's +Z plane and B's -Z plane (`sub_elements` face keys), so B rests on A
after open.
`drawing-bom-rollup.ymodel` holds three sheets: Sheet1/Sheet2 each with a BOM
(`PART_A` 2/5, `PART_B` 1/1) and Sheet3 with `BOMROLLUP` (`PART_A` 7,
`PART_B` 2, `tables/bom-rollup.json`, minor 43).
`drawing-bom-template.ymodel` customizes the BOM column format (PART NAME,
ITEM 24, text height 4), saves it as `WELD-STD`, resets and reapplies it
(`tables/bom-templates.json`, minor 54).
`drawing-bom-derived.ymodel` adds `DESCRIPTION/MATERIAL/WEIGHT` extra columns and a
`TOTAL = QTY × WEIGHT` derived column (`tables/drawing-bom-derived.json`, minor 50);
the sheet table prints TOTAL 5.00/0.75/1.20.
`drawing-bom-columns.ymodel` holds a 100×60 model with three block references,
a `MAKEDRAWING` sheet + `DRAWBOM`, then `BOMCOLUMN ADD DESCRIPTION/MATERIAL` and
per-row values: a five-column table (`ITEM/PART NAME/QTY/DESCRIPTION/MATERIAL`)
stored with `tables/drawing-bom-columns.json` (minor 41) and row `values`.
`drawing-multisheet.ymodel` holds a 100×60 model with two `PART_A` inserts, a
`MAKEDRAWING` sheet with `DRAWBOM`, then `NEWSHEET` + a second `DRAWBOM` +
`DRAWTITLE TITLE "SHEET TWO"` + one `DRAWNOTE`: two sheets, each with its own
BOM table (the second also has its own title and note).
`drawing-note.ymodel` holds a 100×60 wireframe rectangle, a `MAKEDRAWING` sheet
and two `DRAWNOTE` annotations at `(35,185)`/`(35,179)`.
`drawing-detail.ymodel` holds a 100×60×40 wireframe box with a 10×10 rectangle on
its top face, a `MAKEDRAWING` sheet and `DETAILVIEW 75 40 18`: a `DETAIL_` layer
with the clipped top geometry, its border circle, a `DETAIL A` label and a second
paper viewport.
`drawing-section.ymodel` holds a real solidcore 100×60×40 extrusion, a
`MAKEDRAWING` sheet and `SECTIONVIEW 0 30 100 30`: a `SECTION_` layer with the
100×40 section rectangle plus a fixed 45° hatch, a second paper viewport and the
`SECTION A-A` paper label.
`drawing-projected.ymodel` holds a 100×60×40 wireframe box, a drawing sheet made
by `MAKEDRAWING`, and a `DRAWVIEW FRONT` second viewport (VIEW_TOP/VIEW_FRONT
layers with flattened line copies).
`drawing-bom.ymodel` holds a 100×60 model rectangle, three block references
(`PART_A`×2, `PART_B`×1, `PART_C`×1) and a drawing sheet with `DRAWBOM`
(ITEM/PART/QTY), then `BOMSET 1 QTY 5` and `BOMDELETE 2`: `tables/drawing-bom.json`
(minor 39) carries the two remaining rows (`PART_A`×5, `PART_C`×1) and the paper
table is rebuilt from them. `BOMTEMPLATE HEADER PART "PART NAME"`,
`BOMTEMPLATE WIDTH ITEM 24` and `BOMTEMPLATE HEIGHT 4` add the column template
(`tables/drawing-bom-template.json`, minor 40): a 24 mm ITEM column, the
`PART NAME` header and 4 mm cell text.
`drawing-sheet.ymodel` holds a 120×70 rectangle + R20 circle in model space and
the output of `MAKEDRAWING`, `DRAWTITLE TITLE "ACCEPTANCE PART"` and
`DRAWDIM 70 90 220 90` (A4 `Sheet1`, 14 frame/title-block lines, three title
TEXT fields, one projected viewport and one paper linear dimension), with
`application_domain = drawing`.


`mechanical-feature-history.ymodel` carries a four-line sketch, one exact box
body `#100` and three applied feature-history rows (`extrude` 8, `boolean_subtract`
5, `shell` 1) in order. It exercises `tables/feature-history.json`/minor 38 and
the FeatureManager's `applied` rows.

`mechanical-configurations.ymodel` carries one bound circle (`radius` ← parameter
`r` 20) and two named configurations (`Thin` overrides `r`=5/wall=1, `Wide`
overrides `r`=30). It exercises `tables/configurations.json` and the live
ConfigurationManager row activation.

The other JSON fixtures in this directory are structural transcriptions of the
reference applications' chrome (tabs/panels/menus), not their images.
