#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{
    FORMAT_MINOR_ATTRIBUTE_MULTILINE, FORMAT_MINOR_ATTRIBUTE_TEXT_GENERATION,
    FORMAT_MINOR_CAST_SHADOWS, FORMAT_MINOR_CONCENTRIC_MATE, FORMAT_MINOR_CONFIG_DESCRIPTIONS,
    FORMAT_MINOR_CONSTRUCTION, FORMAT_MINOR_DIM_STYLE_A1, FORMAT_MINOR_DIM_STYLE_A2,
    FORMAT_MINOR_DIM_STYLE_A3, FORMAT_MINOR_DRAWING_REVISIONS, FORMAT_MINOR_EXTRUDE_SYMMETRIC,
    FORMAT_MINOR_FIELDS, FORMAT_MINOR_FIX_CONSTRAINT, FORMAT_MINOR_LAYER_SETTINGS,
    FORMAT_MINOR_LAYOUT_VIEWPORT_P2, FORMAT_MINOR_MATERIAL_TEXTURES, FORMAT_MINOR_MATE_ALIGNMENT,
    FORMAT_MINOR_MATE_SYMMETRIC, FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT,
    FORMAT_MINOR_MLEADER_STYLE_EXTENDED, FORMAT_MINOR_PAGE_SETUP_BINDING,
    FORMAT_MINOR_PIERCE_CONSTRAINT, FORMAT_MINOR_PLOT_DEVICE_STYLE, FORMAT_MINOR_REVISION_DETAILS,
    FORMAT_MINOR_SYMMETRIC_LINES, FORMAT_MINOR_SYMMETRIC_RADIALS,
    FORMAT_MINOR_TABLE_CELL_FORMAT_STATE, FORMAT_MINOR_TABLE_STYLE_FIELDS,
    FORMAT_MINOR_TANGENT_CONSTRAINT, FORMAT_MINOR_TANGENT_ELLIPSE, FORMAT_MINOR_TANGENT_MATE,
    FORMAT_MINOR_TANGENT_SIDE, FORMAT_MINOR_XREF_PATH_TYPE,
};

