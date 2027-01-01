// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
//! Archive parse and version gate for `.ymodel` bytes, kept in its own module
//! so `max_entry_bytes.rs` stays inside the code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{
    FORMAT_MINOR_ATTRIBUTE_MULTILINE, FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION,
    FORMAT_MINOR_CAST_SHADOWS, FORMAT_MINOR_CONCENTRIC_MATE, FORMAT_MINOR_CONFIG_DESCRIPTIONS,
    FORMAT_MINOR_CONSTRUCTION, FORMAT_MINOR_DIM_STYLE_A1, FORMAT_MINOR_DIM_STYLE_A2,
    FORMAT_MINOR_DIM_STYLE_A3, FORMAT_MINOR_DRAWING_REVISIONS, FORMAT_MINOR_EXTRUDE_SYMMETRIC,
    FORMAT_MINOR_FIELDS, FORMAT_MINOR_FIELD_HOSTS, FORMAT_MINOR_FIX_CONSTRAINT,
    FORMAT_MINOR_LAYER_SETTINGS, FORMAT_MINOR_LAYOUT_VIEWPORT_P2, FORMAT_MINOR_MATERIAL_TEXTURES,
    FORMAT_MINOR_MATE_ALIGNMENT, FORMAT_MINOR_MATE_SYMMETRIC,
    FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT, FORMAT_MINOR_MLEADER_STYLE_EXTENDED,
    FORMAT_MINOR_PAGE_SETUP_BINDING, FORMAT_MINOR_PIERCE_CONSTRAINT,
    FORMAT_MINOR_PLOT_DEVICE_STYLE, FORMAT_MINOR_REVISION_DETAILS, FORMAT_MINOR_SYMMETRIC_LINES,
    FORMAT_MINOR_SYMMETRIC_RADIALS, FORMAT_MINOR_TABLE_CELL_FORMAT_STATE,
    FORMAT_MINOR_TABLE_STYLE_FIELDS, FORMAT_MINOR_TANGENT_CONSTRAINT, FORMAT_MINOR_TANGENT_ELLIPSE,
    FORMAT_MINOR_TANGENT_MATE, FORMAT_MINOR_TANGENT_SIDE, FORMAT_MINOR_XREF_PATH_TYPE,
};

