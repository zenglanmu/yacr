#![allow(unused_imports, unused_macros)]
use super::*;

/// Source entity classes whose ACIS payload an *older* import tessellated into a
/// plain [`SemanticGeometry::Mesh`]. Current imports produce a
/// [`SemanticGeometry::Body3d`] instead, so this list only keeps legacy database
/// content honest: its original SAT/SAB bytes are gone, so an export writes a
/// polyface and must say so rather than imply a 3DSOLID round trip.
pub(crate) const ACIS_TESSELLATED_TYPE_KEYS: [&str; 4] =
    ["AcDb3dSolid", "AcDbRegion", "AcDbBody", "AcDbSurface"];
/// Immutable inputs shared by the whole export.
pub(crate) struct EntityContext<'a> {
    pub database: &'a DrawingDatabase,
    pub limits: ExportLimits,
    /// The format being written.
    ///
    /// Both formats write an exact ACIS `3DSOLID` for the same planar subset;
    /// the format and the container target only pick the payload encoding. A DWG
    /// is AC1032 and stores the payload as a binary SAB blob in its AcDs section
    /// (R2013+); a R2010 DXF carries ACIS 7.0 SAT text inline and a R2013/R2018
    /// DXF carries the chosen ACIS version as a binary SAB blob in `ACDSDATA`.
    /// Any body outside the subset falls back to its POLYFACE display cache in
    /// **every** combination, under the ACIS writer's own named refusal code.
    pub format: ExportFormat,
    /// The ACIS payload version written into a `3DSOLID` (SAT/SAB header 700 or
    /// 21800). Never changes which bodies are writable.
    pub acis_version: AcisVersion,
    /// The DXF container version. A DWG is always AC1032 (refused otherwise by
    /// the export matrix), so this only selects the DXF payload form.
    pub dxf_target: DxfTarget,
}
/// Type keys whose source entity is an infinite construct line.
///
/// The importer stores both as a finite [`SemanticGeometry::Line`] clipped to
/// the drawing extents (`support::XLINE_SEGMENT_REASON`) **and** retains the
/// true base point, unit direction and ray flag as a construct record beside
/// the element. Export writes a real `XLINE` / `RAY` when that record is
/// present; only an element without a record falls back to this list's
/// `export.*_not_written` LINE conversion.
pub(crate) const FINITE_CONSTRUCT_LINE_TYPE_KEYS: [&str; 2] = ["AcDbXline", "AcDbRay"];
/// Explicit diagnostic code for a construct-line type key written as `LINE`.
///
/// A stored `AcDbXline` / `AcDbRay` element that has **no** retained construct
/// record (an old archive, or a copy path that did not carry the record) can
/// only be written as the finite `LINE` of its display geometry: the entity
/// type changes and the line is no longer infinite. The export reports that
/// under the stable code `export.xline_not_written` / `export.ray_not_written`
/// instead of silently emitting a LINE. Deliberately limited to these two
/// classes: no other source entity reaches the `Line` arm through a class name
/// that lies about the geometry.
pub(crate) fn construct_line_not_written_code(type_key: &str) -> Option<&'static str> {
    FINITE_CONSTRUCT_LINE_TYPE_KEYS
        .iter()
        .find(|key| key.eq_ignore_ascii_case(type_key))
        .map(|key| {
            if key.eq_ignore_ascii_case("AcDbRay") {
                "export.ray_not_written"
            } else {
                "export.xline_not_written"
            }
        })
}
/// Map one model-space entity's geometry, expanding INSERTs and flattening
/// compounds. `transform` is the accumulated block placement (identity at the
/// model root).
/// Emit one entity, attributing the output records it queues to `source`.
///
/// The source is `Some(entity.id)` for the model-space root walk, for a block
/// member written into its `BLOCK_RECORD` (the caller there consumes it into
/// the block-member handle map instead of the top-level group map), and for the
/// records of an addressable compound (an array INSERT); an exploded block
/// member and a dimension content child pass `None` because no group or field
/// row can address them through a written handle. The wrapper restores the
/// accumulator's previous source so nested emission cannot leak an outer
/// identity onto an inner record.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit(
    doc: &mut CadDocument,
    entity: &DbEntity,
    transform: &Transform3,
    depth: usize,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
    source: Option<cad_domain::EntityId>,
) -> CadResult<()> {
    let previous = acc.source;
    acc.source = source;
    let result = emit_inner(doc, entity, transform, depth, ctx, acc, stack);
    acc.source = previous;
    result
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_inner(
    doc: &mut CadDocument,
    entity: &DbEntity,
    transform: &Transform3,
    depth: usize,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
) -> CadResult<()> {
    // A clip is only ever stored on a block reference (the `XCLIP` command and
    // the importer both enforce that). The Insert and Compound arms report their
    // own clip loss on the paths that do not write the reference; anything else
    // carrying one is a database inconsistency and must not be dropped silently.
    if !matches!(
        entity.geometry,
        SemanticGeometry::Insert { .. } | SemanticGeometry::Compound(_)
    ) {
        acc.record_clip_dropped(
            entity,
            ctx,
            "only a block reference can own an XCLIP boundary, and this entity is not one",
        );
    }
    match &entity.geometry {
        SemanticGeometry::Insert {
            block,
            transform: insert_transform,
            // ADR-0055: attribute values are not written by this export lane;
            // they are recorded as dropped when present (see the arm's end).
            ..
        } => {
            let object = Some(entity.object.id);
            if stack.contains(block) {
                acc.record(
                    object,
                    "insert_cycle",
                    MappingOutcome::Dropped(vec![format!(
                        "block reference cycle at {block:?}; not expanded"
                    )]),
                );
                acc.record_clip_dropped(
                    entity,
                    ctx,
                    "the reference is not written (block-reference cycle)",
                );
                return Ok(());
            }
            // An xref-owned block's members are the resolved external drawing,
            // not host geometry. When the xref definition was written (`xref_
            // export` registered it in `written_blocks`), this INSERT is written
            // as one record naming the xref BLOCK_RECORD and the content stays
            // out of the file. A block without a written definition (a nested
            // attachment, or a definition refused with a named boundary such as
            // a missing path) is never flattened into ordinary geometry: the
            // reference is reported and the members are left unwritten.
            if let Some(reference) = ctx.database.external_reference_for_block(*block) {
                if !acc.written_blocks.contains_key(block) {
                    let reason = acc.refused_blocks.get(block).cloned().unwrap_or_else(|| {
                        format!(
                            "external reference '{}' (raw path '{}', status '{}') has no written \
                             host xref BLOCK_RECORD",
                            reference.name,
                            reference.raw_path,
                            reference.status.as_str()
                        )
                    });
                    acc.record_dropped_code(
                        object,
                        "export.xref_insert_not_written",
                        vec![format!(
                            "the INSERT of external reference '{}' (raw path '{}', status '{}') \
                             is not written: {reason}; its content is not flattened into ordinary \
                             geometry",
                            reference.name,
                            reference.raw_path,
                            reference.status.as_str()
                        )],
                    );
                    acc.record_clip_dropped(
                        entity,
                        ctx,
                        "the reference is not written (its external reference definition has no \
                         host xref record)",
                    );
                    return Ok(());
                }
            }
            // Real `INSERT` + `BLOCK_RECORD` when the reference can be one record.
            let placement = transform.matrix_mul(insert_transform);
            let reason = match super::super::insert::emit_insert(
                doc, entity, *block, &placement, ctx, acc, stack,
            )? {
                super::super::insert::InsertEmission::Written => return Ok(()),
                super::super::insert::InsertEmission::Explode(reason) => reason,
            };
            // An xref placement that cannot be one INSERT (mirrored, tilted,
            // sheared, ...) must never fall through to the explode fallback:
            // expanding an xref would flatten the attachment into ordinary
            // geometry. Report the placement loss and leave the members out.
            if let Some(reference) = ctx.database.external_reference_for_block(*block) {
                // The source does reference the xref: this is not the
                // "definition without any placement" boundary.
                acc.xref_inserted_blocks.insert(*block);
                acc.record_dropped_code(
                    object,
                    "export.xref_insert_not_representable",
                    vec![format!(
                        "the INSERT of external reference '{}' is not written: {reason}; the \
                         xref content is not expanded (an attachment record must not be \
                         flattened into host geometry)",
                        reference.name
                    )],
                );
                acc.record_clip_dropped(
                    entity,
                    ctx,
                    "the reference is not written (its placement has no INSERT record)",
                );
                return Ok(());
            }
            // Declared fallback: this reference genuinely cannot be one `INSERT`,
            // so its members are expanded in place and the reason is recorded.
            // Its concrete ATTRIB values have no place to attach once the
            // reference is exploded (they are reference-owned, not block
            // members), so that loss gets its own stable code rather than
            // disappearing with the reference.
            if let SemanticGeometry::Insert { attributes, .. } = &entity.geometry {
                if !attributes.is_empty() {
                    acc.record_dropped_code(
                        object,
                        "export.insert.attributes_dropped",
                        vec![format!(
                            "the exploded reference carries {} attribute value(s); they belong to \
                             the reference and are not written because no INSERT record exists to \
                             attach them to",
                            attributes.len()
                        )],
                    );
                }
            }
            if depth + 1 > ctx.limits.max_explode_depth {
                return Err(CadError::InvalidInput(format!(
                    "insert explode depth exceeds the {} limit",
                    ctx.limits.max_explode_depth
                )));
            }
            let Some(definition) = ctx.database.block(*block) else {
                acc.record(
                    object,
                    "insert",
                    MappingOutcome::Dropped(vec![
                        "insert references a block definition that is not in the database".into(),
                    ]),
                );
                acc.record_clip_dropped(
                    entity,
                    ctx,
                    "the reference is not written (its block definition is not in the database)",
                );
                return Ok(());
            };
            // Dynamic-block visibility: when a descriptor exists, export only
            // the members the active state makes visible.
            let (members, visibility_reason) = match ctx.database.block_visible_entities(*block) {
                Some(visible) => (
                    visible,
                    Some(
                        "dynamic-block visibility applied: only the active state's members \
                             are exported"
                            .to_string(),
                    ),
                ),
                None => (definition.entities.clone(), None),
            };
            acc.expanded_blocks.insert(*block);
            stack.push(*block);
            for member in &members {
                match ctx.database.entity(*member) {
                    Some(child) => emit(doc, child, &placement, depth + 1, ctx, acc, stack, None)?,
                    // A member id that no longer resolves is explicit, never a
                    // silent omission (mirrors the missing-definition arm). The
                    // database builder and validated change path keep block
                    // membership consistent, so this is a defensive branch.
                    None => acc.record(
                        object,
                        "insert_member",
                        MappingOutcome::Dropped(vec![format!(
                            "block member {member:?} is not in the database; skipped"
                        )]),
                    ),
                }
            }
            stack.pop();
            acc.record_clip_dropped(
                entity,
                ctx,
                &format!("the reference is exported exploded ({reason})"),
            );
            let mut reasons = vec![format!(
                "block reference exploded: {reason}; block identity, name and base point are lost"
            )];
            if let Some(reason) = visibility_reason {
                reasons.push(reason);
            }
            acc.record(object, "insert", MappingOutcome::Converted(reasons));
            Ok(())
        }
        SemanticGeometry::Compound(children) => {
            let object = Some(entity.object.id);
            // An array (`MINSERT`) reference reaches this arm as one compound of
            // one `Insert` per cell, so each cell is written as its own `INSERT`
            // record by the arm above. The array header (row/column count and
            // spacing) is not reconstructed, which the outcome states.
            let all_cells = !children.is_empty()
                && children
                    .iter()
                    .all(|child| matches!(child, SemanticGeometry::Insert { .. }));
            let before = acc.written_inserts;
            let source = acc.source;
            flatten_children(
                doc, entity, children, transform, depth, ctx, acc, stack, source,
            )?;
            let written_cells = acc.written_inserts - before;
            let reason = if all_cells && written_cells == children.len() {
                format!(
                    "{} array cell(s) written as independent INSERT records; the MINSERT \
                     row/column count and spacing are not reconstructed",
                    children.len()
                )
            } else {
                "compound flattened into separate output entities".to_string()
            };
            acc.record(object, "compound", MappingOutcome::Converted(vec![reason]));
            Ok(())
        }
        // A first-class MULTILEADER is written as a real `MULTILEADER` entity
        // plus its `MLEADERSTYLE` record and `CLASSES` entries (ADR 0019
        // decision E). The derived display is never written as the entity: it
        // is our rendering, and AutoCAD recomputes it.
        SemanticGeometry::MultiLeader(multileader) => super::super::multileader::emit_multileader(
            doc,
            entity,
            multileader,
            transform,
            depth,
            ctx,
            acc,
            stack,
        ),
        // A first-class TABLE is written as a real `ACAD_TABLE` entity from the
        // domain grid; the derived display is never written as the entity. A
        // block-embedded table is placed first with the accumulated INSERT
        // transform, exactly like every other leaf.
        SemanticGeometry::Table(table) => {
            super::super::table::emit_table(doc, entity, table, transform, ctx, acc)
        }
        leaf => {
            let owned;
            let placed: &SemanticGeometry = if transform == &Transform3::identity() {
                leaf
            } else {
                match cad_db::transform_geometry(leaf, transform) {
                    Ok(geometry) => {
                        owned = geometry;
                        &owned
                    }
                    Err(error) => {
                        acc.record(
                            Some(entity.object.id),
                            "transform",
                            MappingOutcome::Dropped(vec![format!(
                                "cannot place {} under an insert transform: {error}",
                                kind_name(leaf)
                            )]),
                        );
                        return Ok(());
                    }
                }
            };
            emit_leaf(doc, entity, placed, transform, ctx, acc)
        }
    }
}
/// Emit each child of a flattened parent as its own entity, with the parent's
/// identity and the accumulated placement.
///
/// Shared by the `Compound` arm and a MULTILEADER that cannot be written as an
/// entity (a scaling/mirroring insert placement, ADR 0019 C.5), so a child
/// records **its own** outcome — including its own named refusal, such as a
/// `Text` child under a mirror.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flatten_children(
    doc: &mut CadDocument,
    entity: &DbEntity,
    children: &[SemanticGeometry],
    transform: &Transform3,
    depth: usize,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
    source: Option<cad_domain::EntityId>,
) -> CadResult<()> {
    for child in children {
        let child_entity = DbEntity {
            geometry: child.clone(),
            ..entity.clone()
        };
        // `source` is the compound entity's own source when the records it
        // expands into are addressable (a top-level MINSERT array, or a block
        // member): the first written record then carries that entity's handle
        // for the group and field post-passes. A MULTILEADER display fallback
        // passes `None`, keeping its pre-existing behaviour.
        emit(
            doc,
            &child_entity,
            transform,
            depth,
            ctx,
            acc,
            stack,
            source,
        )?;
    }
    Ok(())
}
