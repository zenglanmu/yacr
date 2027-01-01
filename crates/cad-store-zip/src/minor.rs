//! The `manifest.format.minor` one document needs (ADR-0037 D13, ADR-0040 D12,
//! ADR-0042 D6/D3-tail).
//!
//! The version gate fires **before** any entry is decoded, so a minor is a
//! promise about the whole archive: writing a higher one than necessary makes an
//! older build refuse a file it could have opened. Features therefore pick the
//! level **per document**, never from [`cad_domain::ymodel::FORMAT_MINOR`]
//! directly:
//!
//! | the document has | minor | what a minor-4 reader misses |
//! |---|---|---|
//! | applied feature history (`tables/feature-history.json`) | `38` | the part history |
//! | editable drawing BOM (`tables/drawing-bom.json`) | `39` | the BOM rows |
//! | BOM column template (`tables/drawing-bom-template.json`) | `40` | the headers/widths/height |
//! | extra BOM columns (`tables/drawing-bom-columns.json`) | `41` | the key/header rows |
//! | rollback marker (`tables/feature-rollback.json`) | `42` | the applied-history cap |
//! | BOM roll-up (`tables/bom-rollup.json`) | `43` | the cross-sheet aggregate |
//! | weldment members (`tables/weldment.json`) | `44` | the member rows |
//! | weldment end caps (`tables/weldment-features.json`) | `45` | the cap rows |
//! | weldment gussets (`tables/weldment-gussets.json`) | `46` | the plate rows |
//! | weld beads (`tables/weldment-welds.json`) | `47` | the bead rows |
//! | weldment profiles (`tables/weldment-profiles.json`) | `48` | the section catalog |
//! | weldment cut list (`tables/weldment-cutlist.json`) | `49` | the derived rows |
//! | derived BOM columns (`tables/drawing-bom-derived.json`) | `50` | the formula rows |
//! | weldment end trims (`tables/weldment.json` rows with `end_trim`) | `51` | the angled ends |
//! | weld symbols (`tables/weldment-symbols.json`) | `53` | the symbol rows |
//! | named BOM templates (`tables/bom-templates.json`) | `54` | the preset rows |
//! | material textures (`texture` in `tables/materials.json`) | `55` | the material texture key |
//! | imported source views/sheets/viewports (`tables/source-views.json`) | `58` | metadata-only source rows (no camera) |
//! | a derived source-view camera/work plane (`view` in `tables/source-views.json`) | `59` | the restorable 2D source view |
//! | a named-view/scene plan view range (`view_range`) | `60` | the plan cut range |
//! | a named-view hidden snapshot (`hidden` in `tables/views.json`) | `61` | the per-view hidden ids |
//! | a point-cloud entity or `pointcloud` resource | `62` | `cad:PointCloud`, the resource kind |
//! | layout viewport frame/source-handle/lock/hide-plot fields | `63` | the viewport link and plot flag |
//! | hatch boundary association (`assoc` on `cad:Hatch`) | `64` | the recorded source entity ids |
//! | table cell format/state (`format`/`state` on a cell) | `65` | the data format triple and lock state |
//! | plot device/style names (`device_name`/`plot_style_sheet` on a plot row) | `66` | the stored read-only device and plot-style names |
//! | layout viewport `off`/drawing header `maxactvp` | `67` | the display on/off flag and active-viewport limit |
//! | attribute text `backwards`/`upside_down` | `68` | the DXF group-71 generation flags |
//! | table style `direction` or row `format` (`data_row_format`/nested `format`) | `69` | the flow direction and the row data format |
//! | DIMSTYLE Batch A1 stored-only fields (minor 71) | `71` | fixed-length/fill/fit/angular values |
//! | dynamic text field hosts (`tables/fields.json`) | `72` | the template, `_text` children and cached spans |
//! | DIMSTYLE Batch A2 stored-only fields (minor 73) | `73` | Alternate Units and Tolerances values |
//! | attribute `multiple_lines` flag (minor 74) | `74` | the embedded MTEXT multi-line marker |
//! | DIMSTYLE Batch A3 stored-only fields (minor 75) | `75` | annotative, extension-line linetypes and sub-units |
//! | page-setup binding (`page_setup_name` on a plot row) or named device/style names | `75` | the layout→named-setup binding and the captured plot names |
//! | external-reference path type (`path_type` in `tables/xrefs.json`) | `75` | the saved path semantics (Full/Relative/None) |
//! | Layer Settings file-settings keys (`layereval`/`layernotify`/`visretain`/`xrefoverride`) | `76` | the stored layer evaluation, notification, retain and override settings |
//! | mate `flipped` alignment flag or `lock_rotation` kind | `77` | the flipped alignment and locked relative rotation |
//! | mate `concentric` kind | `78` | the aligned cylindrical axes |
//! | mate `tangent` kind | `79` | the tangent cylinder/plane relation |
//! | drawing revision rows (`tables/drawing-revisions.json`) | `80` | the document's revision labels and descriptions |
//! | construction geometry (`construction` in `render_attributes`) | `81` | the per-entity construction marker |
//! | a configuration description (`description` in `tables/configurations.json`) | `82` | the configuration's description text |
//! | mate `symmetric` kind | `83` | the mirrored-face relation |
//! | revision `date`/`approved` details (`tables/drawing-revisions.json`) | `84` | the revision date and approver |
//! | applied feature `symmetric` flag (`tables/feature-history.json`) | `85` | the mid-plane extrusion/cut option |
//! | 2D constraint `tangent` kind (`tables/constraints.json`) | `86` | the line-circle/arc tangency relation |
//! | 2D constraint `midpoint`/`symmetric` kinds (`tables/constraints.json`) | `87` | the point-line midpoint and mirrored-points relations |
//! | 2D constraint `fix` kind (`tables/constraints.json`) | `88` | the locked LINE/POINT/CIRCLE/ARC target geometry |
//! | 2D constraint `pierce` kind (`tables/constraints.json`) | `89` | the point-on-LINE/CIRCLE relation (ARC rows take 96, ELLIPSE rows take 97) |
//! | 2D constraint `tangent` stored side (`value` ±1 in `tables/constraints.json`) | `90` | the kept tangency side |
//! | 2D constraint `pierce` on an ELLIPSE (`tables/constraints.json`; supporting ellipse, superseded by 97) | `91` | the point-on-ellipse relation |
//! | 2D constraint `symmetric` over two LINEs and an axis LINE (`tables/constraints.json`) | `92` | the mirrored-line relation |
//! | 2D constraint `symmetric` over two CIRCLE/ARC entities and an axis LINE (`tables/constraints.json`) | `93` | the mirrored center/radius relation |
//! | 2D constraint `tangent` on an ELLIPSE (`tables/constraints.json`) | `94` | the line-ellipse tangency relation |
//! | 2D constraint `midpoint` on an ARC (`tables/constraints.json`) | `95` | the point-on-arc-midpoint relation |
//! | 2D constraint `pierce` on an ARC (`tables/constraints.json`) | `96` | the point-on-arc-segment relation (sweep clamped) |
//! | 2D constraint `pierce` on an ELLIPSE arc segment (`tables/constraints.json`) | `97` | the point-on-ellipse-arc-segment relation (start/sweep clamped) |
//! | applied feature-history shell `opening` face (`tables/feature-history.json`) | `98` | the removed face of an applied shell (non-default opening) |
//! | persisted `DRAWVIEW` rotation records (`tables/drawing-view-rotations.json`) | `99` | the angle/centre replayed for `DRAWMODELITEMS` on a reopened rotated view |
//! | applied feature-history loft open/closed flag (`loft_closed` in `tables/feature-history.json`) | `100` | the `LOFT` versus `LOFT CLOSED` replay mode of an applied loft base |
//! | applied feature-history sweep twist settings (`sweep_twist`/`sweep_twist_law` in `tables/feature-history.json`) | `101` | the twist degrees and distribution law of an applied sweep base |
//! | rebar cover settings (`tables/rebar-cover.json`) | `102` | the document's default concrete cover thickness and name |
//! | project phase settings (`tables/phases.json`) | `103` | the active phase and the ordered phase list |
//! | area color scheme (`tables/color-schemes.json`) | `104` | the `"Area"` scheme's ordered rules |
//! | project worksets (`tables/worksets.json`) | `105` | the workset list, assignments and `SYNC` checkpoint |
//! | view templates (`tables/view-templates.json`) | `106` | the named view-state templates |
//! | design options (`tables/design-options.json`) | `107` | the active/option list and entity assignments |
//! | view filters (`tables/view-filters.json`) | `108` | the named BIM category filters |
//! | global parameters (`tables/global-parameters.json`) | `109` | the named formula parameters and their evaluated values |
//! | view-filter parameter conditions (`parameter`/`value` in `tables/view-filters.json` rows) | `110` | the pset property condition of each named filter |
//! | keynote library (`tables/keynote-library.json`) | `111` | the persisted annotation key/text library |
//! | view-template detail level (`detail_level` in `tables/view-templates.json` rows) | `112` | the captured view detail level of each saved template |
//! | view-template active filters (`filters` in `tables/view-templates.json` rows) | `113` | the captured active view-filter names of each saved template |
//! | project information (`tables/project-info.json`) | `114` | the persisted project name/number/client/address/status/issue date/author |
//! | table row text angle / border line-type name (`rotation`/`data_row_rotation`/`linetype` on `cad:Table`) | `115` | the row text angle and the per-border line type |
//! | attribute single-line value (`single_line_value` on `cad:AttributeDefinition`/`cad:Insert.attributes`) | `116` | the DXF group-1 single-line value kept beside a multi-line attribute |
//! | georeference (`tables/georeference.json`) | `117` | the document's model-space CRS, points, directions and unit settings |
//! | current plot style header block (`variables.plot_style`: `$PSTYLEMODE` + `$CEPSNTYPE`/`$CEPSNID`) | `118` | the named/ByBlock/dictionary-default current plot style and the named-vs-color-dependent plot style mode |
//! | read-only dynamic-block parameter list (`dynamic_parameters` in `tables/blocks.json`) | `119` | the projected dynamic-block property descriptors |
//! | per-INSERT read-only dynamic-block parameters (`dynamic_parameters` on a `cad:Element` payload) | `122` | the reference's saved dynamic-block parameter values |
//! | field rows hosted by an `ATTDEF`, a `TABLE` cell or `INSERT` attribute value (`host` in `tables/fields.json`) | `120` | the ATTDEF/cell/attribute host locations |
//! | arc-length / jogged large-radius dimension kind (`cad:Dimension` definition `arc_length` / `large_radial`) | `121` | the dimension subtype and its stored fields |
//! | dimension text-format snapshot (`style.text_format` on a `cad:Dimension` payload) | `123` | tolerance/limit, alternate-unit and angular style values driving the measurement text |
//! | bounded associative-dimension record (`assoc` on `cad:Dimension`: source entity + anchor) | `124` | the source association of a radial/diameter/arc-length/jogged dimension |
//! | nested child fields on a `tables/fields.json` field object (`children`) | `125` | an `AcExpr` field's operand fields and their own operands |
//! | dimension tolerance-stack alignment / fraction format (`tolerance_vertical`/`fraction_format` in `cad:Dimension.style.text_format`) | `126` | the `DIMTOLJ` vertical alignment and the `DIMFRAC` fraction style driving the measurement text |
//! | dimension jog / break records (`jog`/`breaks` on `cad:Dimension`) | `127` | the `DIMJOGLINE` jog symbol and the `DIMBREAK` gap intervals on the dimension/extension lines |
//! | model-document source-view records (`tables/drawing-view-records.json`) | `128` | the `VIEWBASE`/`VIEWPROJ` projection records that `VIEWUPDATE`/`VIEWPROJ` replay |
//! | model-document detail/section view records (`kind`/`detail`/`section` on a `tables/drawing-view-records.json` row) | `129` | the `VIEWDETAIL`/`VIEWSECTION` parent, cut/region parameters and letter that `VIEWUPDATE` replays |
//! | resolved field object references (`object_refs` on a `tables/fields.json` field object) | `130` | the `%<\_ObjIdx N>%` targets (imported entities, target `TABLE`s for cross-table `AcExpr`) |
//! | associative `DIMBREAK` gap sources (`sources` on a `cad:Dimension` `breaks` row) | `131` | the crossing entity ids (and kinds) each gap follows, so a source edit recomputes the gap |
//! | retained `XLINE` / `RAY` construct-line record (`construct` on a `cad:Element` payload) | `132` | the true base point, unit direction and ray flag beside the finite clipped display segment |
//! | kernel-record sidecar (`kernel_record` in a body) | `57` | the exact pcurves |
//! | cast shadows (`cast` in `tables/display.json`) | `56` | the cast-shadow request |
//! | assembly mates (`tables/mates.json`) | `37` | the mate graph |
//! | POINT coordinate rows (`tables/constraints.json`) | `36` | the point drives |
//! | end-point coordinate rows (`tables/constraints.json`) | `35` | the end-point drives |
//! | axis/coordinate dimension rows (`tables/constraints.json`) | `34` | the drives |
//! | persisted 2D sketch constraints (`tables/constraints.json`) | `33` | the relation graph |
//! | section planes (`tables/sections.json`, scene `section`) | `32` | the cut plane |
//! | scene hidden-entity snapshots (`hidden` in `tables/scenes.json`) | `31` | the session-hidden ids |
//! | guide styling (`style` row in `tables/guides.json`) | `30` | the colour/dash style |
//! | scene soften-clear lists (`soften_cleared` in `tables/scenes.json`) | `29` | the clear-on-restore ids |
//! | scene soften snapshots (`soften` in `tables/scenes.json`) | `28` | the per-entity soften rows |
//! | guide point markers (`point`-only rows in `tables/guides.json`) | `27` | the point rows |
//! | construction guides (`tables/guides.json`) | `26` | the guide table |
//! | per-face material paints (`faces` in `tables/materials.json`) | `25` | the face-paint rows |
//! | scene display snapshots (`display` in `tables/scenes.json`) | `24` | the Shadows/Fog snapshot |
//! | scene tag snapshots (`tags` in `tables/scenes.json`) | `23` | the visible-tags snapshot |
//! | display settings (`tables/display.json`) | `22` | the Shadows/Fog record |
//! | a per-entity soften angle (minor 21) | `21` | `render_attributes.soften` |
//! | scenes (`tables/scenes.json`) | `20` | the scene table |
//! | document materials (`tables/materials.json`) | `19` | the paint table |
//! | persisted named views (`tables/views.json`) | `18` | the `VIEW` table |
//! | persisted entity groups (`tables/groups.json`) | `17` | the whole group table |
//! | block attributes (ADR-0055) | `14` | `cad:AttributeDefinition`, `cad:Insert.attributes` |
//! | host-owned vendor semantics (ADR-0030 D7) | `12` | `tables/vendor.json` |
//! | in-context relations (ADR-0043 P3) | `11` | `tables/relations.json` |
//! | feature definitions (ADR-0043 P2) | `10` | `tables/features.json` |
//! | a P1 expression node or configuration (ADR-0043 P1) | `9` | `neg`/`pow`/`fn`/`if` tags, `tables/configurations.json` |
//! | parameter rows or element bindings (ADR-0043) | `8` | `tables/parameters.json`, the element `params` block |
//! | BIM data (elements, definitions or **relations**) | `7` | the element `bim` block, `tables/bim-definitions.json`, `tables/bim-relations.json` |
//! | only bundled resources | `5` | `resources/<kind>/<key>`, `tables/resources.json`, the flag |
//! | neither | `4` | — |
//!
//! `15` (`cad:Text.mirrored`) and `17` (GROUP persistence) are owned by other
//! lanes; `16` stayed unused when 2D constraints finally landed at `33`, and
//! named views take `18`.
//!
//! `6` is the **read-only legacy** BIM tier: this build opens a minor-6 archive
//! (the writer that produced it had no relation table), but a resave stamps `7`.
//! Relations and the element/definition blocks are one release, so a BIM document
//! **without** relations is also written at `7` — a `≤6` reader would refuse it
//! for the element block anyway, so there is no lower tier to gain by splitting
//! them.
//!
//! The tiers are spelled out rather than nested as `if/else` on a single
//! `FORMAT_MINOR`, because the failure this module exists to prevent is exactly
//! "resources-only documents were stamped with the newest minor" (ADR-0042 D6
//! and risk 2). A unit test pins the top tier to `FORMAT_MINOR` so raising the
//! format constant without this table fails.

