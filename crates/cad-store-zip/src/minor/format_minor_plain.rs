#![allow(unused_imports, unused_macros)]
// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
use super::*;

/// A document with no minor-5, minor-6 or minor-7 feature.
pub(crate) const FORMAT_MINOR_PLAIN: u32 = 4;
/// A document that packs or maps external resources (ADR-0040 D12).
pub(crate) const FORMAT_MINOR_RESOURCES: u32 = 5;
/// The former BIM tier (minor 6): elements/definitions only, no relation table.
///
/// Still **read**; never written by this build (a resave stamps
/// [`FORMAT_MINOR_BIM`]). Kept as a named tier so the version chain is explicit.
pub(crate) const FORMAT_MINOR_BIM_ELEMENTS: u32 = 6;
/// A document that carries BIM data, with or without relation edges (ADR-0042
/// D6 and D3 tail: one release, so one minor).
pub(crate) const FORMAT_MINOR_BIM: u32 = 7;
/// A document that carries parameter rows or element bindings (ADR-0043 D11).
pub(crate) const FORMAT_MINOR_PARAMS: u32 = 8;
/// A document that uses a P1 expression node or a P1 configuration
/// (ADR-0043 P1).
pub(crate) const FORMAT_MINOR_EXPRESSIONS: u32 = 9;
/// A document that carries feature definitions (ADR-0043 P2).
pub(crate) const FORMAT_MINOR_FEATURES: u32 = 10;
/// A document that carries self-authored in-context relations (ADR-0043 P3).
pub(crate) const FORMAT_MINOR_RELATIONS: u32 = 11;
/// A document that carries host-owned vendor semantics rows (ADR-0030 D7).
pub(crate) const FORMAT_MINOR_VENDOR: u32 = 12;
/// A document that names an interface domain in `document.json` (ADR-0053 D2).
pub(crate) const FORMAT_MINOR_APPLICATION_DOMAIN: u32 = 13;
/// A document that carries block attributes (ADR-0055): an `ATTDEF` member or an
/// `INSERT` with values.
///
/// The definitions and values are both element-payload data, so the tier is
/// decided by [`DocumentSnapshot::has_block_attributes`] before the header-based
/// application-domain tier: a domain document with attributes must be written at
/// `14`, not `13`.
pub(crate) const FORMAT_MINOR_BLOCK_ATTRIBUTES: u32 = 14;
/// A document that carries the `cad:Text.mirrored` glyph flag (minor 15).
pub(crate) const FORMAT_MINOR_TEXT_MIRROR: u32 = 15;
/// Persisted entity groups (`tables/groups.json`); `16` is reserved for
/// ADR-0054 constraints.
pub(crate) const FORMAT_MINOR_GROUPS: u32 = 17;
/// A document that persists named views (`tables/views.json`).
pub(crate) const FORMAT_MINOR_NAMED_VIEWS: u32 = 18;
/// A document that carries document materials (`tables/materials.json`).
pub(crate) const FORMAT_MINOR_MATERIALS: u32 = 19;
/// A document that carries scenes (`tables/scenes.json`).
pub(crate) const FORMAT_MINOR_SCENES: u32 = 20;
/// A document with a per-entity soften angle (minor 21).
pub(crate) const FORMAT_MINOR_SOFTEN: u32 = 21;
/// A document with persisted display settings (minor 22).
pub(crate) const FORMAT_MINOR_DISPLAY: u32 = 22;
/// A document whose scenes capture visible tags/layers (minor 23).
pub(crate) const FORMAT_MINOR_SCENE_TAGS: u32 = 23;
/// A document whose scenes capture the Shadows/Fog record (minor 24).
pub(crate) const FORMAT_MINOR_SCENE_DISPLAY: u32 = 24;
/// A document with per-face material paints (minor 25).
pub(crate) const FORMAT_MINOR_MATERIAL_FACES: u32 = 25;
/// A document with persisted construction guides (minor 26).
pub(crate) const FORMAT_MINOR_GUIDES: u32 = 26;
/// A document with point guide markers (minor 27).
pub(crate) const FORMAT_MINOR_GUIDE_POINTS: u32 = 27;
/// A document whose scenes capture explicit soften angles (minor 28).
pub(crate) const FORMAT_MINOR_SCENE_SOFTEN: u32 = 28;
/// A document whose scenes clear non-explicit soften on restore (minor 29).
pub(crate) const FORMAT_MINOR_SCENE_SOFTEN_CLEARED: u32 = 29;
/// A document with a non-default guide style (minor 30).
pub(crate) const FORMAT_MINOR_GUIDE_STYLE: u32 = 30;
/// A document whose scenes capture session-hidden top-level entities (minor 31).
pub(crate) const FORMAT_MINOR_SCENE_HIDDEN: u32 = 31;
/// A document with a section plane or a scene section capture (minor 32).
pub(crate) const FORMAT_MINOR_SECTION: u32 = 32;
/// A document with persisted 2D sketch constraints (minor 33); axis/coordinate
/// dimensions take minor 34.
pub(crate) const FORMAT_MINOR_CONSTRAINTS: u32 = 33;
/// Axis/coordinate driving dimensions in the constraint table (minor 34).
pub(crate) const FORMAT_MINOR_COORDINATE_DIMENSIONS: u32 = 34;
/// End-point coordinate dimensions in the constraint table (minor 35).
pub(crate) const FORMAT_MINOR_ENDPOINT_COORDINATES: u32 = 35;
/// POINT-entity coordinate dimensions (minor 36).
pub(crate) const FORMAT_MINOR_POINT_COORDINATES: u32 = 36;
/// Persisted assembly mates (minor 37).
pub(crate) const FORMAT_MINOR_MATES: u32 = 37;
/// Applied part-feature history (minor 38).
pub(crate) const FORMAT_MINOR_FEATURE_HISTORY: u32 = 38;
/// Editable drawing BOM rows (minor 39).
pub(crate) const FORMAT_MINOR_DRAWING_BOM: u32 = 39;
/// A non-default BOM column template (minor 40).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_TEMPLATE: u32 = 40;
/// Document-defined extra BOM columns (minor 41).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_COLUMNS: u32 = 41;
/// The applied-history rollback marker (minor 42).
pub(crate) const FORMAT_MINOR_FEATURE_ROLLBACK: u32 = 42;
/// Cross-sheet BOM roll-up tables (minor 43).
pub(crate) const FORMAT_MINOR_BOM_ROLLUP: u32 = 43;
/// Weldment structural members (minor 44).
pub(crate) const FORMAT_MINOR_WELDMENT: u32 = 44;
/// Weldment end caps (minor 45).
pub(crate) const FORMAT_MINOR_WELDMENT_FEATURES: u32 = 45;
/// Weldment gussets (minor 46).
pub(crate) const FORMAT_MINOR_WELDMENT_GUSSETS: u32 = 46;
/// Weldment weld beads (minor 47).
pub(crate) const FORMAT_MINOR_WELDMENT_WELDS: u32 = 47;
/// Weldment section catalog (minor 48).
pub(crate) const FORMAT_MINOR_WELDMENT_PROFILES: u32 = 48;
/// Derived weldment cut list (minor 49).
pub(crate) const FORMAT_MINOR_WELDMENT_CUTLIST: u32 = 49;
/// Derived BOM columns (minor 50).
pub(crate) const FORMAT_MINOR_DRAWING_BOM_DERIVED: u32 = 50;
/// Weldment member end trims (minor 51).
pub(crate) const FORMAT_MINOR_WELDMENT_END_TRIM: u32 = 51;
/// Weld symbols (minor 53).
pub(crate) const FORMAT_MINOR_WELDMENT_SYMBOLS: u32 = 53;
/// Named BOM templates (minor 54).
pub(crate) const FORMAT_MINOR_BOM_TEMPLATES: u32 = 54;
/// Document material texture keys (`texture` in `tables/materials.json`, minor 55).
pub(crate) const FORMAT_MINOR_MATERIAL_TEXTURES: u32 = 55;
/// A display record that asks for cast shadows (`shadows.cast`, minor 56).
pub(crate) const FORMAT_MINOR_CAST_SHADOWS: u32 = 56;
/// A body whose payload carries the kernel-record sidecar (`kernel_record`,
/// minor 57).
pub(crate) const FORMAT_MINOR_KERNEL_RECORD: u32 = 57;
/// Imported source views/sheets/viewports (`tables/source-views.json`, minor 58).
pub(crate) const FORMAT_MINOR_SOURCE_SURFACES: u32 = 58;
/// A derived source-view camera/work plane (`view` in
/// `tables/source-views.json`, minor 59).
pub(crate) const FORMAT_MINOR_SOURCE_VIEW_CAMERAS: u32 = 59;
/// A named view/scene carries a plan view range (`view_range`, minor 60).
pub(crate) const FORMAT_MINOR_VIEW_RANGE: u32 = 60;
/// A named view carries a session-hidden snapshot (`hidden` in
/// `tables/views.json`, minor 61).
pub(crate) const FORMAT_MINOR_VIEW_HIDDEN: u32 = 61;
/// A point-cloud entity (`cad:PointCloud`) or `pointcloud` bundled resource
/// (minor 62).
pub(crate) const FORMAT_MINOR_POINT_CLOUD: u32 = 62;
/// A layout viewport carries a minor-63 field: its `AcDbViewport` frame link,
/// source handle, display-locked flag or hide-plot flag.
pub(crate) const FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES: u32 = 63;
/// A `cad:Hatch` carries the minor-64 `assoc` boundary-association record.
pub(crate) const FORMAT_MINOR_HATCH_ASSOC: u32 = 64;
/// A `cad:Table` cell carries the minor-65 `format` triple or `state` byte.
pub(crate) const FORMAT_MINOR_TABLE_CELL_FORMAT_STATE: u32 = 65;
/// A plot-settings row carries the minor-66 `device_name` or `plot_style_sheet`.
pub(crate) const FORMAT_MINOR_PLOT_DEVICE_STYLE: u32 = 66;
/// A layout viewport carries the minor-67 `off` display flag, or the drawing
/// header carries a non-default `maxactvp`.
pub(crate) const FORMAT_MINOR_LAYOUT_VIEWPORT_P2: u32 = 67;
/// An attribute's text carries a minor-68 `backwards` or `upside_down`
/// generation flag (DXF group 71 bits 2/4).
pub(crate) const FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION: u32 = 68;
/// A `cad:Table` style snapshot carries the minor-69 `direction` or a row-level
/// `format` triple (title/header row `format`, data row `data_row_format`).
pub(crate) const FORMAT_MINOR_TABLE_STYLE_FIELDS: u32 = 69;
/// An `MLEADERSTYLE` row carries one of the 22 minor-70 extended fields
/// (the Modify-dialog columns).
pub(crate) const FORMAT_MINOR_MLEADER_STYLE_EXTENDED: u32 = 70;
/// A `DIMSTYLE` row carries one of the 12 minor-71 Batch A1 stored-only fields
/// (fixed-length extension lines, radius jog angle, text fill/direction, fit
/// options and angular units).
pub(crate) const FORMAT_MINOR_DIM_STYLE_A1: u32 = 71;
/// Dynamic text field hosts (`tables/fields.json`, minor 72): the template and
/// the `_text` child fields of a `TEXT`/`MTEXT` host, with the cached display
/// spans; `UPDATEFIELD` evaluates the supported AcVar Date/Document subset.
pub(crate) const FORMAT_MINOR_FIELDS: u32 = 72;
/// A `DIMSTYLE` row carries one of the 16 minor-73 Batch A2 stored-only
/// fields (Alternate Units and Tolerances).
pub(crate) const FORMAT_MINOR_DIM_STYLE_A2: u32 = 73;
/// An attribute definition or value carries the minor-74 `multiple_lines`
/// flag (R2018+ embedded MTEXT multi-line `ATTDEF`/`ATTRIB`).
pub(crate) const FORMAT_MINOR_ATTRIBUTE_MULTILINE: u32 = 74;
/// A `DIMSTYLE` row carries one of the seven minor-75 Batch A3 stored-only
/// fields (annotative, extension-line linetypes and sub-units).
pub(crate) const FORMAT_MINOR_DIM_STYLE_A3: u32 = 75;
/// A plot-settings row binds a named page setup (`page_setup_name`), or a named
/// page-setup row carries a captured `device_name`/`plot_style_sheet` (shares
/// minor 75 with the DimStyle Batch A3 fields).
pub(crate) const FORMAT_MINOR_PAGE_SETUP_BINDING: u32 = 75;
/// An external-reference row carries the minor-75 `path_type` field
/// (`Full`/`Relative`/`None`). Rows without an explicit path type omit the key
/// and keep their lower minor.
pub(crate) const FORMAT_MINOR_XREF_PATH_TYPE: u32 = 75;
/// `variables.file_settings` carries one of the four minor-76 stored-only Layer
/// Settings keys: `layereval`, `layernotify`, `visretain` or `xrefoverride`.
/// Each key is omitted at its documented default, so an ordinary document keeps
/// its lower minor.
pub(crate) const FORMAT_MINOR_LAYER_SETTINGS: u32 = 76;
/// A mate row in `tables/mates.json` carries the minor-77 `flipped` flag set to
/// `true`, or uses the `lock_rotation` mate kind (whose `value` is the stored
/// signed relative angle). Rows without either keep their lower minor.
pub(crate) const FORMAT_MINOR_MATE_ALIGNMENT: u32 = 77;
/// A mate row in `tables/mates.json` uses the minor-78 `concentric` mate kind
/// (two cylindrical or conical face references whose axes are aligned). Rows
/// of every other kind keep their lower minor.
pub(crate) const FORMAT_MINOR_CONCENTRIC_MATE: u32 = 78;
/// A mate row in `tables/mates.json` uses the minor-79 `tangent` mate kind
/// (one cylindrical face and one planar face in a tangent relation). Rows of
/// every other kind keep their lower minor.
pub(crate) const FORMAT_MINOR_TANGENT_MATE: u32 = 79;
/// A document carrying document-level drawing revision rows
/// (`tables/drawing-revisions.json`): one `{ label, description }` row per
/// revision, with optional `date`/`approved` keys at the minor-84 tier. Written
/// only when the rows are non-empty, so an ordinary document keeps its lower
/// minor.
pub(crate) const FORMAT_MINOR_DRAWING_REVISIONS: u32 = 80;
/// An element's `render_attributes` carries `"construction": true`: the entity
/// is a sketch construction line/curve. Written only when true, so an ordinary
/// document keeps its lower minor.
pub(crate) const FORMAT_MINOR_CONSTRUCTION: u32 = 81;
/// A configuration row in `tables/configurations.json` carries a non-empty
/// `description` string. Written only when non-empty, so an ordinary document
/// keeps its lower minor.
pub(crate) const FORMAT_MINOR_CONFIG_DESCRIPTIONS: u32 = 82;
/// A mate row in `tables/mates.json` uses the minor-83 `symmetric` mate kind
/// (two planar faces mirrored across a third planar face). Rows of every other
/// kind keep their lower minor.
pub(crate) const FORMAT_MINOR_MATE_SYMMETRIC: u32 = 83;
/// A drawing revision row in `tables/drawing-revisions.json` carries a
/// non-empty `date` or `approved` token (minor 84). Written only when
/// non-empty, so rows without details keep minor 80 and a document without
/// revisions keeps its lower minor.
pub(crate) const FORMAT_MINOR_REVISION_DETAILS: u32 = 84;
/// An applied feature-history row carries `symmetric: true` (minor 85): the
/// EXTRUDE/EXTRUDECUT mid-plane option. Written only when true, so one-sided
/// rows keep minor 38 and a document without applied features keeps its lower
/// minor.
pub(crate) const FORMAT_MINOR_EXTRUDE_SYMMETRIC: u32 = 85;
/// A 2D constraint row in `tables/constraints.json` uses the minor-86 `tangent`
/// kind (one LINE and one CIRCLE/ARC). Written only when a row carries the kind,
/// so every other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_TANGENT_CONSTRAINT: u32 = 86;
/// A 2D constraint row in `tables/constraints.json` uses the minor-87
/// `midpoint` (one POINT and one LINE; an ARC target is minor 95) or
/// `symmetric` (two POINTs mirrored about one LINE) kind. Written only when a
/// row carries either kind, so every other constraint table keeps its lower
/// minor.
pub(crate) const FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT: u32 = 87;
/// A 2D constraint row in `tables/constraints.json` uses the minor-88 `fix`
/// kind (one LINE, POINT, CIRCLE or ARC locked at its current geometry) and
/// its additive `fixed` array. Written only when a row carries the kind, so
/// every other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_FIX_CONSTRAINT: u32 = 88;
/// A 2D constraint row in `tables/constraints.json` uses the minor-89 `pierce`
/// kind (one POINT on one LINE/CIRCLE; ARC rows take minor 96 and ELLIPSE rows
/// take 97). Written only when a row carries the kind, so every other
/// constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_PIERCE_CONSTRAINT: u32 = 89;
/// A 2D constraint row in `tables/constraints.json` is a minor-90 `tangent`
/// row that stores its side in `value` (`+1.0` or `-1.0`). Written only when a
/// `tangent` row carries a side, so a legacy tangent row without one keeps
/// minor 86 and every other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_TANGENT_SIDE: u32 = 90;
/// A 2D constraint row in `tables/constraints.json` is a minor-91 `pierce`
/// row whose curve is an ELLIPSE. Written only when a `pierce` row names an
/// ELLIPSE geometry, so a `pierce` row on LINE/CIRCLE keeps minor 89 (an ARC
/// row takes minor 96). Superseded by [`FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT`]
/// (97: the ellipse arc segment); the constant stays in the tier chain for
/// archives written before 97.
pub(crate) const FORMAT_MINOR_PIERCE_ELLIPSE: u32 = 91;
/// A 2D constraint row in `tables/constraints.json` is a minor-92 `symmetric`
/// row whose three entities are LINEs (two mirrored LINEs and one axis LINE).
/// Written only when a `symmetric` row names three LINE elements, so the
/// two-POINTs-and-one-LINE form keeps minor 87 and every other constraint
/// table keeps its lower minor.
pub(crate) const FORMAT_MINOR_SYMMETRIC_LINES: u32 = 92;
/// A 2D constraint row in `tables/constraints.json` is a minor-93 `symmetric`
/// row naming two CIRCLE/ARC entities and an axis LINE. Written only when a
/// `symmetric` row names a CIRCLE/ARC element, so the two-POINTs form keeps
/// minor 87, the three-LINE form keeps minor 92 and every other constraint
/// table keeps its lower minor.
pub(crate) const FORMAT_MINOR_SYMMETRIC_RADIALS: u32 = 93;
/// A 2D constraint row in `tables/constraints.json` is a minor-94 `tangent`
/// row naming an ELLIPSE curve (one LINE tangent to one ELLIPSE). Written only
/// when a `tangent` row names an ELLIPSE element, so a `tangent` row on a
/// CIRCLE/ARC keeps minors 86/90 and every other constraint table keeps its
/// lower minor.
pub(crate) const FORMAT_MINOR_TANGENT_ELLIPSE: u32 = 94;
/// A 2D constraint row in `tables/constraints.json` is a minor-95 `midpoint`
/// row naming an ARC element (one POINT at the ARC's mid-sweep point). Written
/// only when a `midpoint` row names an ARC element, so a `midpoint` row on a
/// LINE keeps minor 87 and every other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_MIDPOINT_ARC: u32 = 95;
/// A 2D constraint row in `tables/constraints.json` is a minor-96 `pierce`
/// row naming an ARC element (one POINT on the ARC segment, sweep clamped).
/// Written only when a `pierce` row names an ARC element, so a `pierce` row on
/// a LINE/CIRCLE keeps minor 89, one on an ELLIPSE takes minor 97 and every
/// other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_PIERCE_ARC: u32 = 96;
/// A 2D constraint row in `tables/constraints.json` is a minor-97 `pierce`
/// row naming an ELLIPSE element (one POINT on the ELLIPSE arc segment, the
/// stored start/sweep clamped). Written only when a `pierce` row names an
/// ELLIPSE element, so a `pierce` row on a LINE/CIRCLE keeps minor 89, one on
/// an ARC takes 96 and every other constraint table keeps its lower minor.
pub(crate) const FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT: u32 = 97;
/// An applied feature-history `shell` row records the removed opening face in
/// its optional `opening` key (`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`, minor 98). The
/// writer emits the key only for a non-default opening (`+X`/`-X`/`+Y`/`-Y`/`-Z`;
/// the default `+Z` top opening omits it), so a default-opening shell row keeps
/// minor 38 and a document without shell rows keeps its lower minor. A pre-98
/// rebuild replays a shell with the default `+Z` opening, so the read gate
/// refuses a lower-minor archive carrying the key instead of silently rebuilding
/// the wrong geometry.
pub(crate) const FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING: u32 = 98;
/// Persisted `DRAWVIEW ... ROTATE <deg>` records
/// (`tables/drawing-view-rotations.json`, minor 99): one row per rotated
/// projected copy layer with the angle and pre-rotation projected bounds
/// centre. The writer emits the table only for a non-empty record set, so a
/// document without rotated views keeps its lower minor. A pre-99 reader would
/// drop the table and reopen the view unrotated, so the read gate refuses a
/// lower-minor archive carrying the table.
pub(crate) const FORMAT_MINOR_DRAWING_VIEW_ROTATIONS: u32 = 99;
/// An applied feature-history `loft` row records its open/closed mode in the
/// optional `loft_closed` boolean key (minor 100). The writer emits the key for
/// every loft row the command records (both `false` and `true`), so a document
/// with a new loft row takes this tier; a legacy loft row without the key (and
/// every non-loft row) keeps its lower minor. A pre-100 reader cannot rebuild a
/// loft base, so the read gate refuses a lower-minor archive carrying the key;
/// an old archive with a legacy loft row still opens, and its rebuild refuses
/// with `feature.loft_closed_missing` rather than guessing the mode.
pub(crate) const FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED: u32 = 100;
/// An applied feature-history `sweep` row records its twist settings in the
/// optional `sweep_twist` (total degrees) and `sweep_twist_law` (`0` linear,
/// `1` per segment, `2` eased) keys (minor 101). The writer emits both keys for
/// every sweep row the command records, so a document with a new sweep row
/// takes this tier; a legacy sweep row without the keys (and every non-sweep
/// row) keeps its lower minor. A pre-101 reader cannot replay the twist and
/// would drop the keys or guess the geometry, so the read gate refuses a
/// lower-minor archive carrying either key; an old archive with a legacy sweep
/// row still opens, and its rebuild refuses with
/// `feature.sweep_settings_missing` rather than guessing the twist settings.
pub(crate) const FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS: u32 = 101;
/// Document-level rebar cover settings (`tables/rebar-cover.json`, minor 102):
/// one singleton row `{ distance, name }` holding the default concrete cover
/// thickness and name. The writer emits the table only when a row exists, so a
/// document without cover settings keeps its lower minor. A pre-102 reader does
/// not model the table and would silently drop the setting, so the read gate
/// refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_REBAR_COVER: u32 = 102;
/// Document-level project phase settings (`tables/phases.json`, minor 103):
/// one singleton row `{ active, phases }` holding the active phase and the
/// ordered phase list. The writer emits the table only when a record exists,
/// so a document without phase settings keeps its lower minor. A pre-103
/// reader does not model the table and would silently drop the setting, so the
/// read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_PHASING: u32 = 103;
/// Document-level area color scheme (`tables/color-schemes.json`, minor 104):
/// one scheme row `{ name, rules }` holding the `"Area"` scheme's sorted rules
/// (`label`, `min`, `max`, `color`). The writer emits the table only when a
/// scheme exists, so a document without one keeps its lower minor. A pre-104
/// reader does not model the table and would silently drop the scheme (falling
/// back to the fixed legend palette), so the read gate refuses a lower-minor
/// archive carrying it.
pub(crate) const FORMAT_MINOR_COLOR_SCHEME: u32 = 104;
/// Document-level project worksets (`tables/worksets.json`, minor 105): one
/// singleton row `{ active, worksets, assignments, synced_revision }` holding
/// the active workset, the ordered workset list, entity assignments and the
/// last `SYNC` revision. The writer emits the table only when a record exists,
/// so a document without worksets keeps its lower minor. A pre-105 reader does
/// not model the table and would silently drop the workset configuration (and
/// the `RELOADLATEST` checkpoint), so the read gate refuses a lower-minor
/// archive carrying it.
pub(crate) const FORMAT_MINOR_WORKSETS: u32 = 105;
/// Document-level view templates (`tables/view-templates.json`, minor 106): a
/// row array of named view states (visual style, shadow switches, annotation
/// scale and plan view range) sorted by name. The writer emits the table only
/// when it holds at least one template, so a document without templates keeps
/// its lower minor. A pre-106 reader does not model the table and would
/// silently drop the saved view templates, so the read gate refuses a
/// lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_VIEW_TEMPLATES: u32 = 106;
/// Document-level design options (`tables/design-options.json`, minor 107):
/// one singleton row `{ active, options, assignments }` holding the active
/// design option, the ordered option list and the entity assignments. The
/// writer emits the table only when a record exists, so a document without
/// design options keeps its lower minor. A pre-107 reader does not model the
/// table and would silently drop the design-option configuration, so the read
/// gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_DESIGN_OPTIONS: u32 = 107;
/// Document-level view filters (`tables/view-filters.json`, minor 108): a row
/// array of named BIM category filters `{ name, category }` sorted by name.
/// The writer emits the table only when it holds at least one filter, so a
/// document without view filters keeps its lower minor. A pre-108 reader does
/// not model the table and would silently drop the saved view filters, so the
/// read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_VIEW_FILTERS: u32 = 108;
/// Document-level global parameters (`tables/global-parameters.json`, minor
/// 109): a row array of named formula parameters
/// `{ name, formula, value }` sorted by name. The writer emits the table only
/// when it holds at least one parameter, so a document without global
/// parameters keeps its lower minor. A pre-109 reader does not model the table
/// and would silently drop the saved global parameters, so the read gate
/// refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_GLOBAL_PARAMETERS: u32 = 109;
/// Document-level view filter parameter conditions (`tables/view-filters.json`
/// rows with `parameter` and `value`, minor 110): a category-only filter row
/// keeps the two-key `{ name, category }` shape and minor 108, while any row
/// carrying a pset `parameter`/`value` condition pair raises the document to
/// minor 110. A pre-110 reader would drop the condition and hide too many
/// elements, so the read gate refuses a lower-minor archive carrying such a
/// row.
pub(crate) const FORMAT_MINOR_VIEW_FILTER_PARAMS: u32 = 110;
/// Document-level keynote library (`tables/keynote-library.json`, minor 111):
/// a row array of `{ key, text }` annotation entries sorted by key. The writer
/// emits the table only when it holds at least one entry, so a document
/// without a keynote library keeps its lower minor. A pre-111 reader does not
/// model the table and would silently drop the saved keynote library, so the
/// read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_KEYNOTE_LIBRARY: u32 = 111;
/// View-template detail level (`detail_level` in `tables/view-templates.json`
/// rows, minor 112): an optional `coarse`/`medium`/`fine` token captured by
/// `VIEWTEMPLATE SAVE`. Rows without the key keep the pre-112 shape and a table
/// of only such rows keeps minor 106. Any detail-bearing row raises the
/// document to minor 112; a pre-112 reader would silently drop the saved detail
/// level, so the read gate refuses a lower-minor archive carrying such a row.
pub(crate) const FORMAT_MINOR_VIEW_TEMPLATE_DETAIL: u32 = 112;
/// View-template active filters (`filters` in `tables/view-templates.json`
/// rows, minor 113): an optional array of captured active view-filter names.
/// Rows without the key keep the pre-113 shape (a table of only such rows keeps
/// its lower tier); any filter-bearing row raises the document to minor 113. A
/// pre-113 reader would silently drop the saved filter list, so the read gate
/// refuses a lower-minor archive carrying such a row.
pub(crate) const FORMAT_MINOR_VIEW_TEMPLATE_FILTERS: u32 = 113;
/// Document-level project information (`tables/project-info.json`, minor 114):
/// one object row holding the seven optional project-information fields
/// (`name`, `number`, `client`, `address`, `status`, `issue_date`, `author`).
/// The writer emits the table only when a non-empty record exists, so a
/// document without project information keeps its lower minor. A pre-114
/// reader does not model the table and would silently drop the saved project
/// information, so the read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_PROJECT_INFO: u32 = 114;
/// Table fidelity fields on a `cad:Table` (minor 115): the row value sets' text
/// angle (`rotation`/`data_row_rotation`, omitted at 0) and the per-border line
/// type name (`linetype`, omitted when the source carried no named line type).
/// A document without either field keeps its lower minor; a pre-115 reader
/// would ignore the row angle and drop the line type, so the read gate refuses
/// a lower-minor archive carrying either key.
pub(crate) const FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE: u32 = 115;
/// Attribute `single_line_value` (minor 116): the optional DXF group-1
/// single-line value on a `cad:AttributeDefinition` or a
/// `cad:Insert.attributes` value. The writer emits the key only when the source
/// had one, so an ordinary attribute keeps its minor-14 payload; a pre-116
/// reader would refuse the unknown key, so the read gate refuses a lower-minor
/// archive carrying it.
pub(crate) const FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE: u32 = 116;
/// Document-level georeference (`tables/georeference.json`, minor 117): one
/// object row holding the model-space `GeoData` georeference (CRS kind, name,
/// optional EPSG code, unit, axes, optional WKT, raw definition, design and
/// reference points, north/up directions, unit codes/scales, scale estimation,
/// user scale factor, sea-level correction/elevation and coordinate-projection
/// radius). The writer emits the table only when the document holds a
/// georeference, so a document without one keeps its lower minor. A pre-117
/// reader does not model the table and would silently drop the saved
/// georeference, so the read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_GEOREFERENCE: u32 = 117;
/// The current plot style header block (`document.json` →
/// `variables.plot_style`, minor 118): `$PSTYLEMODE` (color-dependent vs
/// named) and the current plot style (`$CEPSNTYPE`/`$CEPSNID` — ByLayer,
/// ByBlock, the `ACAD_PLOTSTYLENAME` dictionary default or a named style's
/// dictionary key). The writer emits the key only when the document differs
/// from the default (color-dependent, ByLayer), so an ordinary document keeps
/// its lower minor; a pre-118 reader refuses the unknown header variable, so
/// the read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_CURRENT_PLOT_STYLE: u32 = 118;
/// Read-only dynamic-block parameter list (`dynamic_parameters` in
/// `tables/blocks.json`, minor 119): scalar properties projected from the
/// source's dynamic evaluation graph at import time. The writer emits the key
/// only for a block with projected parameters, so every ordinary block and
/// earlier archive keeps its lower minor. A pre-119 reader refuses the unknown
/// row key instead of dropping the descriptors.
pub(crate) const FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS: u32 = 119;
/// Field hosts in an `ATTDEF` default value, a `TABLE` cell or an `INSERT`
/// attribute value (`host` in `tables/fields.json`, minor 120): the row names
/// an ATTDEF, one cell (0-based row/column) or one attribute (0-based index) of
/// its host entity instead of a `TEXT`/`MTEXT` body. The writer emits `host`
/// only for those rows, so plain entity-host rows and earlier archives keep
/// their lower minor; a pre-120
/// reader refuses the unknown row key instead of dropping the fields.
pub(crate) const FORMAT_MINOR_FIELD_HOSTS: u32 = 120;
/// Arc-length / jogged large-radius dimension kinds (`cad:Dimension` definition
/// `arc_length` / `large_radial`, minor 121): the tier after the field-host
/// tier. The writer stamps any document whose element payload carries
/// one of these kinds; a pre-121 reader has no domain variant for the kind and
/// would refuse the payload as an invalid document, so the read gate refuses a
/// lower-minor archive carrying it as `unsupported_minor`.
pub(crate) const FORMAT_MINOR_DIMENSION_ARC_JOG: u32 = 121;
/// Per-INSERT read-only dynamic-block parameter list (`dynamic_parameters` on
/// a `cad:Element` payload, minor 122): the reference's saved parameter values
/// projected from the source's dynamic evaluation cache at import time. The
/// writer emits the key only for a reference with projected parameters, so
/// every ordinary element and earlier archive keeps its lower minor. A pre-122
/// reader refuses the unknown element key instead of dropping the values.
pub(crate) const FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS: u32 = 122;
/// Per-dimension resolved text-format snapshot (`style.text_format` on a
/// `cad:Dimension` payload, minor 123): tolerance/limit, alternate-unit and
/// angular style values consumed by the measurement-text composition. Sparse:
/// the writer emits the object only when a field is non-default, so ordinary
/// documents keep their lower minor; a pre-123 reader refuses the unknown key.
pub(crate) const FORMAT_MINOR_DIMENSION_TEXT_FORMAT: u32 = 123;
/// Bounded associative-dimension record (`assoc` on a `cad:Dimension` payload,
/// minor 124; `123` is owned by the parallel dimension-text lane). The record
/// names the source CIRCLE/ARC entity and the anchor semantics the subtype
/// follows. The writer emits `assoc` only on an associated dimension, so an
/// ordinary dimension and every earlier archive keep their lower minor. A
/// pre-124 reader refuses the unknown payload key, so the read gate refuses a
/// lower-minor archive carrying one instead of silently dropping the record.
pub(crate) const FORMAT_MINOR_DIMENSION_ASSOC: u32 = 124;
/// Nested child fields of a `tables/fields.json` field object (`children`,
/// minor 125): an `AcExpr` field's modeled operand fields (their evaluator,
/// code, format, evaluation option, cached display and their own children).
/// The writer emits `children` only for a field that carries nested children,
/// so a flat field row keeps its lower minor (72/120); a pre-125 reader
/// refuses the unknown field key instead of dropping the operands.
pub(crate) const FORMAT_MINOR_FIELD_NESTED_CHILDREN: u32 = 125;
/// Tolerance-stack vertical alignment and fraction format inside the
/// per-dimension text-format snapshot (`tolerance_vertical`/`fraction_format`
/// in `cad:Dimension.style.text_format`, minor 126): `DIMTOLJ` and `DIMFRAC`,
/// sparse inside a present `text_format` object and written only when
/// non-default, so a minor-123..=125 text-format object keeps its exact keys
/// and lower minor. A pre-126 reader refuses the two unknown keys (or would
/// drop them and lay the tolerance stack/fraction out differently), so the
/// read gate refuses a lower-minor archive carrying either key and the writer
/// stamps any document carrying one at 126.
pub(crate) const FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT: u32 = 126;
/// The `DIMJOGLINE` jog and `DIMBREAK` gap records on a `cad:Dimension` payload
/// (`jog` / `breaks`, minor 127): each key is written only when the dimension
/// carries that decoration, so an ordinary dimension keeps its exact earlier
/// payload and lower minor. A pre-127 reader refuses the unknown keys (or would
/// drop the jog/gaps from the display), so the read gate refuses a lower-minor
/// archive carrying either key and the writer stamps any document carrying one
/// at 127.
pub(crate) const FORMAT_MINOR_DIMENSION_JOG_BREAK: u32 = 127;
/// Persisted model-document source-view records
/// (`tables/drawing-view-records.json`, minor 128): one row per recorded
/// `VIEWBASE`/`VIEWPROJ` view with its layout, visible/hidden copy layers,
/// projection direction, scale, hidden flag, source entity ids and parent view
/// layer. The writer emits the table only for a non-empty active record set, so
/// a document without source views keeps its lower minor. A pre-128 reader does
/// not model the table and would silently drop the records, so the read gate
/// refuses a lower-minor archive carrying the table.
pub(crate) const FORMAT_MINOR_DRAWING_VIEW_RECORDS: u32 = 128;
/// Persisted model-document detail/section view record keys on
/// `tables/drawing-view-records.json` (minor 129): a `VIEWDETAIL` row adds
/// `kind: "detail"` + `detail: { center, radius, letter }`, a `VIEWSECTION` row
/// adds `kind: "section"` + `section: { start, end, angle, letter }`.
/// Base/projected rows keep the pre-129 keys, so only a table carrying a
/// detail/section row is stamped 129. A pre-129 reader does not know the keys
/// and would drop the detail/section parameters, so the read gate refuses a
/// lower-minor archive carrying one.
pub(crate) const FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION: u32 = 129;
/// Resolved `%<\_ObjIdx N>%` object references on a `tables/fields.json` field
/// object (`object_refs`, minor 130; `129` is reserved for the parallel
/// view-detail lane and is merged by the main control): one entry per marker
/// the importer resolved to an imported entity (a target `TABLE` for the
/// supported cross-table `AcExpr` form). The writer emits the key only when a
/// field carries at least one resolved reference, so a flat or nested-only
/// field row keeps its lower minor (72/120/125). A pre-130 reader refuses the
/// unknown key instead of dropping the references, so the read gate refuses a
/// lower-minor archive carrying one.
pub(crate) const FORMAT_MINOR_FIELD_OBJECT_REFS: u32 = 130;
/// Associative `DIMBREAK` gap sources (`sources` on a `cad:Dimension` `breaks`
/// row, minor 131): each gap may record the crossing entity ids (and crossing
/// geometry kinds) it was computed from, so the shared write path recomputes
/// the gap when a crossing source is moved/edited/erased. The writer emits
/// `sources` only for an associative gap, so a static gap row and every
/// earlier archive keep their exact shape and lower minor. A pre-131 reader
/// refuses the unknown row key instead of silently dropping the source link
/// and freezing the gap, so the read gate refuses a lower-minor archive
/// carrying it.
pub(crate) const FORMAT_MINOR_DIMENSION_BREAK_SOURCES: u32 = 131;
/// Retained `XLINE` / `RAY` construct-line records (`construct` on a
/// `cad:Element` payload, minor 132): the true `base` point, unit `direction`
/// and `ray` flag beside the finite clipped display segment. The writer emits
/// the key only for an element carrying a construct record, so every ordinary
/// element row and every earlier archive keeps its exact shape and lower
/// minor. A pre-132 reader refuses the unknown element key instead of
/// silently dropping the record (which would downgrade the next export to a
/// finite LINE), so the read gate refuses a lower-minor archive carrying it.
pub(crate) const FORMAT_MINOR_CONSTRUCT_LINE: u32 = 132;
/// Per-target feature rollback markers (minor 52).
pub(crate) const FORMAT_MINOR_FEATURE_ROLLBACK_MULTI: u32 = 52;
const _: () = assert!(FORMAT_MINOR_MATERIAL_TEXTURES + 1 == FORMAT_MINOR_CAST_SHADOWS);
const _: () = assert!(FORMAT_MINOR_CAST_SHADOWS + 1 == FORMAT_MINOR_KERNEL_RECORD);
const _: () = assert!(FORMAT_MINOR_KERNEL_RECORD + 1 == FORMAT_MINOR_SOURCE_SURFACES);
const _: () = assert!(FORMAT_MINOR_SOURCE_SURFACES + 1 == FORMAT_MINOR_SOURCE_VIEW_CAMERAS);
const _: () = assert!(FORMAT_MINOR_SOURCE_VIEW_CAMERAS + 1 == FORMAT_MINOR_VIEW_RANGE);
const _: () = assert!(FORMAT_MINOR_VIEW_RANGE + 1 == FORMAT_MINOR_VIEW_HIDDEN);
const _: () = assert!(FORMAT_MINOR_VIEW_HIDDEN + 1 == FORMAT_MINOR_POINT_CLOUD);
const _: () = assert!(FORMAT_MINOR_POINT_CLOUD + 1 == FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES);
const _: () = assert!(FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES + 1 == FORMAT_MINOR_HATCH_ASSOC);
const _: () = assert!(FORMAT_MINOR_HATCH_ASSOC + 1 == FORMAT_MINOR_TABLE_CELL_FORMAT_STATE);
const _: () = assert!(FORMAT_MINOR_TABLE_CELL_FORMAT_STATE + 1 == FORMAT_MINOR_PLOT_DEVICE_STYLE);
const _: () = assert!(FORMAT_MINOR_PLOT_DEVICE_STYLE + 1 == FORMAT_MINOR_LAYOUT_VIEWPORT_P2);
const _: () =
    assert!(FORMAT_MINOR_LAYOUT_VIEWPORT_P2 + 1 == FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION);