/// Parse `bytes` into a snapshot.
pub(crate) fn parse(bytes: &[u8]) -> Result<Parsed, StoreError> {
    let mut archive = open(bytes)?;

    // 1. The manifest, then the version gate — before anything else is read. The
    // gate only needs `format.{read,write,minor}`, so it runs on a probe of the
    // decoded JSON: an archive with a different entry codec is refused as an
    // unsupported version, not as a malformed manifest.
    let manifest = {
        let raw = read_all(&mut archive, MANIFEST_ENTRY)?;
        let value: Value =
            serde_json::from_slice(&raw).map_err(|error| malformed(MANIFEST_ENTRY, error))?;
        let format = probe_format(&value)?;
        gate(&format)?;
        Manifest::from_json_value(&value)?
    };

    // 2. Structural checks that need only the central directory.
    let names = entry_names(&mut archive)?;
    check_listed_entries(&mut archive, &manifest)?;
    let foreign_entries = foreign_entries(&names, &manifest);
    check_known_entries(&manifest)?;

    // 3. Decode what this build models.
    let header = parse_header(&mut archive, &manifest)?;
    parse_classes(&mut archive, &manifest)?;
    let models = parse_models(&mut archive, &manifest)?;
    let tables = parse_tables(&mut archive, &manifest)?;
    let (resources, resource_names, resource_sources) =
        parse_resources(&mut archive, &manifest, &tables)?;
    let textures = parse_textures(&mut archive, &manifest)?;
    let (shards, shard_paths) = parse_shards(&mut archive, &manifest, &models)?;
    check_shard_map(&manifest, &shard_paths)?;
    let manifest_summary = manifest.summary(foreign_entries);
    let snapshot = DocumentSnapshot {
        header,
        // D2: the archive's saved revision seeds the in-memory revision, so
        // an edited-then-reopened document does not satisfy the L0 predicate.
        revision: Revision(manifest.saved_revision),
        models,
        shards,
        tables,
        textures,
        resources,
        resource_names,
        resource_sources,
    };
    // Retained XLINE/RAY construct-line records (`construct` on a `cad:Element`
    // payload) are the newest tier (132): a pre-132 reader refuses the unknown
    // element key and would drop the true base/direction semantics. Refuse
    // first so any lower-minor archive carrying one reports the 132 tier.
    super::construct_line_gate::reject_construct_line_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Associative DIMBREAK gap sources (`sources` on a `cad:Dimension` `breaks`
    // row) are the newest tier (131): a pre-131 reader refuses the unknown row
    // key and would drop the source link. Refuse first so any lower-minor
    // archive carrying one reports the minor-131 tier.
    super::dimension_break_sources_gate::reject_dimension_break_sources_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Resolved field object references (`object_refs` on a `tables/fields.json`
    // field object) are the newest tier (130): a pre-130 reader refuses the unknown key and would drop the
    // referenced-object targets. Refuse first so any lower-minor archive
    // carrying one reports the minor-130 tier.
    super::field_object_refs_gate::reject_field_object_refs_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Persisted model-document detail/section view record keys are the newest
    // tier (129): a pre-129 reader refuses the unknown `kind`/`detail`/
    // `section` keys and would drop the detail/section parameters. Checked
    // before the minor-128 table gate so a lower-minor archive carrying one
    // reports the 129 tier.
    super::drawing_view_detail_section_gate::reject_view_detail_section_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Persisted model-document source-view records are the next tier (128):
    // a pre-128 reader does not model `tables/drawing-view-records.json` and
    // would silently drop the `VIEWBASE`/`VIEWPROJ` records. Refuse instead
    // (ADR-0037 D11/D13).
    super::drawing_view_records_gate::reject_view_records_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // The dimension line decorations (`jog`/`breaks` on a `cad:Dimension`
    // payload) are the next tier (127): a pre-127 reader refuses the unknown
    // keys and would drop the jog symbol / break gaps if kept. Refuse first so
    // any pre-127 archive carrying either key reports the minor-127 tier.
    super::dimension_jog_break_gate::reject_dimension_jog_break_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // The tolerance-stack alignment and fraction format inside the dimension
    // text-format snapshot are the next tier (126): a pre-126 reader refuses
    // the unknown `tolerance_vertical`/`fraction_format` keys and would lay the
    // text out differently if dropped. Checked before the 123 gate because the
    // keys live inside `style.text_format`.
    super::dimension_text_format_gate::reject_dimension_text_format_layout_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Nested child fields of a field row are the next tier (125): a pre-125
    // reader refuses the unknown `children` key on a `tables/fields.json`
    // field object, and dropping it would lose an `AcExpr` formula's operands.
    super::field_nested_children_gate::reject_field_nested_children_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Bounded associative dimensions are the next tier (124): a pre-124 reader
    // refuses the unknown `cad:Dimension.assoc` key, so keeping it would drop
    // the association on resave. Refuse so any pre-124 archive carrying the key
    // reports the minor-124 tier.
    super::dimension_assoc_gate::reject_dimension_assoc_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // The per-dimension text-format snapshot (tolerances/limits, alternate
    // units, angular formatting) is the newest tier (123): a pre-123 reader
    // refuses the unknown `style.text_format` key, so refuse first so any
    // lower-minor archive carrying one reports the minor-123 tier.
    super::dimension_text_format_gate::reject_dimension_text_format_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Per-INSERT read-only dynamic-block parameters are the newest tier (122):
    // a pre-122 reader refuses the unknown element key, so keeping the list
    // would drop the instance values on resave. Refuse first so any pre-122
    // archive carrying the key reports the minor-122 tier.
    super::dynamic_block_instance_parameters_gate::reject_dynamic_block_instance_parameters_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // Arc-length / jogged large-radius dimension kinds are the newest tier
    // (121; 120 is owned by the parallel fields lane): a pre-121 reader has no
    // `DimensionKind` variant for either kind and would decode the payload as
    // an invalid document instead of `unsupported_minor`. Refuse first so any
    // pre-121 archive carrying one reports the minor-121 tier.
    super::dimension_arc_jog_gate::reject_dimension_arc_jog_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a read-only dynamic-block parameter list
    // came from a writer that did not model the blocks-row key: keeping it
    // would drop the imported descriptors on resave. Refuse first so any
    // pre-119 archive carrying the key reports the minor-119 tier.
    super::dynamic_block_parameters_gate::reject_dynamic_block_parameters_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying the current plot style block came from a
    // writer that did not model the header key: keeping it would lose the
    // stored `$PSTYLEMODE` / `$CEPSNTYPE` selection. Refuse a pre-118 archive
    // carrying the key.
    super::current_plot_style_gate::reject_current_plot_style_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a georeference came from a writer that
    // did not model `tables/georeference.json`: keeping it would lose the
    // saved coordinate system. Refuse a pre-117 archive carrying the table.
    super::georeference_gate::reject_georeference_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying an attribute single-line value came from a
    // writer that did not model the sparse key: keeping it would lose the
    // DXF group-1 single-line value. Refuse first so any pre-116 archive
    // carrying the key reports the minor-116 tier.
    super::table_attribute_fidelity_gate::reject_attribute_single_line_value_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a table row text angle or border line-type
    // name came from a writer that did not model the fields: keeping it would
    // ignore the row angle and drop the line type. Refuse first so any pre-115
    // archive carrying them reports the minor-115 tier.
    super::table_attribute_fidelity_gate::reject_table_fidelity_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying project information came from a writer
    // that did not model the table: keeping it would reopen without the
    // project name/number/client/address/status/issue date/author. Refuse
    // first so any pre-114 archive carrying the table reports the minor-114
    // tier.
    super::project_info_gate::reject_project_info_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying view-rotation rows came from a writer that
    // did not model the table: keeping it would silently drop the persisted
    // DRAWVIEW rotations, and dropping it would reopen the view unrotated.
    // Refuse instead (ADR-0037 D11/D13).
    super::drawing_view_rotations_gate::reject_view_rotations_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying rebar cover settings came from a writer
    // that did not model the table: keeping it would reopen without the
    // document's cover setting. Refuse instead (ADR-0037 D11/D13).
    super::rebar_cover_gate::reject_rebar_cover_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying project phase settings came from a writer
    // that did not model the table: keeping it would reopen without the active
    // phase and phase list. Refuse instead (ADR-0037 D11/D13).
    super::phasing_gate::reject_phasing_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying an area color scheme came from a writer
    // that did not model the table: keeping it would reopen without the
    // document's scheme (and fall back to the fixed legend palette). Refuse
    // instead (ADR-0037 D11/D13).
    super::color_scheme_gate::reject_color_scheme_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying project worksets came from a writer that
    // did not model the table: keeping it would reopen without the workset
    // configuration or its `SYNC`/`RELOADLATEST` checkpoint. Refuse instead
    // (ADR-0037 D11/D13).
    super::worksets_gate::reject_worksets_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying view-template active filters came from a
    // writer that did not model the key: keeping it would reopen without the
    // saved active view-filter list. Refuse first so any pre-113 archive
    // carrying the key reports the minor-113 tier, even when it also predates
    // the detail-level key.
    // Refuse instead (ADR-0037 D11/D13).
    super::view_templates_gate::reject_view_template_filters_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a view-template detail level came from a
    // writer that did not model the key: keeping it would reopen without the
    // saved detail level. Refuse first so any pre-112 archive carrying the key
    // reports the minor-112 tier, even when it also predates the table itself.
    // Refuse instead (ADR-0037 D11/D13).
    super::view_templates_gate::reject_view_template_detail_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying view templates came from a writer that did
    // not model the table: keeping it would reopen without the saved templates.
    // Refuse instead (ADR-0037 D11/D13).
    super::view_templates_gate::reject_view_templates_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying design options came from a writer that did
    // not model the table: keeping it would reopen without the saved design
    // options and assignments. Refuse instead (ADR-0037 D11/D13).
    super::design_options_gate::reject_design_options_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying view-filter parameter conditions came from
    // a writer that did not model them: keeping it would drop the condition and
    // hide too many elements. Refuse instead (ADR-0037 D11/D13).
    super::view_filters_gate::reject_view_filter_params_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying view filters came from a writer that did
    // not model the table: keeping it would reopen without the saved view
    // filters. Refuse instead (ADR-0037 D11/D13).
    super::view_filters_gate::reject_view_filters_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive carrying global parameters came from a writer that
    // did not model the table: keeping it would reopen without the saved global
    // parameters. Refuse instead (ADR-0037 D11/D13).
    super::global_parameters_gate::reject_global_parameters_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a keynote library came from a writer that
    // did not model the table: keeping it would reopen without the saved
    // annotation key/text library. Refuse instead (ADR-0037 D11/D13).
    super::keynote_library_gate::reject_keynote_library_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive that asks for cast shadows came from a writer that
    // did not model the flag: keeping it would silently accept a document no
    // reader of that minor could have produced, and dropping it would lose the
    // request. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_CAST_SHADOWS && snapshot.has_cast_shadows() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but the display record asks for cast \
                 shadows, a flag that only minor {FORMAT_MINOR_CAST_SHADOWS} models; refusing \
                 rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries `tables/fields.json` came from a
    // writer that did not model field hosts: keeping it would make a pre-72
    // reader treat the template-and-field table as unknown data, and dropping
    // it would lose the field definitions. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_FIELDS && snapshot.has_fields() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but it carries field host rows in \
                 tables/fields.json that only minor {FORMAT_MINOR_FIELDS} models; refusing \
                 rather than silently keeping or dropping them",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries a field row hosted by a TABLE cell or
    // an INSERT attribute value came from a writer that did not model those
    // host locations: a pre-120 reader refuses the unknown `host` row key, and
    // dropping it would lose the field definitions. Refuse instead.
    if manifest.format.minor < FORMAT_MINOR_FIELD_HOSTS && snapshot.has_field_host_rows() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but it carries field rows hosted by a TABLE \
                 cell or an INSERT attribute value in tables/fields.json that only minor \
                 {FORMAT_MINOR_FIELD_HOSTS} models; refusing rather than silently keeping or \
                 dropping them",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries a material `texture` row came from a
    // writer that did not model the field: keeping it would silently accept a
    // document no reader of that minor could have produced, and dropping it
    // would lose data. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_MATERIAL_TEXTURES && snapshot.has_material_textures() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a material row carries a `texture` \
                 field that only minor {FORMAT_MINOR_MATERIAL_TEXTURES} models; refusing \
                 rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose table cells carry a `format` or `state` field
    // came from a writer that did not model them: keeping them would silently
    // accept a document no reader of that minor could have produced, and
    // dropping them would lose the data format or the lock state. Refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_TABLE_CELL_FORMAT_STATE
        && snapshot.has_table_cell_format_state()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a table cell carries a `format` or \
                 `state` field that only minor {FORMAT_MINOR_TABLE_CELL_FORMAT_STATE} models; \
                 refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose plot-settings row carries a `device_name` or
    // `plot_style_sheet` came from a writer that did not model them: keeping
    // them would silently accept a document no reader of that minor could have
    // produced, and dropping them would lose the stored names. Refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_PLOT_DEVICE_STYLE && snapshot.has_plot_device_style() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a plot-settings row carries a \
                 `device_name` or `plot_style_sheet` field that only minor \
                 {FORMAT_MINOR_PLOT_DEVICE_STYLE} models; refusing rather than silently \
                 keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries a layout viewport `off` flag or a
    // drawing header `maxactvp` value came from a writer that did not model
    // them: keeping them would silently accept a document no reader of that
    // minor could have produced, and dropping them would lose the display
    // state. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_LAYOUT_VIEWPORT_P2 && snapshot.has_viewport_p2() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but it carries a layout viewport `off` flag \
                 or a drawing header `maxactvp` value that only minor \
                 {FORMAT_MINOR_LAYOUT_VIEWPORT_P2} models; refusing rather than silently \
                 keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose table style carries a `direction` or a
    // row-level `format` came from a writer that did not model them: keeping
    // them would silently accept a document no reader of that minor could have
    // produced (and draw/label the row order or format wrong), while dropping
    // them would lose the data. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_DIM_STYLE_A1 && snapshot.has_dim_style_a1() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a dimension style row carries a \
                 Batch A1 stored-only field that only minor {FORMAT_MINOR_DIM_STYLE_A1} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    if manifest.format.minor < FORMAT_MINOR_DIM_STYLE_A2 && snapshot.has_dim_style_a2() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a dimension style row carries a \
                 Batch A2 stored-only field that only minor {FORMAT_MINOR_DIM_STYLE_A2} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries a Batch A3 DIMSTYLE field came from a
    // writer that did not model it: keeping it would accept a document no
    // reader of that minor could have produced, and dropping it would lose the
    // annotative / extension-line linetype / sub-unit value. Refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_DIM_STYLE_A3 && snapshot.has_dim_style_a3() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a dimension style row carries a \
                 Batch A3 stored-only field that only minor {FORMAT_MINOR_DIM_STYLE_A3} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries a layout→named-setup binding or a
    // captured device/style name on a named page-setup row came from a writer
    // that did not model it: keeping it would accept a document no reader of
    // that minor could have produced, and dropping it would lose the binding or
    // the stored names. Refuse instead (ADR-0037 D11/D13).
    // A lower-minor archive whose `file_settings` block carries one of the four
    // Layer Settings keys came from a writer that did not model them: keeping
    // them would silently accept a document no reader of that minor could have
    // produced, and dropping them would lose the stored layer settings. Refuse
    // instead (ADR-0037 D11/D13).
    // A lower-minor archive whose mates table carries the `tangent` kind came
    // from a writer that did not model it: keeping it would accept a document
    // no reader of that minor could have produced, and dropping it would lose
    // the cylinder/plane tangent relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_TANGENT_MATE && snapshot.has_mate_tangent() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a mate row uses the `tangent` kind \
                 that only minor {FORMAT_MINOR_TANGENT_MATE} models; refusing rather than \
                 silently keeping or dropping the tangent relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose mates table carries the `symmetric` kind came
    // from a writer that did not model it: keeping it would accept a document
    // no reader of that minor could have produced, and dropping it would lose
    // the mirrored-face relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_MATE_SYMMETRIC && snapshot.has_mate_symmetric() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a mate row uses the `symmetric` kind \
                 that only minor {FORMAT_MINOR_MATE_SYMMETRIC} models; refusing rather than \
                 silently keeping or dropping the symmetric relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive carrying a configuration description came from a
    // writer that stamped a higher minor than it understood. Accepting it would
    // silently drop the description, so refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_CONFIG_DESCRIPTIONS
        && snapshot.has_config_descriptions()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a configuration row carries a \
                 description in tables/configurations.json that only minor \
                 {FORMAT_MINOR_CONFIG_DESCRIPTIONS} models; refusing rather than silently \
                 dropping the configuration description",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive carrying a construction-geometry marker came from
    // a writer that stamped a higher minor than it understood. Accepting it
    // would silently drop the marker and treat a construction edge as a real
    // profile edge, so refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_CONSTRUCTION && snapshot.has_construction_geometry() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but an element carries \
                 render_attributes.construction that only minor {FORMAT_MINOR_CONSTRUCTION} \
                 models; refusing rather than silently dropping the construction marker",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive carrying a feature-history `symmetric` flag came
    // from a writer that stamped a higher minor than it understood. Accepting
    // it would silently replay a mid-plane extrusion as one-sided, so refuse
    // instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_EXTRUDE_SYMMETRIC
        && snapshot.has_feature_extrude_symmetric()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but an applied feature-history row in \
                 tables/feature-history.json carries `symmetric: true` that only minor \
                 {FORMAT_MINOR_EXTRUDE_SYMMETRIC} models; refusing rather than silently \
                 replaying the mid-plane feature as one-sided",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive carrying a shell history row's `opening` face came
    // from a writer that stamped a higher minor than it understood. Accepting it
    // would silently rebuild the shell with the default `+Z` opening, so refuse
    // instead (ADR-0037 D11/D13).
    super::feature_history_opening_gate::reject_shell_opening_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a loft row's `loft_closed` flag came from a
    // writer that stamped a higher minor than it understood. Accepting it would
    // silently drop the loft mode (or guess open/closed), so refuse instead
    // (ADR-0037 D11/D13).
    super::feature_history_loft_closed_gate::reject_loft_closed_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive carrying a sweep row's `sweep_twist` or
    // `sweep_twist_law` setting came from a writer that stamped a higher minor
    // than it understood. Accepting it would silently drop the twist settings
    // or guess the geometry, so refuse instead (ADR-0037 D11/D13).
    super::feature_history_sweep_settings_gate::reject_sweep_settings_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive whose `symmetric` constraint row names three
    // LINEs came from a writer that did not model the mirrored-line form:
    // keeping it would let a pre-92 reader refuse or mis-solve the three-LINE
    // row (its mapping only accepts two POINTs and one LINE), and dropping the
    // row would silently lose the relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_SYMMETRIC_LINES
        && snapshot.has_symmetric_lines_constraint()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a `symmetric` constraint row in \
                 tables/constraints.json names three LINEs that only minor \
                 {FORMAT_MINOR_SYMMETRIC_LINES} models; refusing rather than silently keeping \
                 or dropping the mirrored-line relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose `pierce` constraint row names an ELLIPSE is
    // refused first, before the minor-96 pierce-arc gate: the ellipse arc
    // segment tier (97) supersedes the supporting-ellipse tier (91).
    super::pierce_ellipse_segment_gate::reject_pierce_ellipse_segment_below_minor(
        manifest.format.minor,
        &snapshot,
    )?;
    // A lower-minor archive whose `pierce` constraint row names an ARC is
    // refused first, before the minor-95 midpoint gate.
    super::pierce_arc_gate::reject_pierce_arc_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive whose `midpoint` constraint row names an ARC is
    // refused before the older tangent-ellipse gate.
    super::midpoint_arc_gate::reject_midpoint_arc_below_minor(manifest.format.minor, &snapshot)?;
    // A lower-minor archive whose `tangent` constraint row names an ELLIPSE
    // came from a writer that did not model line-ellipse tangency: keeping it
    // would let a pre-94 reader hit the ELLIPSE target when the graph is
    // re-solved, and dropping the row would silently lose the relation. Refuse
    // instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_TANGENT_ELLIPSE
        && snapshot.has_tangent_ellipse_constraint()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a `tangent` constraint row in \
                 tables/constraints.json targets an ELLIPSE that only minor \
                 {FORMAT_MINOR_TANGENT_ELLIPSE} models; refusing rather than silently keeping \
                 or dropping the line-ellipse tangency relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose `symmetric` constraint row names a
    // CIRCLE/ARC came from a writer that did not model the center/radius form:
    // keeping it would let a pre-93 reader refuse or mis-solve the row (its
    // mapping only covers two POINTs or three LINEs), and dropping the row
    // would silently lose the relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_SYMMETRIC_RADIALS
        && snapshot.has_symmetric_radials_constraint()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a `symmetric` constraint row in \
                 tables/constraints.json names a CIRCLE/ARC that only minor \
                 {FORMAT_MINOR_SYMMETRIC_RADIALS} models; refusing rather than silently keeping \
                 or dropping the mirrored-center/radius relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose `tangent` constraint row stores a side in
    // `value` came from a writer that did not model it: keeping it would accept
    // a document no reader of that minor could have produced (the pre-90 domain
    // validation refuses a `value` on a non-dimensional row), and dropping the
    // value would silently reset the side. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_TANGENT_SIDE && snapshot.has_tangent_side() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a `tangent` constraint row in \
                 tables/constraints.json stores its side in `value` that only minor \
                 {FORMAT_MINOR_TANGENT_SIDE} models; refusing rather than silently \
                 keeping or dropping the tangency side",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose constraint table carries a `pierce` row came
    // from a writer that did not model it: keeping it would accept a document
    // no reader of that minor could have produced, and dropping it would lose
    // the point-on-curve relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_PIERCE_CONSTRAINT && snapshot.has_pierce_constraint() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a constraint row in \
                 tables/constraints.json uses the `pierce` kind that only minor \
                 {FORMAT_MINOR_PIERCE_CONSTRAINT} models; refusing rather than silently \
                 keeping or dropping the point-on-curve relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose constraint table carries a `fix` row came
    // from a writer that did not model it: keeping it would accept a document
    // no reader of that minor could have produced, and dropping it would lose
    // the locked geometry targets. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_FIX_CONSTRAINT && snapshot.has_fix_constraint() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a constraint row in \
                 tables/constraints.json uses the `fix` kind (and its `fixed` target array) \
                 that only minor {FORMAT_MINOR_FIX_CONSTRAINT} models; refusing rather than \
                 silently keeping or dropping the locked geometry",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose constraint table carries a `midpoint` or
    // `symmetric` row came from a writer that did not model it: keeping it
    // would accept a document no reader of that minor could have produced, and
    // dropping it would lose the relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT
        && (snapshot.has_midpoint_constraint() || snapshot.has_symmetric_constraint())
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a constraint row in \
                 tables/constraints.json uses the `midpoint` or `symmetric` kind that only \
                 minor {FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT} models; refusing rather \
                 than silently keeping or dropping the relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose constraint table carries a `tangent` row came
    // from a writer that did not model it: keeping it would accept a document
    // no reader of that minor could have produced, and dropping it would lose
    // the tangency relation. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_TANGENT_CONSTRAINT && snapshot.has_tangent_constraint()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a constraint row in \
                 tables/constraints.json uses the `tangent` kind that only minor \
                 {FORMAT_MINOR_TANGENT_CONSTRAINT} models; refusing rather than silently \
                 keeping or dropping the tangency relation",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive carrying a revision date or approver came from a
    // writer that stamped a higher minor than it understood. Accepting it would
    // silently drop the row's `date`/`approved` token, so refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_REVISION_DETAILS && snapshot.has_revision_details() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a drawing revision row in \
                 tables/drawing-revisions.json carries a `date` or `approved` field that only \
                 minor {FORMAT_MINOR_REVISION_DETAILS} models; refusing rather than silently \
                 keeping or dropping the revision detail",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries drawing revision rows came from a
    // writer that stamped a higher minor than it understood. Accepting it would
    // silently drop the document's revision labels and descriptions, so refuse
    // instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_DRAWING_REVISIONS && snapshot.has_drawing_revisions() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but it carries drawing revision rows in \
                 tables/drawing-revisions.json that only minor {FORMAT_MINOR_DRAWING_REVISIONS} \
                 models; refusing rather than silently keeping or dropping the revision rows",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose mates table carries the `concentric` kind
    // came from a writer that did not model it: keeping it would accept a
    // document no reader of that minor could have produced, and dropping it
    // would lose the aligned cylindrical axes. Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_CONCENTRIC_MATE && snapshot.has_mate_concentric() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a mate row uses the `concentric` kind \
                 that only minor {FORMAT_MINOR_CONCENTRIC_MATE} models; refusing rather than \
                 silently keeping or dropping the aligned cylindrical axes",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose mates table carries a `flipped` flag or the
    // `lock_rotation` kind came from a writer that did not model them: keeping
    // them would accept a document no reader of that minor could have produced,
    // and dropping them would lose the stored mate alignment. Refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_MATE_ALIGNMENT && snapshot.has_mate_alignment() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a mate row carries a `flipped` flag or \
                 the `lock_rotation` kind that only minor {FORMAT_MINOR_MATE_ALIGNMENT} \
                 models; refusing rather than silently keeping or dropping the mate alignment",
                manifest.format.minor
            ),
        ));
    }
    if manifest.format.minor < FORMAT_MINOR_LAYER_SETTINGS && snapshot.has_layer_settings() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but the `file_settings` block carries a Layer \
                 Settings key (`layereval`, `layernotify`, `visretain` or `xrefoverride`) that \
                 only minor {FORMAT_MINOR_LAYER_SETTINGS} models; refusing rather than silently \
                 keeping or dropping the layer settings",
                manifest.format.minor
            ),
        ));
    }
    if manifest.format.minor < FORMAT_MINOR_PAGE_SETUP_BINDING && snapshot.has_page_setup_binding()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a layout page-setup binding or a \
                 named page-setup device/style name is present that only minor \
                 {FORMAT_MINOR_PAGE_SETUP_BINDING} models; refusing rather than silently \
                 keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that carries an external-reference `path_type`
    // came from a writer that did not model the field: keeping it would
    // silently accept a document no reader of that minor could have produced,
    // and dropping it would lose the saved path semantics. Refuse instead
    // (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_XREF_PATH_TYPE && snapshot.has_xref_path_type() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but an external-reference row carries a \
                 `path_type` field that only minor {FORMAT_MINOR_XREF_PATH_TYPE} models; \
                 refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    if manifest.format.minor < FORMAT_MINOR_MLEADER_STYLE_EXTENDED
        && snapshot.has_mleader_style_extended()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a multileader style row carries an \
                 extended field that only minor {FORMAT_MINOR_MLEADER_STYLE_EXTENDED} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    if manifest.format.minor < FORMAT_MINOR_TABLE_STYLE_FIELDS && snapshot.has_table_style_fields()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but a table style carries a `direction` or a \
                 row-level `format` field that only minor {FORMAT_MINOR_TABLE_STYLE_FIELDS} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive whose attribute text carries a `backwards` or
    // `upside_down` generation flag came from a writer that did not model them:
    // keeping them would silently accept a document no reader of that minor
    // could have produced, and dropping them would lose the text orientation.
    // Refuse instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION
        && snapshot.has_attribute_text_generation()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but an attribute text carries a `backwards` \
                 or `upside_down` flag that only minor {FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    // A lower-minor archive that declares a multi-line attribute came from a
    // writer that did not model the embedded MTEXT flag: dropping the flag
    // would silently collapse the multi-line content to one line. Refuse
    // instead (ADR-0037 D11/D13).
    if manifest.format.minor < FORMAT_MINOR_ATTRIBUTE_MULTILINE && snapshot.has_attdef_multiline() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {}, but an attribute definition or value carries \
                 the `multiple_lines` flag that only minor {FORMAT_MINOR_ATTRIBUTE_MULTILINE} \
                 models; refusing rather than silently keeping or dropping it",
                manifest.format.minor
            ),
        ));
    }
    Ok(Parsed {
        // The two texture views are filled from one decode, so they cannot drift.
        loaded: LoadedDocument {
            textures: snapshot.textures.clone(),
            snapshot,
            manifest: manifest_summary,
        },
        saved_at: manifest.saved_at.clone(),
    })
}
pub(crate) fn open(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>, StoreError> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|error| malformed(ARCHIVE, error))
}
/// D13: refuse what this build cannot represent faithfully.
///
/// `read` is an **equality** gate, not a minimum: version 2 changed the per-entry
/// payload codec (JSON is now a zstd frame in a `Stored` zip entry, with
/// `sha256_c`/`len_c` describing it). A version-1 archive is not unreadable in
/// principle, but this build has no codec for its deflated payloads, and opening
/// it only to refuse an entry mid-way would be worse than a clear version error.
/// Re-importing the source document is the supported path.
pub(crate) fn gate(format: &FormatVersion) -> Result<(), StoreError> {
    if format.read != FORMAT_READ {
        return Err(StoreError::new(
            markers::UNSUPPORTED_VERSION,
            format!(
                "the archive requires format.read {}, but this build reads only \
                 v{FORMAT_READ} zstd-frame archives; a document written before that \
                 codec change must be re-imported",
                format.read
            ),
        ));
    }
    if format.minor > FORMAT_MINOR {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive was written at minor {}, this build writes up to {} \
                 (refusing rather than dropping the fields it does not model)",
                format.minor, FORMAT_MINOR
            ),
        ));
    }
    Ok(())
}