#![allow(unused_imports, unused_macros)]
use cad_db::{DocumentSnapshot, TableKind};

#[cfg(test)]
mod tests {
    use super::*;

    /// The top tier is the format constant, not an independent number.
    #[test]
    fn the_top_tier_is_the_format_minor() {
        assert_eq!(
            FORMAT_MINOR_CONSTRUCT_LINE,
            cad_domain::ymodel::FORMAT_MINOR
        );
        // 132 (retained XLINE/RAY construct-line records) follows 131
        // (associative DIMBREAK gap sources).
        assert_eq!(
            FORMAT_MINOR_CONSTRUCT_LINE,
            FORMAT_MINOR_DIMENSION_BREAK_SOURCES + 1
        );
        assert_eq!(
            FORMAT_MINOR_DIMENSION_BREAK_SOURCES,
            FORMAT_MINOR_FIELD_OBJECT_REFS + 1
        );
        // The merged chain is 128 (source-view records) -> 129 (view
        // detail/section records) -> 130 (field object references).
        assert_eq!(
            FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION,
            FORMAT_MINOR_DRAWING_VIEW_RECORDS + 1
        );
        assert_eq!(
            FORMAT_MINOR_FIELD_OBJECT_REFS,
            FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION + 1
        );
        // 123 (dimension text, parallel lane) sits between 122 and 124; the
        // chain 122 -> 124 (assoc dimensions) -> 125 (nested field children)
        // -> 126 (dimension text-format layout keys) -> 127 (dimension
        // jog/break decorations) -> 128 (source-view records) -> 129
        // (detail/section view record keys).
        assert_eq!(
            FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION,
            FORMAT_MINOR_DRAWING_VIEW_RECORDS + 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_VIEW_RECORDS,
            FORMAT_MINOR_DIMENSION_JOG_BREAK + 1
        );
        assert_eq!(
            FORMAT_MINOR_DIMENSION_JOG_BREAK,
            FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT + 1
        );
        assert_eq!(
            FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT,
            FORMAT_MINOR_FIELD_NESTED_CHILDREN + 1
        );
        assert_eq!(
            FORMAT_MINOR_FIELD_NESTED_CHILDREN,
            FORMAT_MINOR_DIMENSION_ASSOC + 1
        );
        assert_eq!(
            FORMAT_MINOR_DIMENSION_ASSOC,
            FORMAT_MINOR_DIMENSION_TEXT_FORMAT + 1
        );
        assert_eq!(
            FORMAT_MINOR_DIMENSION_TEXT_FORMAT,
            FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS + 1
        );
        assert_eq!(
            FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS,
            FORMAT_MINOR_DIMENSION_ARC_JOG + 1
        );
        assert_eq!(FORMAT_MINOR_DIMENSION_ARC_JOG, FORMAT_MINOR_FIELD_HOSTS + 1);
        assert_eq!(
            FORMAT_MINOR_FIELD_HOSTS,
            FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS + 1
        );
        // splices 120 into the chain without moving this top tier.
        assert_eq!(
            FORMAT_MINOR_DIMENSION_ARC_JOG,
            FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS + 2
        );
        // 116 -> 117 -> 118 -> 119 -> 120 (parallel fields lane) -> 121.
        assert_eq!(
            FORMAT_MINOR_DIMENSION_ARC_JOG,
            FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE + 5
        );
        assert_eq!(
            FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS,
            FORMAT_MINOR_CURRENT_PLOT_STYLE + 1
        );
        assert_eq!(
            FORMAT_MINOR_CURRENT_PLOT_STYLE,
            FORMAT_MINOR_GEOREFERENCE + 1
        );
        assert_eq!(
            FORMAT_MINOR_GEOREFERENCE,
            FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE + 1
        );
        assert_eq!(
            FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE,
            FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE - 1
        );
        assert_eq!(
            FORMAT_MINOR_PROJECT_INFO,
            FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE - 1
        );
        assert_eq!(
            FORMAT_MINOR_VIEW_TEMPLATE_FILTERS,
            FORMAT_MINOR_PROJECT_INFO - 1
        );
        assert_eq!(
            FORMAT_MINOR_VIEW_TEMPLATE_DETAIL,
            FORMAT_MINOR_VIEW_TEMPLATE_FILTERS - 1
        );
        assert_eq!(
            FORMAT_MINOR_KEYNOTE_LIBRARY,
            FORMAT_MINOR_VIEW_TEMPLATE_DETAIL - 1
        );
        assert_eq!(
            FORMAT_MINOR_VIEW_FILTER_PARAMS,
            FORMAT_MINOR_KEYNOTE_LIBRARY - 1
        );
        assert_eq!(
            FORMAT_MINOR_GLOBAL_PARAMETERS,
            FORMAT_MINOR_VIEW_FILTER_PARAMS - 1
        );
        assert_eq!(
            FORMAT_MINOR_VIEW_FILTERS,
            FORMAT_MINOR_GLOBAL_PARAMETERS - 1
        );
        assert_eq!(FORMAT_MINOR_DESIGN_OPTIONS, FORMAT_MINOR_VIEW_FILTERS - 1);
        assert_eq!(FORMAT_MINOR_VIEW_TEMPLATES, FORMAT_MINOR_DESIGN_OPTIONS - 1);
        assert_eq!(FORMAT_MINOR_WORKSETS, FORMAT_MINOR_VIEW_TEMPLATES - 1);
        assert_eq!(FORMAT_MINOR_COLOR_SCHEME, FORMAT_MINOR_WORKSETS - 1);
        assert_eq!(FORMAT_MINOR_PHASING, FORMAT_MINOR_COLOR_SCHEME - 1);
        assert_eq!(FORMAT_MINOR_REBAR_COVER, FORMAT_MINOR_PHASING - 1);
        assert_eq!(
            FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS,
            FORMAT_MINOR_REBAR_COVER - 1
        );
        assert_eq!(
            FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED,
            FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_VIEW_ROTATIONS,
            FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED - 1
        );
        assert_eq!(
            FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING,
            FORMAT_MINOR_DRAWING_VIEW_ROTATIONS - 1
        );
        assert_eq!(
            FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT,
            FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING - 1
        );
        assert_eq!(
            FORMAT_MINOR_PIERCE_ARC,
            FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT - 1
        );
        assert_eq!(FORMAT_MINOR_MIDPOINT_ARC, FORMAT_MINOR_PIERCE_ARC - 1);
        assert_eq!(FORMAT_MINOR_TANGENT_ELLIPSE, FORMAT_MINOR_MIDPOINT_ARC - 1);
        assert_eq!(
            FORMAT_MINOR_SYMMETRIC_RADIALS,
            FORMAT_MINOR_TANGENT_ELLIPSE - 1
        );
        assert_eq!(
            FORMAT_MINOR_SYMMETRIC_LINES,
            FORMAT_MINOR_SYMMETRIC_RADIALS - 1
        );
        assert_eq!(
            FORMAT_MINOR_PIERCE_ELLIPSE,
            FORMAT_MINOR_SYMMETRIC_LINES - 1
        );
        assert_eq!(FORMAT_MINOR_TANGENT_SIDE, FORMAT_MINOR_PIERCE_ELLIPSE - 1);
        assert_eq!(
            FORMAT_MINOR_PIERCE_CONSTRAINT,
            FORMAT_MINOR_TANGENT_SIDE - 1
        );
        assert_eq!(
            FORMAT_MINOR_FIX_CONSTRAINT,
            FORMAT_MINOR_PIERCE_CONSTRAINT - 1
        );
        assert_eq!(
            FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT,
            FORMAT_MINOR_FIX_CONSTRAINT - 1
        );
        assert_eq!(
            FORMAT_MINOR_TANGENT_CONSTRAINT,
            FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT - 1
        );
        assert_eq!(
            FORMAT_MINOR_EXTRUDE_SYMMETRIC,
            FORMAT_MINOR_TANGENT_CONSTRAINT - 1
        );
        assert_eq!(
            FORMAT_MINOR_REVISION_DETAILS,
            FORMAT_MINOR_EXTRUDE_SYMMETRIC - 1
        );
        assert_eq!(
            FORMAT_MINOR_MATE_SYMMETRIC,
            FORMAT_MINOR_REVISION_DETAILS - 1
        );
        assert_eq!(
            FORMAT_MINOR_CONFIG_DESCRIPTIONS,
            FORMAT_MINOR_MATE_SYMMETRIC - 1
        );
        assert_eq!(
            FORMAT_MINOR_CONSTRUCTION,
            FORMAT_MINOR_CONFIG_DESCRIPTIONS - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_REVISIONS,
            FORMAT_MINOR_CONSTRUCTION - 1
        );
        assert_eq!(
            FORMAT_MINOR_TANGENT_MATE,
            FORMAT_MINOR_DRAWING_REVISIONS - 1
        );
        assert_eq!(FORMAT_MINOR_CONCENTRIC_MATE, FORMAT_MINOR_TANGENT_MATE - 1);
        assert_eq!(
            FORMAT_MINOR_MATE_ALIGNMENT,
            FORMAT_MINOR_CONCENTRIC_MATE - 1
        );
        assert_eq!(FORMAT_MINOR_LAYER_SETTINGS, FORMAT_MINOR_MATE_ALIGNMENT - 1);
        assert_eq!(FORMAT_MINOR_XREF_PATH_TYPE, FORMAT_MINOR_LAYER_SETTINGS - 1);
        assert_eq!(FORMAT_MINOR_PAGE_SETUP_BINDING, FORMAT_MINOR_XREF_PATH_TYPE);
        assert_eq!(FORMAT_MINOR_DIM_STYLE_A3, FORMAT_MINOR_XREF_PATH_TYPE);
        assert_eq!(
            FORMAT_MINOR_ATTRIBUTE_MULTILINE,
            FORMAT_MINOR_DIM_STYLE_A3 - 1
        );
        assert_eq!(
            FORMAT_MINOR_DIM_STYLE_A2,
            FORMAT_MINOR_ATTRIBUTE_MULTILINE - 1
        );
        assert_eq!(FORMAT_MINOR_FIELDS, FORMAT_MINOR_DIM_STYLE_A2 - 1);
        assert_eq!(FORMAT_MINOR_DIM_STYLE_A1, FORMAT_MINOR_FIELDS - 1);
        assert_eq!(
            FORMAT_MINOR_MLEADER_STYLE_EXTENDED,
            FORMAT_MINOR_DIM_STYLE_A1 - 1
        );
        assert_eq!(
            FORMAT_MINOR_TABLE_STYLE_FIELDS,
            FORMAT_MINOR_MLEADER_STYLE_EXTENDED - 1
        );
        assert_eq!(
            FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION,
            FORMAT_MINOR_TABLE_STYLE_FIELDS - 1
        );
        assert_eq!(
            FORMAT_MINOR_LAYOUT_VIEWPORT_P2,
            FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION - 1
        );
        assert_eq!(
            FORMAT_MINOR_PLOT_DEVICE_STYLE,
            FORMAT_MINOR_LAYOUT_VIEWPORT_P2 - 1
        );
        assert_eq!(
            FORMAT_MINOR_TABLE_CELL_FORMAT_STATE,
            FORMAT_MINOR_PLOT_DEVICE_STYLE - 1
        );
        assert_eq!(
            FORMAT_MINOR_HATCH_ASSOC,
            FORMAT_MINOR_TABLE_CELL_FORMAT_STATE - 1
        );
        assert_eq!(
            FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES,
            FORMAT_MINOR_HATCH_ASSOC - 1
        );
        assert_eq!(
            FORMAT_MINOR_POINT_CLOUD,
            FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES - 1
        );
        assert_eq!(FORMAT_MINOR_VIEW_HIDDEN, FORMAT_MINOR_POINT_CLOUD - 1);
        assert_eq!(FORMAT_MINOR_VIEW_RANGE, FORMAT_MINOR_VIEW_HIDDEN - 1);
        assert_eq!(
            FORMAT_MINOR_SOURCE_VIEW_CAMERAS,
            FORMAT_MINOR_VIEW_RANGE - 1
        );
        assert_eq!(
            FORMAT_MINOR_SOURCE_SURFACES,
            FORMAT_MINOR_SOURCE_VIEW_CAMERAS - 1
        );
        assert_eq!(FORMAT_MINOR_KERNEL_RECORD, FORMAT_MINOR_SOURCE_SURFACES - 1);
        assert_eq!(FORMAT_MINOR_CAST_SHADOWS, FORMAT_MINOR_KERNEL_RECORD - 1);
        assert_eq!(
            FORMAT_MINOR_MATERIAL_TEXTURES,
            FORMAT_MINOR_CAST_SHADOWS - 1
        );
        assert_eq!(
            FORMAT_MINOR_BOM_TEMPLATES,
            FORMAT_MINOR_MATERIAL_TEXTURES - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_SYMBOLS,
            FORMAT_MINOR_BOM_TEMPLATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_FEATURE_ROLLBACK_MULTI,
            FORMAT_MINOR_WELDMENT_SYMBOLS - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_END_TRIM,
            FORMAT_MINOR_FEATURE_ROLLBACK_MULTI - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_DERIVED,
            FORMAT_MINOR_WELDMENT_END_TRIM - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_CUTLIST,
            FORMAT_MINOR_DRAWING_BOM_DERIVED - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_PROFILES,
            FORMAT_MINOR_WELDMENT_CUTLIST - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_WELDS,
            FORMAT_MINOR_WELDMENT_PROFILES - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_GUSSETS,
            FORMAT_MINOR_WELDMENT_WELDS - 1
        );
        assert_eq!(
            FORMAT_MINOR_WELDMENT_FEATURES,
            FORMAT_MINOR_WELDMENT_GUSSETS - 1
        );
        assert_eq!(FORMAT_MINOR_WELDMENT, FORMAT_MINOR_WELDMENT_FEATURES - 1);
        assert_eq!(FORMAT_MINOR_BOM_ROLLUP, FORMAT_MINOR_WELDMENT - 1);
        assert_eq!(FORMAT_MINOR_FEATURE_ROLLBACK, FORMAT_MINOR_BOM_ROLLUP - 1);
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_COLUMNS,
            FORMAT_MINOR_FEATURE_ROLLBACK - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM_TEMPLATE,
            FORMAT_MINOR_DRAWING_BOM_COLUMNS - 1
        );
        assert_eq!(
            FORMAT_MINOR_DRAWING_BOM,
            FORMAT_MINOR_DRAWING_BOM_TEMPLATE - 1
        );
        assert_eq!(FORMAT_MINOR_FEATURE_HISTORY, FORMAT_MINOR_DRAWING_BOM - 1);
        assert_eq!(FORMAT_MINOR_MATES, FORMAT_MINOR_FEATURE_HISTORY - 1);
        assert_eq!(FORMAT_MINOR_POINT_COORDINATES, FORMAT_MINOR_MATES - 1);
        assert_eq!(
            FORMAT_MINOR_ENDPOINT_COORDINATES,
            FORMAT_MINOR_POINT_COORDINATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_COORDINATE_DIMENSIONS,
            FORMAT_MINOR_ENDPOINT_COORDINATES - 1
        );
        assert_eq!(
            FORMAT_MINOR_CONSTRAINTS,
            FORMAT_MINOR_COORDINATE_DIMENSIONS - 1
        );
        assert_eq!(FORMAT_MINOR_SECTION, FORMAT_MINOR_CONSTRAINTS - 1);
        assert_eq!(FORMAT_MINOR_SCENE_HIDDEN, FORMAT_MINOR_SECTION - 1);
        assert_eq!(
            FORMAT_MINOR_SCENE_SOFTEN,
            FORMAT_MINOR_SCENE_SOFTEN_CLEARED - 1
        );
        assert_eq!(FORMAT_MINOR_GUIDE_POINTS, FORMAT_MINOR_SCENE_SOFTEN - 1);
        assert_eq!(FORMAT_MINOR_GUIDES, FORMAT_MINOR_GUIDE_POINTS - 1);
        assert_eq!(FORMAT_MINOR_MATERIAL_FACES, FORMAT_MINOR_GUIDES - 1);
        assert_eq!(FORMAT_MINOR_SCENE_DISPLAY, FORMAT_MINOR_MATERIAL_FACES - 1);
        assert_eq!(FORMAT_MINOR_SCENE_TAGS, FORMAT_MINOR_SCENE_DISPLAY - 1);
        assert_eq!(FORMAT_MINOR_DISPLAY, FORMAT_MINOR_SCENE_TAGS - 1);
        assert_eq!(FORMAT_MINOR_DISPLAY, FORMAT_MINOR_SOFTEN + 1);
        assert_eq!(FORMAT_MINOR_SOFTEN, FORMAT_MINOR_SCENES + 1);
        assert_eq!(FORMAT_MINOR_SCENES, FORMAT_MINOR_MATERIALS + 1);
        assert_eq!(FORMAT_MINOR_MATERIALS, FORMAT_MINOR_NAMED_VIEWS + 1);
        assert_eq!(FORMAT_MINOR_NAMED_VIEWS, FORMAT_MINOR_BLOCK_ATTRIBUTES + 4);
        assert_eq!(FORMAT_MINOR_GROUPS, FORMAT_MINOR_BLOCK_ATTRIBUTES + 3);
        assert_eq!(FORMAT_MINOR_TEXT_MIRROR, FORMAT_MINOR_BLOCK_ATTRIBUTES + 1);
        assert_eq!(
            FORMAT_MINOR_BLOCK_ATTRIBUTES,
            FORMAT_MINOR_APPLICATION_DOMAIN + 1
        );
        assert_eq!(FORMAT_MINOR_APPLICATION_DOMAIN, FORMAT_MINOR_VENDOR + 1);
        assert_eq!(FORMAT_MINOR_VENDOR, FORMAT_MINOR_RELATIONS + 1);
        assert_eq!(FORMAT_MINOR_RELATIONS, FORMAT_MINOR_FEATURES + 1);
        assert_eq!(FORMAT_MINOR_FEATURES, FORMAT_MINOR_EXPRESSIONS + 1);
        assert_eq!(FORMAT_MINOR_EXPRESSIONS, FORMAT_MINOR_PARAMS + 1);
        assert_eq!(FORMAT_MINOR_PARAMS, FORMAT_MINOR_BIM + 1);
        assert_eq!(FORMAT_MINOR_BIM, FORMAT_MINOR_BIM_ELEMENTS + 1);
        assert_eq!(FORMAT_MINOR_BIM_ELEMENTS, FORMAT_MINOR_RESOURCES + 1);
        assert_eq!(FORMAT_MINOR_RESOURCES, FORMAT_MINOR_PLAIN + 1);
    }
}
mod format_minor_plain;
pub(crate) use format_minor_plain::{
    document_minor, FORMAT_MINOR_APPLICATION_DOMAIN, FORMAT_MINOR_ATTRIBUTE_MULTILINE,
    FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE, FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION,
    FORMAT_MINOR_BIM, FORMAT_MINOR_BIM_ELEMENTS, FORMAT_MINOR_BLOCK_ATTRIBUTES,
    FORMAT_MINOR_BOM_ROLLUP, FORMAT_MINOR_BOM_TEMPLATES, FORMAT_MINOR_CAST_SHADOWS,
    FORMAT_MINOR_COLOR_SCHEME, FORMAT_MINOR_CONCENTRIC_MATE, FORMAT_MINOR_CONFIG_DESCRIPTIONS,
    FORMAT_MINOR_CONSTRAINTS, FORMAT_MINOR_CONSTRUCTION, FORMAT_MINOR_CONSTRUCT_LINE,
    FORMAT_MINOR_COORDINATE_DIMENSIONS, FORMAT_MINOR_CURRENT_PLOT_STYLE,
    FORMAT_MINOR_DESIGN_OPTIONS, FORMAT_MINOR_DIMENSION_ARC_JOG, FORMAT_MINOR_DIMENSION_ASSOC,
    FORMAT_MINOR_DIMENSION_BREAK_SOURCES, FORMAT_MINOR_DIMENSION_JOG_BREAK,
    FORMAT_MINOR_DIMENSION_TEXT_FORMAT, FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT,
    FORMAT_MINOR_DIM_STYLE_A1, FORMAT_MINOR_DIM_STYLE_A2, FORMAT_MINOR_DIM_STYLE_A3,
    FORMAT_MINOR_DISPLAY, FORMAT_MINOR_DRAWING_BOM, FORMAT_MINOR_DRAWING_BOM_COLUMNS,
    FORMAT_MINOR_DRAWING_BOM_DERIVED, FORMAT_MINOR_DRAWING_BOM_TEMPLATE,
    FORMAT_MINOR_DRAWING_REVISIONS, FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION,
    FORMAT_MINOR_DRAWING_VIEW_RECORDS, FORMAT_MINOR_DRAWING_VIEW_ROTATIONS,
    FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS, FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS,
    FORMAT_MINOR_ENDPOINT_COORDINATES, FORMAT_MINOR_EXPRESSIONS, FORMAT_MINOR_EXTRUDE_SYMMETRIC,
    FORMAT_MINOR_FEATURES, FORMAT_MINOR_FEATURE_HISTORY, FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED,
    FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING, FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS,
    FORMAT_MINOR_FEATURE_ROLLBACK, FORMAT_MINOR_FEATURE_ROLLBACK_MULTI, FORMAT_MINOR_FIELDS,
    FORMAT_MINOR_FIELD_HOSTS, FORMAT_MINOR_FIELD_NESTED_CHILDREN, FORMAT_MINOR_FIELD_OBJECT_REFS,
    FORMAT_MINOR_FIX_CONSTRAINT, FORMAT_MINOR_GEOREFERENCE, FORMAT_MINOR_GLOBAL_PARAMETERS,
    FORMAT_MINOR_GROUPS, FORMAT_MINOR_GUIDES, FORMAT_MINOR_GUIDE_POINTS, FORMAT_MINOR_GUIDE_STYLE,
    FORMAT_MINOR_HATCH_ASSOC, FORMAT_MINOR_KERNEL_RECORD, FORMAT_MINOR_KEYNOTE_LIBRARY,
    FORMAT_MINOR_LAYER_SETTINGS, FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES,
    FORMAT_MINOR_LAYOUT_VIEWPORT_P2, FORMAT_MINOR_MATERIALS, FORMAT_MINOR_MATERIAL_FACES,
    FORMAT_MINOR_MATERIAL_TEXTURES, FORMAT_MINOR_MATES, FORMAT_MINOR_MATE_ALIGNMENT,
    FORMAT_MINOR_MATE_SYMMETRIC, FORMAT_MINOR_MIDPOINT_ARC,
    FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT, FORMAT_MINOR_MLEADER_STYLE_EXTENDED,
    FORMAT_MINOR_NAMED_VIEWS, FORMAT_MINOR_PAGE_SETUP_BINDING, FORMAT_MINOR_PARAMS,
    FORMAT_MINOR_PHASING, FORMAT_MINOR_PIERCE_ARC, FORMAT_MINOR_PIERCE_CONSTRAINT,
    FORMAT_MINOR_PIERCE_ELLIPSE, FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT, FORMAT_MINOR_PLAIN,
    FORMAT_MINOR_PLOT_DEVICE_STYLE, FORMAT_MINOR_POINT_CLOUD, FORMAT_MINOR_POINT_COORDINATES,
    FORMAT_MINOR_PROJECT_INFO, FORMAT_MINOR_REBAR_COVER, FORMAT_MINOR_RELATIONS,
    FORMAT_MINOR_RESOURCES, FORMAT_MINOR_REVISION_DETAILS, FORMAT_MINOR_SCENES,
    FORMAT_MINOR_SCENE_DISPLAY, FORMAT_MINOR_SCENE_HIDDEN, FORMAT_MINOR_SCENE_SOFTEN,
    FORMAT_MINOR_SCENE_SOFTEN_CLEARED, FORMAT_MINOR_SCENE_TAGS, FORMAT_MINOR_SECTION,
    FORMAT_MINOR_SOFTEN, FORMAT_MINOR_SOURCE_SURFACES, FORMAT_MINOR_SOURCE_VIEW_CAMERAS,
    FORMAT_MINOR_SYMMETRIC_LINES, FORMAT_MINOR_SYMMETRIC_RADIALS,
    FORMAT_MINOR_TABLE_CELL_FORMAT_STATE, FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE,
    FORMAT_MINOR_TABLE_STYLE_FIELDS, FORMAT_MINOR_TANGENT_CONSTRAINT, FORMAT_MINOR_TANGENT_ELLIPSE,
    FORMAT_MINOR_TANGENT_MATE, FORMAT_MINOR_TANGENT_SIDE, FORMAT_MINOR_TEXT_MIRROR,
    FORMAT_MINOR_VENDOR, FORMAT_MINOR_VIEW_FILTERS, FORMAT_MINOR_VIEW_FILTER_PARAMS,
    FORMAT_MINOR_VIEW_HIDDEN, FORMAT_MINOR_VIEW_RANGE, FORMAT_MINOR_VIEW_TEMPLATES,
    FORMAT_MINOR_VIEW_TEMPLATE_DETAIL, FORMAT_MINOR_VIEW_TEMPLATE_FILTERS, FORMAT_MINOR_WELDMENT,
    FORMAT_MINOR_WELDMENT_CUTLIST, FORMAT_MINOR_WELDMENT_END_TRIM, FORMAT_MINOR_WELDMENT_FEATURES,
    FORMAT_MINOR_WELDMENT_GUSSETS, FORMAT_MINOR_WELDMENT_PROFILES, FORMAT_MINOR_WELDMENT_SYMBOLS,
    FORMAT_MINOR_WELDMENT_WELDS, FORMAT_MINOR_WORKSETS, FORMAT_MINOR_XREF_PATH_TYPE,
};
