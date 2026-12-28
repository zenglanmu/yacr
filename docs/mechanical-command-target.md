# Mechanical real-command target

**Baseline (2026-12-21):** 115 distinct real commands are surfaced by the
mechanical ribbon, menu and heads-up toolbar (`test/mechanical-entrypoints.test.ts`).
The 2026-12-20 baseline was 108; round34 (UI round 100) added the
`mechanical.feature.primitives` panel with the seven exact-kernel primitives
(`BOX`, `CONE`, `CYLINDER`, `SPHERE`, `TORUS`, `WEDGE`, `PYRAMID`). Those are
shared-base command names, not new mechanical command IDs, so they widen the
entry-point baseline by seven without adding to the progress ledger below (the
same convention as the shared `DWGPROPS` entry on 2026-12-18, which moved the
2026-12-14 baseline from 107 to 108). The `mechanical.menu.slot` row opens the
real Sketch Slot panel (`SHELL_ACTIONS.slot`) instead of being pending; `SLOT`
is dispatched by that panel and is not a direct ribbon/menu command item, so it
does not change this entry-point count.

**Target:** add **100 new real commands**, reaching 215 distinct real commands.

## What counts

A new command counts only when all of these are true:

1. it has real backend behavior (a new `CommandId`, or a new persisted mate kind
   with a real solver branch), not an alias, a named refusal, or a read-only
   report that merely restates existing data;
2. it is reachable from a real UI entry point or an admitted typed selector;
3. it has contract tests for success, refusal, and persistence/undo where
   applicable;
4. no pending placeholder is converted into a button without the behavior.

## Progress

