#![allow(unused_imports, unused_macros)]
use super::*;

/// CLASSES group 3 for the entity class (U-5: unverified upstream, pinned by
/// the tests).
pub(crate) const MULTILEADER_APPLICATION: &str = "ACDB_MLEADER_CLASS";
/// CLASSES group 3 for the style class (U-5).
pub(crate) const MLEADERSTYLE_APPLICATION: &str = "ACDB_MLEADERSTYLE_CLASS";
/// CLASSES group 90 written when acadrust has no pre-registered entry.
///
/// acadrust 0.6.5's `CadDocument::new()` already registers both classes, so the
/// normal path never adds one. These are that table's own values (ADR 0019 U-5:
/// unverified upstream; the test pins them).
pub(crate) const MULTILEADER_PROXY_FLAGS: u16 = 1025; // ERASE_ALLOWED | DISABLES_PROXY_WARNING_DIALOG
pub(crate) const MLEADERSTYLE_PROXY_FLAGS: u16 = 4095; // every proxy capability bit
/// The right attachment written when the model carries none (it has no field).
pub(crate) const UNMODELLED_RIGHT_ATTACHMENT: TextAttachmentType = TextAttachmentType::MiddleOfText;
/// The style record's mirror of [`UNMODELLED_RIGHT_ATTACHMENT`].
pub(crate) const UNMODELLED_STYLE_RIGHT_ATTACHMENT: StyleTextAttachment =
    StyleTextAttachment::MiddleOfText;
/// The flow direction written when the model carries none (it has no field).
pub(crate) const UNMODELLED_FLOW_DIRECTION: acadrust::entities::FlowDirectionType =
    acadrust::entities::FlowDirectionType::Horizontal;
/// Named deviation: unapplied entity-level leader colour/linetype/lineweight.
pub(crate) const REASON_LINE_DEFAULTS: &str =
    "entity-level leader colour, linetype and lineweight (entity-tail 91/341/171) are written \
     as defaults; the import resolves but does not apply them";
/// Named deviation: the override mask is source data, not a derived value.
pub(crate) const REASON_MASK_VERBATIM: &str =
    "the 90 property-override mask is written verbatim and is never re-derived";
/// Named deviation: P7b-1 stores effective style values, not the source record.
pub(crate) const REASON_EFFECTIVE_STYLE: &str =
    "the MLEADERSTYLE record holds the resolved effective values snapshot, not the source \
     record; fields the 90 mask suppresses are not a verbatim round-trip (P7b-1 deviation)";
/// Named deviation: fields with no model home are written as their defaults.
pub(crate) const REASON_SEEDS: &str =
    "MULTILEADER seed values the entity model does not carry are written empty/identity; the \
     MLEADERSTYLE row's default text (300) and block scale (47/49/140) are written from the \
     stored style table row";
/// Named deviation: `CONTEXT_DATA` properties the model does not carry.
pub(crate) const REASON_CONTEXT_DEFAULTS: &str =
    "CONTEXT_DATA text colour, flow direction, alignment, line spacing and the text \
     normal/direction are not modelled; they are written from defaults or derived values";
/// Named deviation: the tolerance kind reloads through the style record.
pub(crate) const REASON_TOLERANCE_READER: &str =
    "tolerance content is written as entity 172 = 3 plus the CONTEXT_DATA text fields (DXF has no \
     separate tolerance payload) and the MLEADERSTYLE 170 record is written as 3, because \
     the built-in DXF reader reports 172 = 3 as no content and the reload resolves the kind \
     from the style record";
/// Standing named deviation: parsed source groups the model never reads.
pub(crate) const REASON_UNMODELLED_GROUPS: &str =
    "these parsed MULTILEADER groups have no model field, so they are written as built-in \
     defaults and are not round-tripped: entity-tail text frame (292), annotation scale (293), \
     text direction negative (294), text align in IPE (178) and extend leader to text (295), \
     plus context text boundary height (44), text height automatic (293) and word break (295)";