const _: () =
    assert!(FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION + 1 == FORMAT_MINOR_TABLE_STYLE_FIELDS);
const _: () = assert!(FORMAT_MINOR_TABLE_STYLE_FIELDS + 1 == FORMAT_MINOR_MLEADER_STYLE_EXTENDED);
const _: () = assert!(FORMAT_MINOR_MLEADER_STYLE_EXTENDED + 1 == FORMAT_MINOR_DIM_STYLE_A1);
const _: () = assert!(FORMAT_MINOR_DIM_STYLE_A1 + 1 == FORMAT_MINOR_FIELDS);
const _: () = assert!(FORMAT_MINOR_FIELDS + 1 == FORMAT_MINOR_DIM_STYLE_A2);
const _: () = assert!(FORMAT_MINOR_DIM_STYLE_A2 + 1 == FORMAT_MINOR_ATTRIBUTE_MULTILINE);
const _: () = assert!(FORMAT_MINOR_ATTRIBUTE_MULTILINE + 1 == FORMAT_MINOR_DIM_STYLE_A3);
// Both minor-75 owners share the tier: the DIMSTYLE Batch A3 fields and the
// external-reference path type land at the same format minor.
const _: () = assert!(FORMAT_MINOR_DIM_STYLE_A3 == FORMAT_MINOR_XREF_PATH_TYPE);
const _: () = assert!(FORMAT_MINOR_PAGE_SETUP_BINDING == FORMAT_MINOR_XREF_PATH_TYPE);
// The Layer Settings file-settings keys are the next tier after the shared
// minor-75 owners.
const _: () = assert!(FORMAT_MINOR_XREF_PATH_TYPE + 1 == FORMAT_MINOR_LAYER_SETTINGS);
// Mate alignment/lock rotation is the next tier after Layer Settings.
const _: () = assert!(FORMAT_MINOR_LAYER_SETTINGS + 1 == FORMAT_MINOR_MATE_ALIGNMENT);
// The concentric mate kind is the next tier after mate alignment/lock rotation.
const _: () = assert!(FORMAT_MINOR_MATE_ALIGNMENT + 1 == FORMAT_MINOR_CONCENTRIC_MATE);
const _: () = assert!(FORMAT_MINOR_CONCENTRIC_MATE + 1 == FORMAT_MINOR_TANGENT_MATE);
const _: () = assert!(FORMAT_MINOR_TANGENT_MATE + 1 == FORMAT_MINOR_DRAWING_REVISIONS);
const _: () = assert!(FORMAT_MINOR_DRAWING_REVISIONS + 1 == FORMAT_MINOR_CONSTRUCTION);
const _: () = assert!(FORMAT_MINOR_CONSTRUCTION + 1 == FORMAT_MINOR_CONFIG_DESCRIPTIONS);
const _: () = assert!(FORMAT_MINOR_CONFIG_DESCRIPTIONS + 1 == FORMAT_MINOR_MATE_SYMMETRIC);
const _: () = assert!(FORMAT_MINOR_MATE_SYMMETRIC + 1 == FORMAT_MINOR_REVISION_DETAILS);
const _: () = assert!(FORMAT_MINOR_REVISION_DETAILS + 1 == FORMAT_MINOR_EXTRUDE_SYMMETRIC);
const _: () = assert!(FORMAT_MINOR_EXTRUDE_SYMMETRIC + 1 == FORMAT_MINOR_TANGENT_CONSTRAINT);
const _: () =
    assert!(FORMAT_MINOR_TANGENT_CONSTRAINT + 1 == FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT);
