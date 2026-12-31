#![allow(unused_imports, unused_macros)]
use super::*;

/// Outcome of trying to write one block reference as a real `INSERT`.
pub(crate) enum InsertEmission {
    /// One `INSERT` record was written (with its clip chain when it has a clip).
    Written,
    /// The reference is not representable as one record: the caller explodes it
    /// and declares `export.converted.insert` with this reason.
    Explode(String),
}
/// Why a referenced definition could not be written.
pub(crate) enum BlockWriteError {
    /// A declared refusal: the reference converts (explodes) with this reason.
    Refused(String),
    /// A hard export failure (output limit, document add, ...).
    Failed(CadError),
}
/// The `INSERT` fields recovered from a stored reference placement.
pub(crate) struct Reference {
    insertion: Point3,
    rotation: f64,
    scale: [f64; 3],
}
/// Write one block reference as a real `INSERT` record when it is representable.
///
/// `placement` is the reference's transform in the space it is written into
/// (model space, or the containing block definition). On
/// [`InsertEmission::Explode`] the caller keeps the previous behaviour: expand
/// the members and record `export.converted.insert` with the returned reason;
/// nothing was written by this call.
pub(crate) fn emit_insert(
    doc: &mut CadDocument,
    entity: &DbEntity,
    block: BlockId,
    placement: &Transform3,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
) -> CadResult<InsertEmission> {
    // The placement is checked before anything is written, so a reference that
    // cannot be one record never leaves an unreferenced definition behind.
    let Some(metadata) = ctx.database.block_metadata(block) else {
        return Ok(InsertEmission::Explode(format!(
            "block {block:?} has no registered table name and base point, so no BLOCK_RECORD can \
             name it"
        )));
    };
    let reference = match decompose(placement, metadata.base_point) {
        Ok(reference) => reference,
        Err(reason) => return Ok(InsertEmission::Explode(reason)),
    };
    let written = match ensure_block_written(doc, block, ctx, acc, stack) {
        Ok(written) => written,
        Err(BlockWriteError::Refused(reason)) => return Ok(InsertEmission::Explode(reason)),
        Err(BlockWriteError::Failed(error)) => return Err(error),
    };
    if ctx.database.is_xref_block(block) {
        // A placement INSERT naming an xref block is still one record; record
        // that the written xref definition has its reference.
        acc.xref_inserted_blocks.insert(block);
    }

    let (common, mut reasons) = common_for(doc, entity, ctx);
    let mut insert = DxfInsert::new(written.name.clone(), v3(reference.insertion));
    insert.set_x_scale(reference.scale[0]);
    insert.set_y_scale(reference.scale[1]);
    insert.set_z_scale(reference.scale[2]);
    insert.rotation = reference.rotation;
    // The exporter only writes plan placements; a tilted reference is exploded
    // above, so the extrusion normal is the world +Z.
    insert.normal = Vector3::UNIT_Z;
    insert.common = common;
    // The handle is allocated here (through the document's own allocator) because
    // the clip chain hangs off the reference's handle; `add_entity` keeps it.
    insert.common.handle = doc.allocate_handle();
    let handle = insert.common.handle;

    // ADR-0055: the reference's concrete attribute values are stored block-local;
    // they are mapped into this reference's drawn frame before attaching to the
    // `INSERT`, whose `ATTRIB` children DXF stores in world coordinates.
    if let SemanticGeometry::Insert { attributes, .. } = &entity.geometry {
        let (written, attribute_reasons) =
            super::super::attribute::attributes_for(doc, attributes, placement, ctx);
        insert.attributes = written;
        reasons.extend(attribute_reasons);
    }

    if let Some(clip) = ctx.database.entity_render_attributes(entity.id).clip {
        match write_clip(doc, handle, &clip, placement, ctx.format) {
            Ok((xdict, depth_loss)) => {
                insert.common.xdictionary_handle = Some(xdict);
                if let Some(reason) = depth_loss {
                    // The boundary itself was written; only the depth band could
                    // not be carried, and it says so under its own code.
                    acc.record_dropped_code(
                        Some(entity.object.id),
                        "export.xclip_depth_dropped",
                        vec![format!(
                            "the block reference's XCLIP boundary is written, but its depth band \
                             (block-local z {}..{}) is not: {reason}",
                            clip.front_clip
                                .map_or("-inf".to_string(), |value| value.to_string()),
                            clip.back_clip
                                .map_or("inf".to_string(), |value| value.to_string())
                        )],
                    );
                }
            }
            Err(reason) => acc.record_dropped_code(
                Some(entity.object.id),
                "export.xclip_clip_dropped",
                vec![format!(
                    "the block reference's XCLIP boundary ({} point(s), switched {}) is not \
                     written: {reason}",
                    clip.vertices.len(),
                    if clip.visible { "on" } else { "off" }
                )],
            ),
        }
    }
    if written.visibility_applied {
        reasons.push(
            "dynamic-block visibility applied: only the active state's members are written into \
             the block definition, so the other states' geometry is not in the file"
                .to_string(),
        );
    }

    acc.push(EntityType::Insert(insert), ctx)?;
    acc.written_inserts += 1;
    acc.record(
        Some(entity.object.id),
        "insert",
        if reasons.is_empty() {
            MappingOutcome::Exact
        } else {
            MappingOutcome::Converted(reasons)
        },
    );
    Ok(InsertEmission::Written)
}
/// Recover the `INSERT` fields a stored reference placement encodes.
///
/// The database bakes the block base point into every reference transform
/// (`transform = T(insertion) · R(rotation) · S(scale) · T(−base)`), so the
/// insertion point is the placement applied to the base point and the linear
/// part has to be exactly `R · S` in the block's XY plane. Anything else is a
/// declared refusal, never a silently distorted placement.
pub(crate) fn decompose(placement: &Transform3, base: Point3) -> Result<Reference, String> {
    let m = &placement.matrix;
    if m[3] != [0.0, 0.0, 0.0, 1.0] || m.iter().flatten().any(|value| !value.is_finite()) {
        return Err(
            "the reference transform is not a finite affine map, so no INSERT placement can \
             express it"
                .into(),
        );
    }
    if placement.inverse().is_none() {
        return Err(
            "the reference transform is singular, and a DXF INSERT scale factor cannot be zero"
                .into(),
        );
    }
    if placement.determinant() < 0.0 {
        return Err(
            "the reference is mirrored (negative determinant); a DXF INSERT carries an insertion \
             point, an in-plane rotation and positive scale factors only, so a mirror has no \
             record"
                .into(),
        );
    }
    let z_axis = placement.apply_vector(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    let z_length = z_axis.x.hypot(z_axis.y).hypot(z_axis.z);
    let normal_tolerance = 1e-9 * z_length.max(1.0);
    if z_axis.x.abs() > normal_tolerance || z_axis.y.abs() > normal_tolerance || z_axis.z <= 0.0 {
        return Err(format!(
            "the reference tilts the block's +Z axis to ({}, {}, {}); a DXF INSERT places the \
             block plane parallel to the container's XY plane, with only an in-plane rotation",
            z_axis.x, z_axis.y, z_axis.z
        ));
    }

    let sx = m[0][0].hypot(m[1][0]);
    let sy = m[0][1].hypot(m[1][1]);
    let sz = m[2][2];
    let rotation = m[1][0].atan2(m[0][0]);
    let (sin, cos) = rotation.sin_cos();
    // Rebuild the only linear part an INSERT can express and compare it with the
    // stored one: shear (and a mis-signed in-plane axis) is refused here instead
    // of being written as a rotation × scale that does not match.
    let magnitude = sx.max(sy).max(sz).max(1.0);
    let close = |actual: f64, expected: f64| (actual - expected).abs() <= 1e-9 * magnitude;
    if !close(m[0][0], cos * sx)
        || !close(m[1][0], sin * sx)
        || !close(m[0][1], -sin * sy)
        || !close(m[1][1], cos * sy)
        || !close(m[0][2], 0.0)
        || !close(m[1][2], 0.0)
        || !close(m[2][0], 0.0)
        || !close(m[2][1], 0.0)
    {
        return Err(
            "the reference linear part is not rotation × scale (it has shear or a skew), which \
             no combination of INSERT rotation and scale factors can express"
                .into(),
        );
    }
    if sx <= 1e-12 || sy <= 1e-12 || sz <= 1e-12 {
        return Err(
            "the reference collapses one axis (a scale factor at or below zero), which a DXF \
             INSERT cannot express"
                .into(),
        );
    }
    let insertion = placement.apply_point(base);
    if !insertion.x.is_finite() || !insertion.y.is_finite() || !insertion.z.is_finite() {
        return Err(
            "the reference maps its block base point to a non-finite insertion point".into(),
        );
    }
    Ok(Reference {
        insertion,
        rotation,
        scale: [sx, sy, sz],
    })
}
/// Write the definition of `block` (once), returning the name it was written as.
///
/// The definition is written with its members in block-local coordinates, so a
/// nested `INSERT` member is placed exactly as it is stored. Members are drained
/// into the block record as they are emitted, which is what keeps the block's
/// output order and lets a member's own `INSERT`/clip resolve immediately.
pub(crate) fn ensure_block_written(
    doc: &mut CadDocument,
    block: BlockId,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
    stack: &mut Vec<BlockId>,
) -> Result<WrittenBlock, BlockWriteError> {
    if let Some(written) = acc.written_blocks.get(&block) {
        return Ok(written.clone());
    }
    if let Some(reason) = acc.refused_blocks.get(&block) {
        return Err(BlockWriteError::Refused(reason.clone()));
    }
    if stack.contains(&block) {
        return Err(BlockWriteError::Refused(format!(
            "the reference closes a block-definition cycle at {block:?}; a DXF block definition \
             cannot contain itself"
        )));
    }
    let Some(metadata) = ctx.database.block_metadata(block) else {
        return Err(refuse(
            acc,
            block,
            format!(
                "block {block:?} has no registered table name and base point, so no BLOCK_RECORD \
                 can name it"
            ),
        ));
    };
    if crate::support::is_space_block_name(&metadata.name) {
        return Err(refuse(
            acc,
            block,
            format!(
                "block {block:?} is named '{}', which is a DXF space block name, not a block \
                 definition",
                metadata.name
            ),
        ));
    }
    if doc.block_records.get(&metadata.name).is_some() {
        return Err(refuse(
            acc,
            block,
            format!(
                "block {block:?} is named '{}', but the output document already owns that name",
                metadata.name
            ),
        ));
    }
    let Some(definition) = ctx.database.block(block) else {
        return Err(refuse(
            acc,
            block,
            format!("block {block:?} is not in the database"),
        ));
    };
    if let Some(reference) = ctx.database.external_reference_for_block(block) {
        return Err(refuse(
            acc,
            block,
            format!(
                "external reference '{}' (raw path '{}', status '{}') has no written host xref \
                 BLOCK_RECORD; it is not expanded into a normal block definition",
                reference.name,
                reference.raw_path,
                reference.status.as_str()
            ),
        ));
    }
    if stack.len() + 1 > ctx.limits.max_explode_depth {
        return Err(BlockWriteError::Refused(format!(
            "the block nest is deeper than the {}-level explode-depth limit",
            ctx.limits.max_explode_depth
        )));
    }

    // Dynamic-block visibility: when a descriptor exists, only the members the
    // active state makes visible are written into the definition (declared on the
    // reference, which is where the loss belongs).
    let (members, visibility_applied) = match ctx.database.block_visible_entities(block) {
        Some(visible) => (visible, true),
        None => (definition.entities.clone(), false),
    };

    let block_handle = doc.allocate_handle();
    let mut record = BlockRecord::new(metadata.name.clone());
    record.handle = block_handle;
    record.block_entity_handle = doc.allocate_handle();
    record.block_end_handle = doc.allocate_handle();
    // ADR-0055: group 70 bit 2 tells a reader the definition owns `ATTDEF`
    // members. It is derived from the members actually written, never set on a
    // block that has none.
    record.flags.has_attributes = members.iter().any(|id| {
        ctx.database.entity(*id).is_some_and(|member| {
            matches!(member.geometry, SemanticGeometry::AttributeDefinition(_))
        })
    });
    // The base point the importer bakes into every reference transform, written
    // back verbatim so a reference re-imports to the same placement.
    record.base_point = v3(metadata.base_point);
    doc.block_records.add_or_replace(record);

    let written = WrittenBlock {
        name: metadata.name.clone(),
        visibility_applied,
    };
    // Registered before the members are walked: a member may reference this same
    // definition again (a cycle), and must be refused by `stack`, not loop.
    acc.written_blocks.insert(block, written.clone());
    stack.push(block);
    let mut failure: Option<CadError> = None;
    for member in &members {
        let Some(child) = ctx.database.entity(*member) else {
            acc.record(
                None,
                "insert_member",
                MappingOutcome::Dropped(vec![format!(
                    "block member {member:?} is not in the database; skipped"
                )]),
            );
            continue;
        };
        let start = acc.entities.len();
        // The member's source id rides on the emitted records so the handle the
        // document assigns below can be recorded for post-passes that address a
        // block member (a field host on an ATTDEF default, TABLE cell or nested
        // INSERT attribute). It is consumed here and never reaches the
        // top-level group handle map.
        if let Err(error) = emit(
            doc,
            child,
            &Transform3::identity(),
            stack.len(),
            ctx,
            acc,
            stack,
            Some(child.id),
        ) {
            failure = Some(error);
            break;
        }
        for (source, mut member_entity) in acc.entities.split_off(start) {
            // An emitted member normally has no owner yet (it is a plain
            // geometric record). A writer that already placed its own output —
            // the DIMENSION content-block children, for example — keeps that
            // owner: overwriting it would move those records out of their block.
            if member_entity.common().owner_handle.is_null() {
                member_entity.common_mut().owner_handle = block_handle;
            }
            let handle = doc.add_entity(member_entity).map_err(|error| {
                BlockWriteError::Failed(CadError::InvalidInput(format!(
                    "add block member failed: {error}"
                )))
            })?;
            if let Some(source) = source {
                acc.block_member_handles.entry(source).or_insert(handle);
            }
        }
    }
    stack.pop();
    if let Some(error) = failure {
        return Err(BlockWriteError::Failed(error));
    }
    Ok(written)
}
/// Refuse a definition by name, remembering the reason for later references.
pub(crate) fn refuse(
    acc: &mut ExportAccumulator,
    block: BlockId,
    reason: String,
) -> BlockWriteError {
    acc.refused_blocks.insert(block, reason.clone());
    BlockWriteError::Refused(reason)
}