/// Write one MULTILEADER entity plus the style record and class entries it
/// needs (ADR 0019 decision E).
///
/// Identity or rigid insert placement writes a real `MULTILEADER`; a
/// scaling/mirroring insert placement cannot be baked (decision C.5), so the
/// entity is **flattened to its display primitives** through the same path the
/// `Compound` arm uses — never dropped, and never silently. Each child records
/// its own outcome.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_multileader(
    doc: &mut CadDocument,
    entity: &DbEntity,
    geometry: &MultiLeaderGeometry,
    transform: &Transform3,
    depth: usize,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
) -> CadResult<()> {
    let object = Some(entity.object.id);
    let placed;
    let geometry = if transform == &Transform3::identity() {
        geometry
    } else {
        match geometry.transformed(transform) {
            Ok(transformed) => {
                placed = transformed;
                &placed
            }
            Err(_) => {
                // Same fallback the pre-P7b `Compound` path gave these entities:
                // the annotations survive as primitives with the insert
                // transform composed in, and the report says the MULTILEADER
                // identity is gone on round trip.
                super::super::entity::flatten_children(
                    doc,
                    entity,
                    geometry.display(),
                    transform,
                    depth,
                    ctx,
                    acc,
                    stack,
                    None,
                )?;
                acc.record(
                    object,
                    "multileader_flattened",
                    MappingOutcome::Converted(vec![
                        "a MULTILEADER cannot be written under a scaling/mirroring insert \
                         transform; flattened to its display primitives and no longer a \
                         MULTILEADER on round trip"
                            .into(),
                    ]),
                );
                return Ok(());
            }
        }
    };

    ensure_classes(doc);

    let style = geometry.style();
    let text = geometry.text();
    let mut reasons = vec![
        REASON_LINE_DEFAULTS.to_string(),
        REASON_MASK_VERBATIM.to_string(),
        REASON_EFFECTIVE_STYLE.to_string(),
        REASON_SEEDS.to_string(),
        REASON_CONTEXT_DEFAULTS.to_string(),
        REASON_UNMODELLED_GROUPS.to_string(),
    ];
    let (style_name, name_reasons) = resolve_style_name(geometry);
    reasons.extend(name_reasons);
    let (text_style_name, text_reasons) =
        ensure_text_style(doc, &style.text_style_name, style.text_font.as_deref());
    reasons.extend(text_reasons);
    let text_style_handle = ensure_style_handle(doc, &text_style_name);
    let (style_handle, style_reasons) = ensure_style_record(
        doc,
        acc,
        ctx.database,
        &style_name,
        geometry,
        text_style_handle,
    );
    reasons.extend(style_reasons);

    let (common, common_reasons) = common_for(doc, entity, ctx);
    reasons.extend(common_reasons);

    // Block content references a BLOCK_RECORD, so the definition has to exist in
    // the output document before the handle can be written. A definition the
    // exporter refuses (an xref, a cycle, a depth overflow, a name the document
    // already owns, an unresolved identity) leaves no dangling handle: the leader
    // is flattened to its display primitives with the reason, exactly like the
    // scaling/mirroring fallback below.
    //
    // The placement is written the way an `INSERT` is: `CONTEXT_DATA 15` is the
    // **insertion point** (the leader's content point) and the block's base point
    // is the `BLOCK` record's own group `10`, so a reader composes
    // `T(15) · R · S · T(−base)` — exactly the display's `transform()`. The DXF
    // reference names group 15 "block content location" without spelling out the
    // base-point rule; the INSERT-consistent reading is the one this build writes
    // **and** reads, and it is unverified against a vendor MULTILEADER whose
    // content block has a non-zero base point.
    let mut content_block_handle: Option<Handle> = None;
    let mut content_base_point_reasons: Vec<String> = Vec::new();
    if let Some(block) = geometry.content().block() {
        let refusal = match block.block {
            None => Some(
                "the multileader's block content identity did not resolve to a block definition"
                    .to_string(),
            ),
            Some(block_id) => {
                // Xref blocks are written as xref BLOCK_RECORDs (or, for nested
                // attachments and xref-owned content, not written as host
                // definitions at all). None of them is a normal host block a
                // MULTILEADER's block content may name: keep the old flatten
                // path with a named refusal instead of pointing the leader at
                // an xref attachment record.
                if let Some(reference) = ctx.database.external_reference_for_block(block_id) {
                    Some(format!(
                        "external reference '{}' (raw path '{}', status '{}') is written as an \
                         xref BLOCK_RECORD (or not written at all), not as a normal block \
                         definition that a MULTILEADER's block content can reference",
                        reference.name,
                        reference.raw_path,
                        reference.status.as_str()
                    ))
                } else if super::super::xref_export::is_xref_or_xref_content_block(
                    ctx.database,
                    block_id,
                ) {
                    Some(
                        "the block definition belongs to an external reference's content \
                         namespace (an xref-owned block), not to this drawing's own block \
                         definitions"
                            .to_string(),
                    )
                } else {
                    // The DXF placement is `CONTEXT_DATA 15` (an insertion point)
                    // against the `BLOCK` record's own base point (group `10`), so the
                    // file places the block exactly the way the display does — as long
                    // as the definition's metadata base point is the one the stored
                    // payload used. A disagreement is named, never silent.
                    let definition_base = ctx
                        .database
                        .block_metadata(block_id)
                        .map(|metadata| metadata.base_point);
                    if definition_base != block.base_point {
                        content_base_point_reasons.push(format!(
                            "the stored block content base point {:?} differs from the \
                             definition's metadata base point {definition_base:?}; the display \
                             places the block by the stored one and the written file places it by \
                             the definition's (BLOCK group 10), so a reload can move the content",
                            block.base_point
                        ));
                    }
                    match super::super::insert::ensure_block_written(doc, block_id, ctx, acc, stack)
                    {
                        Ok(written) => match doc.block_records.get(&written.name) {
                            Some(record) => {
                                content_block_handle = Some(record.handle);
                                None
                            }
                            None => Some(format!(
                                "block '{}' was written without a BLOCK_RECORD",
                                written.name
                            )),
                        },
                        Err(super::super::insert::BlockWriteError::Refused(reason)) => Some(reason),
                        Err(super::super::insert::BlockWriteError::Failed(error)) => {
                            return Err(error)
                        }
                    }
                }
            }
        };
        if let Some(reason) = refusal {
            super::super::entity::flatten_children(
                doc,
                entity,
                geometry.display(),
                &Transform3::identity(),
                depth,
                ctx,
                acc,
                stack,
                None,
            )?;
            acc.record(
                object,
                "multileader_flattened",
                MappingOutcome::Converted(vec![format!(
                    "the multileader's block content cannot be written as a BLOCK_RECORD: \
                     {reason}; flattened to its display primitives and no longer a MULTILEADER \
                     on round trip"
                )]),
            );
            return Ok(());
        }
    }

    let mut ml = AcadMultiLeader::new();
    ml.common = common;
    ml.style_handle = Some(style_handle);
    ml.content_type = content_type(geometry.content());
    ml.property_override_flags = AcadMask::from_bits_retain(geometry.override_mask());
    ml.path_type = acad_path_type(style.path_type);
    ml.enable_landing = style.enable_landing;
    ml.enable_dogleg = style.enable_dogleg;
    ml.dogleg_length = style.landing_distance;
    ml.arrowhead_size = style.arrowhead_size;
    ml.text_style_handle = Some(text_style_handle);
    ml.text_height = style.text_height;
    ml.text_left_attachment = TextAttachmentType::from(text.left_attachment);
    ml.text_attachment_point = TextAttachmentPointType::from(text.attachment_point);
    // Entity `174`: the effective text angle type. It is written verbatim and
    // gated by the `0x2000` bit of the verbatim `90` mask, so an entity override
    // and an inherited style value both survive a reload.
    ml.text_angle_type = acad_text_angle(style.text_angle_type);
    ml.text_attachment_direction = reserved_root(geometry, 0)
        .map(|extras| attachment_direction(extras.text_attachment_direction))
        .unwrap_or(TextAttachmentDirectionType::Horizontal);
    ml.scale_factor = style.scale_factor;

    let mut context = build_context(geometry, style, text, text_style_handle);
    if geometry.content().block().is_some() {
        context.block_content_handle = content_block_handle;
    }
    context.leader_roots = build_roots(geometry);
    ml.context = context;

    reasons.append(&mut content_base_point_reasons);

    // The entity's own block placement (entity `344`/`10`/`43`/`176`): the same
    // values the `CONTEXT_DATA` mirror carries, so a reader that prefers either
    // group reloads one placement.
    if let Some(block) = geometry.content().block() {
        ml.block_content_handle = content_block_handle;
        ml.block_scale = v3(block.scale);
        ml.block_rotation = block.rotation;
        ml.block_connection_type =
            acadrust::entities::BlockContentConnectionType::from(block.connection);
    }
    if geometry.content().kind() == MLeaderContentKind::Text && text.string.is_empty() {
        reasons.push(
            "empty text content is written as MText content; a reload treats an empty string as \
             no content"
                .into(),
        );
    }
    if geometry.reserved().background.is_some() {
        reasons.push(
            "multileader background-fill parameters are written verbatim from the preserved \
             source data but are not rendered"
                .into(),
        );
    }
    if geometry.reserved().columns.is_some() {
        reasons.push(
            "multileader column-layout parameters are written verbatim from the preserved \
             source data but are not rendered"
                .into(),
        );
    }
    if has_breaks(geometry) {
        reasons.push(
            "multileader leader-line break data is written verbatim from the preserved source \
             data but is not rendered"
                .into(),
        );
    }
    if let Some(handle) = geometry
        .lines()
        .iter()
        .find_map(|line| line.arrowhead_handle.filter(|handle| *handle != 0))
    {
        reasons.push(format!(
            "per-line arrowhead block handle {handle:X} is written verbatim; the referenced \
             block is not exported, so the handle dangles"
        ));
    }
    if geometry
        .reserved()
        .lines
        .iter()
        .any(|line| line.line_type_handle.is_some_and(|handle| handle != 0))
    {
        reasons.push(
            "per-line linetype handles are written verbatim from the source and are not remapped \
             to an exported LINETYPE record"
                .into(),
        );
    }

    // A tolerance kind is written as entity `172 = 3` **and** the style record's
    // `170 = 3`: acadrust 0.6.8's DXF reader maps `172 = 3` to "no content", so the
    // reload resolves the kind from the style record this writer controls. When
    // the shared record belongs to another entity and carries a different kind,
    // the reload cannot recover it and the loss is named.
    if let MLeaderContent::Tolerance(_) = geometry.content() {
        let style_kind = doc
            .objects
            .get(&style_handle)
            .and_then(|object| match object {
                ObjectType::MultiLeaderStyle(record) => Some(record.content_type),
                _ => None,
            });
        match style_kind {
            Some(StyleContentType::Tolerance) => reasons.push(REASON_TOLERANCE_READER.into()),
            other => reasons.push(format!(
                "this leader's tolerance content kind cannot round-trip: it is written as entity \
                 172 = 3, but the built-in DXF reader reports 172 = 3 as no content and the \
                 shared MLEADERSTYLE record '{style_name}' carries content kind {:?}, so a reload \
                 reads this leader as text/none content instead of a tolerance frame",
                other
            )),
        }
    }

    acc.push(acadrust::EntityType::MultiLeader(Box::new(ml)), ctx)?;
    acc.record(object, "multileader", MappingOutcome::Converted(reasons));
    Ok(())
}
/// Insert the two `CLASSES` entries (ADR 0019 E / U-5).
///
/// Group 1 is `MULTILEADER` for the entity class — a real file does **not** use
/// `MLEADER` here — and `MLEADERSTYLE` for the object class. `ProxyFlags`,
/// `instance_count` and `was_zombie` are unverified upstream.
///
/// acadrust 0.6.5's `CadDocument::new()` already registers both classes with
/// these exact names; the insert below is the defensive path for a document
/// whose class table lacks them (ADR 0019 §0.8 assumed an empty table, which is
/// not true for this version). Either way the written values are pinned by the
/// tests, not chosen silently.
pub(crate) fn ensure_classes(doc: &mut CadDocument) {
    if doc.classes.get_by_name("MULTILEADER").is_none() {
        let mut entity_class = DxfClass::new_entity("MULTILEADER", "AcDbMLeader");
        entity_class.application_name = MULTILEADER_APPLICATION.to_string();
        entity_class.proxy_flags = ProxyFlags(MULTILEADER_PROXY_FLAGS);
        entity_class.instance_count = 0;
        entity_class.was_zombie = false;
        doc.classes.add_or_update(entity_class);
    }
    if doc.classes.get_by_name("MLEADERSTYLE").is_none() {
        let mut style_class = DxfClass::new("MLEADERSTYLE", "AcDbMLeaderStyle");
        style_class.application_name = MLEADERSTYLE_APPLICATION.to_string();
        style_class.proxy_flags = ProxyFlags(MLEADERSTYLE_PROXY_FLAGS);
        style_class.instance_count = 0;
        style_class.was_zombie = false;
        style_class.is_an_entity = false;
        doc.classes.add_or_update(style_class);
    }
}
/// The style name to write, normalising an empty one to `Standard`.
pub(crate) fn resolve_style_name(geometry: &MultiLeaderGeometry) -> (String, Vec<String>) {
    let name = geometry.style_name().trim();
    if name.is_empty() {
        (
            "Standard".to_string(),
            vec!["multileader has no style name; written with 'Standard'".to_string()],
        )
    } else {
        (name.to_string(), Vec::new())
    }
}
/// The handle of a text style entry, allocating one when the table entry has
/// none (the DXF writer only fills null table-entry handles on its own copy, so
/// a `340`/`342`/`343` reference needs a stable value here).
pub(crate) fn ensure_style_handle(doc: &mut CadDocument, name: &str) -> Handle {
    let needs_handle = doc
        .text_styles
        .get(name)
        .map(|entry| entry.handle.is_null())
        .unwrap_or(false);
    if needs_handle {
        let handle = doc.allocate_handle();
        if let Some(entry) = doc.text_styles.get_mut(name) {
            entry.handle = handle;
        }
    }
    doc.text_styles
        .get(name)
        .map(|entry| entry.handle)
        .unwrap_or(Handle::NULL)
}