| Tranche | Delivered | New command IDs | New mate kinds | Evidence |
|---|---|---|---|---|
| 1 (2026-12-14) | `BOMCLEAR`, `BOMRENUMBER`, `MATE PERPENDICULAR`, `MATE LOCK` | 2 | 2 | `cad-app` BOM/assembly tests, `drawing-domain.test.ts`, `assembly-mates-panel.test.ts` |
| 2 (2026-12-14) | `BOMINSERT`, `BOMCOPY`, `BOMMOVEUP`, `BOMMOVEDOWN`, `BOMSORT` | 5 | 0 | `crates/cad-app/src/tests/drawing/bom/insert_copy_move_sort.rs`, BOM panel tests |
| 3 (2026-12-14) | `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT` | 5 | 0 | `crates/cad-app/src/tests/drawing/symbols.rs`, `drawing-symbols-panel.test.ts`, typed argument contracts |
| 4 (2026-12-14) | `REPLACECOMPONENT` | 1 | 0 | `crates/cad-app/src/tests/assembly.rs`, `replace-component-panel.test.ts`, typed argument contract |
| 5a (2026-12-14) | `SLOT`; `MIRROR3D`/`ROTATE3D` converted from named refusals to real world-plane/world-axis transforms | 1 (plus 2 real converted capabilities) | 0 | `crates/cad-app/src/tests/drawing/{slot,mirror3d,rotate3d}.rs`, `slot-panel.test.ts`, `transform3d-panel.test.ts`, `cad-domain` transform unit tests |
| 5b (2026-12-14) | `FEATUREDELETE`, `FEATUREREORDER` | 2 | 0 | `crates/cad-app/src/tests/drawing/extrude_profile/{feature_delete,feature_reorder}.rs`, `feature-ops-panel.test.ts`, typed argument contracts |
| 5c (2026-12-14) | `WELDCUTLIST`, `SHEETLIST`, `MATLIST` | 3 | 0 | `crates/cad-app/src/tests/drawing/weldcutlist.rs`, `drawing-tables-panel.test.ts`, typed argument contracts |
| 5d (2026-12-14) | `BOMEXPORT` | 1 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/bom_export.rs`, typed argument contract |
| 6 (2026-12-26) | `HOLE` (simple vertical cut), `COMPONENTPATTERN LINEAR`, `WELDCUTLISTEXPORT` | 3 | 0 | `crates/cad-app/src/tests/drawing/hole.rs`, `crates/cad-app/src/tests/assembly.rs` (`component_pattern_*`), `crates/cad-ui-core/src/session/tests/tests_commands/{hole_arguments,weldcutlist_export}.rs`, `mechanical-hole.test.ts`, `mechanical-component-pattern.test.ts`, `weldcutlist-export.test.ts` |
| 7 (2026-12-26) | `MATEFLIP`; `MATE LOCKROTATION`; `.ymodel` minor 77 (mate `flipped` + `lock_rotation`) | 1 | 1 | `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`, `crates/cad-app/tests/assembly_face_mate.rs`, `crates/cad-store-zip/tests/mate_alignment_minor.rs`, `mechanical-quick-mate-options.test.ts`, `docs/validation-mechanical-ui-r96-mateflip.md` |
| 8 (2026-12-26) | `MATE CONCENTRIC` (two cylindrical B-Rep faces), `COMPONENTPATTERN CIRCULAR`, `.ymodel` minor 78 (mate `concentric`) | 0 | 1 | `crates/cad-app/tests/assembly_concentric_mate.rs`, `crates/cad-app/src/tests/assembly_circular.rs`, `crates/cad-store-zip/tests/mate_concentric_minor.rs`, `assembly-mates-panel.test.ts`, `mechanical-component-pattern.test.ts`, `docs/validation-mechanical-ui-r97-concentric.md` |
| 9 (2026-12-26) | `MATE TANGENT` (cylindrical face + planar face), `DRAWVIEW ... SCALE <factor>`, `.ymodel` minor 79 (mate `tangent`) | 0 | 1 | `crates/cad-app/tests/assembly_tangent_mate.rs`, `crates/cad-app/tests/drawing_projected_view.rs`, `crates/cad-store-zip/tests/mate_tangent_minor.rs`, `assembly-mates-panel.test.ts`, `view-palette.test.ts`, `docs/validation-mechanical-ui-r98-tangent.md` |
| 10 (2026-12-26) | `REVISION` / `REVISIONTABLE` (drawing revision rows + static revision table), `MATE TANGENT` cylinder–cylinder, `INSERTCOMPONENT ... [Z] [ROTATE]`, `.ymodel` minor 80 (drawing revisions table) | 2 | 2 | `crates/cad-app/tests/drawing_revisions.rs`, `crates/cad-app/tests/assembly_tangent_cylinder.rs`, `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_insert_component.rs`, `crates/cad-store-zip/tests/drawing_revisions_minor.rs`, `drawing-revisions.test.ts`, `mechanical-selection-quick-mates.test.ts`, `docs/validation-mechanical-ui-r99-revisiontable.md` |
| 11 (2026-12-26) | `CONSTRUCTION` (sketch construction geometry; `.ymodel` minor 81 `render_attributes.construction`), `HOLE ... [CBORE <d> <depth>]` counterbore, `SECTIONVIEW`/`DETAILVIEW` parent-view cut line/arrows/detail circle markers | 1 | 3 | `crates/cad-app/src/tests/construction.rs`, `crates/cad-app/src/tests/drawing/section.rs`, `crates/cad-app/src/tests/drawing/detail.rs`, `crates/cad-app/src/tests/drawing/hole.rs`, `crates/cad-store-zip/tests/construction_minor.rs`, `crates/cad-representation/src/tests/construction.rs`, `mechanical-construction.test.ts`, `mechanical-hole.test.ts`, `docs/validation-mechanical-ui-r100-construction.md` |
| 12 (2026-12-26) | `-PARAMETERS CONFIGDESC` configuration description (`.ymodel` minor 82), `HOLE ... [CSINK <diameter> <angle>]` countersink, `INSERTCOMPONENT ... [SCALE <factor>]`, CommandManager custom tabs (New Tab/Rename/Delete/catalog command add) | 0 | 4 | `crates/cad-app/src/tests/drawing/hole.rs`, `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_insert_component.rs`, `crates/cad-store-zip/tests/config_description_minor.rs`, `crates/cad-db/src/snapshot/configurations/tests.rs`, `mechanical-configuration-description.test.ts`, `custom-tabs.test.ts`, `mechanical-hole.test.ts`, `docs/validation-mechanical-ui-r101-configdesc.md` |
| 13 (2026-12-26) | `MATE SYMMETRIC` (two planar faces about a third planar face; `.ymodel` minor 83), construction geometry as SWEEP path/guide, `DRAWNOTE ... [LEADER <tx> <ty>]` note leader, DisplayManager Lights page | 0 | 4 | `crates/cad-app/tests/assembly_symmetric_mate.rs`, `crates/cad-app/src/tests/construction.rs`, `crates/cad-app/src/tests/drawing/note.rs`, `crates/cad-store-zip/tests/mate_symmetric_minor.rs`, `assembly-mates-panel.test.ts`, `mechanical-selection-quick-mates.test.ts`, `drawing-note.test.ts`, `mechanical-display-lights.test.ts`, `docs/validation-mechanical-ui-r102-symmetric.md` |
| 14 (2026-12-26) | Revision `DATE`/`APPROVED` columns (`.ymodel` minor 84), `HOLE POINT` sketch-point centre, Customize add-to-built-in-tab, Weldment tray panel | 0 | 4 | `crates/cad-app/tests/drawing_revisions.rs`, `crates/cad-app/src/tests/drawing/hole_point.rs`, `crates/cad-store-zip/tests/revision_details_minor.rs`, `apps/desktop-ui/test/drawing-revisions.test.ts`, `builtin-tab-additions.test.ts`, `mechanical-weldment-panel.test.ts`, `mechanical-hole.test.ts`, `docs/validation-mechanical-ui-r103-revisioncols.md` |
| 15 (2026-12-26) | `SKETCHFILLET <radius>` (2D line-corner sketch fillet; new ID), `REVOLVE` about a selected construction line, `WELDSYMBOL ... [LEADER <x> <y>]`, Customize remove added command from custom tab | 1 | 4 | `crates/cad-app/src/tests/drawing/sketch_fillet.rs`, `crates/cad-app/src/tests/drawing/revolve.rs`, `crates/cad-app/src/tests/drawing/weldment/structuralmember_welds_axis_aligned_x_and_y_line.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/weldsymbol_leader_arguments.rs`, `mechanical-sketch-fillet.test.ts`, `drawing-symbols-panel.test.ts`, `custom-tabs.test.ts`, `docs/validation-mechanical-ui-r104-sketchfillet.md` |
| 16 (2026-12-26) | `SKETCHCHAMFER <distance> [<distance2>]` (2D line-corner sketch chamfer; new ID), `HOLE FACE <diameter> <depth|THROUGH>` planar-face normal hole, `MATE CONCENTRIC` conical faces, custom-tab command reorder | 1 | 4 | `crates/cad-app/src/tests/drawing/sketch_chamfer.rs`, `crates/cad-app/src/tests/drawing/hole_face.rs`, `crates/cad-app/tests/assembly_cone_concentric.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/draw3_arguments`, `mechanical-sketch-chamfer.test.ts`, `mechanical-hole.test.ts`, `custom-tabs.test.ts`, `docs/validation-mechanical-ui-r105-sketchchamfer.md` |
| 17 (2026-12-26) | `HOLE FACE ... [CBORE …|CSINK …]`, weldment profile catalog in `cad_status.weldProfiles` + panel list/select, `EXPLODEASSEMBLY <dx> <dy> <dz>` direction form, built-in tab addition reorder | 0 | 4 | `crates/cad-app/src/tests/drawing/hole_face_features.rs`, `crates/cad-ui-core/src/session/tests/tests_weld_profiles.rs`, `crates/cad-app/src/tests/drawing/explode_assembly.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs`, `mechanical-hole.test.ts`, `mechanical-weldment-panel.test.ts`, `builtin-tab-additions.test.ts`, `docs/validation-mechanical-ui-r106-holefacefeat.md` |
| 18 (2026-12-26) | `extrudeSymmetric` tool parameter (mid-plane EXTRUDE/EXTRUDECUT; `.ymodel` minor 85), adaptive revision column widths + CIRCLE `DRAWSMARTDIM`, WELDCUTLISTEXPORT entry in the Weldment panel, SWEEP construction-line precedence with an explicit open chain | 0 | 5 | `crates/cad-app/src/tests/drawing/extrude_profile/midplane.rs`, `crates/cad-store-zip/tests/extrude_symmetric_minor.rs`, `crates/cad-app/tests/drawing_revisions.rs`, `crates/cad-app/src/tests/drawing/smart_dim.rs`, `crates/cad-app/src/tests/construction.rs`, `mechanical-weldment-panel.test.ts`, `tool-parameters.test.ts`, `docs/validation-mechanical-ui-r107-extrudemidplane.md` |
| 19 (2026-12-26) | `MIRRORCOMPONENT <X|Y|Z> [<offset>]` mirrored components + tray panel (new ID), `DRAWSMARTDIM` ARC radius callout, Customize drag-reorder of added commands, two-step weldment profile row delete | 1 | 4 | `crates/cad-app/src/tests/assembly_mirror.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/assembly_arguments.rs`, `crates/cad-app/src/tests/drawing/smart_dim.rs`, `mechanical-mirror-component.test.ts`, `added-command-drag.test.ts`, `custom-tabs.test.ts`, `builtin-tab-additions.test.ts`, `mechanical-weldment-panel.test.ts`, `docs/validation-mechanical-ui-r108-mirrorcomponent.md` |
| 20 (2026-12-26) | Sheet formats `MAKEDRAWING [A4|A3|A2|A1|A0]`/`NEWSHEET [...]` (`.ymodel` unchanged; title anchors from frame), `-PARAMETERS CONFIGSET/CONFIGUNSET` config overrides, `DRAWSMARTDIM` two-line angle dimension, sheet-format selector in the Sheet List | 0 | 4 | `crates/cad-app/src/tests/drawing/drawing_sheet.rs`, `crates/cad-app/src/tests/drawing/multisheet.rs`, `crates/cad-app/src/tests/drawing/param/param_config_set.rs`, `crates/cad-app/src/tests/drawing/smart_dim_angle.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs`, `crates/cad-ui-core/src/session/tests/tests_param/circle.rs`, `drawing-sheet-format.test.ts`, `sheet-actions.test.ts`, `parameters.test.ts`, `docs/validation-mechanical-ui-r109-sheetformat.md` |
| 21 (2026-12-26) | `GEOMCONSTRAINT TANGENT` line–circle/arc solver (`.ymodel` minor 86), sheet-format view region for drawing views, `cad_param_list` per-configuration effective cells, Design Table matrix + override form in ConfigurationManager | 0 | 4 | `crates/cad-constraint/src/tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent.rs`, `crates/cad-store-zip/tests/tangent_constraint_minor.rs`, `crates/cad-app/src/tests/drawing/sheet_view_region.rs`, `crates/cad-host/src/tests/param_list.rs`, `design-table.test.ts`, `constraint-argument.test.ts`, `docs/validation-mechanical-ui-r110-tangentconstraint.md` |
| 22 (2026-12-26) | `GEOMCONSTRAINT MIDPOINT`/`SYMMETRIC` solver (`.ymodel` minor 87), `-PARAMETERS CONFIGSUPPRESS/CONFIGUNSUPPRESS` config parameter suppression, Design Table suppress + cell quick actions, drawing title `SHEET n/N` maintenance across sheet commands | 0 | 5 | `crates/cad-constraint/src/tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_more.rs`, `crates/cad-store-zip/tests/constraint_more_minor.rs`, `crates/cad-app/tests/drawing/sheet_numbers.rs`, `crates/cad-app/src/tests/drawing/param/param_config_suppress.rs`, `crates/cad-ui-core/src/session/tests/tests_param/param_config_suppress.rs`, `design-table.test.ts`, `parameters.test.ts`, `docs/validation-mechanical-ui-r111-constraintmore.md` |
| 23 (2026-12-26) | `GEOMCONSTRAINT FIX` locking constraint with persisted `fixed` values (`.ymodel` minor 88), `MATEFLIP` for tangent mates (plane side swap / cylinder internal tangency), Design Table inline cell editing, `-PARAMETERS CONFIGPARENT <config> <parent|NONE>` | 0 | 4 | `crates/cad-constraint/src/tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_fix.rs`, `crates/cad-store-zip/tests/fix_constraint_minor.rs`, `crates/cad-app/tests/assembly_tangent_flip.rs`, `crates/cad-app/src/tests/drawing/param/param_config_parent.rs`, `crates/cad-ui-core/src/session/tests/tests_param/param_config_parent.rs`, `design-table.test.ts`, `parameters.test.ts`, `docs/validation-mechanical-ui-r112-constraintfix.md` |
| 24 (2026-12-26) | `GEOMCONSTRAINT PIERCE` point-on-line/circle/arc constraint (`.ymodel` minor 89), `DRAWSMARTDIM` ELLIPSE major-axis diameter callout, FeatureManager tree options with persisted scroll-selected preference, weldment profile row rename shortcut | 0 | 4 | `crates/cad-constraint/src/tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce.rs`, `crates/cad-store-zip/tests/pierce_constraint_minor.rs`, `crates/cad-app/src/tests/drawing/smart_dim_ellipse.rs`, `tree-options.test.ts`, `mechanical-weldment-panel.test.ts`, `ui-copy-clean-batch4.test.ts`, `docs/validation-mechanical-ui-r113-pierceconstraint.md` |
| 25 (2026-12-26) | `SKETCHFILLET`/`SKETCHCHAMFER` generalized to non-shared corners (extension/trim; crossing/parallel refusals), Sketch tab PIERCE row no longer pending, active-configuration table edits re-derive bound geometry in one revision, ConfigurationManager parent selects (create + per row via CONFIGPARENT) | 0 | 4 | `crates/cad-app/src/tests/drawing/fillet_general.rs`, `crates/cad-app/src/tests/drawing/param/param_config_rederive.rs`, `crates/cad-ui-core/src/session/tests/tests_param/param_config_rederive.rs`, `crates/cad-db/src/drawing/param/apply_config_table.rs`, `config-parent-ui.test.ts`, `mechanical-copy-clean.test.ts`, `mechanical-help-center.test.ts`, `docs/validation-mechanical-ui-r114-filletgeneral.md` |
| 26 (2026-12-26) | `SHEETFORMAT A4\|A3\|A2\|A1\|A0` (migrate the active sheet: border + title-block lines, title text anchors preserved, one undo), `MATEFLIP` for angle/perpendicular/distance mates, `DRAWSMARTDIM` parallel-line distance dimension, DisplayManager Decals page (explicit unavailable state) | 1 | 0 | `crates/cad-app/src/tests/drawing/sheet_format.rs`, `crates/cad-app/tests/assembly_mate_flip_more.rs`, `crates/cad-app/src/tests/drawing/smart_dim_parallel.rs`, `crates/cad-ui-core` sheetformat parser tests, `display-manager-decals.test.ts`, `agent-plugin.test.ts`, `docs/validation-mechanical-ui-r115-sheetformatcmd.md` |
| 27 (2026-12-26) | TANGENT constraint persists its side (row `value` ±1; `.ymodel` minor 90), `HOLE FACE` area centroid + hole-fits-face containment (`hole.face_bounds`), `LAYOUTMERGE` sheet-number maintenance + Drawing-tray sheet-format buttons, `DETAILVIEW RECT x1 y1 x2 y2` rectangular detail | 0 | 0 | `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent_side.rs`, `crates/cad-store-zip/tests/tangent_side_minor.rs`, `crates/cad-app/src/tests/drawing/hole_face_region.rs`, `crates/cad-app/src/tests/drawing/layout_merge_numbers.rs`, `crates/cad-app/src/tests/drawing/detail_rect.rs`, `sheet-format-tray.test.ts`, `docs/validation-mechanical-ui-r116-tangentside.md` |
| 28 (2026-12-26) | `HOLE ... THREAD <nominal>` cosmetic thread construction circle (all three forms + Hole panel input), `MATE CONCENTRIC` for spherical B-Rep faces (sphere–sphere / sphere–axis), `SHEETFORMAT` also migrates the view-region frame lines, Drawing detail panel rectangular inputs | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread.rs`, `crates/cad-app/tests/assembly_sphere_concentric.rs`, `crates/cad-app/src/tests/drawing/sheet_format.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`, `detail-rect-panel.test.ts`, `mechanical-hole.test.ts`, `docs/validation-mechanical-ui-r117-holethread.md` |
| 29 (2026-12-26) | `DETAILVIEW POLY x1 y1 …` simple-polygon detail boundary + polygonal input in the detail panel, `HOLE POINT` honors a strictly-inside point z as the hole top, `MATE TANGENT` plane–sphere (radius-bearing sphere ref; MATEFLIP other side) | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_poly.rs`, `crates/cad-app/src/tests/drawing/hole_point_z.rs`, `crates/cad-app/tests/assembly_tangent_sphere.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/detail_poly_arguments.rs`, `detail-poly-panel.test.ts`, `docs/validation-mechanical-ui-r118-detailpoly.md` |
| 30 (2026-12-26) | `GEOMCONSTRAINT PIERCE` on ELLIPSE (`.ymodel` minor 91; DXF/DWG ellipse node mapping), `HOLE FACE` ring topology validation (`hole.face_loops`), `MATE TANGENT` sphere–sphere (MATEFLIP internal tangency), `cad_status.sheetFormat` + SheetList current-format highlight | 0 | 0 | `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce_ellipse.rs`, `crates/cad-store-zip/tests/pierce_ellipse_minor.rs`, `crates/cad-app/src/tests/drawing/hole_face_loops.rs`, `crates/cad-app/tests/assembly_tangent_sphere_pair.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/status_projection/sheet_format_projection.rs`, `sheet-format-tray.test.ts`, `docs/validation-mechanical-ui-r119-pierceellipse.md` |
| 31 (2026-12-26) | `MATE DISTANCE` face–face (2 sub-element distance, MATEFLIP other side), `HOLE ... THREAD M3..M20` metric coarse standards (tap-drill check, Hole panel select), `GEOMCONSTRAINT SYMMETRIC` two lines about an axis line (`.ymodel` minor 92; DXF/DWG mapping), `HOLE FACE` single-ring self-intersection (`hole.face_loops`) | 0 | 0 | `crates/cad-app/tests/assembly_distance_face.rs`, `crates/cad-app/src/tests/drawing/hole_thread_standard.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_symmetric_lines.rs`, `crates/cad-store-zip/tests/symmetric_lines_minor.rs`, `crates/cad-app/src/tests/drawing/hole_face_selfintersect.rs`, `docs/validation-mechanical-ui-r120-symmetriclines.md` |
| 32 (2026-12-26) | `MATEFLIP [<index>]` flips a named (1-based) session mate + per-row flip button in the mates panel, `GEOMCONSTRAINT SYMMETRIC` two CIRCLE/ARC about an axis line (`.ymodel` minor 93; DXF/DWG mapping), `HOLE FACE` exact Green-theorem area/centroid for Line/Circle/Arc loops | 0 | 0 | `crates/cad-app/tests/assembly_mateflip_index.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_symmetric_radials.rs`, `crates/cad-store-zip/tests/symmetric_radials_minor.rs`, `crates/cad-app/src/tests/drawing/hole_face_exact.rs`, `crates/cad-ui-core/src/session/tests/tests_mate.rs`, `assembly-mateflip-index.test.ts`, `assembly-mates-flip.test.ts`, `docs/validation-mechanical-ui-r121-mateflipindex.md` |
| 33 (2026-12-26) | `GEOMCONSTRAINT TANGENT` on LINE+ELLIPSE (`.ymodel` minor 94; DXF/DWG ellipse mapping), `MATE PARALLEL` over cylinder/cone axes (MATEFLIP antiparallel), `HOLE THREAD` metric fine sizes (M6x0.75, M8x1, M10x1.25, M12x1.25, M16x1.5, M20x1.5), `HOLE FACE` exact point-to-curve fit distance | 0 | 0 | `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent_ellipse.rs`, `crates/cad-store-zip/tests/tangent_ellipse_minor.rs`, `crates/cad-app/tests/assembly_parallel_axis.rs`, `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`, `crates/cad-app/src/tests/drawing/hole_face_fit.rs`, `docs/validation-mechanical-ui-r122-tangentellipse.md` |
| 34 (2026-12-27) | `DESIGNTABLEEXPORT <path.csv>` new command (design table CSV via the host file channel; `ExtendedCommandId::DesignTableExport`; + Design Table panel export row), `GEOMCONSTRAINT MIDPOINT` on POINT+ARC (`.ymodel` minor 95; DXF/DWG arc node mapping), `MATE TANGENT` sphere–cylinder (external tangency), plugin ownership mirror | 1 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/design_table_export.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_midpoint_arc.rs`, `crates/cad-store-zip/tests/midpoint_arc_minor.rs`, `crates/cad-app/tests/assembly_tangent_sphere_axis.rs`, `crates/cad-ui-core/src/session/design_table_export.rs`, `design-table-export.test.ts`, `design-table.test.ts`, `docs/validation-mechanical-ui-r123-designtableexport.md` |
| 35 (2026-12-27) | `LOFT CLOSED` closed loft (≥3 sections, no end caps; DXF-independent B-rep), `GEOMCONSTRAINT PIERCE` on ARC uses the arc segment (`.ymodel` minor 96; DXF/DWG ARC node), `HOLE FACE` exact point-in-loop hole-centre membership, mates-panel flip index from host row id | 0 | 0 | `crates/cad-app/src/tests/drawing/loft_closed.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/loft_arguments.rs`, `crates/cad-constraint/src/pierce_arc_tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce_arc.rs`, `crates/cad-store-zip/tests/pierce_arc_minor.rs`, `crates/cad-app/src/tests/drawing/hole_face_inside.rs`, `crates/cad-connector-acadrust/src/tests_export_constraints_pierce_arc.rs`, `apps/desktop-ui/test/loft-closed-argument.test.ts`, `docs/validation-mechanical-ui-r124-piercearc.md` |
| 36 (2026-12-27) | `GEOMCONSTRAINT PIERCE` on ELLIPSE uses the ellipse arc segment (`.ymodel` minor 97; DXF/DWG ellipse extent), `BOMROLLUP` rolls up agreed extra columns and renders derived columns (persisted row values), ribbon/menu `闭合放样` (`LOFT CLOSED`) entry | 0 | 0 | `crates/cad-constraint/src/pierce_ellipse_arc_tests.rs`, `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_pierce_ellipse_arc.rs`, `crates/cad-store-zip/tests/pierce_ellipse_arc_minor.rs`, `crates/cad-app/src/tests/drawing/bom_rollup_columns.rs`, `crates/cad-connector-acadrust/src/tests_export_constraints_pierce_ellipse_arc.rs`, `apps/desktop-ui/test/mechanical-loft-closed.test.ts`, `docs/validation-mechanical-ui-r125-pierceellipse.md` |
| 37 (2026-12-27) | `DESIGNTABLEIMPORT <path.csv>` new command (design table CSV import with atomic config/override apply; `ExtendedCommandId::DesignTableImport`; + Design Table panel import row), plugin ownership mirror | 1 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/design_table_import.rs`, `crates/cad-ui-core/src/session/design_table_csv.rs`, `crates/cad-app/src/app_design_table_import.rs`, `apps/desktop-ui/test/design-table-import-command.test.ts`, `apps/desktop-ui/test/design-table-import.test.ts`, `docs/validation-mechanical-ui-r126-designtableimport.md` |
| 38 (2026-12-27) | `cad_param_list` row `base` (raw parameter base value) + `DESIGNTABLEEXPORT` BASE column from it (export→import works with an active configuration), Design Table read-only base column | 0 | 0 | `crates/cad-host/src/tests/param_list.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/design_table_export.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/design_table_import.rs`, `apps/desktop-ui/test/design-table-base-column.test.ts`, `docs/validation-mechanical-ui-r127-designtablebase.md` |
| 39 (2026-12-27) | `HOLE FACE` exact cross-ring intersection (Line/Circle/Arc analytic) and exact outer-loop classification (sampled fallback for Unsupported); accepts sliver inner-curved rings the sampled polygons falsely rejected | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_face_cross.rs`, `crates/cad-app/src/app_hole/face_intersect.rs`, `docs/validation-mechanical-ui-r128-holefacecross.md` |
| 40 (2026-12-27) | `HOLE FACE` exact single-ring self-intersection (Line/Circle/Arc edges, adjacent-edge shared-endpoint rule) and exact inner-loop nesting (sampled fallback for Unsupported) | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_face_topology.rs`, `crates/cad-app/src/app_hole/face_intersect.rs`, `docs/validation-mechanical-ui-r129-holefacetopology.md` |
| 41 (2026-12-27) | `MATE TANGENT` plane–cone (axis half angle + apex; MATEFLIP flips to the mirror tangent family; DXF-independent) | 0 | 0 | `crates/cad-app/tests/assembly_tangent_cone.rs`, `crates/cad-app/src/assembly/mate_tangent_cone.rs`, `docs/validation-mechanical-ui-r130-tangentcone.md` |
| 42 (2026-12-27) | `MATE TANGENT` cone–sphere (signed distance to the cone lateral surface; external/inscribed families with MATEFLIP; nappe constraint) | 0 | 0 | `crates/cad-app/tests/assembly_tangent_cone_sphere.rs`, `crates/cad-app/src/assembly/mate_tangent_cone.rs`, `docs/validation-mechanical-ui-r131-tangentcones.md` |
| 43 (2026-12-27) | `LOFT CLOSED` front-end selection gate needs three selected sections (`SELECTION_REQUIREMENTS_BY_TEXT`, full-line lookup; bare `LOFT` stays two) | 0 | 0 | `apps/desktop-ui/test/loft-closed-gating.test.ts`, `apps/desktop-ui/src/commands/gating-selection.ts`, `docs/validation-mechanical-ui-r132-loftclosedgating.md` |
| 44 (2026-12-27) | retire stale pending copy: update `mechanical.pending.drawing` / `assembly.mates.pending` to current behaviour; remove 8 unreferenced legacy pending i18n keys (11006 → 10998 keys); AGENTS mate-kinds sentence corrected | 0 | 0 | `apps/desktop-ui/test/pending-copy.test.ts`, `crates/cad-ui-core/i18n/zh-CN.json`, `docs/validation-mechanical-ui-r133-pendingcopy.md` |
| 45 (2026-12-27) | `HOLE THREAD` five more metric fine sizes (`M3x0.35`, `M4x0.5`, `M5x0.5`, `M14x1.5`, `M18x1.5`; 15 → 20 standard names, interleaved order; hint list 20 names) | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_fine_arguments.rs`, `apps/desktop-ui/test/mechanical-hole.test.ts`, `docs/validation-mechanical-ui-r134-threadextra2.md` |
| 46 (2026-12-27) | `MATE PERPENDICULAR` over two cylinder/cone axes (rotate-only about the second axis anchor; `MATEFLIP` reverses the second axis direction) | 0 | 0 | `crates/cad-app/tests/assembly_perpendicular_axis.rs`, `crates/cad-app/src/assembly/assembly_mate.rs`, `docs/validation-mechanical-ui-r135-perpendicularaxis.md` |
| 47 (2026-12-27) | `MATE ANGLE <deg>` over two cylinder/cone axes (same `angle_side_delta` helper as faces/edges; `MATEFLIP` mirrors to the other side) | 0 | 0 | `crates/cad-app/tests/assembly_angle_axis.rs`, `crates/cad-app/src/assembly/assembly_mate.rs`, `docs/validation-mechanical-ui-r136-angleaxis.md` |
| 48 (2026-12-27) | doc/copy cleanup: `app_hole.rs` thread list note (20 standard names), drop dead `NO_DRAWING` constant and its now-unreferenced `mechanical.pending.drawing` i18n key (10998 → 10997 keys), stale mate-kinds comment update | 0 | 0 | `apps/desktop-ui/test/pending-copy.test.ts`, `apps/desktop-ui/src/domains/mechanical/ribbon.ts`, `docs/validation-mechanical-ui-r137-doccleanup.md` |
| 49 (2026-12-27) | `MATE DISTANCE <value>` between two cylinder/cone axes (parallel or skew axes; shortest-distance separation along the common perpendicular, translate-only second axis; `MATEFLIP` other side) | 0 | 0 | `crates/cad-app/tests/assembly_distance_axis.rs`, `crates/cad-app/src/assembly/assembly_mate.rs`, `docs/validation-mechanical-ui-r138-distanceaxis.md` |
| 50 (2026-12-27) | `MATE DISTANCE <value>` between two linear mesh edges (supporting-line distance; shared `line_pair_distance_delta` with the axis pair; translate-only second edge; `MATEFLIP` other side) | 0 | 0 | `crates/cad-app/tests/assembly_distance_edge.rs`, `crates/cad-app/src/assembly/assembly_mate.rs`, `docs/validation-mechanical-ui-r139-distanceedge.md` |
| 51 (2026-12-27) | `MATE DISTANCE <value>` between a planar face and a spherical centre (translate-only both orders; `MATEFLIP` other side) | 0 | 0 | `crates/cad-app/tests/assembly_distance_point.rs`, `crates/cad-app/src/assembly/assembly_mate.rs`, `docs/validation-mechanical-ui-r140-distancepoint.md` |
| 52 (2026-12-27) | `MATE DISTANCE <value>` between two spherical centres (translate-only along the centre line; coincident centres use +X; no flip side, `MATEFLIP` refuses) | 0 | 0 | `crates/cad-app/tests/assembly_distance_center.rs`, `crates/cad-app/src/assembly/mate_distance.rs`, `docs/validation-mechanical-ui-r141-distancecenter.md` |
| 53 (2026-12-27) | `MATE DISTANCE <value>` between a planar face and an axis parallel to it (translate-only both orders; `MATEFLIP` other side; non-parallel axis refused) | 0 | 0 | `crates/cad-app/tests/assembly_distance_face_axis.rs`, `crates/cad-app/src/assembly/mate_distance.rs`, `docs/validation-mechanical-ui-r142-distancefaceaxis.md` |
| 54 (2026-12-27) | `MATE DISTANCE <value>` between a linear axis/edge and a spherical centre (point-to-line distance; translate-only either side; `MATEFLIP` other side) | 0 | 0 | `crates/cad-app/tests/assembly_distance_line_center.rs`, `crates/cad-app/src/assembly/mate_distance.rs`, `docs/validation-mechanical-ui-r143-distancelinecenter.md` |
| 55 (2026-12-27) | `MATE DISTANCE <value>` between a planar face and a linear edge parallel to it (translate-only both orders; `MATEFLIP` other side; non-parallel edge refused) | 0 | 0 | `crates/cad-app/tests/assembly_distance_face_edge.rs`, `crates/cad-app/src/assembly/mate_distance.rs`, `docs/validation-mechanical-ui-r144-distancefaceedge.md` |
| 56 (2026-12-27) | `MATE DISTANCE <value>` between a cylindrical/conical axis and a linear edge (supporting-line distance via the shared line-pair helper; translate-only either order; `MATEFLIP` other side) | 0 | 0 | `crates/cad-app/tests/assembly_distance_axis_edge.rs`, `crates/cad-app/src/assembly/mate_distance.rs`, `docs/validation-mechanical-ui-r145-distanceaxisedge.md` |
| 57 (2026-12-27) | `MATE SYMMETRIC` between two linear edge/axis references about a planar face (mirror the first line across the plane; align the second line collinear; symmetric stays non-flippable) | 0 | 0 | `crates/cad-app/tests/assembly_symmetric_linear.rs`, `crates/cad-app/src/assembly/mate_symmetric.rs`, `docs/validation-mechanical-ui-r146-symmetrylinear.md` |
| 58 (2026-12-27) | `MATE COINCIDENT` between linear axis/edge references (axis–axis, axis–edge, edge–axis collinear via the shared `line_coincident_delta`; edge–edge stays the existing path; MATEFLIP reverses the second direction) | 0 | 0 | `crates/cad-app/tests/assembly_coincident_line.rs`, `crates/cad-app/src/assembly/mate_line.rs`, `docs/validation-mechanical-ui-r147-coincidentline.md` |
| 59 (2026-12-27) | `MATE PARALLEL` between mixed linear axis/edge references (any two of Axis/Edge: axis–axis, edge–edge, axis–edge, edge–axis; rotate-only about the second anchor; `MATEFLIP` reverses direction) | 0 | 0 | `crates/cad-app/tests/assembly_parallel_axis_edge.rs`, `crates/cad-app/src/assembly/mate_line.rs`, `docs/validation-mechanical-ui-r148-parallelaxisedge.md` |
| 60 (2026-12-27) | `MATE PERPENDICULAR` / `MATE ANGLE <deg>` between mixed linear axis/edge references (any two of Axis/Edge; rotate-only about the second anchor; `MATEFLIP` reverses/mirrors) | 0 | 0 | `crates/cad-app/tests/assembly_angle_perpendicular_axis_edge.rs`, `crates/cad-app/src/assembly/mate_line.rs`, `docs/validation-mechanical-ui-r149-angleperpaxisedge.md` |
| 61 (2026-12-27) | `MATE SYMMETRIC` between two spherical centres about a planar face (translate-only second centre to the mirrored first centre; symmetric stays non-flippable) | 0 | 0 | `crates/cad-app/tests/assembly_symmetric_center.rs`, `crates/cad-app/src/assembly/mate_symmetric.rs`, `docs/validation-mechanical-ui-r150-symmetrypoint.md` |
| 62 (2026-12-27) | copy/docs audit: `draw.kind.mateflip.hint` rewritten to the current flip matrix; `mechanical.pending.assembly`/`assembly.mates.hint`/`selection_hint`/`item.more_mates` refreshed; `AGENTS.md` assembly capability sentence updated; no behavior change | 0 | 0 | `crates/cad-ui-core/i18n/zh-CN.json`, `AGENTS.md`, `docs/validation-mechanical-ui-r151-matecopy.md` |
| 63 (2026-12-27) | dedicated Extruded Cut tray panel (`ExtrudeCutPanel`, host-true through-all, no depth input; ribbon/menu Extruded Cut opens the panel and dispatches bare `EXTRUDECUT`) | 0 | 0 | `apps/desktop-ui/test/extrude-cut.test.ts`, `apps/desktop-ui/src/domains/mechanical/ExtrudeCutPanel.tsx`, `docs/validation-mechanical-ui-r152-extrudecutpanel.md` |
| 64 (2026-12-27) | `EXTRUDECUT <depth>` blind depth (finite positive depth ≤ 1e6; cutter from profile plane along the normal toward the target side; bare `EXTRUDECUT` through-all unchanged; session argument grammar `extrudecut.depth_invalid`) | 0 | 0 | `crates/cad-app/tests/extrude_cut_depth.rs`, `crates/cad-ui-core/src/session/commands/extrude_cut_grammar.rs`, `docs/validation-mechanical-ui-r153-extrudecutdepth.md` |
| 65 (2026-12-27) | Extruded Cut panel gains depth mode (through-all / blind depth) and the command line admits `EXTRUDECUT [<depth>]` in the frontend argument grammar (snapshot 246) | 0 | 0 | `apps/desktop-ui/test/extrude-cut.test.ts`, `apps/desktop-ui/test/extrudecut-argument.test.ts`, `docs/validation-mechanical-ui-r154-extrudecutpanel-depth.md` |
| 66 (2026-12-27) | feature rebuild preserves blind `EXTRUDECUT <depth>` (`BooleanSubtract` row `value=Some(depth)` replays blind; through-all rows write `value=None` and recompute reach; symmetric keeps `value=total,symmetric=true`; shared `resolve_cut_scope`) | 0 | 0 | `crates/cad-app/tests/extrude_cut_rebuild.rs`, `crates/cad-app/src/app_extrude/extrude_cut_scope.rs`, `docs/validation-mechanical-ui-r155-blindrebuild.md` |
| 67 (2026-12-27) | drawing `sheet_size` derives width/height from any usable border edge subset (bottom/top width, left/right height; max candidate; A4 fallback only when a dimension has none) → `DRAWTITLE`/view regions work when a border side is missing | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_size_borders.rs`, `crates/cad-app/src/app_drawing_sheet/frame.rs`, `docs/validation-mechanical-ui-r156-sheetborder.md` |
| 68 (2026-12-27) | drawing `current_sheet_format` recognizes a format from partial borders (complete frame first, then unique most-matching template border edges; ties/no edges → `drawing.sheet_frame_missing`) so `SHEETFORMAT` migrates sheets with 1–3 border edges missing | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_format_partial.rs`, `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`, `docs/validation-mechanical-ui-r157-sheetformatpartial.md` |
| 69 (2026-12-27) | `SHEETFORMAT` migration clears all standard frame template lines (all 5 formats × 14) and stale standard-anchor title texts before inserting the target 14 lines (no duplicate/stray frames when frames overlap) | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_format_overlap.rs`, `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`, `docs/validation-mechanical-ui-r158-sheetformatcleanup.md` |
| 70 (2026-12-27) | `DETAILVIEW ELLIPSE cx cy rx ry` axis-aligned elliptical detail boundary (exact `SemanticGeometry::Ellipse` boundary entity, clipped to the scaled unit disc; label/viewport/undo/save-reopen follow the detail pipeline) | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_ellipse.rs`, `crates/cad-app/src/app_drawing_detail_ellipse.rs`, `docs/validation-mechanical-ui-r159-detailellipse.md` |
| 71 (2026-12-27) | `DETAILVIEW ELLIPSE cx cy rx ry [angle]` optional rotation angle (degrees; rotation stored in the ELLIPSE major_axis; rotated clip scaling, rotated AABB, rotated parent marker anchor; angle 0 = axis-aligned) | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_ellipse_rotated.rs`, `crates/cad-app/src/app_drawing_detail_ellipse.rs`, `docs/validation-mechanical-ui-r160-detailellipserotate.md` |
| 72 (2026-12-27) | DETAILVIEW also copies clipped CIRCLE/ARC (64-chord sampling, clipped line segments, `drawing.detail_approx` diagnostic) and boundary-inside POINT entities | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_curves.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r161-detailcurves.md` |
| 73 (2026-12-27) | `SHEETFORMAT <same format>` cleans and repairs dirty sheets (overlapping/duplicate frames, missing border edges, stale standard-anchor title texts) and is idempotent (clean sheet → unchanged); title migration now falls back to a target/other standard anchor text source | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_format_clean.rs`, `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`, `docs/validation-mechanical-ui-r162-sheetformatalreadyclean.md` |
| 74 (2026-12-27) | `HOLE ... THREAD` adds 10 unified inch UNC/UNF standards (1/4-20, 1/4-28, 5/16-18, 5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11; tap-drill validation; 30 standards total) across host/session/frontend/hints | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`, `crates/cad-app/src/app_hole/thread.rs`, `docs/validation-mechanical-ui-r163-inchthreads.md` |
| 75 (2026-12-27) | `SHEETFORMAT <format> ALL` migrates/cleans every drawing layout in one transaction (per-layout source format, clean layouts skipped, any frameless layout refuses the whole command, all-clean → unchanged; frontend command-line grammar accepts `<fmt> ALL`) | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_format_all.rs`, `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`, `docs/validation-mechanical-ui-r164-sheetformatall.md` |
| 76 (2026-12-27) | drawing sheet-list panel gains an “Apply to all sheets” checkbox: format buttons dispatch `SHEETFORMAT <fmt> ALL` when checked (`sheetFormatApplyCommand` helper, disabled/aria branches, 2 new i18n keys) | 0 | 0 | `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts`, `apps/desktop-ui/src/domains/drawing/SheetList.tsx`, `docs/validation-mechanical-ui-r165-sheetlistapplyall.md` |
| 77 (2026-12-27) | `SHEETLIST` adds a FORMAT column (per-sheet format token from `current_sheet_format`; empty cell when the sheet has no standard frame; 4 columns, 110 mm wide) | 0 | 0 | `crates/cad-app/src/tests/drawing/sheet_list_format.rs`, `crates/cad-app/src/app_drawing_paper_tables.rs`, `docs/validation-mechanical-ui-r166-sheetlistformat.md` |
| 78 (2026-12-27) | assembly tree marks mirrored component instances (`mirrored` derived from the INSERT 3×3 determinant < 0; wire field omitted when false; tree row badge `assembly.tree.mirrored`; no persistence/schema change) | 0 | 0 | `apps/desktop-ui/test/mechanical-tree-mirror.test.ts`, `crates/cad-host/src/mechanical.rs`, `docs/validation-mechanical-ui-r167-mirrormarker.md` |
| 79 (2026-12-27) | real solidcore `EXTRUDECUT <depth>` geometry contract (7 tests: blind depth volume/centroid/bbox/direction/history/undo/snapshot/invalid) + boolean results keep their kernel record so later lifts (mass properties/boolean) reuse it verbatim (mass of cut solids works) | 0 | 0 | `crates/cad-cli-tools/tests/solid_extrude_cut_blind.rs`, `crates/cad-kernel-solidcore/src/ops/boolean.rs`, `docs/validation-mechanical-ui-r168-extrudecutrealkernel.md` |
| 80 (2026-12-27) | solidcore ops keep the kernel record behind a single-unplaced-shell guard and an exact-pcurve lift gate (boolean/revolve/chamfer/fillet/offset/extrude/curved-primitive); real-kernel `MASSPROP` on a blind-cut body + extrude/fillet/chamfer/offset result records/volumes/snapshot tests; off-grid cone trim still refuses `solid.pcurve_not_exact` | 0 | 0 | `crates/cad-cli-tools/tests/solid_kernel_record_lift.rs`, `crates/cad-kernel-solidcore/src/ops/mod.rs`, `docs/validation-mechanical-ui-r169-kernelrecordops.md` |
| 81 (2026-12-27) | polish: scoped CSS for the sheet-list apply-all checkbox; stale comments/doc sync (`ids.rs`/`argument_table.rs` `[ALL]`, feature edit/rebuild/history value docs, AGENTS DETAILVIEW/DRAWNOTE sentences); no behavior change | 0 | 0 | `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts`, `AGENTS.md`, `docs/validation-mechanical-ui-r170-polishdocs.md` |
| 82 (2026-12-27) | real solidcore `EXTRUDE` → blind `EXTRUDECUT 8` → `FEATUREEDIT` base thickness 20→30 rebuild contract (volume 36000−200π vs through-all 36000−750π; history/undo/snapshot/reopen and a second edit) | 0 | 0 | `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs`, `docs/validation-mechanical-ui-r171-extrudecutrebuildrealkernel.md` |
| 83 (2026-12-27) | `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>]` optional hatch angle (default 45° geometry unchanged; normalized mod 180; panel optional angle input + 2 i18n keys) | 0 | 0 | `crates/cad-app/src/tests/drawing/section_hatch_angle.rs`, `crates/cad-app/src/app_drawing_section.rs`, `docs/validation-mechanical-ui-r172-sectionhatchangle.md` |
| 84 (2026-12-27) | `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>]` optional hatch scale factor (finite >0 ≤1000; default 1.0 geometry unchanged; any order each at most once; panel optional scale input + 2 i18n keys; HATCH_CAP guard) | 0 | 0 | `crates/cad-app/src/tests/drawing/section_hatch_scale.rs`, `crates/cad-app/src/app_drawing_section.rs`, `docs/validation-mechanical-ui-r173-sectionhatchscale.md` |
| 85 (2026-12-27) | DETAILVIEW copies a CIRCLE/ARC whose full circle lies conservatively inside the boundary as an exact CIRCLE/ARC entity (no chord approximation, not counted in `drawing.detail_approx`); crossing/outside curves keep the 64-chord clipped approximation | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_exact_curves.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r174-detailexactcurves.md` |
| 86 (2026-12-27) | DRAWVIEW projects CIRCLE/ARC copies exactly: parallel-plane views keep circle/arc (mirror-aware start/sweep), edge-on views become LINE (arc min/max across extrema), tilted planes become exact ELLIPSE (2×2 SVD); Ellipse bounds, view fit, type keys, reopen tests | 0 | 0 | `crates/cad-app/src/tests/drawing/view_curves.rs`, `crates/cad-app/src/app_drawing_view_curves.rs`, `docs/validation-mechanical-ui-r175-drawviewcurves.md` |
| 87 (2026-12-27) | DETAILVIEW model source excludes drawing copy layers (`VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_`, case-insensitive) so view/section/detail copies are never re-copied as top-model geometry; regression tests compare with/without DRAWVIEW and cover SECTION_/CUTMARK_/recursive DETAIL and boundary-only copies (`drawing.detail_empty`) | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_source_filter.rs`, `crates/cad-app/src/app_drawing_detail.rs`, `docs/validation-mechanical-ui-r176-detailsourcefilter.md` |
| 88 (2026-12-27) | `FEATUREEDIT` cut-row depth/symmetric-width validation gains the ≤1e6 bound (`feature.edit_value`, before kernel/writes); real solidcore cut-row edit tests (8→12 volume 24000−300π, invalid values zero write incl 1000000.1, undo restores B-rep, snapshot/reopen + edit to 5, symmetric mid-plane width edit) | 0 | 0 | `crates/cad-cli-tools/tests/solid_feature_edit_cut.rs`, `crates/cad-app/src/app_extrude/body_display_bounds.rs`, `docs/validation-mechanical-ui-r177-featureeditcutrealkernel.md` |
| 89 (2026-12-27) | `EXTRUDECUT SYMMETRIC <total>`: mid-plane symmetric blind cut (total width, centered on the profile plane, ≤1e6; panel third mode + i18n `extrudecut.mode.symmetric`, frontend grammar; real-kernel volume 192000−5625π vs blind 30 192000−6750π, FEATUREEDIT to 20, reopen, invalid zero write) | 0 | 0 | `crates/cad-cli-tools/tests/solid_extrude_cut_symmetric.rs`, `crates/cad-app/src/app_extrude/extrude_cut_selected.rs`, `docs/validation-mechanical-ui-r178-extrudecutsymmetric.md` |
| 90 (2026-12-27) | DETAILVIEW exact-copy test for an ARC is arc-aware now: a whole arc inside the boundary (full circle not) becomes an exact ARC; Circle/Rect exact interval extrema, Ellipse/Poly conservative arc sampling, full-turn arc falls back to full-circle rule; 9 new tests | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_arc_inside.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r179-detailarcexact.md` |
| 91 (2026-12-27) | `DETAILVIEW <boundary> [SCALE <factor>]`: optional detail-view scale (finite, 0<factor≤1000; default fit unchanged); paper→model stored transform linear part ÷ factor anchored at the detail viewport centre; panel optional scale input + 2 i18n keys; syntax/host/panel/save-reopen tests | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_scale.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r180-detailviewscale.md` |
| 92 (2026-12-27) | DetailPanel ellipse boundary input + `detailEllipseCommand` (center/rx/ry/optional angle/optional SCALE) so the panel reaches `DETAILVIEW ELLIPSE`; +8 i18n keys (11016→11024), hint updated | 0 | 0 | `apps/desktop-ui/test/detail-ellipse-panel.test.ts`, `apps/desktop-ui/src/domains/drawing/DetailPanel.tsx`, `docs/validation-mechanical-ui-r181-detailellipsepanel.md` |
| 93 (2026-12-27) | `BOMROLLUP` extra-column conflicts (different/missing/blank values across sources) now emit a `drawing.bom_rollup_conflict` diagnostic listing up to 8 `PART/KEY` cells sorted (with `... (+N more)`), cells stay blank as before; trim-equal values still agree, all-blank columns stay silent | 0 | 0 | `crates/cad-app/src/tests/drawing/bom_rollup_conflict_diagnostic.rs`, `crates/cad-app/src/app_drawing_bom_rollup.rs`, `docs/validation-mechanical-ui-r182-rollupconflictdiag.md` |
| 94 (2026-12-27) | `FEATUREEDIT` Shell wall now bounded to ≤1e6 (`feature.edit_value` before kernel/writes, fake zero-call tests incl 1_000_000 boundary); scoped CSS for the detail-panel ellipse fieldset matching rect/poly | 0 | 0 | `crates/cad-app/tests/extrude_cut_rebuild.rs`, `apps/desktop-ui/test/detail-ellipse-panel.test.ts`, `docs/validation-mechanical-ui-r183-shellboundcss.md` |
| 95 (2026-12-27) | HOLE THREAD standards 30→44: +6 metric (M24, M24x2, M30, M30x2, M36, M36x3) and +8 inch (3/4-10, 3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12) in the single source, grammar/UI mirrors, i18n hints and tests (tap-drill acceptance/refusal, cosmetic circle radius, case variants) | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_standard_more.rs`, `crates/cad-app/src/app_hole/thread.rs`, `docs/validation-mechanical-ui-r184-holemorethreads.md` |
| 96 (2026-12-27) | DRAWVIEW model source excludes drawing copy layers (`VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_`, case-insensitive) so earlier section/detail copies are never projected into new views; direction + STANDARD paths share the filter; source-compare tests after SECTIONVIEW/DETAILVIEW, empty-with-copies refusal | 0 | 0 | `crates/cad-app/src/tests/drawing/view_source_filter.rs`, `crates/cad-app/src/app_drawing_view.rs`, `docs/validation-mechanical-ui-r185-viewsourcefilter.md` |
| 97 (2026-12-27) | DRAWVIEW projects source ELLIPSE entities exactly (TOP keeps ellipse/circle, edge-on views become LINE with interval extrema, tilted planes project via 2×2 SVD to exact ellipse/circle, partial-arc start/sweep mapped); model_bounds includes ELLIPSE so ellipse-only documents can make a drawing; tests incl. reopen | 0 | 0 | `crates/cad-app/src/tests/drawing/view_ellipse_source.rs`, `crates/cad-app/src/app_drawing_view_curves.rs`, `docs/validation-mechanical-ui-r186-drawviewellipse.md` |
| 98 (2026-12-27) | DETAILVIEW model source supports ELLIPSE (XY-plane only): wholly inside → exact ELLIPSE copy (`AcDbEllipse`, 128-point conservative containment), crossing → sampled chords + `drawing.detail_approx` counts it, outside → none, non-XY/non-finite skipped; empty/approx messages include ELLIPSE | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_ellipse_source.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r187-detailellipsesource.md` |
| 99 (2026-12-27) | `SECTIONVIEW ... [VIEWSCALE <factor>]`: optional section-view scale separate from hatch `SCALE` (finite 0<factor≤1000; default fit bit-identical; paper→model transform divided by factor anchored at the section viewport centre); panel optional input + 2 i18n keys (11026); grammar/host/save-reopen tests | 0 | 0 | `crates/cad-app/src/tests/drawing/section_view_scale.rs`, `crates/cad-app/src/app_drawing_section.rs`, `docs/validation-mechanical-ui-r188-sectionviewscale.md` |
| 100 (2026-12-27) | DETAILVIEW model source supports SPLINE (XY plane): sampled via NurbsCurve::discretize, wholly inside → exact `AcDbSpline` copy, crossing → clipped chords + `drawing.detail_approx`, closed spline closing segment, outside/non-XY/invalid skipped; model_bounds includes SPLINE; empty/approx messages include SPLINE | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_spline_source.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r189-detailsplinesource.md` |
| 101 (2026-12-27) | DRAWVIEW projects source SPLINE exactly via NURBS affine invariance (rotate control points, flatten z, keep degree/knots/weights/closed; `AcDbSpline`); control-hull AABB fit; malformed projected copies refused by geometry validation; tests incl. save/reopen | 0 | 0 | `crates/cad-app/src/tests/drawing/view_spline_source.rs`, `crates/cad-app/src/app_drawing_view_curves.rs`, `docs/validation-mechanical-ui-r190-drawviewspline.md` |
| 102 (2026-12-27) | `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`: optional balloon leader (rim→target paper LINE + V arrow, same transaction; coincident/rim target refused zero write; panel optional leader inputs + 2 i18n keys 11028; frontend grammar accepts LEADER) | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_leader.rs`, `crates/cad-app/src/app_drawing_symbols.rs`, `docs/validation-mechanical-ui-r191-balloonleader.md` |
| 103 (2026-12-27) | real solidcore feature-history operations contract: FEATURESUPPRESS/UNSUPPRESS are display/tree-only (no B-rep recompute; hidden body / transparency; volume unchanged), ROLLBACK 0 / ROLLFORWARD recompute base only / full, FEATUREDELETE 1 removes the cut row (undo restores B-rep only), FEATUREREORDER swaps two cuts with volume 24000−280π, snapshot reopen keeps states, invalid orders zero-write | 0 | 0 | `crates/cad-cli-tools/tests/solid_feature_ops.rs`, `crates/cad-cli-tools/tests/common/solid_feature_ops_helpers.rs`, `docs/validation-mechanical-ui-r192-featureopsrealkernel.md` |
| 104 (2026-12-27) | `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: optional datum feature leader from the 6 mm frame edge to a target with V arrow (orders 821/822/823, shared leader helper with BALLOON); coincident/frame-edge targets refused; panel optional leader inputs + 2 i18n keys (11030); frontend grammar accepts LEADER | 0 | 0 | `crates/cad-app/src/tests/drawing/datum_leader.rs`, `crates/cad-app/src/app_drawing_symbols.rs`, `docs/validation-mechanical-ui-r193-datumleader.md` |
| 105 (2026-12-27) | `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: optional tolerance-frame leader from the frame edge (width from text) with V arrow (orders 831/832/833); LEADER only parsed when followed by two finite numbers and remaining text; panel optional leader inputs + 2 i18n keys (11032); frontend grammar same fallback | 0 | 0 | `crates/cad-app/src/tests/drawing/geomtol_leader.rs`, `crates/cad-app/src/app_drawing_symbols.rs`, `docs/validation-mechanical-ui-r194-geotolleader.md` |
| 106 (2026-12-27) | `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: optional surface-finish leader from the underline-tick anchor `(x, y−1.2)` with V arrow (orders 841/842/843); LEADER parsed only with two finite numbers + remaining text; panel optional leader inputs + 2 i18n keys (11034); frontend grammar same fallback | 0 | 0 | `crates/cad-app/src/tests/drawing/surfacefinish_leader.rs`, `crates/cad-app/src/app_drawing_symbols.rs`, `docs/validation-mechanical-ui-r195-surfacefinishleader.md` |
| 107 (2026-12-27) | `MATLIST` gains a `TEXTURE` column (material texture key or empty cell; adaptive column width 24..80 mm via cell_text_width; headers MATERIAL/COLOR/TRANSPARENCY/TEXTURE; empty cell TEXT kept; rerun/undo/static behavior unchanged) | 0 | 0 | `crates/cad-app/src/tests/drawing/matlist_texture.rs`, `crates/cad-app/src/app_drawing_paper_tables.rs`, `docs/validation-mechanical-ui-r196-matlisttexture.md` |
| 108 (2026-12-27) | `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: optional explicit hole-callout leader from the text origin with V arrow (orders 851/852/853); LEADER only with two finite numbers + remaining text; shared leader helper extracted to `app_drawing_symbols_leader.rs`; panel optional leader inputs + 2 i18n keys (11036); frontend grammar same fallback | 0 | 0 | `crates/cad-app/src/tests/drawing/holecallout_leader.rs`, `crates/cad-app/src/app_drawing_symbols.rs`, `docs/validation-mechanical-ui-r197-holecalloutleader.md` |
| 109 (2026-12-27) | SECTIONVIEW capped hatch now diagnosed: `drawing.section_hatch_truncated` second diagnostic when the 40-line hatch cap drops remaining candidates (angle/scale in message); untruncated path keeps single `drawing.section_created` byte-identical; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/section_hatch_cap.rs`, `crates/cad-app/src/app_drawing_section.rs`, `docs/validation-mechanical-ui-r198-sectionhatchcap.md` |
| 110 (2026-12-27) | DRAWVIEW projects exact B-rep edges of Body3d: deduped Line/Circle/Arc edges (placement applied to world, 1e-6 tolerance; arc midpoint key), projected exactly to LINE/CIRCLE/ARC copies on VIEW_* layers; STANDARD too; Unavailable bodies and Unsupported edges skipped (no display-edge fallback, no HLR); new `app_drawing_view_body.rs`; tests 8 | 0 | 0 | `crates/cad-app/src/tests/drawing/view_body_edges.rs`, `crates/cad-app/src/app_drawing_view_body.rs`, `docs/validation-mechanical-ui-r199-drawviewbodyedges.md` |
| 111 (2026-12-27) | DETAILVIEW expands exact body B-rep edges (same deduped Line/Circle/Arc expansion as DRAWVIEW): XY-plane circles/arcs (normal ±Z, −Z arc re-framed to +Z) and XY-projected lines; non-XY circles/arcs skipped; degenerate XY segments dropped in `Copies::add_segment`; `add_model_sources` helper; Unavailable/Unsupported produce no rows; tests 9 | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_body_edges.rs`, `crates/cad-app/src/app_drawing_detail_curves.rs`, `docs/validation-mechanical-ui-r200-detailbodyedges.md` |
| 112 (2026-12-27) | HOLE THREAD gains five unified inch numbered sizes `#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32` (nominal/tap-drill/pitch mm); standards 44→49; Rust `thread.rs` authoritative table, `hole_grammar` + frontend `THREAD_STANDARDS`/`INCH_THREAD_NAMES` mirrors; panel select auto includes them; `#` token accepted; tests +5 new / existing counts updated | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_sharp.rs`, `crates/cad-app/src/app_hole/thread.rs`, `docs/validation-mechanical-ui-r201-holenumbersizes.md` |
| 113 (2026-12-27) | BOMROLLUP conflict diagnostic annotates each dropped cell with a reason: `PART/COL (values differ)` or `PART/COL (missing or blank)`; list cap 8 + `... (+N more)` kept; conflict set/blanking/derived values unchanged; tests 9 new + existing assertions synced | 0 | 0 | `crates/cad-app/src/tests/drawing/bom_rollup_conflict_reason.rs`, `crates/cad-app/src/app_drawing_bom_rollup.rs`, `docs/validation-mechanical-ui-r202-bomrollupreason.md` |
| 114 (2026-12-27) | DETAILVIEW projects non-XY body Circle/Arc edges: world circle→64 XY chords, arc→ceil(|sweep|/2π·64).clamp(2,256) chords (full turn 64 closed), clipped by boundary and counted 1 per curve in `drawing.detail_approx` (`Copies::add_sampled_curve`); XY circle/arc path (incl. −Z arc reframe) unchanged; all-outside curves count nothing; degenerate/finite guards | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_projected_curves.rs`, `crates/cad-app/src/app_drawing_detail_body.rs`, `docs/validation-mechanical-ui-r203-detailprojectedcurves.md` |
| 115 (2026-12-28) | real solidcore `FEATUREEDIT` on a Shell row: base 40×30×20 extrude + SHELLBOX (wall ratio 0.1 → 2.0, +Z open; 7152) → edit wall 3 → 10128, 4 → 12736; validation (`feature.edit_value` bound, wall 1000 `shell.wall_too_large`), single shell/kernel_record, undo/redo semantics, snapshot reopen, downstream cut replay (7152−50π → 10128−75π), second target untouched | 0 | 0 | `crates/cad-cli-tools/tests/solid_feature_edit_shell.rs`, `docs/validation-mechanical-ui-r204-featureshellrealkernel.md` |
| 116 (2026-12-28) | FEATURESUPPRESS/UNSUPPRESS now rebuild geometry: prefix before the first suppressed row rebuilt from base via real kernel (downstream rows skipped), suppressed target hidden Explicit(0); unsuppress rebuilds remaining prefix/full chain or display-only for base-only chains; base-row suppress stays display-only; no modeler on non-base suppress refuses Unsupported zero write; undo/redo restore geometry+display; r192 expectations updated; tests 7 real-kernel + 4 fake | 0 | 0 | `crates/cad-cli-tools/tests/solid_feature_suppress_geometry.rs`, `crates/cad-app/src/feature_suppress.rs`, `docs/validation-mechanical-ui-r205-truesuppression.md` |
| 117 (2026-12-28) | DRAWMODELITEMS now dimensions visible model CIRCLE (Ø), ARC (R), ELLIPSE (major-axis Ø) plus LINE using DRAWSMARTDIM projection/dimension helpers; dedupe per type, shared 64-item `drawitem.cap`; draw_order rebased 100+; pure-LINE messages byte-identical, curve-aware messages say `visible model geometry/items`; logic extracted to `app_drawing_items_model.rs`; tests 10 new | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_curves.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r206-drawmodelitemscurves.md` |
| 118 (2026-12-28) | DRAWMODELITEMS source filter excludes drawing-copy layers (`VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` prefixes via is_model_source_layer; copy curves no longer trigger curve wording); curve dimension entities checked against sheet bounds and skipped when off-sheet (LINE/TEXT/CIRCLE/ARC/ELLIPSE checks); all-skipped yields `drawitem.nothing` zero write (line vs geometry wording); tests 8 new | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_filter.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r207-modelitemscleanup.md` |
| 119 (2026-12-28) | BOMSET grammar accepts extra column keys: `BOMSET <item> <KEY> <value>` (KEY uppercased, shape `1..=16` A-Z/0-9/_ per host BomColumn rule; unknown well-shaped key passes grammar and host reports `drawing.bom_field`; undefined/derived/empty-clear and 128-byte rules stay host-side); pure `parse_bomset_argument` extracted; error wording updated; host unknown-field wording updated; Rust tests 3 grammar + 1 host; no frontend change | 0 | 0 | `crates/cad-app/src/tests/drawing/bom/column.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/bom_arguments.rs`, `docs/validation-mechanical-ui-r208-bomsetcolumns.md` |
| 120 (2026-12-28) | BOMSET two-token clear: `BOMSET <item> <KEY>` (extra column key shape) dispatches value `""` clearing the override (real command funnel trims trailing spaces so r208 empty-value three-token form was unreachable); QTY/PART still require a value; frontend `bomSetValueCommand` sends two-token form for empty/blank value (BOM panel can clear extra columns); tests 4 new frontend + core grammar updates; CENTERMARK already exists (no new command ID) | 0 | 0 | `apps/desktop-ui/test/bom-clear.test.ts`, `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`, `docs/validation-mechanical-ui-r209-bomsetclear.md` |
| 121 (2026-12-28) | frontend ARGUMENT_COMMANDS gains 34 mechanical-domain typed grammars (BOM 13, drawing 6, feature/datum 7 + THICKEN, weldment 7) so typed command-line input is locally admitted (246→280 keys; BOMSET two/token clear, BOM template/column/derived forms, DRAWVIEW/SECTIONVIEW/DETAILVIEW/DRAWTITLE/DRAWDIM/DRAWNOTE, FEATUREEDIT/SUPPRESS/ROLLBACK, DATUMPLANE/AXIS/DRAFTCHECK/THICKEN, STRUCTURALMEMBER/ENDCAP/GUSSET/WELDBEAD/WELDPROFILE/ENDTRIM/WELDSYMBOL); new argument-bom-grammar.ts; tests 34 matrices + exact list updates | 0 | 0 | `apps/desktop-ui/test/argument-bom.test.ts`, `apps/desktop-ui/src/commands/argument-bom-grammar.ts`, `docs/validation-mechanical-ui-r210-frontendbomgrammar.md` |
| 122 (2026-12-28) | command-text CASE_PRESERVING_ARGUMENTS gains 16 mechanical text commands (BOMSET text tails, BOMINSERT, BOMCOLUMN/DERIVED ADD, BOMTEMPLATE HEADER, BOMTEMPLATESAVE/APPLY/DELETE, DRAWTITLE, DRAWNOTE, GEOMTOL, SURFACEFINISH, HOLECALLOUT, DATUMPLANE/AXIS with name, WELDPROFILE) so typed command-line text tails keep case (host matches keywords case-insensitively); numeric-only forms still upper-cased; tests new 170 lines + 4 updated emissions | 0 | 0 | `apps/desktop-ui/test/case-preserving-mechanical.test.ts`, `apps/desktop-ui/src/commands/command-text.ts`, `docs/validation-mechanical-ui-r211-casepreserve.md` |
| 123 (2026-12-28) | command palette/catalog gains 22 mechanical rows (MAKEDRAWING, NEWSHEET, DRAWTITLE, DRAWDIM, DRAWMODELITEMS, DRAWSMARTDIM, DRAWBOM, DRAWVIEW, SECTIONVIEW, DETAILVIEW, DRAWNOTE, DATUMAXIS, DRAFTCHECK, INTERFERENCECHECK, SECTIONPROPS, BOMINSERT, BOMCOPY, BOMMOVEUP, BOMMOVEDOWN, BOMSORT, BOMCLEAR, BOMRENUMBER); new catalog-mechanical.ts; 22 bilingual draw.kind labels (11036→11058); test host vocabulary mirror gains 13 missing mechanical names; BOM row edits/THICKEN remain shared base (plugin ownership mirror unchanged) | 0 | 0 | `apps/desktop-ui/test/mechanical-catalog.test.ts`, `apps/desktop-ui/src/commands/catalog-mechanical.ts`, `docs/validation-mechanical-ui-r212-mechanicalcatalog.md` |
| 124 (2026-12-28) | command palette/catalog gains remaining 21 mechanical rows (BOMSET, BOMDELETE, BOMTEMPLATE, BOMCOLUMN, BOMROLLUP, BOMDERIVED, BOMTEMPLATESAVE/APPLY/DELETE, FEATUREEDIT, FEATURESUPPRESS, FEATUREUNSUPPRESS, ROLLBACK, ROLLFORWARD, STRUCTURALMEMBER, ENDCAP, GUSSET, WELDBEAD, WELDPROFILE, ENDTRIM, WELDSYMBOL); 21 bilingual draw.kind labels (11058→11079); catalog-mechanical.ts 61 lines (43 rows total); SCENE left shared concept command | 0 | 0 | `apps/desktop-ui/test/mechanical-catalog.test.ts`, `apps/desktop-ui/src/commands/catalog-mechanical.ts`, `docs/validation-mechanical-ui-r213-mechanicalcatalog2.md` |
| 125 (2026-12-28) | frontend ARGUMENT_COMMANDS gains 44 shared/base command grammars (ARRAY/-ARRAY/ARRAYCLASSIC, HATCH/-HATCH, ACADINFO, ALIGNSPACE, AUDIT, BASE, LIMITS, CAMERA, CENTERMARK, CENTERLINE, CHAMFER, FILLET, JOIN, OFFSET, MIRROR, EXPLODE, CVPORT, ELEV, FSMODE, MSTRETCH, VPSYNC, LAYFRZ, VPLAYER, DIMSPACE, QDIM, DIST, PROTRACTOR, FLIP, JULIAN, MINSERT, SHAPE, MLEADER, OVERKILL, WIPEOUT, TEXTMASK, TXT2MTXT, WALK, LOOKAROUND, TEXT3D, REFSET, REFCLOSE) mirroring Rust parsers; new argument-shared-grammar.ts 757 lines; keys 280→324; host mirror gains CVPORT/FLIP/FSMODE/REFCLOSE/REFSET/SHAPE; tests 316 lines | 0 | 0 | `apps/desktop-ui/test/argument-shared.test.ts`, `apps/desktop-ui/src/commands/argument-shared-grammar.ts`, `docs/validation-mechanical-ui-r214-sharedgrammars.md` |
| 126 (2026-12-28) | command-text CASE_PRESERVING_ARGUMENTS gains 8 shared command text/path tails (ACADINFO path; HATCH/-HATCH PATTERNFILE path/name; MLEADER STYLE/BLOCK/text; TEXT3D font/text; SHAPE name; MINSERT block; VPLAYER layer names); host keywords stay case-insensitive; 3 argument-shared emissions updated; tests 140 lines | 0 | 0 | `apps/desktop-ui/test/case-preserving-shared.test.ts`, `apps/desktop-ui/src/commands/command-text.ts`, `docs/validation-mechanical-ui-r215-casepreserveshared.md` |
| 127 (2026-12-28) | real host screenshot evidence (Weston headless + lavapipe, `scripts/capture-full.sh` + probe script) found: MAKEDRAWING/SPACE from a 3D part landed on paper space but stayed 3D perspective (sheet hidden, 3D model shown); fixed in cad-app `fit_active_space`: paper space always frames 2D plan (model 3D FIT unchanged); MAKEDRAWING/NEWSHEET/SPACE/LAYOUT SET/LAYOUTMERGE/paper FIT enter 2D; 8 new cad-app tests; recaptured screenshot shows A4 sheet in 2D with title block and annotations | 0 | 0 | `docs/evidence/mechanical-ui-r216-2026-12-28/`, `crates/cad-app/src/tests/drawing/paper_view.rs`, `docs/validation-mechanical-ui-r216-2026-12-28.md` |
| 128 (2026-12-28) | host screenshot probe isolation (no code change): corrected r216 annotation probe coordinates into A4 landscape (previous y=205..260 outside 210 mm height was a probe placement error, not an app bug); MAKEDRAWING-only/DRAWVIEW FRONT-only/DRAWNOTE-only title text clean; with five symbols + note (8 annotation texts) title block and annotation texts show garbled/clipped rendering and the paper viewport shows a white filled block in some runs (software Vulkan / WebKit snapshot observation; suspected text atlas or viewport draw-order issue, to investigate); DRAWBOM on a part without INSERT rows rejected InvalidInput (expected); capability count unchanged | 0 | 0 | `docs/evidence/mechanical-ui-r217-2026-12-28/`, `docs/validation-mechanical-ui-r217-2026-12-28.md` |
| 129 (2026-12-28) | host screenshot probe at 2400x1431 (no code change): title block text (YACR DRAWING / SHEET 1/1 / SCALE 1:0.05) and annotation texts (Flatness 0.05, Ra 3.2, Ø10 H7, Surface finish 3.2) render clean -> the 1600x931 clipping/garbling is small-glyph software rasterization, not a text-atlas bug; BALLOON (60,150) and DATUMFEATURE (100,175) not visible in the captured frame (open observation); no white viewport block at 2400; capability count unchanged | 0 | 0 | `docs/evidence/mechanical-ui-r218-2026-12-28/`, `docs/validation-mechanical-ui-r218-2026-12-28.md` |
| 130 (2026-12-28) | probe syntax correction (no code change): BALLOON is `BALLOON <item> <x> <y> [LEADER tx ty]` and DATUMFEATURE is `DATUMFEATURE <letter> <x> <y> [LEADER tx ty]` (id/letter first); earlier probe `BALLOON 60 150 1` parsed item=60 at (150,1) and `DATUMFEATURE 100 175 A` rejected `drawing.datum_letter` (also cad_command accepted=true is pre-parse; error lands in cad_status.error); corrected probe `BALLOON 1 60 150` + `DATUMFEATURE A 100 175` → `error=no error`, entityCount=48, balloon circle 1 and datum frame visible in A4 2D sheet; no app bug; capability unchanged | 0 | 0 | `docs/evidence/mechanical-ui-r219-2026-12-28/`, `docs/validation-mechanical-ui-r219-2026-12-28.md` |
| 131 (2026-12-28) | `MATLISTEXPORT`/`SHEETLISTEXPORT` new commands (material-list and sheet-list CSV via the host file channel, same columns as paper `MATLIST`/`SHEETLIST`, RFC 4180, drawing untouched) + Drawing Tables panel export buttons | 2 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/table_list_exports.rs`, `crates/cad-app/src/tests/table_list_exports.rs`, `apps/desktop-ui/test/table-list-exports.test.ts`, `docs/validation-mechanical-ui-r220-tableexports.md` |
| 132 (2026-12-28) | BOMROLLUP conflict reasons split: `missing or blank` -> `column missing` (row lacks the extra-column key) / `blank cell` (key present but trim-empty), `values differ` unchanged; tri-state CellState, first no-value kind kept when missing precedes blank; rendering/derived/JSON unchanged; 4 new tests; no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/bom_rollup_conflict_reason.rs`, `crates/cad-app/src/app_drawing_bom_rollup.rs`, `docs/validation-mechanical-ui-r221-bomrollupreasons.md` |
| 133 (2026-12-28) | DRAWVIEW/STANDARD/DETAILVIEW report skipped body geometry explicitly: `drawing.view_body_unavailable` (Unavailable body count, no display fallback) and `drawing.view_body_edges_skipped` (unsupported/degenerate exact edges); STANDARD once per command; DETAILVIEW prefix; stats SourceExpansionStats; 10 new tests; no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/view_body_diagnostics.rs`, `crates/cad-app/src/app_drawing_view_body.rs`, `docs/validation-mechanical-ui-r222-viewbodydiag.md` |
| 134 (2026-12-28) | DRAWNOTE optional BORDER: `DRAWNOTE [BORDER] x y [LEADER tx ty] <text>` writes 4 paper border LINEs (layer 0, draw_order 795, width chars*3.5*0.7, 1 mm padding) in the same transaction/undo; DrawNoteInput.border; NotePanel checkbox + `drawing.note.border` key (11081→11082); tests 2 core + 2 cad-app + frontend; no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/note.rs`, `crates/cad-app/src/app_drawing_note.rs`, `apps/desktop-ui/test/drawing-note.test.ts`, `docs/validation-mechanical-ui-r223-noteborder.md` |
| 135 (2026-12-28) | HOLE THREAD custom metric M<major>x<pitch> (table-first, case-insensitive M/X, positive pitch<major, <=1e6, canonical trailing-zero trim; tap drill = major-pitch within 1e-6; cosmetic circle radius major/2; custom nominal must match major); core grammar + host validate_thread + frontend hole.ts/argument-hole-grammar + tests; no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_custom.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/hole_custom_thread_arguments.rs`, `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts`, `docs/validation-mechanical-ui-r224-holecustomthread.md` |
| 136 (2026-12-28) | REVISIONTABLEEXPORT new extended command (revision rows CSV with paper REVISIONTABLE columns: REV,DESCRIPTION or +DATE,APPROVED when any detail non-empty; RFC 4180; host file channel; drawing untouched) + Drawing Tables panel button; shared cad_app::revision_table_rows; new ID +1 (36/100), capability +1 | 1 | 0 | `crates/cad-app/src/tests/table_list_exports.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/revision_table_export.rs`, `apps/desktop-ui/test/revision-table-export.test.ts`, `docs/validation-mechanical-ui-r225-revisiontableexport.md` |
| 137 (2026-12-28) | user-facing hint sync (no code/ID/i18n key count change): drawing.tables.export_hint/placeholder generalized for four CSV exports; drawing.item.model_items.hint describes LINE/CIRCLE/ARC/ELLIPSE, copy-layer/dup skip, off-sheet skip, 64 cap without internal codes; hole.hint adds custom metric M<major>x<pitch>; tests updated (mechanical-hole.test.ts 990→992 lines) | 0 | 0 | `crates/cad-ui-core/i18n/zh-CN.json`, `crates/cad-ui-core/i18n/en.json`, `docs/validation-mechanical-ui-r226-uicopysync.md` |
| 138 (2026-12-28) | real-host Drawing Tables panel export probe found export controls squeezed into 4-column grid (labels wrapped vertically); fixed DrawingTablesPanel to stack CSV path + four export buttons full width; probe also verified host file channel writes `/tmp/r227-sheet.csv` (44 B, A4) and `/tmp/r227-rev.csv` (60 B, REV,DESCRIPTION,DATE,APPROVED + row) and correct refusals for MATLIST/WELDCUTLIST/BOM without data; recaptured screenshot shows clean panel; no new ID | 0 | 0 | `docs/evidence/mechanical-ui-r227-2026-12-28/`, `apps/desktop-ui/src/domains/drawing/DrawingTablesPanel.tsx`, `docs/validation-mechanical-ui-r227-2026-12-28.md` |
| 139 (2026-12-28) | SHELLBOX non-default opening persisted: `FeatureHistoryRow.opening` (optional JSON key on shell rows, 6 labels), `record_shell`, rebuild chain (FEATUREEDIT/suppress/delete/reorder/rollback) rebuilds with recorded opening (None -> +Z), `rebuild_shell_brep(..., opening)`; `.ymodel` minor 97 -> 98 (`FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING`, read gate rejects lower minor with opening); new tests: feature_history unit 5, roundtrip, cad-app shell_opening_history 8 (fake modeler), cad-cli-tools solid_shell_opening 5 (real kernel: +X vols 8192/11568/14496 vs +Z 7152/10128/12736), store-zip minor 5 | 0 | 0 | `crates/cad-cli-tools/tests/solid_shell_opening.rs`, `crates/cad-app/src/tests/drawing/shell_opening_history.rs`, `docs/validation-mechanical-ui-r228-shellopening.md` |
| 140 (2026-12-28) | DRAWVIEW ISO isometric projection: orthogonal det=+1 rotation (paper x=(x-y)/sqrt2, y=(x+y-2z)/sqrt6, depth=(x+y+z)/sqrt3), VIEW_ISO layer + second right-band viewport, circles/arcs become exact ellipses (ratio 1/sqrt3), View Palette tile + Drawing ribbon button (existing view.standard.isometric key, viewIsometric icon), no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/view_iso.rs`, `apps/desktop-ui/test/view-palette.test.ts`, `docs/validation-mechanical-ui-r229-drawviewiso.md` |
| 141 (2026-12-28) | DRAWVIEW DIMETRIC/TRIMETRIC + corrected ISO orientation (Z up): shared axis_view_rotation helper (new app_drawing_view_rotation.rs 126 lines; app_drawing_view.rs 921→856); ISO paper x=(-x+y)/sqrt2, y=(-x-y+2z)/sqrt6; DIMETRIC sight (1,1,.5) X/Y equal; TRIMETRIC sight (1,.75,.5) all three unequal; VIEW_* layers; View Palette view.dimetric/view.trimetric tiles + i18n keys (11083→11085); no new ID | 0 | 0 | `crates/cad-app/src/tests/drawing/view_dimetric_trimetric.rs`, `apps/desktop-ui/test/view-palette.test.ts`, `docs/validation-mechanical-ui-r230-drawviewdimetric.md` |
| 142 (2026-12-28) | feature rebuild chain supports REVOLVE base: shared revolve_setup/revolve_brep helpers; FEATUREEDIT angle, downstream cut/shell, suppress/delete/reorder/rollback/replay; error wording `extrude or revolve`; fake modeler 10 tests; real solidcore 7 tests (360° tube 150π, cuts 135π/120π, construction axis 72π; partial 180°/90° explicitly refused by solidcore lift_unsupported rational-spline, zero writes); no new ID/schema/minor | 0 | 0 | `crates/cad-cli-tools/tests/solid_revolve_rebuild.rs`, `crates/cad-app/src/tests/drawing/revolve_base_rebuild.rs`, `docs/validation-mechanical-ui-r231-revolvebase.md` |
| 143 (2026-12-28) | BALLOON SHAPE options: optional SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON (any order with LEADER, each once); BalloonShape payload enum; polygon outlines 3/4/6 paper LINEs radius 5, precise ray-edge leader rim, Circle unchanged; SymbolsPanel shape select; +5 i18n keys (11085→11090); no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r232-balloonshape.md` |
| 144 (2026-12-28) | DRAWNOTE HEIGHT option: optional HEIGHT <mm> after LEADER before text; finite 0<h<=1000; DrawNoteInput.height Option (None=3.5); TEXT height, border width chars*h*0.7/top y+h+1, leader unchanged; default geometry/messages unchanged; NotePanel height input + drawing.note_panel.height key + invalid copy (11090→11091); no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/note.rs`, `apps/desktop-ui/test/drawing-note.test.ts`, `docs/validation-mechanical-ui-r233-noteheight.md` |
| 145 (2026-12-28) | mechanical domain ownership completed: BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/BOMSORT/BOMCLEAR/BOMRENUMBER/THICKEN/MATLISTEXPORT/SHEETLISTEXPORT/REVISIONTABLEEXPORT are mechanical-only (frontend command-domains.ts 83 commands == ai-agent submodule 08e4f68, gitlink 5a954f723; plugin pushed to GitHub); ownership/domain tests updated; no new ID | 0 | 0 | `apps/desktop-ui/test/command-domains.test.ts`, `plugins/ai-agent/src/domains/command-ownership.ts`, `docs/validation-mechanical-ui-r234-ownership.md` |
| 146 (2026-12-28) | BALLOON DIAMOND/FLAG shapes: BalloonShape + Diamond/Flag tokens; diamond 4 vertices cardinal radius 5, flag 5-vertex swallowtail (x-R,y-R)->(x+R,y-R)->(x+0.55R,y)->(x+R,y+R)->(x-R,y+R); generic ray-polygon rim for flag (existing shapes unchanged); SymbolsPanel 6 options; +2 i18n keys (11091→11093); no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r235-balloonshape2.md` |
| 147 (2026-12-28) | paper-space CENTERMARK/CENTERLINE: active Paper sheet writes paper LINE annotations (layer 0, draw_order 805, z=0, one undo) from paper CIRCLE/ARC or two parallel paper LINEs with the model rules/options; new errors centermark.paper_space/centerline.paper_space; Drawing ribbon adds two buttons + 2 i18n keys (11093→11095); hint copy updated; model branch unchanged | 0 | 0 | `crates/cad-app/src/tests/drawing/paper_center_mark_line.rs`, `crates/cad-app/src/app_extended_edit4/paper_center.rs`, `docs/validation-mechanical-ui-r236-papercentermark.md` |
| 148 (2026-12-28) | UI evidence probe (no code change): real host Drawing tab shows new 中心标记/中心线 ribbon buttons; View Palette shows 9 tiles (前/右/左/后/仰/等轴测/二轴测/三轴测/标准三视图); Symbols panel shape select lists 6 shapes; screenshots/logs in docs/evidence/mechanical-ui-r237-2026-12-28/ | 0 | 0 | `docs/evidence/mechanical-ui-r237-2026-12-28/`, `docs/validation-mechanical-ui-r237-2026-12-28.md` |
| 149 (2026-12-28) | DRAWVIEW ROTATE option: optional ROTATE <deg> (any order with SCALE, once each); rotates only the requested VIEW_<dir> projected copies in paper plane about pre-rotation bounds centre; top view/left viewport unchanged; right viewport refit after rotation; STANDARD+ROTATE refused drawing.view_rotate; ROTATE 0 == omitted; finite angle check; DrawingViewInput.rotate field; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/view_rotate.rs`, `apps/desktop-ui/test/argument-bom.test.ts`, `docs/validation-mechanical-ui-r238-viewrotate.md` |
| 150 (2026-12-28) | View Palette rotation input: optional rotation angle (deg, any finite, empty/0 = omitted) composed after scale into DRAWVIEW <DIR> [SCALE k] [ROTATE deg]; separate local errors for scale/rotation; +2 i18n keys (11095→11097); STANDARD+rotation left to host drawing.view_rotate; no new ID | 0 | 0 | `apps/desktop-ui/src/domains/drawing/ViewPalette.tsx`, `apps/desktop-ui/test/view-palette.test.ts`, `docs/validation-mechanical-ui-r239-viewpaletterotate.md` |
| 151 (2026-12-28) | INTERFERENCECHECK 2..=8 selected bodies pairwise: per-entity bounds + per-pair AABB screening then exact boolean volume for up to 4 overlapping exact pairs (pair_budget thereafter); two-body diagnostics unchanged; new tests fake 5 + real solidcore 3-body 500/300 volumes; i18n hint copy update; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/interference_multi.rs`, `crates/cad-cli-tools/tests/interference_check.rs`, `docs/validation-mechanical-ui-r240-interferencemulti.md` |
| 152 (2026-12-28) | fix DRAWMODELITEMS/DRAWSMARTDIM model-source visibility after DRAWVIEW: no longer consult viewport layer_overrides/frozen for model-space entities (only layer.visible + is_model_source_layer); hidden layers/copy layers still excluded; DRAWVIEW page isolation unchanged; new regression tests after DRAWVIEW FRONT (frozen model layer precondition, model items 12 objects, smart dim line/circle/arc/two-line angle); 6 existing frozen-half tests updated; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_after_view.rs`, `docs/validation-mechanical-ui-r241-modelitemsafterview.md` |
| 153 (2026-12-28) | DRAWMODELITEMS uses selected projected view: when selection is whole entities on one VIEW_* copy layer matching an unfrozen VIEW layer of a supported viewport, project with that viewport (right band etc); default/mixed/unmappable fall back to first view; new tests 6 (FRONT right band, TOP/model/mixed fallback, same-layer multi, unmapped/other sheet, STANDARD FRONT 2nd/RIGHT 3rd); hint copy update; no new ID/schema/minor/i18n key | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_view.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r242-modelitemsview.md` |
| 154 (2026-12-28) | DRAWMODELITEMS true directional projection for selected views: view_layer_rotation(VIEW_TOP identity, VIEW_<DIR> uses DRAWVIEW projection_rotation); LINE/CIRCLE/ARC/ELLIPSE points, normals, major axes rotated and flattened before viewport.model_to_paper; model measurements unchanged; rotated normals not facing view skipped; identity default/fallback unchanged; new tests 7 (rotation mapping, 3D FRONT/RIGHT/ISO lines, FRONT XZ circle/arc/ellipse vs XY skipped, RIGHT YZ circle, ISO XY circle skipped + Z line) plus r242 planar fixtures recalculated 16→4 objects; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_projection.rs`, `crates/cad-app/src/tests/drawing/model_items_view.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r243-modelitemsprojection.md` |
| 155 (2026-12-28) | DRAWSMARTDIM dimensions selected view/section/detail copy geometry: copy layer prefixes VIEW_/SECTION_/DETAIL_, unique unfrozen copy layer of a supported viewport, value = displayed copy length/2r/r/2*major; hidden/unmapped/ambiguous copy layers keep refusals; model selection + two-line angle unchanged; new tests 10 (FRONT copy line/circle/arc, ISO copy ellipse projected length, TOP/STANDARD RIGHT viewports, hidden/unmapped refusals, Paper/angle refusals, SECTION/DETAIL copy lines); old r241 copy refusal updated; hint copy update; no new ID/schema/minor/i18n key | 0 | 0 | `crates/cad-app/src/tests/drawing/smart_dim_copy.rs`, `crates/cad-app/src/app_drawing_items.rs`, `docs/validation-mechanical-ui-r244-smartdimcopy.md` |
| 156 (2026-12-28) | View Palette field-label polish + real-host evidence: label spans `flex:0 0 auto; white-space:nowrap` so 视图比例/旋转角度（度，可选） stay on one line in 250px tray (screenshot r245); CSS assertion in drawing-view-palette.test.ts; probe fills rotation 90 and clicks 前视 (no error; fields reported); no new ID/schema/minor/i18n; capability stays 249 | 0 | 0 | `docs/evidence/mechanical-ui-r245-2026-12-28/`, `apps/desktop-ui/src/domains/drawing/drawing-view-palette.css`, `docs/validation-mechanical-ui-r245-2026-12-28.md` |
| 157 (2026-12-28) | DRAWSMARTDIM two-copy-line angle/parallel: two copies on the same copy layer/viewport use that viewport for angle (paper angle) and parallel distance (copy geometry distance); two model lines unchanged; mixed model+copy or different copy layers refused drawsmartdim.not_in_view (zero write); two detail copies use detail viewport; copy selection refusal test updated; hint copy; no new ID/schema/minor/i18n key | 0 | 0 | `crates/cad-app/src/app_drawing_items.rs`, `crates/cad-app/src/tests/drawing/smart_dim_copy_angle.rs`, `docs/validation-mechanical-ui-r246-smartdimcopyangle.md` |
| 158 (2026-12-28) | CENTERMARK/CENTERLINE accept same-view copy selections: Model-space whole copies on one visible VIEW_/SECTION_/DETAIL_ layer that is the sole unfrozen copy layer of a supported viewport map through that viewport to paper; centermark paper centre/paper radius (arm paper-mm / paper-radius factor), centerline paper endpoints + paper-mm EXTENSION/GAP; paper path unchanged; mixed/different/hidden/unmapped copies keep paper_space refusal; 8 new tests including STANDARD right viewport/undo/refusals; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/paper_center_copy.rs`, `crates/cad-app/src/app_extended_edit4/paper_center.rs`, `docs/validation-mechanical-ui-r247-centercopy.md` |
| 159 (2026-12-28) | DRAWMODELITEMS selected DETAIL_/SECTION_ copies: view_layer_rotation maps DETAIL_*/SECTION_* to identity (top-view XY) and selected_view_viewport uses is_dimension_copy_layer + copy_layer_viewport; selected detail/section copy uses its viewport clip/transform to project model sources; DETAIL 16 objects vs baseline 36, SECTION 16 vs baseline 20, fallback/mixed unchanged; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_copy_views.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r248-modelitemscopyviews.md` |
| 160 (2026-12-28) | BALLOON PENTAGON shape: official pentagon balloon (regular pentagon R=5, vertices 90/162/234/306/18 deg, top point up, 5 LINE outline, centered text, exact polygon leader rim); SHAPE PENTAGON grammar/UI select 7 options; +1 i18n key drawing.balloon.shape.pentagon (11097→11098); new tests pentagon outline/leader rim 9 objects; syntax accept/refuse updated; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r249-balloonpentagon.md` |
| 161 (2026-12-28) | BALLOON FLAG_TRIANGLE shape: official Flag - Triangle balloon (3 LINE outline (x−R,y−R)→(x+R,y)→(x−R,y+R), R=5, right-pointing; centered text; generic polygon leader rim); SHAPE FLAG_TRIANGLE grammar/UI select 8 options; +1 i18n key drawing.balloon.shape.flag_triangle (11098→11099); new tests 3 closed edges/9 leader rim directions/refusals 7 objects; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r250-balloonflagtriangle.md` |
| 162 (2026-12-28) | BALLOON CIRCULAR_SPLIT_LINE shape: official Circular Split Line (R=5 AcDbCircle + horizontal diameter line (x−R,y)→(x+R,y) + centered text, all layer0/Paper/810; leader rim = radius 5 circle; 3 objects no leader / 6 with leader); SHAPE CIRCULAR_SPLIT_LINE grammar/UI select 9 options; +1 i18n key (11099→11100); tests circle+line+text order/rim 4 directions; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r251-balloonsplitcircle.md` |
| 163 (2026-12-28) | BALLOON BOX shape: official Box rectangle (half-width R=5, half-height R/2=2.5; vertices (x−R,y−R/2)→(x+R,y−R/2)→(x+R,y+R/2)→(x−R,y+R/2); 4 LINEs + centered text = 5 objects, 8 with leader; polygon leader rim exact); SHAPE BOX grammar/UI select 10 options; +1 i18n key drawing.balloon.shape.box (11100→11101); new tests rectangle edges/6 leader rim directions/refusals; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_shape.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r252-balloonbox.md` |
| 164 (2026-12-28) | BALLOON SQUARE_SPLIT_LINE shape: square outline (half=R/√2) + horizontal centre split line + centered text (6 objects, 9 with leader; leader rim same as square regular polygon); SHAPE SQUARE_SPLIT_LINE grammar/UI select 11 options; +1 i18n key (11101→11102); new test file 4 tests; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_square_split.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r253-balloonsplitsquare.md` |
| 165 (2026-12-28) | BALLOON NONE and UNDERLINE shapes + shape-writing refactor: NONE writes only centered text (1 object/4 with leader); UNDERLINE writes LINE→TEXT (2/5 with leader) with text-box underline; both leader rim = text box half_w=max(1,digits*2.1/2+1)/half_h=2.5 exact polygon; write_balloon_shape moved to balloon module (app_drawing_symbols.rs 995→948), balloon_rim/leader_rim take item; SHAPE NONE|UNDERLINE grammar/UI select 13; +2 i18n keys (11102→11104); new tests 10; existing shapes unchanged; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_none_underline.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r254-balloonnoneunderline.md` |
| 166 (2026-12-28) | DRAWNOTE optional ANGLE <deg>: fixed after optional HEIGHT before text; finite degrees any value (negative/0/large; 0=omitted); rotation=deg.to_radians() on TEXT only (border/leader unchanged axis-aligned); non-finite/parse drawing.note_angle; default geometry/messages verbatim; frontend grammar/argument-bom matrix; i18n hint text update (keys 11104); 6 host tests + ui-core parse tests; DrawNoteInput.angle field; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/drawnote_angle.rs`, `apps/desktop-ui/test/argument-bom.test.ts`, `docs/validation-mechanical-ui-r255-drawnoteangle.md` |
| 167 (2026-12-28) | Note panel rotation input: optional angle field (deg, empty/0 omitted) composed after HEIGHT before text (DRAWNOTE ... [HEIGHT] [ANGLE] <text>); separate generic invalid error; +1 i18n key drawing.note_panel.angle (11104→11105); hint/invalid copy update; edge reword to pass retired-limit scan; no Rust/ID/schema/minor | 0 | 0 | `apps/desktop-ui/src/domains/drawing/NotePanel.tsx`, `apps/desktop-ui/test/drawing-note.test.ts`, `docs/validation-mechanical-ui-r256-notepanelangle.md` |
| 168 (2026-12-28) | Real-host Note panel probe (evidence only): opens drawing sheet + Drawing tab + More → 图纸 drawing manager panel; reads `.drawing-note` fields X/Y/leader/text/height/旋转角度（度，可选）/边框, sets rotation 30, dispatches 添加注释 → panel notice `DRAWNOTE 35 200 ANGLE 30 ROUGH MACHINED FINISH`, cad_status.error no error; screenshot capture refused fullCapture.snapshot_stalled in drawing-panels tray view (honestly recorded; no PNG); no code/ID/schema/minor/i18n change; capability stays 260 | 0 | 0 | `docs/evidence/mechanical-ui-r257-2026-12-28/`, `docs/validation-mechanical-ui-r257-2026-12-28.md` |
| 169 (2026-12-28) | INTERFERENCECHECK empty selection auto-collects model-space top-level Body3d/Mesh sorted by entity id (no layer filter; Paper/non-body excluded; same 2..=8 limit and message); explicit selection unchanged; frontend gating count 2→0; new fake tests (auto objects/order/identical diagnostics to explicit 3-body; <2 refusal) + real solidcore zero-selection three-box test; hint copy updated; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/interference_multi.rs`, `crates/cad-cli-tools/tests/interference_check.rs`, `apps/desktop-ui/test/mechanical-domain.test.ts`, `docs/validation-mechanical-ui-r258-interferenceauto.md` |
| 170 (2026-12-28) | DRAWNOTE BORDER rotates with ANGLE: 4 estimated corners rotated about note origin (x,y) by angle.to_radians(), same edge order and draw_order 795; ANGLE 0/omitted keeps legacy axis-aligned geometry verbatim; LEADER line/arrows stay unrotated; hint copy updated (border rotates, leader not); drawnote_angle tests 3 new + 1 updated (SEE DETAIL 90° coords); +i18n no key change; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/drawnote_angle.rs`, `docs/validation-mechanical-ui-r259-noteborderrotate.md` |
| 171 (2026-12-28) | DRAWNOTE HEIGHT and ANGLE accepted in either order (each at most once; keywords case-insensitive; duplicate → drawing.note_argument "... at most once each"; missing/invalid values keep drawing.note_height/drawing.note_angle; fixed canonical order unchanged); frontend isDrawNoteArgument loop any order/dup false; +Rust ui-core 2 tests, app either-order equality test, frontend ADMITTED +7/REFUSED +12; hint copy updates (keys 11105); no new ID/schema/minor | 0 | 0 | `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`, `apps/desktop-ui/test/argument-bom.test.ts`, `docs/validation-mechanical-ui-r260-notekeywordorder.md` |
| 172 (2026-12-28) | DRAWMODELITEMS honors DRAWVIEW ROTATE: in-memory Application.drawing_view_rotations keyed (document, layout, VIEW_<dir> layer) → (degrees, pre-rotation projected bounds center); DRAWVIEW records non-zero rotation after commit, clears on rotate 0/unrotated/STANDARD/failure, reset_for_new_content clears; DRAWMODELITEMS selected rotated copy view applies extra planar rotation to LINE/CIRCLE/ARC/ELLIPSE projection before viewport, true model measurements unchanged; not persisted across reopen (documented fallback); new model_items_rotated 5 tests; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_rotated.rs`, `crates/cad-app/src/app_drawing_items_model.rs`, `docs/validation-mechanical-ui-r261-modelitemsrotated.md` |
| 173 (2026-12-28) | Two parallel lanes: (a) DRAWMODELITEMS dimensions tilted CIRCLE/ARC at projected ellipse/arc positions (true diameter/radius; facing old path and side-on skip unchanged; source ELLIPSE unchanged; new model_items_tilted_curves 4 tests; one old projection test updated); (b) HOLE THREAD custom trapezoidal Tr<major>x<pitch> (case-insensitive Tr/x, narrow decimal, positive, pitch<major<=1e6; canonical Tr<major>x<pitch>; tap drill=major-pitch tol 1e-6; cosmetic circle radius=major/2; 49 standard table unchanged; Rust thread/hole_grammar/frontend hole.ts/argument-hole-grammar; 6+4+9 new tests; no new ID/schema/minor) | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_tilted_curves.rs`, `crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs`, `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts`, `docs/validation-mechanical-ui-r262-*.md` |
| 174 (2026-12-28) | Two parallel lanes: (a) persist DRAWVIEW rotation records in .ymodel table tables/drawing-view-rotations.json ({layout,layer,degrees,center} sorted, nonzero only, validation), FORMAT_MINOR 98→99 (read gate unsupported_minor for minor<99 with table; no-table docs stay old tier; OPEN installs map, SAVE writes current-doc rows; pin tests updated 12+; new store 6 + app 6 tests); (b) BALLOON SQUARE_CIRCLE_INSPECTION 14th shape (square half=R/√2 + inscribed circle radius half + centered text; 6/9 objects; rim inner circle; UI select 14; +1 i18n key 11106; new balloon tests 4 + grammar/UI matrix updates) | 0 | 0 | `crates/cad-store-zip/tests/drawing_view_rotations_minor.rs`, `crates/cad-app/src/tests/drawing/model_items_rotated_persist.rs`, `crates/cad-app/src/tests/drawing/balloon_square_circle.rs`, `apps/desktop-ui/test/drawing-symbols-panel.test.ts`, `docs/validation-mechanical-ui-r263-*.md` |
| 175 (2026-12-28) | Two parallel lanes: (a) DRAWMODELITEMS tilted source ELLIPSE via projected SVD (full ellipse only; true major diameter text, projected major direction/ratio; facing old helper path verbatim; side-on/degenerate/partial skip; new plan_ellipse_major_dimension_with_diameter + app_drawing_items_tilted_ellipse; new 7 tests; DRAWSMARTDIM unchanged); (b) DRAWNOTE optional uppercase TEXT literal marker (text may start HEIGHT/ANGLE/TEXT; TEXT without text note_empty; lowercase text remains legacy; Note panel auto-prefixes TEXT for HEIGHT/ANGLE/TEXT first word; frontend grammar; tests; no new ID/schema/minor) | 0 | 0 | `crates/cad-app/src/tests/drawing/model_items_tilted_ellipse.rs`, `crates/cad-ui-core/src/session/tests/tests_commands/note_arguments.rs`, `apps/desktop-ui/test/drawing-note.test.ts`, `docs/validation-mechanical-ui-r264-*.md` |
| 176 (2026-12-28) | DRAWVIEW multiple projected side views per sheet: first call unchanged; append distinct directions writes only new VIEW_<dir> layer + viewport (no duplicate VIEW_TOP), up to 3 side views (4 viewports); deterministic bands (2/3/4 viewport layouts), existing views refit preserving scale; new viewport layer_overrides freeze all other copy layers, old viewports freeze new layer; ROTATE/SCALE work on appended views; duplicate direction view_exists; >3 side views view_limit new message; STANDARD/SECTION/DETAIL limits unchanged; downstream copy_layer_viewport unchanged; new app_drawing_view_more + projected_view_clips; tests 3 new + 1 old updated; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/drawview_multiple.rs`, `crates/cad-app/tests/drawing_projected_view.rs`, `docs/validation-mechanical-ui-r265-multiview.md` |
| 177 (2026-12-28) | HOLE THREAD nine BSPP pipe standards: G1/8..G2 with major/tap-drill values (9.728/8.8 ... 59.614/56.0), case-insensitive G/g canonical spelling, tap drill=major tolerance 1e-6, cosmetic radius=nominal/2; standards table 49→58; host thread.rs 764, hole_grammar 593, frontend hole.ts 341, argument-hole-grammar 122, HolePanel 282; i18n hint update keys 11106; new host 5 + ui-core 5 + frontend 6 tests; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_pipe.rs`, `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts`, `docs/validation-mechanical-ui-r266-gthread.md` |
| 178 (2026-12-28) | HOLE THREAD nine BSPT R pipe thread standards: R1/8..R2 with major/tap-drill (9.728/8.6 ... 59.614/56.5), case-insensitive R/r canonical spelling, G/R separate tables (G1/2 tap 19.0 vs R1/2 18.5), tap drill=major tolerance 1e-6, cosmetic radius=nominal/2; standards 58→67; host thread.rs 836, hole_grammar 627, hole.ts 375, argument-hole-grammar 131, HolePanel 283; i18n hint update keys 11106; new host 6 + ui-core 5 + frontend 6 tests; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_bspt.rs`, `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts`, `docs/validation-mechanical-ui-r267-rthread.md` |
| 179 (2026-12-28) | HOLE THREAD nine NPT taper pipe standards: NPT1/8..NPT2 with nominal/tap-drill (10.287/8.334 ... 60.325/56.356), case-insensitive NPT/npt canonical spelling, G/R/NPT separate tables, tap drill=major tolerance 1e-6, cosmetic radius=nominal/2; standards 67→76; host thread.rs 908, hole_grammar 661, hole.ts 405, argument-hole-grammar 140, HolePanel 284; i18n hint update keys 11106; new host 6 + ui-core 5 + frontend 6 tests; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/hole_thread_npt.rs`, `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts`, `docs/validation-mechanical-ui-r268-npt.md` |
| 180 (2026-12-28) | Two parallel UI lanes: (a) drawing Markup/Layout ribbon tabs (drawing context only; Markup 12 rows: drawingSymbols action + DRAWNOTE/BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH/HOLECALLOUT/WELDSYMBOL/DRAWSMARTDIM/DRAWMODELITEMS/CENTERMARK/CENTERLINE; Layout 6 rows: NEWSHEET/LAYOUT LIST/DRAWBOM/DRAWVIEW STANDARD/drawingTables/viewPalette; all existing real commands/actions no pending; full 9 tabs, drawing 7; simplified fixed 4 unchanged; 4 i18n keys); (b) Hole panel thread select grouped into 5 optgroups Metric/Inch/BSPP/BSPT/NPT (THREAD_GROUPS 26/23/9/9/9=76 flat unchanged, options/behaviour unchanged; 5 i18n keys); final i18n 11115; new tests 2 + 345/188 lines; no new command ID/schema/minor | 0 | 0 | `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`, `apps/desktop-ui/test/mechanical-hole-thread-groups.test.ts`, `docs/validation-mechanical-ui-r269-*.md` |
| 181 (2026-12-28) | SECTIONVIEW beside one projected side view: allow at most 2 existing viewports (3 total); existing side view refit to right-top band from its own visible layers, section on right-bottom band; old 1-viewport A4 bands/geometry/diagnostic unchanged; 3+ viewports (e.g. STANDARD) still section_limit new message; section_exists unchanged; VIEWSCALE around right-bottom band center; mark layer only parent view, second view freezes section/mark; new section_beside_view.rs 642 lines 5 tests; old section.rs 1 test updated; host app_drawing_section.rs 897; no new ID/schema/minor/i18n | 0 | 0 | `crates/cad-app/src/tests/drawing/section_beside_view.rs`, `docs/validation-mechanical-ui-r270-sectiontwo.md` |
| 182 (2026-12-28) | Structure-only round (no behavior change): argument-commands.ts 999→530 split into argument-command-viewport.ts 279 + argument-command-annotation.ts 225 (exports/order frozen); app_drawing_detail.rs 998→785 split into app_drawing_detail_geom.rs 177 + app_drawing_detail_layout.rs 58 (pub(crate) helpers, re-exports preserved); mechanical-hole.test.ts 998→507 split into mechanical-hole-thread.test.ts 317 + mechanical-hole-command.test.ts 188 (17 tests unchanged); freed four near-limit files; validation only | 0 | 0 | `docs/validation-mechanical-ui-r271-*.md` |
| 183 (2026-12-28) | DETAILVIEW per-sheet letter labels (first stays DETAIL A/A, second DETAIL B/B; counts visible unfrozen DETAIL_ layers on the sheet; >25 letters drawing.detail_letter; view limit 3 unchanged) + pure split of mechanical-help-center.test.ts 989→584 into fallback 248 + dialog 266 (13 tests unchanged); new detail_letters.rs 309 lines 4 tests; app_drawing_detail.rs 817; no new ID/schema/minor/i18n; real-host Markup tab screenshot added | 0 | 0 | `crates/cad-app/src/tests/drawing/detail_letters.rs`, `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts`, `docs/evidence/mechanical-ui-r272-2026-12-28/r272-markup.png`, `docs/validation-mechanical-ui-r272-*.md` |
| 184 (2026-12-28) | Two lanes: (a) DRAWNOTE JUSTIFY LEFT|CENTER|RIGHT (keyword any order with HEIGHT/ANGLE; invalid drawing.note_justify; missing/repeated note_argument; default LEFT geometry verbatim; TextAlignH + border left/right by alignment; Note panel select + 5 i18n keys; helper 9th arg; parser split drawnote_argument.rs 226, drawtitle_argument 981→800) + (b) SECTIONVIEW letters document-wide (count all SECTION_ layers; first A-A/A unchanged; second sheet B-B/B; 26 letters then drawing.section_letter; per-sheet one section/section_limit unchanged); new tests host drawnote_justify 434, section_letters 446, ui-core 266, frontend 133; i18n 11120; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/drawnote_justify.rs`, `crates/cad-app/src/tests/drawing/section_letters.rs`, `docs/validation-mechanical-ui-r273-*.md` |
| 185 (2026-12-28) | Two lanes: (a) DRAWNOTE PADDING <mm> border padding (0..=1000, default 1.0; keyword any order with HEIGHT/ANGLE/JUSTIFY; invalid drawing.note_padding; missing/repeated note_argument; border left/right/bottom/top follow padding; panel input + helper 10th arg; i18n +1 →11121); (b) DETAILVIEW creation diagnostic uses actual detail letter (A label stays for first, B label for second; detail_poly 1 old assertion updated); new tests drawnote_padding 510 + padding args 268 + mechanical-note-padding 133, detail diagnostics assertions; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/drawnote_padding.rs`, `apps/desktop-ui/test/mechanical-note-padding.test.ts`, `docs/validation-mechanical-ui-r274-*.md` |
| 186 (2026-12-28) | Two lanes: (a) DRAWNOTE BORDER styles BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON (optional shape token after BORDER; BOX/default old 4 lines verbatim; CIRCLE one ELLIPSE bounding-box fit; polygons closed LINE loops; all rotate about note origin; Note panel style select linked to border toggle; helper 11th arg; +1 i18n key 11122; new host 669 + ui-core 197 + frontend 168 tests); (b) INTERFERENCECHECK [IGNOREHIDDEN] (new typed payload; hidden = layer invisible or session hidden_entities; old validation errors first, then filter hidden body/mesh, then 2..8; bare None old behavior verbatim; new host 497 + ui-core 130 + frontend 94 tests; argument commands 327→328; no new command ID/schema/minor) | 0 | 0 | `crates/cad-app/src/tests/drawing/drawnote_border_style.rs`, `crates/cad-app/src/tests/drawing/interference_ignore_hidden.rs`, `docs/validation-mechanical-ui-r275-*.md` |
| 187 (2026-12-28) | BALLOON SIZE TIGHT|<mm> (optional tail; TIGHT radius max(2.5, digits*3*0.7/2+1); fixed mm radius mm/2; all outline shapes/leader rim scale; NONE/UNDERLINE accept but geometry unchanged; default/10mm legacy verbatim; SymbolsPanel size input + helper 7th arg + i18n key →11123; new host 624 + ui-core 169 + frontend 131 tests) + CommandPayload split (command_payload.rs 1000→33 + command_payload_types.rs 642, paths/behavior unchanged); command_payload.rs freed; no new ID/schema/minor | 0 | 0 | `crates/cad-app/src/tests/drawing/balloon_size.rs`, `apps/desktop-ui/test/mechanical-balloon-size.test.ts`, `docs/validation-mechanical-ui-r276-*.md` |
| 188 (2026-12-28) | DRAWVIEW side view limit 3→4 (top+4 side=5 viewports): 5-view right column three bands A4 side2 (160,152)-(277,190), side3 (160,106)-(277,144), side4 (160,60)-(277,98); old 2/3/4 bands verbatim; sixth side view_limit new message "at most four projected side views per sheet"; old views refit preserving scale; fourth side ROTATE/SCALE; STANDARD/SECTION/DETAIL limits unchanged; new drawview_five.rs 687 lines 6 tests; drawview_multiple old 4th-side rejection updated to 5th-side; new real-host Symbols panel screenshot evidence (Balloon size input TIGHT readback) | 0 | 0 | `crates/cad-app/src/tests/drawing/drawview_five.rs`, `docs/evidence/mechanical-ui-r277-2026-12-29/r277-symbols.png`, `docs/validation-mechanical-ui-r277-viewfive.md` |
| 189 (2026-12-28) | Markup tab adds two real existing shared-base command rows: REVCLOUD (mechanical.markup.revcloud, labelKey draw.kind.revcloud, icon polyline, hintKey draw.kind.revcloud.hint) and REVCLOUDPROPERTIES (mechanical.markup.revcloud_properties, labelKey draw.kind.revcloudproperties, icon properties, hintKey draw.kind.revcloudproperties.hint) after symbols action; Markup 12→14 rows; Help entries 175→177, explicit 35→37, visible 45→47; no new command ID/i18n/schema/minor; real-host Markup screenshot with revision cloud rows added | 0 | 0 | `apps/desktop-ui/test/mechanical-markup-layout-tabs.test.ts`, `docs/evidence/mechanical-ui-r278-2026-12-29/r278-markup-revcloud.png`, `docs/validation-mechanical-ui-r278-markuprevcloud.md` |