const _: () =
    assert!(FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT + 1 == FORMAT_MINOR_FIX_CONSTRAINT);
const _: () = assert!(FORMAT_MINOR_FIX_CONSTRAINT + 1 == FORMAT_MINOR_PIERCE_CONSTRAINT);
const _: () = assert!(FORMAT_MINOR_PIERCE_CONSTRAINT + 1 == FORMAT_MINOR_TANGENT_SIDE);
const _: () = assert!(FORMAT_MINOR_TANGENT_SIDE + 1 == FORMAT_MINOR_PIERCE_ELLIPSE);
const _: () = assert!(FORMAT_MINOR_PIERCE_ELLIPSE + 1 == FORMAT_MINOR_SYMMETRIC_LINES);
const _: () = assert!(FORMAT_MINOR_SYMMETRIC_LINES + 1 == FORMAT_MINOR_SYMMETRIC_RADIALS);
const _: () = assert!(FORMAT_MINOR_SYMMETRIC_RADIALS + 1 == FORMAT_MINOR_TANGENT_ELLIPSE);
const _: () = assert!(FORMAT_MINOR_TANGENT_ELLIPSE + 1 == FORMAT_MINOR_MIDPOINT_ARC);
const _: () = assert!(FORMAT_MINOR_MIDPOINT_ARC + 1 == FORMAT_MINOR_PIERCE_ARC);
const _: () = assert!(FORMAT_MINOR_PIERCE_ARC + 1 == FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT);
const _: () =
    assert!(FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT + 1 == FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING);
