#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// ARRAYPATH: insert independent copies of the selected items along the
    /// selected path.
    ///
    /// **Input rule (v1)**: the **first `refs` entry is the path**; every
    /// remaining entry is an **item**. The refs travel in the payload (the typed
    /// path fills them from the session selection at argument-dispatch time), so
    /// the handler never re-reads a mutable selection. The path must be one of
    /// the kinds the shared equal-distance walker supports (`LINE`, `ARC`,
    /// `CIRCLE`, `SPLINE`, `ELLIPSE`, open/closed `LWPOLYLINE`); the source items
    /// are retained and the path itself is never duplicated. Every ref must be a
    /// directly addressable model-or-paper entity (no block-instance member, no
    /// sub-element) and all of them must share the path's [`SpaceId`].
    ///
    /// **Placement (declared rule)**: each item's own anchor is its block base
    /// point mapped to world (`INSERT`) or its bounding-box XY minimum (every
    /// other kind), carried at the path start's Z. The group anchor is the
    /// componentwise minimum of those per-item anchors; every position translates
    /// the whole group by `position − group anchor`.
    ///
    /// **Positions**: `count` is the number of **copies** (the N source objects
    /// stay; position 0 can coincide with a retained source whose anchor equals
    /// the path start). An **open** path places the copies at `i / (count - 1)`
    /// of its arc length (**both ends included**); a **periodic** path (CIRCLE,
    /// full-turn ARC, full ELLIPSE, closed LWPOLYLINE) places them at
    /// `i / count`, so `point_at(1.0) == point_at(0.0)` never produces a seam
    /// duplicate. `count == 1` places the single copy at the path start.
    ///
    /// **`ALIGN` (declared approximation)**: each copy keeps the group
    /// translation and is rotated **in place about its own translated anchor** by
    /// `tangent_i − tangent_0`, so a spread selection never swings around the
    /// path point. A position with no in-plane (XY) tangent (a purely vertical
    /// path) refuses `arraypath.no_plane_tangent`; without `ALIGN` the
    /// orientation is unchanged and no tangent is needed.
    ///
    /// One transaction / one undo step; all inputs are validated before any write,
    /// so a refusal changes nothing. Refusals: fewer than two payload refs (a
    /// path needs at least one item), a block-instance member or sub-element
    /// (`arraypath.block_member`), a path/item space mismatch
    /// (`arraypath.space_mismatch`), an unsupported or zero-length path,
    /// `count == 0`, an uncomputable item anchor, an untransformable item and a
    /// total copy count above [`MAX_ARRAY_ENTITIES`]. Associativity is **NOT
    /// IMPLEMENTED**.
    pub(crate) fn array_path(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ArrayPath { refs, count, align } = &command.payload else {
            return Err(CadError::InvalidInput(
                "arraypath.needs_argument: ARRAYPATH needs a typed position count, e.g. \
                 `ARRAYPATH 4 [ALIGN]`; nothing was changed"
                    .into(),
            ));
        };
        let refs = refs.clone();
        let count = *count;
        let align = *align;
        if count == 0 {
            return Err(CadError::InvalidInput(
                "arraypath.invalid_count: ARRAYPATH needs a copy count >= 1".into(),
            ));
        }
        if refs.len() < 2 {
            return Err(CadError::InvalidInput(
                "arraypath.selection: ARRAYPATH needs a path and at least one item (select two or \
                 more objects, path first)"
                    .into(),
            ));
        }
        // Directly addressable entities only: a block-instance member or a
        // sub-element is never mistaken for a whole selectable path/item. The
        // check runs before the drawing is read (matching DIVIDE's guard).
        for reference in &refs {
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(CadError::InvalidInput(format!(
                    "arraypath.block_member: ARRAYPATH target {} is a block-instance member or \
                     sub-element; only directly addressable entities can be arrayed",
                    reference.entity.0
                )));
            }
        }

        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        let (sources, mut diagnostics) = Self::resolve_selection(
            drawing,
            document_id,
            &refs,
            "arraypath",
            "ARRAYPATH",
            "array",
            false,
        )?;
        if sources.len() < 2 {
            return Err(CadError::InvalidInput(
                "arraypath.selection: ARRAYPATH needs a path and at least one item (select two or \
                 more objects, path first)"
                    .into(),
            ));
        }
        let (path, items) = sources.split_first().expect("checked at least two sources");

        // The path and every item must live in the same space: a path in model
        // space cannot place copies of a paper-space or block-owned item.
        for item in items {
            if item.space != path.space {
                return Err(CadError::InvalidInput(format!(
                    "arraypath.space_mismatch: the path (entity {}) and item (entity {}) are in \
                     different spaces",
                    path.id.0, item.id.0
                )));
            }
        }

        // Every placement of every item is a fresh copy (the path itself is not
        // duplicated), so the produced total is `count * items`.
        let produced = count as f64 * items.len() as f64;
        check_array_cap(produced, "ARRAYPATH")?;

        let positions = super::super::divide::path_distribution(&path.geometry, count)?;
        let anchors = array_path_anchor(drawing, items, positions[0].0)?;
        let shared_anchor = anchors.iter().fold(anchors[0], |group, anchor| Point3 {
            x: group.x.min(anchor.x),
            y: group.y.min(anchor.y),
            z: group.z,
        });
        let tangent_0 = positions[0].1;
        let missing_tangent = if align {
            positions.iter().position(|(_, tangent)| tangent.is_none())
        } else {
            None
        };
        if let Some(index) = missing_tangent {
            return Err(array_path_no_plane_tangent(path.id, index));
        }

        // Refuse the whole command if any item geometry cannot take the copy
        // transform (a proper rotation for ALIGN, a translation otherwise).
        let probe = if align {
            rotation_transform(shared_anchor, 0.0)
        } else {
            Transform3::translation(Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            })
        };
        for item in items {
            transform_geometry(&item.geometry, &probe)
                .map_err(|error| array_transform_refusal("ARRAYPATH", item, error))?;
            push_array_style_diagnostic(drawing, item, &mut diagnostics);
        }

        let base_order = next_draw_order(drawing);
        let mut copies: Vec<(EntityId, DbEntity)> = Vec::with_capacity(produced as usize);
        let mut index = 0usize;
        for (point, tangent) in &positions {
            let offset = Point3 {
                x: point.x - shared_anchor.x,
                y: point.y - shared_anchor.y,
                z: point.z - shared_anchor.z,
            };
            let group_translation = Transform3::translation(offset);
            for (item, anchor) in items.iter().zip(&anchors) {
                let transform = if align {
                    // Keep the group translation, then rotate in place about the
                    // item's own translated anchor:
                    // `T(delta) · T(anchor_i) · R(Δ) · T(−anchor_i)`.
                    let delta = tangent.expect("checked for every position")
                        - tangent_0.expect("checked for position 0");
                    group_translation.matrix_mul(&rotation_transform(*anchor, delta))
                } else {
                    group_translation
                };
                copies.push(array_copy(
                    drawing,
                    item,
                    &transform,
                    base_order + index as i64,
                )?);
                index += 1;
            }
        }

        let label = "array path";
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction(label, transaction)?;
            for (_, copy) in &copies {
                staged.insert_entity(copy.clone())?;
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|(id, copy)| drawing_patch(*id, None, Some(copy.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        diagnostics.push(array_path_diagnostic(
            count,
            items.len(),
            path.id,
            class_name(&path.geometry),
            align,
        ));
        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
/// Build one fresh-id copy of `source` under `transform`, preserving its layer,
/// space and type key.
pub(crate) fn array_copy(
    drawing: &mut DrawingDatabase,
    source: &DbEntity,
    transform: &Transform3,
    draw_order: i64,
) -> CadResult<(EntityId, DbEntity)> {
    let new_id = drawing.allocate_entity_id();
    let geometry = transform_geometry(&source.geometry, transform)?;
    let copy = DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(new_id.0),
            type_key: source.object.type_key.clone(),
            revision: Revision(0),
            source_handle: None,
        },
        id: new_id,
        layer: source.layer,
        space: source.space.clone(),
        geometry,
        draw_order,
    };
    Ok((new_id, copy))
}
/// The next free draw order above every model-space entity.
pub(crate) fn next_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}
/// The selection's bounding-box lower-left, or an explicit `Unsupported` when no
/// selected entity contributes a computable box.
pub(crate) fn selection_lower_left(sources: &[DbEntity], operation: &str) -> CadResult<Point3> {
    let mut bounds = BoundsAccumulator::new();
    for source in sources {
        bounds.add_geometry(&source.geometry);
    }
    let (min, _max) = bounds.finish().ok_or_else(|| {
        CadError::Unsupported(format!(
            "{operation} cannot determine the selection bounding box"
        ))
    })?;
    Ok(min)
}
/// The row/column/item count of a session parameter, defensively validated as a
/// finite integer `>= 1` (the channel is the authority, but the command never
/// trusts an unvalidated value).
pub(crate) fn array_count(
    session: &SessionState,
    parameter: ToolParameter,
    command: &str,
) -> CadResult<f64> {
    let value = session.tool_parameter(parameter).number().unwrap_or(0.0);
    if value.is_finite() && value.fract() == 0.0 && value >= 1.0 {
        Ok(value)
    } else {
        Err(CadError::InvalidInput(format!(
            "{command} parameter '{}' must be an integer >= 1, got {value}",
            parameter.key()
        )))
    }
}
/// The row/column spacing of a session parameter: finite (either sign).
///
/// The channel accepts any finite spacing; this command accepts the sign too,
/// because the cell offset *is* `row · rowSpacing` / `column · columnSpacing`, so
/// a negative spacing arrays in the negative direction (down / left) without
/// mirroring or a second code path. Only a non-finite value is refused.
pub(crate) fn array_spacing(
    session: &SessionState,
    parameter: ToolParameter,
    command: &str,
) -> CadResult<f64> {
    let value = session.tool_parameter(parameter).number().unwrap_or(0.0);
    if !value.is_finite() {
        return Err(CadError::InvalidInput(format!(
            "{command} parameter '{}' must be finite, got {value}",
            parameter.key()
        )));
    }
    Ok(value)
}
/// The ARRAYPOLAR fill angle in degrees.
///
/// The legal range (ADR 0016 decision A, mirrored by the channel) is
/// `0 < |angle| <= 360`: `360`/`-360` (the full-circle default) are valid, while
/// `0`, `|angle| > 360` and non-finite values are refused with no implicit wrap.
pub(crate) fn array_fill_angle(session: &SessionState) -> CadResult<f64> {
    let value = session
        .tool_parameter(ToolParameter::ArrayFillAngle)
        .number()
        .unwrap_or(0.0);
    if value.is_finite() && value != 0.0 && value.abs() <= 360.0 {
        Ok(value)
    } else {
        Err(CadError::InvalidInput(format!(
            "ARRAYPOLAR fill angle must be finite, non-zero and within a single turn \
             (0 < |angle| <= 360), got {value}"
        )))
    }
}
/// The boolean value of a session flag parameter (the channel validates the kind,
/// so the numeric arm is unreachable and falls back to `false`).
pub(crate) fn array_flag(session: &SessionState, parameter: ToolParameter) -> bool {
    match session.tool_parameter(parameter) {
        ToolValue::Flag(value) => value,
        ToolValue::Number(_) => false,
    }
}
/// Refuse a total produced copy count above [`MAX_ARRAY_ENTITIES`], never truncate.
pub(crate) fn check_array_cap(produced: f64, command: &str) -> CadResult<()> {
    if produced.is_finite() && produced <= MAX_ARRAY_ENTITIES as f64 {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "{command} would produce {produced} entities; the array cap is {MAX_ARRAY_ENTITIES}"
        )))
    }
}
/// Relabel an unsupported transform refusal with the command context (matching the
/// COPY/MIRROR style).
pub(crate) fn array_transform_refusal(
    command: &str,
    source: &DbEntity,
    error: CadError,
) -> CadError {
    match error {
        CadError::Unsupported(reason) => CadError::Unsupported(format!(
            "{command} cannot transform {}: {reason}",
            geometry_kind(&source.geometry)
        )),
        other => other,
    }
}
/// Report a per-entity display override that the copy path cannot carry (the same
/// honest fallback COPY/MIRROR report), never a silent style change.
pub(crate) fn push_array_style_diagnostic(
    drawing: &DrawingDatabase,
    source: &DbEntity,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if drawing.entity_render_attributes(source.id) != cad_db::EntityRenderAttributes::default() {
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(source.id.0)),
            code: "drawing.array.style".into(),
            message: format!(
                "实体 {} 的按对象颜色/线型/线宽覆盖未复制，副本继承图层样式",
                source.id.0
            ),
        });
    }
}
/// The locale-neutral array summary diagnostic.
pub(crate) fn array_diagnostic(command: &str, copies: usize) -> Diagnostic {
    Diagnostic {
        object: None,
        code: format!("drawing.{}", command.to_ascii_lowercase()),
        message: format!(
            "{command}: {copies} independent copies inserted (sources retained; \
             associative arrays NOT IMPLEMENTED)"
        ),
    }
}