**Cumulative new command IDs:** 24 / 100.

The two mate kinds are real solver/persistence capabilities but share the
existing `MATE` command name, so they are not counted as new command IDs. If the
target is interpreted as new *capabilities*, tranche 1–4 is 15 / 100. Tranche 5a
adds `SLOT` plus two converted named refusals, 5b adds two feature-history
commands, 5c adds three paper tables and 5d adds the BOM CSV export, so the
capability count is 24 / 100 while the new-ID count is 20 / 100; this ledger
reports both numbers rather than inflating one. Tranche 6 (2026-12-26, round 95)
adds `HOLE`, `COMPONENTPATTERN LINEAR` and `WELDCUTLISTEXPORT`, moving both
counts by three: capability count 27 / 100, new-ID count 23 / 100. Tranche 7
(2026-12-26, round 96) adds `MATEFLIP` plus the new `LOCKROTATION` mate kind
(shared `MATE` command) and the persisted mate alignment tier: new-ID count
24 / 100, capability count 29 / 100. Tranche 8 (2026-12-26, round 97) adds the
`CONCENTRIC` mate kind (shared `MATE` command) and the `COMPONENTPATTERN
CIRCULAR` form (shared command name), so the new-ID count stays 24 / 100 while
the capability count moves to 31 / 100. Tranche 9 (2026-12-26, round 98) adds the
`TANGENT` mate kind (shared `MATE` command) and the `DRAWVIEW ... SCALE <factor>`
view scale (shared `DRAWVIEW` command), so the new-ID count stays 24 / 100 while
the capability count moves to 33 / 100. Tranche 10 (2026-12-26, round 99) adds
two new command IDs (`REVISION`/`REVISIONTABLE`; new-ID count 24 → 26 / 100) and the
revision-table + cylinder–cylinder tangent capabilities (capability count 33 →
35 / 100), plus the Z/rotation insert options, the Quick Mates concentric/tangent
rows and the BOM panel export/rollup/derived-column UI; `.ymodel` minor **80**.
Tranche 11 (2026-12-26, round 100) adds one new command ID (`CONSTRUCTION`;
new-ID count 26 → 27 / 100) and three capabilities (construction geometry,
counterbore hole, parent-view section/detail markers; capability count 33 →
35 → 38 / 100) plus the weld-symbol section in the Drawing Symbols panel; `.ymodel`
minor **81**. Tranche 12 (2026-12-26, round 101) adds no new command ID (new-ID count stays
27 / 100) and four capabilities (configuration description, countersink hole,
insert-component uniform scale, custom CommandManager tabs; capability count
38 → 42 / 100); `.ymodel` minor **82**. Tranche 13 (2026-12-26, round 102) adds no new command ID (new-ID count stays
27 / 100) and four capabilities (symmetric mate, construction geometry as SWEEP
path/guide, note leader, DisplayManager Lights page; capability count 42 →
46 / 100); `.ymodel` minor **83**. Tranche 14 (2026-12-26, round 103) adds no new command ID (new-ID count stays
27 / 100) and four capabilities (revision date/approver columns, hole at a
selected sketch point, add-command-to-built-in-tab customization, weldment tray
panel; capability count 46 → 50 / 100); `.ymodel` minor **84**. Tranche 15
(2026-12-26, round 104) adds one new command ID (`SKETCHFILLET`; new-ID count
27 → 28 / 100) and four capabilities (2D sketch fillet, revolve about a selected
construction line, weld-symbol leader/arrow, custom-tab command management;
capability count 50 → 54 / 100); no `.ymodel` minor change (stays 84). Tranche 16
(2026-12-26, round 105) adds one new command ID (`SKETCHCHAMFER`; new-ID count
28 → 29 / 100) and four capabilities (2D sketch chamfer, planar-face normal hole,
conical-face concentric mate, custom-tab command reorder; capability count 54 →
58 / 100); no `.ymodel` minor change (stays 84). Tranche 17
(2026-12-26, round 106) adds no new command ID (new-ID count stays 29 / 100)
and four capabilities (face-normal hole with counterbore/countersink, weldment
profile catalog read + panel list, directional explode, built-in-tab addition
reorder; capability count 58 → 62 / 100); no `.ymodel` minor change (stays 84).
Tranche 18 (2026-12-26, round 107) adds no new command ID (new-ID count stays
29 / 100) and five capabilities (mid-plane extrude/cut symmetry option, adaptive
revision column widths, circle smart dimension, weldment cut-list export panel
entry, sweep construction-line precedence; capability count 62 → 67 / 100);
`.ymodel` minor **85** (EXTRUDE/EXTRUDECUT feature-history `symmetric`).
Tranche 19 (2026-12-26, round 108) adds one new command ID (`MIRRORCOMPONENT`;
new-ID count 29 → 30 / 100) and four capabilities (mirrored components,
ARC radius smart dimension, Customize drag-reorder, two-step weldment profile
row delete; capability count 67 → 71 / 100); no `.ymodel` minor change (stays
85). Tranche 20 (2026-12-26, round 109) adds no new command ID (new-ID count
stays 30 / 100) and four capabilities (sheet formats, configuration-specific
parameter overrides, two-line angle smart dimension, sheet-format selector;
capability count 71 → 75 / 100); no `.ymodel` minor change (stays 85).
Tranche 21 (2026-12-26, round 110) adds no new command ID (new-ID count
stays 30 / 100) and four capabilities (line–circle/arc tangency constraint,
sheet-format view region, per-configuration parameter cells, Design Table UI;
capability count 75 → 79 / 100); `.ymodel` minor **86** (tangent constraint
tier). Tranche 22 (2026-12-26, round 111) adds no new command ID (new-ID
count stays 30 / 100) and five capabilities (midpoint and symmetric sketch
constraints, configuration parameter suppression, Design Table suppress/cell
actions, drawing title sheet-number maintenance; capability count 79 →
84 / 100); `.ymodel` minor **87** (midpoint/symmetric constraint tier).
Tranche 23 (2026-12-26, round 112) adds no new command ID (new-ID count stays
30 / 100) and four capabilities (FIX locking constraint, tangent mate flip,
Design Table inline editing, configuration parent editing; capability count
84 → 88 / 100); `.ymodel` minor **88** (FIX constraint `fixed` values).
Tranche 24 (2026-12-26, round 113) adds no new command ID (new-ID count stays
30 / 100) and four capabilities (PIERCE point-on-curve constraint, ellipse
smart dimension, tree scroll-selected preference, weldment row rename
shortcut; capability count 88 → 92 / 100); `.ymodel` minor **89** (PIERCE
constraint tier). Tranche 25 (2026-12-26, round 114) adds no new command ID
(new-ID count stays 30 / 100) and four capabilities (generalized sketch
fillet/chamfer corners, real Sketch-tab PIERCE row, active-config geometry
re-derivation, configuration parent UI; capability count 92 → 96 / 100); no
`.ymodel` minor change (stays 89). Tranche 26 (2026-12-26, round 115) adds
one new command ID (`SHEETFORMAT`; new-ID count 30 → 31 / 100) and four
capabilities (sheet format migration command, angle/perpendicular/distance
mate flip, parallel-line distance smart dimension, Decals page; capability
count 96 → 100 / 100); no `.ymodel` minor change (stays 89). Tranche 27 (2026-12-26, round 116) adds no new command ID (new-ID
count stays 31 / 100) and five capabilities (tangent side persistence,
HOLE FACE area centroid + containment, LAYOUTMERGE sheet-number maintenance,
Drawing-tray sheet-format buttons, rectangular DETAILVIEW; capability count
100 → 105 — the 100-point capability scale was reached in round 115 and the
counter continues to accumulate); `.ymodel` minor **90** (tangent side value). Tranche 28 (2026-12-26, round 117)
adds no new command ID (new-ID count stays 31 / 100) and four capabilities
(HOLE THREAD cosmetic thread marker, spherical concentric mate, SHEETFORMAT
view-frame migration, rectangular detail panel inputs; capability count
105 → 109); no `.ymodel` minor change (stays 90). Tranche 29 (2026-12-26, round 118) adds no
new command ID (new-ID count stays 31 / 100) and four capabilities (polygonal
DETAILVIEW boundary + panel input, HOLE POINT z top, sphere–plane tangent
mate; capability count 109 → 113). Tranche 30 (2026-12-26, round 119) adds no new
command ID (new-ID count stays 31 / 100) and four capabilities (PIERCE on
ellipse, HOLE FACE ring topology, sphere–sphere tangent mate, sheet-format
status + tray highlight; capability count 113 → 117); `.ymodel` minor **91**
(PIERCE on ellipse tier). Tranche 31 (2026-12-26, round 120) adds no new command
ID (new-ID count stays 31 / 100) and four capabilities (face–face distance
mate, metric thread standards, symmetric two-lines-about-axis constraint,
HOLE FACE single-ring self-intersection; capability count 117 → 121);
`.ymodel` minor **92** (symmetric lines tier). Tranche 32 (2026-12-26, round 121)
adds no new command ID (new-ID count stays 31 / 100) and four capabilities (MATEFLIP
index + mates-panel flip button, symmetric circles/arcs about an axis,
HOLE FACE exact curved-loop area/centroid; capability count 121 → 125);
`.ymodel` minor **93** (symmetric radials tier). Tranche 33 (2026-12-26, round 122)
adds no new command ID (new-ID count stays 31 / 100) and four capabilities
(tangent LINE–ELLIPSE, parallel mate over axes, metric fine thread sizes,
HOLE FACE exact fit distance; capability count 125 → 129); `.ymodel` minor
**94** (tangent ellipse tier). Tranche 34 (2026-12-27, round 123) adds one new
command ID (`DESIGNTABLEEXPORT`; new-ID count 31 → 32 / 100) and four
capabilities (design table CSV export + panel entry, MIDPOINT on point+arc,
sphere–cylinder tangent mate; capability count 129 → 133); `.ymodel` minor
**95** (midpoint arc tier). Tranche 35 (2026-12-27, round 124) adds no new
command ID (new-ID count stays 32 / 100) and three capabilities (closed loft,
PIERCE on the arc segment, exact point-in-loop hole-centre membership, plus
a mates-panel index bug fix; capability count 133 → 136); `.ymodel` minor
**96** (pierce arc tier). Tranche 36 (2026-12-27, round 125) adds no new
command ID (new-ID count stays 32 / 100) and three capabilities (PIERCE on the
ellipse arc segment, BOM roll-up extra/derived columns, ribbon/menu entry for
closed loft; capability count 136 → 139); `.ymodel` minor **97** (pierce
ellipse segment tier). Tranche 37 (2026-12-27, round 126) adds one new command
ID (`DESIGNTABLEIMPORT`; new-ID count 32 → 33 / 100) and two capabilities
(design table CSV import + panel import row; capability count 139 → 141);
`.ymodel` minor stays **97**. Tranche 38 (2026-12-27, round 127) adds no new command
ID (new-ID count stays 33 / 100) and one capability (Design Table read-only
base column) plus the param-list `base` value / export BASE fix (capability
count 141 → 142); Tranche 39 (2026-12-27, round 128) adds no new command ID
(new-ID count stays 33 / 100) and one capability (exact cross-ring intersection
and outer-loop classification in HOLE FACE; capability count 142 → 143);
`.ymodel` minor stays **97**. Tranche 40 (2026-12-27, round 129) adds no new
command ID (new-ID count stays 33 / 100) and one capability (exact HOLE FACE
ring simplicity and inner-loop nesting; capability count 143 → 144); `.ymodel`
minor stays **97**. Tranche 41 (2026-12-27, round 130) adds no new command ID
(new-ID count stays 33 / 100) and one capability (plane–cone tangent mate;
capability count 144 → 145); `.ymodel` minor stays **97**. Tranche 42 (2026-12-27, round 131) adds no new command ID (new-ID
count stays 33 / 100) and one capability (cone–sphere tangent mate; capability
count 145 → 146); `.ymodel` minor stays **97**. Tranche 43 (2026-12-27, round 132) adds no new command ID
(new-ID count stays 33 / 100) and one capability (LOFT CLOSED three-section
selection gate; capability count 146 → 147); `.ymodel` minor stays **97**. Tranche 44 (2026-12-27, round 133) adds no new command ID
(new-ID count stays 33 / 100) and no new CAD capability (stale pending-copy
cleanup; capability count stays 147); `.ymodel` minor stays **97**. Tranche 45 (2026-12-27, round 134) adds no new command ID
(new-ID count stays 33 / 100) and one capability (five more metric fine
thread standards; capability count 147 → 148); `.ymodel` minor stays **97**. Tranche 46 (2026-12-27, round 135) adds no new
command ID (new-ID count stays 33 / 100) and one capability (perpendicular mate
over cylinder/cone axes; capability count 148 → 149); `.ymodel` minor stays
**97**. Tranche 47 (2026-12-27, round 136) adds no new command ID (new-ID
count stays 33 / 100) and one capability (angle mate over cylinder/cone axes;
capability count 149 → 150); `.ymodel` minor stays **97**. Tranche 48 (2026-12-27, round 137) adds no new command ID (new-ID
count stays 33 / 100) and no new capability (legacy doc/dead-copy cleanup;
capability count stays 150); `.ymodel` minor stays **97**. Tranche 49 (2026-12-27, round 138) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between two cylinder/cone axes; capability count
150 → 151); `.ymodel` minor stays **97**. Tranche 50 (2026-12-27, round 139) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between two linear edges; capability count
151 → 152); `.ymodel` minor stays **97**. Tranche 51 (2026-12-27, round 140) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between a planar face and a spherical centre;
capability count 152 → 153); `.ymodel` minor stays **97**. Tranche 52 (2026-12-27, round 141) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between two spherical centres; capability count
153 → 154); `.ymodel` minor stays **97**. Tranche 53 (2026-12-27, round 142) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between a planar face and a parallel axis;
capability count 154 → 155); `.ymodel` minor stays **97**. Tranche 54 (2026-12-27, round 143) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between a linear axis/edge and a spherical
centre; capability count 155 → 156); `.ymodel` minor stays **97**. Tranche 55 (2026-12-27, round 144) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between a planar face and a parallel linear
edge; capability count 156 → 157); `.ymodel` minor stays **97**. Tranche 56 (2026-12-27, round 145) adds no new command ID (new-ID count stays 33 / 100)
and one capability (distance mate between an axis and a linear edge; capability
count 157 → 158); `.ymodel` minor stays **97**. Tranche 57 (2026-12-27, round 146) adds no new command ID (new-ID count stays 33 / 100)
and one capability (symmetric mate between two linear edge/axis references;
capability count 158 → 159); `.ymodel` minor stays **97**. Tranche 58 (2026-12-27, round 147) adds no new command ID (new-ID count stays 33 / 100)
and one capability (coincident mate between linear axis/edge references;
capability count 159 → 160); `.ymodel` minor stays **97**. Tranche 59 (2026-12-27, round 148) adds no new command ID (new-ID count stays 33 / 100)
and one capability (parallel mate between mixed linear axis/edge references;
capability count 160 → 161); `.ymodel` minor stays **97**. Tranche 60 (2026-12-27, round 149) adds no new command ID (new-ID count stays 33 / 100)
and one capability (perpendicular and angle mates between mixed linear axis/edge
references; capability count 161 → 162); `.ymodel` minor stays **97**. Tranche 61 (2026-12-27, round 150) adds no new command ID (new-ID count stays 33 / 100)
and one capability (symmetric mate between two spherical centres;
capability count 162 → 163); `.ymodel` minor stays **97**. Tranche 62 (2026-12-27, round 151) adds no new command ID (new-ID count stays 33 / 100)
and no new capability (mate hint/assembly-note copy audit; capability count stays
163); `.ymodel` minor stays **97**. Tranche 63 (2026-12-27, round 152) adds no new command ID (new-ID count stays 33 / 100)
and one capability (dedicated Extruded Cut parameter panel; capability count
163 → 164); `.ymodel` minor stays **97**. Tranche 64 (2026-12-27, round 153) adds no new command ID (new-ID count stays 33 / 100)
and one capability (blind-depth `EXTRUDECUT <depth>`; capability count 164 → 165);
`.ymodel` minor stays **97**. Tranche 65 (2026-12-27, round 154) adds no new command ID (new-ID count stays 33 / 100)
and one capability (Extruded Cut depth mode in the panel and frontend command-line
grammar; capability count 165 → 166); `.ymodel` minor stays **97**. Tranche 66 (2026-12-27, round 155) adds no new command ID (new-ID count stays 33 / 100)
and one capability (blind extrude-cut depth preserved across feature rebuilds;
capability count 166 → 167); `.ymodel` minor stays **97**. Tranche 67 (2026-12-27, round 156) adds no new command ID (new-ID count stays 33 / 100)
and one capability (sheet size from any border edge subset; capability count
167 → 168); `.ymodel` minor stays **97**. Tranche 68 (2026-12-27, round 157) adds no new command ID (new-ID count stays 33 / 100)
and one capability (SHEETFORMAT/sheet-format recognition from partial borders;
capability count 168 → 169); `.ymodel` minor stays **97**. Tranche 69 (2026-12-27, round 158) adds no new command ID (new-ID count stays 33 / 100)
and one capability (SHEETFORMAT clears overlapping standard frames and stale
title texts; capability count 169 → 170); `.ymodel` minor stays **97**. Tranche 70 (2026-12-27, round 159) adds no new command ID (new-ID count stays 33 / 100)
and one capability (ellipse detail-view boundary; capability count 170 → 171);
`.ymodel` minor stays **97**. Tranche 71 (2026-12-27, round 160) adds no new command ID (new-ID count stays 33 / 100)
and one capability (rotated ellipse detail-view boundary; capability count
171 → 172); `.ymodel` minor stays **97**. Tranche 72 (2026-12-27, round 161) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DETAILVIEW copies clipped curves and points; capability count
172 → 173); `.ymodel` minor stays **97**. Tranche 73 (2026-12-27, round 162) adds no new command ID (new-ID count stays 33 / 100)
and one capability (same-format SHEETFORMAT cleans dirty sheets; capability count
173 → 174); `.ymodel` minor stays **97**. Tranche 74 (2026-12-27, round 163) adds no new command ID (new-ID count stays 33 / 100)
and one capability (unified inch UNC/UNF hole thread standards; capability count
174 → 175); `.ymodel` minor stays **97**. Tranche 75 (2026-12-27, round 164) adds no new command ID (new-ID count stays 33 / 100)
and one capability (SHEETFORMAT ALL across every layout; capability count
175 → 176); `.ymodel` minor stays **97**. Tranche 76 (2026-12-27, round 165) adds no new command ID (new-ID count stays 33 / 100)
and one capability (sheet-list panel apply-all-sheets option; capability count
176 → 177); `.ymodel` minor stays **97**. Tranche 77 (2026-12-27, round 166) adds no new command ID (new-ID count stays 33 / 100)
and one capability (SHEETLIST sheet format column; capability count 177 → 178);
`.ymodel` minor stays **97**. Tranche 78 (2026-12-27, round 167) adds no new command ID (new-ID count stays 33 / 100)
and one capability (mirrored component instance marker in the tree; capability
count 178 → 179); `.ymodel` minor stays **97**. Tranche 79 (2026-12-27, round 168) adds no new command ID (new-ID count stays 33 / 100)
and one capability (real-kernel blind cut geometry verified; boolean results keep
the kernel record for later lifts/mass properties; capability count 179 → 180);
`.ymodel` minor stays **97**. Tranche 80 (2026-12-27, round 169) adds no new command ID (new-ID count stays 33 / 100)
and one capability (kernel record retention for solidcore ops with exact-pcurve
and single-shell guards; MASSPROP on cut bodies; capability count 180 → 181);
`.ymodel` minor stays **97**. Tranche 81 (2026-12-27, round 170) adds no new command ID (new-ID count stays 33 / 100)
and no new capability (CSS/comment/doc polish; capability count stays 181);
`.ymodel` minor stays **97**. Tranche 82 (2026-12-27, round 171) adds no new command ID (new-ID count stays 33 / 100)
and one capability (real-kernel feature rebuild preserves blind cut depth;
capability count 181 → 182); `.ymodel` minor stays **97**. Tranche 83 (2026-12-27, round 172) adds no new command ID (new-ID count stays 33 / 100)
and one capability (section-view hatch angle; capability count 182 → 183);
`.ymodel` minor stays **97**. Tranche 84 (2026-12-27, round 173) adds no new command ID (new-ID count stays 33 / 100)
and one capability (section-view hatch scale; capability count 183 → 184);
`.ymodel` minor stays **97**. Tranche 85 (2026-12-27, round 174) adds no new command ID (new-ID count stays 33 / 100)
and one capability (exact CIRCLE/ARC copies for detail-view curves wholly inside
the boundary; capability count 184 → 185); `.ymodel` minor stays **97**. Tranche 86 (2026-12-27, round 175) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWVIEW exact circle/arc projection as circle/arc, edge-on
line or tilt ellipse; capability count 185 → 186); `.ymodel` minor stays **97**. Tranche 87 (2026-12-27, round 176) adds no new command ID (new-ID count stays 33 / 100)
and no new capability (correctness fix: detail views ignore drawing copy
layers; capability count stays 186); `.ymodel` minor stays **97**. Tranche 88 (2026-12-27, round 177) adds no new command ID (new-ID count stays 33 / 100)
and one capability (FEATUREEDIT bounded cut-row value validation + real-kernel
cut-row edit verification; capability count 186 → 187); `.ymodel` minor stays **97**. Tranche 89 (2026-12-27, round 178) adds no new command ID (new-ID count stays 33 / 100)
and one capability (`EXTRUDECUT SYMMETRIC <total>` mid-plane blind cut;
capability count 187 → 188); `.ymodel` minor stays **97**. Tranche 90 (2026-12-27, round 179) adds no new command ID (new-ID count stays 33 / 100)
and one capability (arc-aware exact copies in detail views; capability count
188 → 189); `.ymodel` minor stays **97**. Tranche 91 (2026-12-27, round 180) adds no new command ID (new-ID count stays 33 / 100)
and one capability (optional detail-view scale factor; capability count
189 → 190); `.ymodel` minor stays **97**. Tranche 92 (2026-12-27, round 181) adds no new command ID (new-ID count stays 33 / 100)
and one capability (detail-panel ellipse boundary UI; capability count
190 → 191); `.ymodel` minor stays **97**. Tranche 93 (2026-12-27, round 182) adds no new command ID (new-ID count stays 33 / 100)
and one capability (BOM roll-up conflict diagnostics; capability count
191 → 192); `.ymodel` minor stays **97**. Tranche 94 (2026-12-27, round 183) adds no new command ID (new-ID count stays 33 / 100)
and no new capability (shell edit bound consistency + ellipse fieldset CSS;
capability count stays 192); `.ymodel` minor stays **97**. Tranche 95 (2026-12-27, round 184) adds no new command ID (new-ID count stays 33 / 100)
and one capability (more standard hole thread sizes, 30→44; capability count
192 → 193); `.ymodel` minor stays **97**. Tranche 96 (2026-12-27, round 185) adds no new command ID (new-ID count stays 33 / 100)
and no new capability (correctness fix: DRAWVIEW ignores drawing copy layers;
capability count stays 193); `.ymodel` minor stays **97**. Tranche 97 (2026-12-27, round 186) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWVIEW projects source ellipses exactly; capability count
193 → 194); `.ymodel` minor stays **97**. Tranche 98 (2026-12-27, round 187) adds no new command ID (new-ID count stays 33 / 100)
and one capability (detail views copy source ellipses exactly/approx; capability
count 194 → 195); `.ymodel` minor stays **97**. Tranche 99 (2026-12-27, round 188) adds no new command ID (new-ID count stays 33 / 100)
and one capability (optional section-view scale); capability count
195 → 196); `.ymodel` minor stays **97**. Tranche 100 (2026-12-27, round 189) adds no new command ID (new-ID count stays 33 / 100)
and one capability (detail views copy source splines; capability count
196 → 197); `.ymodel` minor stays **97**. Tranche 101 (2026-12-27, round 190) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWVIEW projects source splines exactly; capability count
197 → 198); `.ymodel` minor stays **97**. Tranche 102 (2026-12-27, round 191) adds no new command ID (new-ID count stays 33 / 100)
and one capability (balloon leader); capability count 198 → 199);
`.ymodel` minor stays **97**. Tranche 103 (2026-12-27, round 192) adds no new command ID (new-ID count stays 33 / 100)
and one capability (real-kernel feature-history operations contract verified;
capability count 199 → 200); `.ymodel` minor stays **97**. Tranche 104 (2026-12-27, round 193) adds no new command ID (new-ID count stays 33 / 100)
and one capability (datum feature leader); capability count 200 → 201);
`.ymodel` minor stays **97**. Tranche 105 (2026-12-27, round 194) adds no new command ID (new-ID count stays 33 / 100)
and one capability (GEOMTOL leader); capability count 201 → 202);
`.ymodel` minor stays **97**. Tranche 106 (2026-12-27, round 195) adds no new command ID (new-ID count stays 33 / 100)
and one capability (SURFACEFINISH leader); capability count 202 → 203);
`.ymodel` minor stays **97**. Tranche 107 (2026-12-27, round 196) adds no new command ID (new-ID count stays 33 / 100)
and one capability (MATLIST texture column); capability count 203 → 204);
`.ymodel` minor stays **97**. Tranche 108 (2026-12-27, round 197) adds no new command ID (new-ID count stays 33 / 100)
and one capability (HOLECALLOUT explicit leader); capability count 204 → 205);
`.ymodel` minor stays **97**. Tranche 109 (2026-12-27, round 198) adds no new command ID (new-ID count stays 33 / 100)
and one capability (explicit section-hatch truncation diagnostic; capability
count 205 → 206); `.ymodel` minor stays **97**. Tranche 110 (2026-12-27, round 199) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWVIEW body B-rep edge projection; capability count
206 → 207); `.ymodel` minor stays **97**. Tranche 111 (2026-12-27, round 200) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DETAILVIEW body B-rep edge sources; capability count
207 → 208); `.ymodel` minor stays **97**. Tranche 112 (2026-12-27, round 201) adds no new command ID (new-ID count stays 33 / 100)
and one capability (numbered unified inch thread standards); capability count
208 → 209); `.ymodel` minor stays **97**. Tranche 113 (2026-12-27, round 202) adds no new command ID (new-ID count stays 33 / 100)
and one capability (BOMROLLUP conflict reasons; capability count 209 → 210);
`.ymodel` minor stays **97**. Tranche 114 (2026-12-27, round 203) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DETAILVIEW projected non-XY body curves; capability count
210 → 211); `.ymodel` minor stays **97**. Tranche 115 (2026-12-28, round 204) adds no new command ID (new-ID count stays 33 / 100)
and one capability (real-kernel FEATUREEDIT shell row contract; capability count
211 → 212); `.ymodel` minor stays **97**. Tranche 116 (2026-12-28, round 205) adds no new command ID (new-ID count stays 33 / 100)
and one capability (real FEATURESUPPRESS geometry rebuild; capability count
212 → 213); `.ymodel` minor stays **97**. Tranche 117 (2026-12-28, round 206) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWMODELITEMS circular/arc/ellipse dimensions; capability count
213 → 214); `.ymodel` minor stays **97**. Tranche 118 (2026-12-28, round 207) adds no new command ID (new-ID count stays 33 / 100)
and one capability (DRAWMODELITEMS source-layer filter and on-sheet curve leaders; capability count
214 → 215); `.ymodel` minor stays **97**. Tranche 119 (2026-12-28, round 208) adds no new command ID (new-ID count stays 33 / 100)
and one capability (BOMSET extra-column CLI grammar; capability count 215 → 216);
`.ymodel` minor stays **97**. Tranche 120 (2026-12-28, round 209) adds no new command ID (new-ID count stays 33 / 100)
and one capability (BOMSET two-token extra-column clear + panel clearing; capability count
216 → 217); `.ymodel` minor stays **97**. Tranche 121 (2026-12-28, round 210) adds no new command ID (new-ID count stays 33 / 100)
and one capability (frontend typed grammar for 34 mechanical commands; capability
count 217 → 218); `.ymodel` minor stays **97**. Tranche 122 (2026-12-28, round 211) adds no new command ID (new-ID count stays 33 / 100)
and one capability (case-preserving typed tails for 16 mechanical commands; capability
count 218 → 219); `.ymodel` minor stays **97**. Tranche 123 (2026-12-28, round 212) adds no new command ID (new-ID count stays 33 / 100)
and one capability (mechanical command catalog coverage; capability count
219 → 220); `.ymodel` minor stays **97**. Tranche 124 (2026-12-28, round 213) adds no new command ID (new-ID count stays 33 / 100)
and one capability (remaining mechanical command catalog rows; capability count
220 → 221); `.ymodel` minor stays **97**. Tranche 125 (2026-12-28, round 214) adds no new command ID (new-ID count stays 33 / 100)
and one capability (frontend typed grammar for 44 shared commands; capability
count 221 → 222); `.ymodel` minor stays **97**. Tranche 126 (2026-12-28, round 215) adds no new command ID (new-ID count stays 33 / 100)
and one capability (case-preserving typed tails for 8 shared commands; capability
count 222 → 223); `.ymodel` minor stays **97**. Tranche 127 (2026-12-28, round 216) adds no new command ID (new-ID count stays 33 / 100)
and one capability (paper space switches/FIT from a 3D view land in the 2D sheet plan;
capability count 223 → 224); `.ymodel` minor stays **97**. Tranche 128 (2026-12-28, round 217) adds no new command ID (new-ID count stays 33 / 100)
and no capability change (capability count stays 224); `.ymodel` minor stays **97**.
Tranche 129 (2026-12-28, round 218) adds no new command ID (new-ID count stays 33 / 100)
and no capability change (capability count stays 224); `.ymodel` minor stays **97**.
Tranche 130 (2026-12-28, round 219) adds no new command ID (new-ID count stays 33 / 100)
and no capability change (capability count stays 224); `.ymodel` minor stays **97**.
Tranche 131 (2026-12-28, round 220) adds two new command IDs
(`MATLISTEXPORT`/`SHEETLISTEXPORT`; new-ID count 33 → 35 / 100) and two capabilities
(material-list and sheet-list CSV exports with the paper tables' columns; capability
count 224 → 226); `.ymodel` minor stays **97**.
Tranche 132 (2026-12-28, round 221) adds no new command ID (new-ID count stays 35 / 100)
and one capability (BOMROLLUP conflict reason diagnostics; capability count 226 → 227);
`.ymodel` minor stays **97**. Tranche 133 (2026-12-28, round 222) adds no new command ID (new-ID count stays 35 / 100)
and one capability (drawing view skipped-body diagnostics; capability count 227 → 228);
`.ymodel` minor stays **97**. Tranche 134 (2026-12-28, round 223) adds no new command ID (new-ID count stays 35 / 100)
and one capability (DRAWNOTE optional border; capability count 228 → 229);
`.ymodel` minor stays **97**. Tranche 135 (2026-12-28, round 224) adds no new command ID (new-ID count stays 35 / 100)
and one capability (custom metric HOLE THREAD designations; capability count 229 → 230);
`.ymodel` minor stays **97**. Tranche 136 (2026-12-28, round 225) adds one new command ID (`REVISIONTABLEEXPORT`;
new-ID count 35 → 36 / 100) and one capability (revision-table CSV export; capability
count 230 → 231); `.ymodel` minor stays **97**. Tranche 137 (2026-12-28, round 226) adds no new command ID (new-ID count stays 36 / 100)
and one capability (accurate user-facing hints; capability count 231 → 232);
`.ymodel` minor stays **97**. Tranche 138 (2026-12-28, round 227) adds no new command ID (new-ID count stays 36 / 100)
and one capability (clean Drawing Tables export layout; capability count 232 → 233);
`.ymodel` minor stays **97**. Tranche 139 (2026-12-28, round 228) adds no new command ID (new-ID count stays 36 / 100)
and one capability (persisted SHELLBOX opening across rebuilds; capability count 233 → 234);
`.ymodel` minor **97 → 98** (only documents with a non-default shell opening write 98).
Tranche 140 (2026-12-28, round 229) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWVIEW ISO isometric projection; capability count 234 → 235);
`.ymodel` minor stays **98**. Tranche 141 (2026-12-28, round 230) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DIMETRIC/TRIMETRIC drawing views + corrected ISO orientation; capability count 235 → 236);
`.ymodel` minor stays **98**.
Tranche 142 (2026-12-28, round 231) adds no new command ID (new-ID count stays 36 / 100)
and one capability (REVOLVE base in the feature rebuild chain; capability count 236 → 237);
`.ymodel` minor stays **98**.
Tranche 143 (2026-12-28, round 232) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON shape options; capability count 237 → 238);
`.ymodel` minor stays **98**.
Tranche 144 (2026-12-28, round 233) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWNOTE text height option; capability count 238 → 239);
`.ymodel` minor stays **98**.
Tranche 145 (2026-12-28, round 234) adds no new command ID (new-ID count stays 36 / 100)
and one capability (complete mechanical-domain ownership for BOM edits, THICKEN and table exports; capability count 239 → 240);
`.ymodel` minor stays **98**.
Tranche 146 (2026-12-28, round 235) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON diamond and flag shapes; capability count 240 → 241);
`.ymodel` minor stays **98**.
Tranche 147 (2026-12-28, round 236) adds no new command ID (new-ID count stays 36 / 100)
and one capability (paper-space CENTERMARK/CENTERLINE + ribbon entries; capability count 241 → 242);
`.ymodel` minor stays **98**.
Tranche 148 (2026-12-28, round 237) adds no new command ID (new-ID count stays 36 / 100)
and no new capability (UI evidence probe only; capability count stays 242);
`.ymodel` minor stays **98**.
Tranche 149 (2026-12-28, round 238) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWVIEW ROTATE option; capability count 242 → 243);
`.ymodel` minor stays **98**.
Tranche 150 (2026-12-28, round 239) adds no new command ID (new-ID count stays 36 / 100)
and one capability (View Palette rotation input; capability count 243 → 244);
`.ymodel` minor stays **98**.
Tranche 151 (2026-12-28, round 240) adds no new command ID (new-ID count stays 36 / 100)
and one capability (multi-body pairwise INTERFERENCECHECK; capability count 244 → 245);
`.ymodel` minor stays **98**.
Tranche 152 (2026-12-28, round 241) adds no new command ID (new-ID count stays 36 / 100)
and one capability (model items/smart dimension work after adding a projected view; capability count 245 → 246);
`.ymodel` minor stays **98**.
Tranche 153 (2026-12-28, round 242) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWMODELITEMS targets the selected projected view; capability count 246 → 247);
`.ymodel` minor stays **98**.
Tranche 154 (2026-12-28, round 243) adds no new command ID (new-ID count stays 36 / 100)
and one capability (directional model-items projection for selected views; capability count 247 → 248);
`.ymodel` minor stays **98**.
Tranche 155 (2026-12-28, round 244) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWSMARTDIM on view/section/detail copy geometry; capability count 248 → 249);
`.ymodel` minor stays **98**.
Tranche 156 (2026-12-28, round 245) adds no new command ID (new-ID count stays 36 / 100)
and no new capability (View Palette label polish + real-host evidence; capability count stays 249);
`.ymodel` minor stays **98**.
Tranche 157 (2026-12-28, round 246) adds no new command ID (new-ID count stays 36 / 100)
and one capability (two-copy-line angle/parallel DRAWSMARTDIM; capability count 249 → 250);
`.ymodel` minor stays **98**.
Tranche 158 (2026-12-28, round 247) adds no new command ID (new-ID count stays 36 / 100)
and one capability (CENTERMARK/CENTERLINE on view/section/detail copies; capability count 250 → 251);
`.ymodel` minor stays **98**.
Tranche 159 (2026-12-28, round 248) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWMODELITEMS selected detail/section views; capability count 251 → 252);
`.ymodel` minor stays **98**.
Tranche 160 (2026-12-28, round 249) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON PENTAGON shape; capability count 252 → 253);
`.ymodel` minor stays **98**.
Tranche 161 (2026-12-28, round 250) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON FLAG_TRIANGLE shape; capability count 253 → 254);
`.ymodel` minor stays **98**.
Tranche 162 (2026-12-28, round 251) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON CIRCULAR_SPLIT_LINE shape; capability count 254 → 255);
`.ymodel` minor stays **98**.
Tranche 163 (2026-12-28, round 252) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON BOX shape; capability count 255 → 256);
`.ymodel` minor stays **98**.
Tranche 164 (2026-12-28, round 253) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON SQUARE_SPLIT_LINE shape; capability count 256 → 257);
`.ymodel` minor stays **98**.
Tranche 165 (2026-12-28, round 254) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON NONE + UNDERLINE shapes, capability count 257 → 258);
`.ymodel` minor stays **98**.
Tranche 166 (2026-12-28, round 255) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWNOTE ANGLE text rotation; capability count 258 → 259);
`.ymodel` minor stays **98**.
Tranche 167 (2026-12-28, round 256) adds no new command ID (new-ID count stays 36 / 100)
and one capability (Note panel rotation angle input; capability count 259 → 260);
`.ymodel` minor stays **98**.
Tranche 168 (2026-12-28, round 257) adds no new command ID (new-ID count stays 36 / 100)
and no new capability (real-host Note panel DOM probe evidence; capability count stays 260);
`.ymodel` minor stays **98**.
Tranche 169 (2026-12-28, round 258) adds no new command ID (new-ID count stays 36 / 100)
and one capability (INTERFERENCECHECK empty-selection auto-collect; capability count 260 → 261);
`.ymodel` minor stays **98**.
Tranche 170 (2026-12-28, round 259) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWNOTE border rotation with ANGLE; capability count 261 → 262);
`.ymodel` minor stays **98**.
Tranche 171 (2026-12-28, round 260) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWNOTE HEIGHT/ANGLE free order; capability count 262 → 263);
`.ymodel` minor stays **98**.
Tranche 172 (2026-12-28, round 261) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWMODELITEMS replay of DRAWVIEW ROTATE; capability count 263 → 264);
`.ymodel` minor stays **98**.
Tranche 173 (2026-12-28, round 262) adds no new command ID (new-ID count stays 36 / 100)
and two capabilities (DRAWMODELITEMS tilted circle/arc projected dimensions; HOLE THREAD custom trapezoidal Tr; capability count 264 → 266);
`.ymodel` minor stays **98**.
Tranche 174 (2026-12-28, round 263) adds no new command ID (new-ID count stays 36 / 100)
and two capabilities (persisted DRAWVIEW rotation records; BALLOON SQUARE_CIRCLE_INSPECTION; capability count 266 → 268);
`.ymodel` minor rises **99** (only documents with rotation records write 99).
Tranche 175 (2026-12-28, round 264) adds no new command ID (new-ID count stays 36 / 100)
and two capabilities (DRAWMODELITEMS tilted source ellipse SVD dimensions; DRAWNOTE TEXT literal marker; capability count 268 → 270);
`.ymodel` minor stays **99**.
Tranche 176 (2026-12-28, round 265) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWVIEW multiple side views per sheet; capability count 270 → 271);
`.ymodel` minor stays **99**.
Tranche 177 (2026-12-28, round 266) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BSPP G pipe thread standards for HOLE THREAD; capability count 271 → 272);
`.ymodel` minor stays **99**.
Tranche 178 (2026-12-28, round 267) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BSPT R pipe thread standards for HOLE THREAD; capability count 272 → 273);
`.ymodel` minor stays **99**.
Tranche 179 (2026-12-28, round 268) adds no new command ID (new-ID count stays 36 / 100)
and one capability (NPT taper pipe thread standards for HOLE THREAD; capability count 273 → 274);
`.ymodel` minor stays **99**.
Tranche 180 (2026-12-28, round 269) adds no new command ID (new-ID count stays 36 / 100)
and two UI capabilities (drawing Markup/Layout ribbon tabs; grouped thread standards in the Hole panel;
capability count 274 → 276); `.ymodel` minor stays **99**; i18n 11106 → 11115.
Tranche 181 (2026-12-28, round 270) adds no new command ID (new-ID count stays 36 / 100)
and one capability (SECTIONVIEW beside one projected side view, 3 viewports; capability count 276 → 277);
`.ymodel` minor stays **99**; i18n stays 11115; real-host ribbon tabs screenshot evidence added.
Tranche 182 (2026-12-28, round 271) is a structure-only round: no new command ID (new-ID count stays 36 / 100)
and no capability change (capability count stays 277); `.ymodel` minor stays **99**; i18n stays 11115.
Tranche 183 (2026-12-28, round 272) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DETAILVIEW letter labels A/B per sheet; capability count 277 → 278);
`.ymodel` minor stays **99**; i18n stays 11115; real-host Markup tab screenshot evidence added.
Tranche 184 (2026-12-28, round 273) adds no new command ID (new-ID count stays 36 / 100)
and two capabilities (DRAWNOTE JUSTIFY alignment; SECTIONVIEW document-wide letter labels; capability count 278 → 280);
`.ymodel` minor stays **99**; i18n 11115 → 11120.
Tranche 185 (2026-12-28, round 274) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWNOTE PADDING border padding; detail diagnostic letter fix is a correction;
capability count 280 → 281); `.ymodel` minor stays **99**; i18n 11120 → 11121.
Tranche 186 (2026-12-28, round 275) adds no new command ID (new-ID count stays 36 / 100)
and two capabilities (DRAWNOTE border outline styles; INTERFERENCECHECK IGNOREHIDDEN;
capability count 281 → 283); `.ymodel` minor stays **99**; i18n 11121 → 11122;
argument-taking selectors 327 → 328.
Tranche 187 (2026-12-28, round 276) adds no new command ID (new-ID count stays 36 / 100)
and one capability (BALLOON SIZE TIGHT|<mm>; capability count 283 → 284);
`.ymodel` minor stays **99**; i18n 11122 → 11123; command_payload.rs split to 33 lines + types 642.
Tranche 188 (2026-12-28, round 277) adds no new command ID (new-ID count stays 36 / 100)
and one capability (DRAWVIEW up to four projected side views, five viewports; capability count 284 → 285);
`.ymodel` minor stays **99**; i18n stays 11123; real-host Symbols panel/Balloon size screenshot added.
Tranche 189 (2026-12-28, round 278) adds no new command ID (new-ID count stays 36 / 100)
and one UI capability (Markup tab Revision Cloud / Revision Cloud Properties rows; capability count 285 → 286);
`.ymodel` minor stays **99**; i18n stays 11123; real-host Markup RevCloud screenshot added.
Round 98 also
added the Insert Component
panel (real block definitions), the ConfigurationManager Tree Order menu and the
`.ymodel` minor 79 tier; those are UI/host capabilities, not new CAD command IDs.
Round 97 also added the DisplayManager
Cameras page (real named views), the ordinary CommandManager per document kind
with the status-bar editing context, and the `.ymodel` minor 78 tier; those are
UI/host capabilities, not new CAD command IDs. Round 96 also added the Tauri-only
`cad_open_path` host capability (File Explorer file open), the mechanical
document-kind status context with per-kind Simplified CommandManager tabs, and
the Context Toolbar option/follow-up controls; those are UI/host capabilities,
not new CAD command IDs, so they are not added to the command-ID count.

## Candidate areas for the remaining 80 command IDs

These are real capability areas, not yet committed names; each tranche must pass
the counting rules above before it is listed as delivered.

- Sketch: rib, draft, sketch patterns (ARRAYRECT/ARRAYPOLAR already exist), construction geometry; Hole Wizard advanced options (the simple vertical `HOLE` landed in tranche 6).
- Part features: surface features, body operations (delete/move face) and
  history feature pattern/mirror.
- Assembly: tangent/concentric mates, component patterns, mirror components,
  interference volume.
- Drawing: projected/auxiliary/rotated views, view alignment, view scale,
  view break/crop, annotation sets, revision tables, sheet formats.
- BOM: per-source quantities.
- Weldment: profile trim, cut-list file export, weld symbol library.
- Evaluation: exact boolean interference volume (current `INTERFERENCECHECK`
  is AABB screening only) and curvature reports; exact `Body3d` mass properties
  and `DRAFTCHECK` are already real commands.
- Configurations: per-configuration feature suppression, description editing.