const _: () =
    assert!(FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING + 1 == FORMAT_MINOR_DRAWING_VIEW_ROTATIONS);
const _: () =
    assert!(FORMAT_MINOR_DRAWING_VIEW_ROTATIONS + 1 == FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED);
const _: () = assert!(
    FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED + 1 == FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS
);
const _: () = assert!(FORMAT_MINOR_REBAR_COVER == FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS + 1);
const _: () = assert!(FORMAT_MINOR_PHASING == FORMAT_MINOR_REBAR_COVER + 1);
const _: () = assert!(FORMAT_MINOR_COLOR_SCHEME == FORMAT_MINOR_PHASING + 1);
const _: () = assert!(FORMAT_MINOR_WORKSETS == FORMAT_MINOR_COLOR_SCHEME + 1);
const _: () = assert!(FORMAT_MINOR_VIEW_TEMPLATES == FORMAT_MINOR_WORKSETS + 1);
const _: () = assert!(FORMAT_MINOR_DESIGN_OPTIONS == FORMAT_MINOR_VIEW_TEMPLATES + 1);
const _: () = assert!(FORMAT_MINOR_VIEW_FILTERS == FORMAT_MINOR_DESIGN_OPTIONS + 1);
const _: () = assert!(FORMAT_MINOR_GLOBAL_PARAMETERS == FORMAT_MINOR_VIEW_FILTERS + 1);
const _: () = assert!(FORMAT_MINOR_VIEW_FILTER_PARAMS == FORMAT_MINOR_GLOBAL_PARAMETERS + 1);
const _: () = assert!(FORMAT_MINOR_KEYNOTE_LIBRARY == FORMAT_MINOR_VIEW_FILTER_PARAMS + 1);
const _: () = assert!(FORMAT_MINOR_VIEW_TEMPLATE_DETAIL == FORMAT_MINOR_KEYNOTE_LIBRARY + 1);
const _: () = assert!(FORMAT_MINOR_VIEW_TEMPLATE_FILTERS == FORMAT_MINOR_VIEW_TEMPLATE_DETAIL + 1);
const _: () = assert!(FORMAT_MINOR_PROJECT_INFO == FORMAT_MINOR_VIEW_TEMPLATE_FILTERS + 1);
const _: () =
    assert!(FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE == FORMAT_MINOR_PROJECT_INFO + 1);