/// The largest logical or stored entry this build will decode: 1 GiB.
///
/// The archive is untrusted input, so a manifest-declared length is refused before
/// a buffer of that size is allocated. A modelled entry larger than this is not a
/// document this build can represent; the limit is well above any real shard (the
/// web budget is 256 MB for the whole archive, ADR-0037 D16).
pub(crate) const MAX_ENTRY_BYTES: u64 = 1 << 30;
/// The element shards plus the raw-model → paths map they imply.
pub(crate) type ShardEntries = (Vec<ShardSnapshot>, BTreeMap<i64, Vec<String>>);
/// The three resource views one decode fills, kept together so they cannot drift.
pub(crate) type ResourceEntries = (
    BTreeMap<(BundledKind, String), Arc<[u8]>>,
    BTreeMap<(BundledKind, String), String>,
    BTreeMap<(BundledKind, String), Option<String>>,
);
/// One successfully parsed archive.
pub(crate) struct Parsed {
    pub loaded: LoadedDocument,
    /// `manifest.saved_at`, kept so a load → save cycle does not rewrite it.
    pub saved_at: Option<String>,
}
/// The parse failures the format does not attribute to one entry.
pub(crate) const ARCHIVE: &str = "archive";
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
    // A lower-minor archive carrying view-rotation rows came from a writer that
    // did not model the table: keeping it would silently drop the persisted
    // DRAWVIEW rotations, and dropping it would reopen the view unrotated.
    // Refuse instead (ADR-0037 D11/D13).
    super::drawing_view_rotations_gate::reject_view_rotations_below_minor(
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
/// Every entry name, refused if the archive repeats one.
pub(crate) fn entry_names(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
) -> Result<Vec<String>, StoreError> {
    let mut names = Vec::with_capacity(archive.len());
    let mut seen = BTreeSet::new();
    for name in archive.file_names() {
        let name = name
            .map_err(|error| malformed(ARCHIVE, error))?
            .into_owned();
        if !seen.insert(name.clone()) {
            return Err(malformed(
                ARCHIVE,
                format!("{name:?} appears more than once in the archive"),
            ));
        }
        names.push(name);
    }
    Ok(names)
}
/// Every listed entry exists and matches what the manifest records about its
/// stored and logical bytes.
pub(crate) fn check_listed_entries(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<(), StoreError> {
    for record in &manifest.entries {
        // The declared lengths are the allocation bounds a decode would use, so
        // they are capped before anything is read.
        if record.len > MAX_ENTRY_BYTES || record.len_c > MAX_ENTRY_BYTES {
            return Err(malformed(
                &record.path,
                format!(
                    "manifest.json declares {} logical / {} stored bytes, over the \
                     {MAX_ENTRY_BYTES}-byte entry limit",
                    record.len, record.len_c
                ),
            ));
        }
        let file = archive
            .by_name(&record.path)
            .map_err(|error| malformed(&record.path, error))?;
        if file.crc32() != record.crc {
            return Err(malformed(
                &record.path,
                "the archive's zip CRC does not match manifest.json",
            ));
        }
        if file.compressed_size() != record.len_c {
            return Err(malformed(
                &record.path,
                format!(
                    "the archive stores {} bytes, manifest.json records {}",
                    file.compressed_size(),
                    record.len_c
                ),
            ));
        }
        match record.codec {
            // A modelled payload is Stored, so the zip entry's bytes are exactly
            // the payload `sha256_c`/`len_c` describe and `len_c == size`.
            Codec::Zstd | Codec::Raw => {
                if file.compression() != CompressionMethod::Stored {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "a {} entry must be zip Stored, the archive has {:?}",
                            record.codec.as_str(),
                            file.compression()
                        ),
                    ));
                }
                if file.size() != record.len_c {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "the stored entry is {} bytes, manifest.json records {}",
                            file.size(),
                            record.len_c
                        ),
                    ));
                }
            }
            // A foreign entry may be deflated by another writer and is never
            // decoded here, but its logical length is still a recorded claim.
            Codec::Opaque => {
                if file.size() != record.len {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "the archive holds {} logical bytes, manifest.json records {}",
                            file.size(),
                            record.len
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}
/// Entries this build must carry over untouched, sorted.
pub(crate) fn foreign_entries(names: &[String], manifest: &Manifest) -> Vec<String> {
    let mut foreign = BTreeSet::new();
    for name in names {
        if name == MANIFEST_ENTRY {
            continue;
        }
        match manifest.entry(name) {
            Some(record) if !record.foreign => {}
            _ => {
                foreign.insert(name.clone());
            }
        }
    }
    foreign.into_iter().collect()
}
pub(crate) fn parse_header(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<DocumentHeader, StoreError> {
    let record = required_entry(manifest, DOCUMENT_ENTRY)?;
    let value = read_json(archive, record)?;
    DocumentHeader::from_json_value(&value).map_err(|error| malformed(DOCUMENT_ENTRY, error))
}
/// `schema/classes.json` must be present and structurally a class registry.
///
/// It is not compared field by field with this build's registry on purpose: the
/// version gate already guarantees the same `minor`, and a byte-for-byte
/// comparison would reject a re-serialization that is semantically identical. The
/// shape check catches the failures that matter — a truncated registry, or one
/// whose classes have no `type_key` — so a caller can trust the entry to describe
/// the payloads it reads.
pub(crate) fn parse_classes(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<(), StoreError> {
    let record = required_entry(manifest, CLASSES_ENTRY)?;
    let value = read_json(archive, record)?;
    let mut reader = Reader::new(&value, CLASSES_ENTRY)?;
    let classes = reader.array("classes")?;
    reader.finish()?;
    if classes.is_empty() {
        return Err(malformed(CLASSES_ENTRY, "the class registry is empty"));
    }
    for class in &classes {
        let mut class_reader = Reader::new(class, CLASSES_ENTRY)?;
        let _ = class_reader.object("id")?;
        let type_key = class_reader.string("type_key")?;
        if type_key.is_empty() {
            return Err(malformed(CLASSES_ENTRY, "a class has an empty type_key"));
        }
        let fields = class_reader.array("fields")?;
        class_reader.finish()?;
        for field in &fields {
            let mut field_reader = Reader::new(field, CLASSES_ENTRY)?;
            let _ = field_reader.string("name")?;
            let _ = field_reader.string("kind")?;
            field_reader.finish()?;
        }
    }
    Ok(())
}
pub(crate) fn parse_models(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<Vec<ModelRecord>, StoreError> {
    let record = required_entry(manifest, MODELS_ENTRY)?;
    let value = read_json(archive, record)?;
    let models = models_from_value(&value)?;
    let mut seen = BTreeSet::new();
    for model in &models {
        if !seen.insert(model.key.persistent().raw()) {
            return Err(malformed(
                MODELS_ENTRY,
                format!("model {} is listed twice", model.key.persistent().raw()),
            ));
        }
    }
    Ok(models)
}
pub(crate) fn parse_tables(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<TableSnapshot, StoreError> {
    let mut tables = TableSnapshot::default();
    for record in listed_live(manifest) {
        let Some(kind) = table_kind_for_entry(&record.path) else {
            continue;
        };
        let value = read_json(archive, record)?;
        let Value::Array(rows) = value else {
            return Err(malformed(
                &record.path,
                "a table entry must be a JSON array",
            ));
        };
        tables.set(kind, rows);
    }
    Ok(tables)
}
/// Every table path this build models, and the kind it holds.
///
/// The list is a mirror of [`cad_db::table_entry`] and must be updated with it:
/// `TableKind` has no `ALL` constant here on purpose (the enumeration belongs to
/// `cad-db`, and `check-architecture.py` forbids this crate from editing it), so
/// the reverse map is written out and a table missing from it is refused by
/// [`unknown_live_entry`] rather than silently dropped.
pub(crate) const TABLE_ENTRIES: [(TableKind, &str); 48] = [
    (TableKind::Layers, "tables/layers.json"),
    (TableKind::Layouts, "tables/layouts.json"),
    (TableKind::Styles, "tables/styles.json"),
    (TableKind::DimStyles, "tables/dimstyles.json"),
    (TableKind::MLeaderStyles, "tables/mleaderstyles.json"),
    (TableKind::Linetypes, "tables/linetypes.json"),
    (TableKind::Scales, "tables/scales.json"),
    (TableKind::PlotSettings, "tables/plot-settings.json"),
    (TableKind::ExternalReferences, "tables/xrefs.json"),
    (TableKind::Blocks, "tables/blocks.json"),
    // The resource name ⇄ key mapping (ADR-0040 D4). A row array like every
    // other table; the payloads are the `resources/<kind>/<key>` entries.
    (TableKind::Resources, "tables/resources.json"),
    // Host-owned document metadata (ADR-0037 D11). Decoded as opaque rows: the
    // store never interprets a report, it only carries it across a save.
    (TableKind::Sources, "tables/sources.json"),
    (TableKind::Compat, "tables/compat.json"),
    // Shared BIM definitions (ADR-0042 D3). Opaque rows here too: `cad-db`'s
    // snapshot codec owns their shape and their budget.
    (TableKind::BimDefinitions, "tables/bim-definitions.json"),
    // BIM relation edges (ADR-0042 D3 tail/D12). Opaque rows: the endpoints use
    // the element `bim.source` key shape and the snapshot codec owns budgets.
    (TableKind::BimRelations, "tables/bim-relations.json"),
    // Document parameters (ADR-0043 D4). Opaque rows here: `cad-db`'s snapshot
    // codec owns the expression shape and its budgets.
    (TableKind::Parameters, "tables/parameters.json"),
    // Named parameter configurations (ADR-0043 P1). Opaque rows here: the
    // snapshot codec owns the overlay shape and its budgets.
    (TableKind::Configurations, "tables/configurations.json"),
    // P2 feature definitions and P3 in-context relations (opaque rows; the
    // snapshot codec owns their shapes and budgets).
    (TableKind::Features, "tables/features.json"),
    (TableKind::Relations, "tables/relations.json"),
    // Host-owned vendor semantics (ADR-0030 D7). Opaque rows here too: the host
    // owns the row shape, the store only carries it across a save.
    (TableKind::Vendor, "tables/vendor.json"),
    // Persisted entity groups. Opaque rows: the snapshot codec owns the row
    // shape and its member-identity rules.
    (TableKind::Groups, "tables/groups.json"),
    // Persisted named views (minor 18). Opaque rows like the other side tables:
    // `cad-db`'s snapshot codec owns the row shape and its strictness.
    (TableKind::Views, "tables/views.json"),
    // Imported source views/sheets/viewports (minor 58). Opaque rows: the
    // snapshot codec owns the metadata shape and the no-camera rule.
    (TableKind::SourceSurfaces, "tables/source-views.json"),
    // Document materials (minor 19). Opaque rows: the snapshot codec owns the
    // name/colour/assignment rules.
    (TableKind::Materials, "tables/materials.json"),
    (TableKind::Scenes, "tables/scenes.json"),
    (TableKind::Display, "tables/display.json"),
    // Persisted construction guides (minor 26). Opaque rows: the snapshot codec
    // owns the point/direction shape and the cap.
    (TableKind::Guides, "tables/guides.json"),
    // The optional section plane (minor 32). Opaque row: `cad-db`'s snapshot
    // codec owns the origin/normal/active shape.
    (TableKind::Sections, "tables/sections.json"),
    // Persisted 2D sketch constraints (minor 33; axis/coordinate rows minor 34). Opaque rows: `cad-app` owns
    // the relation shape.
    (TableKind::Constraints, "tables/constraints.json"),
    (TableKind::Mates, "tables/mates.json"),
    // Applied part-feature history (minor 38). Opaque rows: the session/`cad-app`
    // owns the order/target/input shape.
    (TableKind::FeatureHistory, "tables/feature-history.json"),
    (TableKind::DrawingBom, "tables/drawing-bom.json"),
    (
        TableKind::DrawingBomTemplate,
        "tables/drawing-bom-template.json",
    ),
    (
        TableKind::DrawingBomColumns,
        "tables/drawing-bom-columns.json",
    ),
    (TableKind::FeatureRollback, "tables/feature-rollback.json"),
    (TableKind::BomRollup, "tables/bom-rollup.json"),
    (TableKind::Weldment, "tables/weldment.json"),
    (TableKind::WeldmentFeatures, "tables/weldment-features.json"),
    (TableKind::WeldmentGussets, "tables/weldment-gussets.json"),
    (TableKind::WeldmentWelds, "tables/weldment-welds.json"),
    (TableKind::WeldmentProfiles, "tables/weldment-profiles.json"),
    (TableKind::WeldmentCutList, "tables/weldment-cutlist.json"),
    (
        TableKind::DrawingBomDerived,
        "tables/drawing-bom-derived.json",
    ),
    (TableKind::WeldmentSymbols, "tables/weldment-symbols.json"),
    (TableKind::BomTemplates, "tables/bom-templates.json"),
    // Dynamic text field hosts (minor 72). Opaque rows here: the snapshot codec
    // owns the row shape, template/span strictness and the host-text check.
    (TableKind::Fields, "tables/fields.json"),
    (TableKind::DrawingRevisions, "tables/drawing-revisions.json"),
    (
        TableKind::DrawingViewRotations,
        "tables/drawing-view-rotations.json",
    ),
];