const _: () = assert!(
    FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE == FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE + 1
);
// The georeference table (117) follows the single-line attribute tier (116),
// the current plot style block (118) follows the georeference tier, the
// read-only dynamic-block parameter list (119) follows it, and the
// field-host location rows (120) are the newest tier.
const _: () = assert!(FORMAT_MINOR_GEOREFERENCE == FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE + 1);
const _: () = assert!(FORMAT_MINOR_CURRENT_PLOT_STYLE == FORMAT_MINOR_GEOREFERENCE + 1);
const _: () = assert!(FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS == FORMAT_MINOR_CURRENT_PLOT_STYLE + 1);
const _: () = assert!(FORMAT_MINOR_FIELD_HOSTS == FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS + 1);
const _: () = assert!(FORMAT_MINOR_DIMENSION_ARC_JOG == FORMAT_MINOR_FIELD_HOSTS + 1);
const _: () = assert!(FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS == 122);
const _: () =
    assert!(FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS == FORMAT_MINOR_DIMENSION_ARC_JOG + 1);
const _: () = assert!(FORMAT_MINOR_DIMENSION_TEXT_FORMAT == 123);
const _: () = assert!(
    FORMAT_MINOR_DIMENSION_TEXT_FORMAT == FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS + 1
);
const _: () = assert!(FORMAT_MINOR_DIMENSION_ASSOC == FORMAT_MINOR_DIMENSION_TEXT_FORMAT + 1);
const _: () = assert!(FORMAT_MINOR_FIELD_NESTED_CHILDREN == FORMAT_MINOR_DIMENSION_ASSOC + 1);
const _: () =
    assert!(FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT == FORMAT_MINOR_FIELD_NESTED_CHILDREN + 1);
const _: () =
    assert!(FORMAT_MINOR_DIMENSION_JOG_BREAK == FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT + 1);
const _: () = assert!(FORMAT_MINOR_DRAWING_VIEW_RECORDS == FORMAT_MINOR_DIMENSION_JOG_BREAK + 1);
const _: () =
    assert!(FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION == FORMAT_MINOR_DRAWING_VIEW_RECORDS + 1);
const _: () =
    assert!(FORMAT_MINOR_FIELD_OBJECT_REFS == FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION + 1);
const _: () = assert!(FORMAT_MINOR_DIMENSION_BREAK_SOURCES == FORMAT_MINOR_FIELD_OBJECT_REFS + 1);
const _: () = assert!(FORMAT_MINOR_CONSTRUCT_LINE == FORMAT_MINOR_DIMENSION_BREAK_SOURCES + 1);
const _: () = assert!(FORMAT_MINOR_BOM_TEMPLATES + 1 == FORMAT_MINOR_MATERIAL_TEXTURES);
const _: () = assert!(FORMAT_MINOR_DRAWING_BOM + 1 == FORMAT_MINOR_DRAWING_BOM_TEMPLATE);
const _: () = assert!(FORMAT_MINOR_FEATURE_HISTORY + 1 == FORMAT_MINOR_DRAWING_BOM);
const _: () = assert!(FORMAT_MINOR_MATES + 1 == FORMAT_MINOR_FEATURE_HISTORY);
const _: () = assert!(FORMAT_MINOR_CONSTRAINTS + 1 == FORMAT_MINOR_COORDINATE_DIMENSIONS);
const _: () = assert!(FORMAT_MINOR_COORDINATE_DIMENSIONS + 1 == FORMAT_MINOR_ENDPOINT_COORDINATES);
// The chain is a compile-time fact, not a convention: a future tier inserted in
// the middle cannot silently leave the constants out of order. `16` is an unused
// gap, so the top tiers are checked by explicit offsets.
const _: () = assert!(FORMAT_MINOR_BLOCK_ATTRIBUTES + 1 == FORMAT_MINOR_TEXT_MIRROR);
const _: () = assert!(FORMAT_MINOR_GROUPS == FORMAT_MINOR_BLOCK_ATTRIBUTES + 3);
const _: () = assert!(FORMAT_MINOR_NAMED_VIEWS == FORMAT_MINOR_BLOCK_ATTRIBUTES + 4);
const _: () = assert!(FORMAT_MINOR_MATERIALS == FORMAT_MINOR_NAMED_VIEWS + 1);
const _: () = assert!(FORMAT_MINOR_SCENES == FORMAT_MINOR_MATERIALS + 1);
const _: () = assert!(FORMAT_MINOR_SOFTEN == FORMAT_MINOR_SCENES + 1);
const _: () = assert!(FORMAT_MINOR_DISPLAY == FORMAT_MINOR_SOFTEN + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_TAGS == FORMAT_MINOR_DISPLAY + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_DISPLAY == FORMAT_MINOR_SCENE_TAGS + 1);
const _: () = assert!(FORMAT_MINOR_MATERIAL_FACES == FORMAT_MINOR_SCENE_DISPLAY + 1);
const _: () = assert!(FORMAT_MINOR_GUIDES == FORMAT_MINOR_MATERIAL_FACES + 1);
const _: () = assert!(FORMAT_MINOR_GUIDE_POINTS == FORMAT_MINOR_GUIDES + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_SOFTEN == FORMAT_MINOR_GUIDE_POINTS + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_SOFTEN_CLEARED == FORMAT_MINOR_SCENE_SOFTEN + 1);
const _: () = assert!(FORMAT_MINOR_GUIDE_STYLE == FORMAT_MINOR_SCENE_SOFTEN_CLEARED + 1);
const _: () = assert!(FORMAT_MINOR_SCENE_HIDDEN == FORMAT_MINOR_GUIDE_STYLE + 1);
const _: () = assert!(FORMAT_MINOR_SECTION == FORMAT_MINOR_SCENE_HIDDEN + 1);
const _: () = assert!(FORMAT_MINOR_CONSTRAINTS == FORMAT_MINOR_SECTION + 1);
const _: () = assert!(FORMAT_MINOR_APPLICATION_DOMAIN + 1 == FORMAT_MINOR_BLOCK_ATTRIBUTES);
const _: () = assert!(FORMAT_MINOR_VENDOR + 1 == FORMAT_MINOR_APPLICATION_DOMAIN);
const _: () = assert!(FORMAT_MINOR_RELATIONS + 1 == FORMAT_MINOR_VENDOR);
const _: () = assert!(FORMAT_MINOR_FEATURES + 1 == FORMAT_MINOR_RELATIONS);
const _: () = assert!(FORMAT_MINOR_EXPRESSIONS + 1 == FORMAT_MINOR_FEATURES);
const _: () = assert!(FORMAT_MINOR_PARAMS + 1 == FORMAT_MINOR_EXPRESSIONS);
const _: () = assert!(FORMAT_MINOR_BIM + 1 == FORMAT_MINOR_PARAMS);
const _: () = assert!(FORMAT_MINOR_BIM_ELEMENTS + 1 == FORMAT_MINOR_BIM);
const _: () = assert!(FORMAT_MINOR_RESOURCES + 1 == FORMAT_MINOR_BIM_ELEMENTS);
const _: () = assert!(FORMAT_MINOR_PLAIN + 1 == FORMAT_MINOR_RESOURCES);
/// The `manifest.format.minor` this document needs.
///
/// `has_bim` is [`DocumentSnapshot::has_bim`] — `cad-db` owns that predicate
/// (definitions table, relation table or any element `bim` block), so this crate
/// never names the element `bim` field or the relation table path. The resource
/// tier here is about archive entries and the header flag, both of which the
/// store already models.
pub(crate) fn document_minor(snapshot: &DocumentSnapshot) -> u32 {
    // Retained XLINE/RAY construct-line records (`construct` on a `cad:Element`
    // payload) are the newest tier (132): a pre-132 reader refuses the unknown
    // element key, so any document carrying a construct record is stamped here.
    // An ordinary document omits the key everywhere and keeps its lower minor.
    if snapshot.has_construct_line() {
        return FORMAT_MINOR_CONSTRUCT_LINE;
    }
    // Associative DIMBREAK gap sources (`sources` on a `cad:Dimension`
    // `breaks` row) are the newest tier (131): a pre-131 reader refuses the
    // unknown row key, so any document whose gaps record crossing sources is
    // stamped here. A static gap omits the key and keeps its lower minor.
    if snapshot.has_dimension_break_sources() {
        return FORMAT_MINOR_DIMENSION_BREAK_SOURCES;
    }
    // Resolved field object references (`object_refs` on a
    // `tables/fields.json` field object) are the newest tier (130): a pre-130
    // reader refuses the unknown key, so any document carrying a resolved
    // reference is stamped here. A field without references omits the key and
    // keeps its lower minor. (129 is the parallel view-detail lane.)
    if snapshot.has_field_object_refs() {
        return FORMAT_MINOR_FIELD_OBJECT_REFS;
    }
    // Persisted model-document detail/section view record keys are the newest
    // tier (129): a pre-129 reader refuses the unknown `kind`/`detail`/
    // `section` keys and would drop the detail/section parameters, so any
    // document whose records table carries one is stamped here. A table with
    // only base/projected rows keeps the lower minor-128 tier.
    if snapshot.has_drawing_view_detail_section_records() {
        return FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION;
    }
    // Persisted model-document source-view records are the next tier (128):
    // a pre-128 reader does not model `tables/drawing-view-records.json` and
    // would drop the recorded views, so any document carrying the table is
    // stamped here. A document without source views omits the table and keeps
    // its lower minor.
    if snapshot.has_drawing_view_records() {
        return FORMAT_MINOR_DRAWING_VIEW_RECORDS;
    }
    // The `DIMJOGLINE` jog / `DIMBREAK` break records on a `cad:Dimension`
    // payload are the next tier (127): a pre-127 reader refuses the unknown
    // `jog`/`breaks` keys (or would drop the jog/gaps), so any document carrying
    // one is stamped here. A dimension without decorations keeps its lower
    // minor.
    if snapshot.has_dimension_line_decorations() {
        return FORMAT_MINOR_DIMENSION_JOG_BREAK;
    }
    // DIMTOLJ/DIMFRAC inside the dimension text-format snapshot are the next tier (126):
    // `tolerance_vertical`/`fraction_format` keys inside `style.text_format`
    // (or would silently drop them and change the text layout), so any
    // document carrying either key is stamped here. A text-format object with
    // only the pre-126 fields keeps its minor-123 tier.
    if snapshot.has_dimension_text_format_layout() {
        return FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT;
    }
    // Nested child fields of a field row are the next tier (125): a pre-125
    // reader refuses the unknown `children` key on a `tables/fields.json`
    // field object, so any document carrying one is stamped here. A flat row
    // omits the key and keeps its lower minor (72/120).
    if snapshot.has_field_nested_children() {
        return FORMAT_MINOR_FIELD_NESTED_CHILDREN;
    }
    // Bounded associative dimensions are the newest tier (124; 123 is the
    // parallel dimension-text lane): a pre-124 reader refuses the unknown
    // `assoc` payload key, so any document carrying an associated dimension is
    // stamped here. An ordinary dimension keeps its lower minor.
    if snapshot.has_associative_dimension() {
        return FORMAT_MINOR_DIMENSION_ASSOC;
    }
    // The per-dimension text-format snapshot (tolerances/limits, alternate
    // units and angular formatting) is the newest tier (123): a pre-123 reader
    // refuses the unknown `style.text_format` key, so any document carrying one
    // is stamped here. An ordinary dimension keeps its lower minor.
    if snapshot.has_dimension_text_format() {
        return FORMAT_MINOR_DIMENSION_TEXT_FORMAT;
    }
    // Per-INSERT read-only dynamic-block parameters are the newest tier (122):
    // a pre-122 reader refuses the unknown element key, so any document
    // carrying the list is stamped here. An ordinary reference keeps its lower
    // minor.
    if snapshot.has_insert_dynamic_parameters() {
        return FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS;
    }
    // Arc-length / jogged large-radius dimension kinds are the newest tier
    // (121; 120 is owned by the parallel fields lane): a pre-121 reader has no
    // domain variant for the `arc_length` / `large_radial` definition kind and
    // would refuse the payload as an invalid document. Any document carrying
    // one is stamped here; an ordinary dimension keeps its lower minor.
    if snapshot.has_arc_jogged_dimension() {
        return FORMAT_MINOR_DIMENSION_ARC_JOG;
    }
    // Field rows hosted by an ATTDEF, a TABLE cell or an INSERT attribute value
    // are the newest tier (120): a pre-120 reader refuses the unknown `host`
    // row key, so any document carrying such a row is stamped here. Plain
    // TEXT/MTEXT entity-host rows omit the key and keep their lower minor.
    if snapshot.has_field_host_rows() {
        return FORMAT_MINOR_FIELD_HOSTS;
    }
    // Read-only dynamic-block parameters are the newest tier (119): a pre-119
    // reader refuses the unknown blocks-row key, so any document carrying the
    // list is stamped here. An ordinary block keeps its lower minor.
    if snapshot.has_dynamic_block_parameters() {
        return FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS;
    }
    // The current plot style header block is the newest tier (118): a pre-118
    // reader refuses the unknown `plot_style` header variable, so any document
    // carrying the key is stamped here. A document at the default
    // (color-dependent mode + ByLayer) writes no key and keeps its lower minor.
    if snapshot.has_current_plot_style() {
        return FORMAT_MINOR_CURRENT_PLOT_STYLE;
    }
    // The georeference table is the next tier (117): a pre-117 reader does
    // not model `tables/georeference.json` and would drop the saved
    // coordinate system. A document without the table keeps its lower minor.
    if snapshot.has_georeference() {
        return FORMAT_MINOR_GEOREFERENCE;
    }
    // Attribute single-line values are the next tier (116): a pre-116 reader
    // refuses the sparse `single_line_value` key, so any document carrying one
    // is stamped here. An ordinary attribute keeps the lower minor.
    if snapshot.has_attribute_single_line_value() {
        return FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE;
    }
    // Table row text angles and border line-type names are the next tier (115):
    // a pre-115 reader would ignore the row angle and drop the line type. A
    // table without either field keeps its lower minor.
    if snapshot.has_table_row_rotation() || snapshot.has_table_border_linetype() {
        return FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE;
    }
    // Project information is the newest tier (114): a pre-114 reader does not
    // model `tables/project-info.json` and would drop the saved project
    // information. A document without the table keeps its lower minor.
    if snapshot.has_project_info() {
        return FORMAT_MINOR_PROJECT_INFO;
    }
    // View-template active filters are the newest tier (113): a pre-113 reader
    // does not model `filters` in `tables/view-templates.json` rows and would
    // drop the saved filter list. Rows without the key keep their lower minor.
    if snapshot.has_view_template_filters() {
        return FORMAT_MINOR_VIEW_TEMPLATE_FILTERS;
    }
    // View-template detail levels are the next tier (112): a pre-112 reader
    // does not model `detail_level` in `tables/view-templates.json` rows and
    // would drop the saved detail level. Rows without the key keep their lower
    // minor (view templates stay 106).
    if snapshot.has_view_template_detail_level() {
        return FORMAT_MINOR_VIEW_TEMPLATE_DETAIL;
    }
    // The keynote library is the newest tier (111): a pre-111 reader does not
    // model `tables/keynote-library.json` and would drop the saved keynote
    // library. A document without the table keeps its lower minor.
    if snapshot.has_keynote_library() {
        return FORMAT_MINOR_KEYNOTE_LIBRARY;
    }
    // View-filter parameter conditions are the newest tier (110): a pre-110
    // reader does not model `parameter`/`value` rows in
    // `tables/view-filters.json` and would drop the condition (hiding too many
    // elements). Category-only view filters keep minor 108 below.
    if snapshot.has_view_filter_params() {
        return FORMAT_MINOR_VIEW_FILTER_PARAMS;
    }
    // Global parameters are the next tier (109): a pre-109 reader does not
    // model `tables/global-parameters.json` and would drop the saved global
    // parameters. A document without the table keeps its lower minor.
    if snapshot.has_global_parameters() {
        return FORMAT_MINOR_GLOBAL_PARAMETERS;
    }
    // View filters are the next tier (108): a pre-108 reader does not model
    // `tables/view-filters.json` and would drop the saved view filters. A
    // document without the table keeps its lower minor.
    if snapshot.has_view_filters() {
        return FORMAT_MINOR_VIEW_FILTERS;
    }
    // Design options are the newest tier (107): a pre-107 reader does not
    // model `tables/design-options.json` and would drop the design-option
    // configuration. A document without the table keeps its lower minor.
    if snapshot.has_design_options() {
        return FORMAT_MINOR_DESIGN_OPTIONS;
    }
    // View templates are the newest tier (106): a pre-106 reader does not model
    // `tables/view-templates.json` and would drop the saved view templates. A
    // document without the table keeps its lower minor.
    if snapshot.has_view_templates() {
        return FORMAT_MINOR_VIEW_TEMPLATES;
    }
    // Project worksets are the newest tier (105): a pre-105 reader does not
    // model `tables/worksets.json` and would drop the document's workset
    // configuration and its `SYNC` checkpoint. A document without the
    // table keeps its lower minor.
    if snapshot.has_worksets() {
        return FORMAT_MINOR_WORKSETS;
    }
    // An area color scheme is the newest tier (104): a pre-104 reader does
    // not model `tables/color-schemes.json` and would drop the document's
    // scheme, falling back to the fixed legend palette. A document without
    // the table keeps its lower minor.
    if snapshot.has_color_scheme() {
        return FORMAT_MINOR_COLOR_SCHEME;
    }
    // Project phase settings are the newest tier (103): a pre-103 reader does
    // not model `tables/phases.json` and would drop the document's active
    // phase and phase list. A document without the table keeps its lower
    // minor.
    if snapshot.has_phasing() {
        return FORMAT_MINOR_PHASING;
    }
    // Rebar cover settings are the newest tier (102): a pre-102 reader does
    // not model `tables/rebar-cover.json` and would drop the document's cover
    // setting. A document without the table keeps its lower minor.
    if snapshot.has_rebar_cover() {
        return FORMAT_MINOR_REBAR_COVER;
    }
    // Sweep feature-history twist settings are the newest tier (101): a
    // pre-101 reader cannot replay the sweep twist and would drop the keys or
    // guess the geometry. Legacy sweep rows without the keys and non-sweep
    // rows keep their lower minor.
    if snapshot.has_feature_history_sweep_settings() {
        return FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS;
    }
    // A loft feature-history row recording its open/closed mode is the newest
    // tier (100): a pre-100 reader cannot replay a loft base, so refuse instead
    // of dropping the flag or guessing the geometry. Legacy loft rows without
    // the key and non-loft rows keep their lower minor.
    if snapshot.has_feature_history_loft_closed() {
        return FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED;
    }
    // Persisted DRAWVIEW rotation rows are the newest tier (99): a pre-99
    // reader would drop the table and reopen the rotated view unrotated, so
    // refuse instead. A document without rotation records omits the table and
    // keeps its lower minor.
    if snapshot.has_drawing_view_rotations() {
        return FORMAT_MINOR_DRAWING_VIEW_ROTATIONS;
    }
    // A shell feature-history row recording its removed opening face is the
    // newest tier (98): a pre-98 rebuild replays the shell with the default +Z
    // opening and would silently produce wrong geometry. Rows without
    // `opening` (including default-opening shells) keep their lower minor.
    if snapshot.has_feature_history_shell_opening() {
        return FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING;
    }
    // A `pierce` row whose curve is an ELLIPSE is the newest tier (97): a
    // pre-97 reader solves the supporting XY ellipse without clamping the
    // sweep and can store the point off the ellipse arc segment. A `pierce`
    // row on LINE/CIRCLE keeps minor 89 and one on ARC takes minor 96.
    if snapshot.has_pierce_ellipse_constraint() {
        return FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT;
    }
    // A `pierce` row whose curve is an ARC is the newest tier below (96): a pre-96
    // reader solves the ARC's supporting circle without clamping the sweep and
    // can store the point off the arc segment. A `pierce` row on LINE/CIRCLE
    // keeps minor 89 and one on ELLIPSE takes minor 97.
    if snapshot.has_pierce_arc_constraint() {
        return FORMAT_MINOR_PIERCE_ARC;
    }
    // A `midpoint` row whose curve is an ARC is the newest tier (95): a
    // minor-94 reader maps midpoint only as a POINT with a LINE and refuses
    // the ARC target when it rebuilds the solve model instead of silently
    // dropping the relation. A `midpoint` row on a LINE keeps minor 87.
    if snapshot.has_midpoint_arc_constraint() {
        return FORMAT_MINOR_MIDPOINT_ARC;
    }
    // A `tangent` row whose curve is an ELLIPSE is the newest tier (94): a
    // minor-93 reader maps tangent only as a LINE with a CIRCLE/ARC and
    // refuses the ELLIPSE target when it rebuilds the solve model instead of
    // silently dropping the tangency. A `tangent` row on a CIRCLE/ARC keeps
    // minors 86/90.
    if snapshot.has_tangent_ellipse_constraint() {
        return FORMAT_MINOR_TANGENT_ELLIPSE;
    }
    // A `symmetric` row naming a CIRCLE/ARC is the next tier (93): a
    // minor-92 reader maps symmetric only as two POINTs or three LINEs and
    // would refuse or mis-solve the center/radius form instead of silently
    // dropping the relation. The two-POINT and three-LINE forms keep minors
    // 87 and 92.
    if snapshot.has_symmetric_radials_constraint() {
        return FORMAT_MINOR_SYMMETRIC_RADIALS;
    }
    // A `symmetric` row whose three entities are LINEs is the next tier
    // (92): a minor-91 reader maps symmetric only as two POINTs and one LINE
    // and would refuse or mis-solve the three-LINE form instead of silently
    // dropping the relation. The two-POINTs-and-one-LINE form keeps minor 87.
    if snapshot.has_symmetric_lines_constraint() {
        return FORMAT_MINOR_SYMMETRIC_LINES;
    }
    // A `tangent` row with a stored side in `value` is the newest tier (90):
    // a minor-89 reader refuses a `value` on a non-dimensional row in
    // `tables/constraints.json` instead of silently ignoring or dropping the
    // side. A legacy tangent row without a side keeps minor 86.
    if snapshot.has_tangent_side() {
        return FORMAT_MINOR_TANGENT_SIDE;
    }
    // A constraint row with the `pierce` kind (one POINT on one LINE, CIRCLE or
    // ARC; ARC rows take 96, ELLIPSE rows 97) is the newest tier (89): a
    // minor-88 reader refuses the unknown
    // `kind` token in `tables/constraints.json` instead of silently dropping
    // the point-on-curve relation. Every other constraint row keeps its lower
    // minor.
    if snapshot.has_pierce_constraint() {
        return FORMAT_MINOR_PIERCE_CONSTRAINT;
    }
    // A constraint row with the `fix` kind (and its `fixed` target array) is
    // the next tier (88): a minor-87 reader refuses both the unknown `kind`
    // token and the unknown `fixed` row key in `tables/constraints.json`
    // instead of silently dropping the locked geometry. Every other constraint
    // row keeps its lower minor.
    if snapshot.has_fix_constraint() {
        return FORMAT_MINOR_FIX_CONSTRAINT;
    }
    // A constraint row with the `midpoint` or `symmetric` kind is the newest
    // tier (87): a minor-86 reader refuses the unknown `kind` token in
    // `tables/constraints.json` instead of silently dropping the relation.
    // Every other constraint row keeps its lower minor.
    if snapshot.has_midpoint_constraint() || snapshot.has_symmetric_constraint() {
        return FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT;
    }
    // A constraint row with the `tangent` kind is the newest tier (86): a
    // minor-85 reader refuses the unknown `kind` token in
    // `tables/constraints.json` instead of silently dropping the relation.
    // Every other constraint row keeps its lower minor.
    if snapshot.has_tangent_constraint() {
        return FORMAT_MINOR_TANGENT_CONSTRAINT;
    }
    // A feature-history row with `symmetric: true` is the newest tier (85): a
    // minor-84 reader refuses the unknown row key instead of silently
    // replaying the feature as one-sided. One-sided rows keep minor 38.
    if snapshot.has_feature_extrude_symmetric() {
        return FORMAT_MINOR_EXTRUDE_SYMMETRIC;
    }
    // A revision row with a date or approver is the newest tier (84): a
    // minor-83 reader refuses the unknown `date`/`approved` row keys instead of
    // silently dropping them. Rows without details keep minor 80.
    if snapshot.has_revision_details() {
        return FORMAT_MINOR_REVISION_DETAILS;
    }
    // The symmetric mate kind is the newest tier (83): a minor-82 reader
    // refuses the unknown `symmetric` kind instead of silently dropping the
    // mirrored-face relation. Rows of every other kind keep their lower minor.
    if snapshot.has_mate_symmetric() {
        return FORMAT_MINOR_MATE_SYMMETRIC;
    }
    // Configuration descriptions are the newest tier (82): a minor-81 reader
    // refuses the unknown `description` row key instead of silently dropping the
    // configuration's description. The writer omits the key when empty, so an
    // ordinary document keeps its lower minor.
    if snapshot.has_config_descriptions() {
        return FORMAT_MINOR_CONFIG_DESCRIPTIONS;
    }
    // Construction geometry is the newest tier (81): a minor-80 reader would
    // drop the unknown `render_attributes.construction` key and redraw the
    // entity as an ordinary profile edge, so refuse instead. The writer omits
    // the key unless true, so ordinary documents keep their lower minor.
    if snapshot.has_construction_geometry() {
        return FORMAT_MINOR_CONSTRUCTION;
    }
    // Drawing revision rows are the newest tier (80): a minor-79 reader refuses
    // the unknown `tables/drawing-revisions.json` path instead of silently
    // dropping the document's revision history. The writer omits an empty
    // table, so documents without revisions keep their lower minor.
    if snapshot.has_drawing_revisions() {
        return FORMAT_MINOR_DRAWING_REVISIONS;
    }
    // The tangent mate kind is the newest tier (79): a minor-78 reader refuses
    // the unknown `tangent` kind instead of silently dropping the plane/cylinder
    // relation. Ordinary, flipped/lock-rotation and concentric rows keep their
    // lower minor.
    if snapshot.has_mate_tangent() {
        return FORMAT_MINOR_TANGENT_MATE;
    }
    // The concentric mate kind is the next tier (78): a minor-77 reader
    // refuses the unknown `concentric` kind instead of silently dropping the
    // axis relation. Ordinary mate rows (including flipped/lock_rotation ones)
    // keep their lower minor.
    if snapshot.has_mate_concentric() {
        return FORMAT_MINOR_CONCENTRIC_MATE;
    }
    // The mate alignment fields are the next tier (77): a minor-76 reader
    // refuses the unknown `flipped` row key or `lock_rotation` kind instead of
    // silently dropping the stored alignment. The writer omits `flipped` when
    // false and keeps ordinary mate kinds, so ordinary documents keep their
    // lower minor.
    if snapshot.has_mate_alignment() {
        return FORMAT_MINOR_MATE_ALIGNMENT;
    }
    // The Layer Settings file-settings keys are the newest tier (76): a minor-75
    // reader refuses the unknown file-settings keys instead of silently
    // dropping the stored layer evaluation/notification/retain/override values.
    // The writer omits each key at its default, so ordinary documents keep
    // their lower minor.
    if snapshot.has_layer_settings() {
        return FORMAT_MINOR_LAYER_SETTINGS;
    }
    // The page-setup name binding and named plot names share the next tier
    // (75): a minor-74 reader refuses the unknown plot-row/header-row keys
    // instead of silently dropping the binding or the device/style names. The
    // writer omits each key at its default, so ordinary documents keep their
    // lower minor.
    if snapshot.has_page_setup_binding() {
        return FORMAT_MINOR_PAGE_SETUP_BINDING;
    }
    // The external-reference path type is the newest tier: a minor-74 reader
    // refuses the unknown `path_type` row key instead of silently dropping the
    // saved path semantics. The writer omits the key when no row carries an
    // explicit path type, so legacy rows keep their lower minor.
    if snapshot.has_xref_path_type() {
        return FORMAT_MINOR_XREF_PATH_TYPE;
    }
    // The DimStyle Batch A3 stored-only fields are the newest tier: a minor-74
    // reader refuses the unknown row keys instead of silently dropping the
    // annotative, extension-line linetype and sub-unit values. The writer omits
    // each key at its default, so ordinary styles keep their lower minor.
    if snapshot.has_dim_style_a3() {
        return FORMAT_MINOR_DIM_STYLE_A3;
    }
    // Multi-line attribute definitions/values are the newest tier: a minor-73
    // reader refuses the unknown `multiple_lines` flag key instead of silently
    // collapsing the embedded MTEXT content to one line. The writer omits the
    // key at its default, so ordinary attributes keep their lower minor.
    if snapshot.has_attdef_multiline() {
        return FORMAT_MINOR_ATTRIBUTE_MULTILINE;
    }
    // The DimStyle Batch A2 stored-only fields are the newest tier: a minor-72
    // reader refuses the unknown row keys instead of silently dropping the
    // Alternate Units and Tolerances values. The writer omits each key at its
    // default, so ordinary styles keep their lower minor.
    if snapshot.has_dim_style_a2() {
        return FORMAT_MINOR_DIM_STYLE_A2;
    }
    // Dynamic text field hosts are the newest tier: a minor-71 reader refuses
    // the unknown `tables/fields.json` path instead of silently dropping the
    // field definitions and updating the host text as plain static text.
    if snapshot.has_fields() {
        return FORMAT_MINOR_FIELDS;
    }
    // The DimStyle Batch A1 stored-only fields are the newest tier: a minor-70
    // reader refuses the unknown row keys instead of silently dropping the
    // fixed-length/fill/fit/angular values. The writer omits each key at its
    // default, so ordinary styles keep their lower minor.
    if snapshot.has_dim_style_a1() {
        return FORMAT_MINOR_DIM_STYLE_A1;
    }
    // The extended MLEADERSTYLE row fields are the newest tier: a minor-69
    // reader refuses the unknown row keys instead of silently dropping the
    // stored leader/block/attachment values. The writer omits each key at its
    // default, so ordinary styles keep their lower minor.
    if snapshot.has_mleader_style_extended() {
        return FORMAT_MINOR_MLEADER_STYLE_EXTENDED;
    }
    // TableStyle direction / row format is the newest tier: a minor-68 reader
    // refuses the unknown style/row fields instead of returning the old row
    // order or dropping the row format. The writer omits each key at its
    // default, so ordinary tables keep their lower minor.
    if snapshot.has_table_style_fields() {
        return FORMAT_MINOR_TABLE_STYLE_FIELDS;
    }
    // Attribute text generation flags are the newest tier: a minor-67 reader
    // refuses the unknown `backwards`/`upside_down` text keys instead of
    // dropping them. The writer omits both at their default, so ordinary
    // attributes keep their lower minor.
    if snapshot.has_attribute_text_generation() {
        return FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION;
    }
    // Layout viewport on/off and the drawing-header MAXACTVP are the next tier:
    // a minor-66 reader refuses the unknown viewport key or header variable
    // instead of dropping the display state. The writer omits both keys at
    // their defaults, so ordinary documents keep their lower minor.
    if snapshot.has_viewport_p2() {
        return FORMAT_MINOR_LAYOUT_VIEWPORT_P2;
    }
    // Stored plot device/style names are the newest tier: a minor-65 reader
    // refuses the unknown plot-settings row fields instead of dropping them. The
    // writer omits both keys when absent, so ordinary page setups keep their
    // lower minor.
    if snapshot.has_plot_device_style() {
        return FORMAT_MINOR_PLOT_DEVICE_STYLE;
    }
    // Table cell data format / lock state is the next tier: a minor-64 reader
    // refuses the unknown cell fields instead of dropping them. The writer
    // omits both keys on a default cell, so ordinary tables keep their lower
    // minor.
    if snapshot.has_table_cell_format_state() {
        return FORMAT_MINOR_TABLE_CELL_FORMAT_STATE;
    }
    // Hatch boundary association is the newest tier: a minor-63 reader refuses
    // the unknown `assoc` hatch field instead of dropping the record. The writer
    // omits the key on a non-associative hatch, so ordinary hatches keep their
    // lower minor.
    if snapshot.has_hatch_assoc() {
        return FORMAT_MINOR_HATCH_ASSOC;
    }
    // Layout viewport objectification is the newest tier: a minor-62 reader
    // refuses the unknown viewport key instead of dropping the frame link or
    // the hide-plot flag.
    if snapshot.has_viewport_frames() {
        return FORMAT_MINOR_LAYOUT_VIEWPORT_FRAMES;
    }
    // A point cloud (element class or `pointcloud` resource kind) is the newest
    // tier: a minor-61 reader refuses the unknown class or resource token.
    if snapshot.has_point_cloud() {
        return FORMAT_MINOR_POINT_CLOUD;
    }
    // A named-view hidden snapshot is the next tier: a minor-60 reader refuses
    // the unknown `hidden` field rather than silently keeping the wrong
    // visibility when the view is restored.
    if snapshot.has_view_hidden() {
        return FORMAT_MINOR_VIEW_HIDDEN;
    }
    // The cast flag rides the minor-22 display record, so it decides before both
    // the material texture tier and the plain display tier: a pre-56 reader
    // refuses the flag rather than dropping the request.
    if snapshot.has_view_range() {
        return FORMAT_MINOR_VIEW_RANGE;
    }
    if snapshot.has_source_view_cameras() {
        return FORMAT_MINOR_SOURCE_VIEW_CAMERAS;
    }
    if snapshot.has_source_surfaces() {
        return FORMAT_MINOR_SOURCE_SURFACES;
    }
    if snapshot.has_kernel_record() {
        return FORMAT_MINOR_KERNEL_RECORD;
    }
    if snapshot.has_cast_shadows() {
        return FORMAT_MINOR_CAST_SHADOWS;
    }
    if snapshot.has_material_textures() {
        return FORMAT_MINOR_MATERIAL_TEXTURES;
    }
    if snapshot.has_bom_templates() {
        return FORMAT_MINOR_BOM_TEMPLATES;
    }
    if snapshot.has_weldment_symbols() {
        return FORMAT_MINOR_WELDMENT_SYMBOLS;
    }
    if snapshot.has_feature_rollback() && snapshot.feature_rollback_has_targets() {
        return FORMAT_MINOR_FEATURE_ROLLBACK_MULTI;
    }
    if snapshot.has_weldment_end_trim() {
        return FORMAT_MINOR_WELDMENT_END_TRIM;
    }
    if snapshot.has_drawing_bom_derived() {
        return FORMAT_MINOR_DRAWING_BOM_DERIVED;
    }
    if snapshot.has_weldment_cutlist() {
        return FORMAT_MINOR_WELDMENT_CUTLIST;
    }
    if snapshot.has_weldment_profiles() {
        return FORMAT_MINOR_WELDMENT_PROFILES;
    }
    if snapshot.has_weldment_welds() {
        return FORMAT_MINOR_WELDMENT_WELDS;
    }
    if snapshot.has_weldment_gussets() {
        return FORMAT_MINOR_WELDMENT_GUSSETS;
    }
    if snapshot.has_weldment_features() {
        return FORMAT_MINOR_WELDMENT_FEATURES;
    }
    if snapshot.has_weldment() {
        return FORMAT_MINOR_WELDMENT;
    }
    if snapshot.has_bom_rollup() {
        return FORMAT_MINOR_BOM_ROLLUP;
    }
    if snapshot.has_feature_rollback() {
        return FORMAT_MINOR_FEATURE_ROLLBACK;
    }
    if snapshot.has_drawing_bom_columns() {
        return FORMAT_MINOR_DRAWING_BOM_COLUMNS;
    }
    if snapshot.has_drawing_bom_template() {
        return FORMAT_MINOR_DRAWING_BOM_TEMPLATE;
    }
    if snapshot.has_drawing_bom() {
        return FORMAT_MINOR_DRAWING_BOM;
    }
    if snapshot.has_feature_history() {
        return FORMAT_MINOR_FEATURE_HISTORY;
    }
    if snapshot.has_mates() {
        return FORMAT_MINOR_MATES;
    }
    if snapshot.has_point_coordinate_dimensions() {
        return FORMAT_MINOR_POINT_COORDINATES;
    }
    // End-point coordinates are the next tier.
    if snapshot.has_endpoint_coordinate_dimensions() {
        return FORMAT_MINOR_ENDPOINT_COORDINATES;
    }
    // Axis/coordinate dimensions are the next tier: a minor-33 reader would
    // refuse the unknown row kinds rather than silently dropping the drive.
    if snapshot.has_coordinate_dimensions() {
        return FORMAT_MINOR_COORDINATE_DIMENSIONS;
    }
    // Persisted constraints are the next tier: a minor-32 reader refuses the
    // unknown `tables/constraints.json` path rather than dropping the graph.
    if snapshot.has_constraints() {
        return FORMAT_MINOR_CONSTRAINTS;
    }
    // A section plane (or a scene's section capture) is the next tier.
    if snapshot.has_sections() || snapshot.has_scene_section() {
        return FORMAT_MINOR_SECTION;
    }
    // Scene hidden snapshots are the next tier: a minor-30 reader would refuse
    // the unknown `hidden` key rather than restore the wrong hidden state.
    if snapshot.has_scene_hidden() {
        return FORMAT_MINOR_SCENE_HIDDEN;
    }
    // A guide style row is the next tier: a minor-29 reader would refuse the
    // unknown `style` row rather than draw guides with the wrong colour/dash.
    if snapshot.has_guide_style() {
        return FORMAT_MINOR_GUIDE_STYLE;
    }
    // Scene soften-clear lists are the next tier: a minor-28 reader would
    // refuse the unknown `soften_cleared` key rather than leave a stale soften.
    if snapshot.has_scene_soften_cleared() {
        return FORMAT_MINOR_SCENE_SOFTEN_CLEARED;
    }
    // Explicit soften snapshots are the next tier: a minor-27 reader would refuse
    // the unknown `soften` row key rather than drop the snapshot.
    if snapshot.has_scene_soften() {
        return FORMAT_MINOR_SCENE_SOFTEN;
    }
    // Guide point markers are the next tier: a minor-26 reader would refuse the
    // point row shape rather than drop the marker.
    if snapshot.has_guide_points() {
        return FORMAT_MINOR_GUIDE_POINTS;
    }
    // Construction guides are the next tier: a minor-25 reader would refuse
    // the `tables/guides.json` path rather than drop the guides.
    if snapshot.has_guides() {
        return FORMAT_MINOR_GUIDES;
    }
    // Per-face paints are the next tier: a minor-24 reader would refuse the
    // unknown `faces` key rather than drop the face paint.
    if snapshot.has_face_materials() {
        return FORMAT_MINOR_MATERIAL_FACES;
    }
    // Scene display snapshots are the next tier: a minor-23 reader would
    // refuse the unknown `display` row key rather than restore the wrong sun/fog.
    if snapshot.has_scene_display() {
        return FORMAT_MINOR_SCENE_DISPLAY;
    }
    // Tag snapshots are the next tier: a minor-22 reader would refuse the
    // unknown `tags` row key rather than restore the wrong visibility.
    if snapshot.has_scene_tags() {
        return FORMAT_MINOR_SCENE_TAGS;
    }
    // Display settings are the next tier.
    if snapshot.has_display_settings() {
        return FORMAT_MINOR_DISPLAY;
    }
    // Soften is the next tier: a minor-20 reader refuses the unknown
    // `render_attributes.soften` key rather than drawing hard edges.
    if snapshot.has_soften() {
        return FORMAT_MINOR_SOFTEN;
    }
    // Scenes come next: a minor-19 reader refuses the `tables/scenes.json`
    // path rather than dropping the scenes.
    if snapshot.has_scenes() {
        return FORMAT_MINOR_SCENES;
    }
    // Materials come next: a minor-18 reader refuses `tables/materials.json`
    // rather than dropping the paint.
    if snapshot.has_materials() {
        return FORMAT_MINOR_MATERIALS;
    }
    // Named views are the next tier and can coexist with any other feature, so
    // they decide next: a minor-17 reader refuses the `tables/views.json` path
    // (`unsupported_minor`) rather than dropping the user's saved views.
    if snapshot.has_named_views() {
        return FORMAT_MINOR_NAMED_VIEWS;
    }
    // Groups are the newest tier and can coexist with every other feature
    // (including block attributes and a named interface domain), so they decide
    // first: a pre-17 reader refuses an unknown table path rather than dropping
    // the group rows.
    if snapshot.has_groups() {
        return FORMAT_MINOR_GROUPS;
    }
    // The glyph-mirror flag is element-payload data and can coexist with every
    // other feature, so it decides next: a minor-14 reader refuses the unknown
    // `cad:Text.mirrored` key, and a document that also has block attributes
    // must still be stamped 15.
    if snapshot.has_mirrored_text() {
        return FORMAT_MINOR_TEXT_MIRROR;
    }
    // Block attributes are the next newest tier and can coexist with any other
    // feature (including a named interface domain), so they decide next: a
    // minor-13 reader would refuse the `cad:AttributeDefinition` class or the
    // insert `attributes` array, and a domain-bearing document would otherwise
    // be stamped 13 and lose them on the reader side.
    if snapshot.has_block_attributes() {
        return FORMAT_MINOR_BLOCK_ATTRIBUTES;
    }
    // A named interface domain is a `document.json` scalar: a minor-12 reader
    // would refuse the unknown header key, so it decides before every
    // table-based tier.
    if snapshot.header.application_domain.is_some() {
        return FORMAT_MINOR_APPLICATION_DOMAIN;
    }
    // The vendor tier is about a host-owned table only: no geometry, no element
    // block. An empty (or absent) table is not a vendor document, so an ordinary
    // `.ymodel` never pays the minor-12 gate.
    if snapshot
        .tables
        .get(TableKind::Vendor)
        .is_some_and(|rows| !rows.is_empty())
    {
        return FORMAT_MINOR_VENDOR;
    }
    if snapshot.has_relations() {
        return FORMAT_MINOR_RELATIONS;
    }
    if snapshot.has_features() {
        return FORMAT_MINOR_FEATURES;
    }
    // P1 expression tags need their own tier: a minor-8 reader would refuse the
    // unknown tag as a malformed document instead of `unsupported_minor`. The
    // configuration table shares the tier (both landed in P1).
    if snapshot.has_p1_params() || snapshot.has_configurations() {
        return FORMAT_MINOR_EXPRESSIONS;
    }
    // Parameters are the newest P0 tier and imply nothing about BIM: a document
    // may carry both, and minor 8 is the only level that models the table and
    // the element `params` block.
    if snapshot.has_params() {
        return FORMAT_MINOR_PARAMS;
    }
    if snapshot.has_bim() {
        return FORMAT_MINOR_BIM;
    }
    // The resource tier: a payload, the mapping table (**even an empty one**), or
    // the self-containment flag in `document.json`. The table, not the payload
    // count, decides — the writer emits `tables/resources.json` whenever the
    // snapshot holds it, and a minor-4 reader refuses a table path it does not
    // model.
    let has_resource_table = snapshot.tables.get(TableKind::Resources).is_some();
    if snapshot.header.embed_resources || !snapshot.resources.is_empty() || has_resource_table {
        return FORMAT_MINOR_RESOURCES;
    }
    FORMAT_MINOR_PLAIN
}
