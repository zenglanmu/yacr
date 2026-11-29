#![allow(unused_imports, unused_macros)]
use super::*;

/// The explicit ARRAY entity cap (ADR 0016 decision D, the `MAXARRAY` order of
/// magnitude): the total number of copies an array may produce.
///
/// A request that would produce more than this is **refused**, never truncated.
pub const MAX_ARRAY_ENTITIES: usize = 100_000;
/// The minimum centre→base extent for an ARRAYPOLAR direction.
///
/// A centre coincident with the base point has no direction; it is a degenerate
/// centre and is refused rather than fabricating an angle.
pub(crate) const MIN_ARRAY_RADIUS: f64 = 1e-12;
/// A full turn in the prompt unit (degrees). `|fillAngle| == 360` is ARRAYPOLAR's
/// full-circle default, and it is the one fill that divides by `items` instead of
/// `items − 1` (see [`Application::array_polar`]).
pub(crate) const FULL_TURN_DEGREES: f64 = 360.0;
impl Application {
    /// ARRAYRECT: insert independent copies of the selection on a rectangular grid.
    ///
    /// Our declared geometry rule (AutoCAD's exact rule is unverified): the base
    /// point is the selection's **bounding-box lower-left**, and cell `(row,
    /// column)` translates the source by `(column·columnSpacing, row·rowSpacing)`
    /// — spacing is the **distance between base points**, and a positive spacing
    /// grows the array **up and to the right**. (The offsets are measured between
    /// base points, so the numeric result is independent of where the declared
    /// base sits.)
    ///
    /// **Signed spacing** (`-ARRAY`'s negative spacing): a negative `rowSpacing`
    /// (resp. `columnSpacing`) arrays **downward** (respectively to the left),
    /// because the cell offset *is* `row · rowSpacing`. Nothing is mirrored and
    /// the source's own cell stays `(0, 0)`, so the sign only selects the
    /// direction of growth. Zero spacing is legal (the cells coincide) and is
    /// reported by the ordinary copy count, never hidden.
    ///
    /// **Copy count** (ADR 0016 decision D): `rows × columns` is the total
    /// **including the source object**, which stays where it is and is not
    /// duplicated, so the array inserts `rows × columns − 1` copies. The source's
    /// own cell `(0, 0)` is skipped. A 1×1 "array" therefore produces **0 copies**;
    /// that is an explicit diagnostic, never a silent success.
    ///
    /// **NOT IMPLEMENTED — `Levels` (the Z direction) and the rotated grid
    /// (`ANGLE`)**: the session tool-parameter channel this build exposes carries
    /// neither an array level count nor a grid angle (the frozen
    /// `ToolParameter` vocabulary has `ArrayRows`/`ArrayColumns`/spacings only),
    /// so an ARRAYRECT is always **one level** on an **axis-aligned** grid. There
    /// is no implicit rotation and no invented second store: a request that would
    /// need either option cannot be expressed, so nothing is silently approximated.
    ///
    /// Refusals (nothing written): non-integer or `< 1` rows/columns; non-finite
    /// spacing; an empty selection; source geometry that cannot be translated (the
    /// existing `Unsupported` surface); and a total produced copy count above
    /// [`MAX_ARRAY_ENTITIES`].
    pub(crate) fn array_rect(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ArrayRect { refs } = &command.payload else {
            return Err(CadError::InvalidInput(
                "ArrayRectangular needs an ArrayRect { refs } payload".into(),
            ));
        };
        let rows = array_count(session, ToolParameter::ArrayRows, "ARRAYRECT")?;
        let columns = array_count(session, ToolParameter::ArrayColumns, "ARRAYRECT")?;
        let row_spacing = array_spacing(session, ToolParameter::ArrayRowSpacing, "ARRAYRECT")?;
        let column_spacing =
            array_spacing(session, ToolParameter::ArrayColumnSpacing, "ARRAYRECT")?;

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
            refs,
            "array",
            "ARRAYRECT",
            "array",
            false,
        )?;

        // `rows * columns` includes the source's own cell, so the copies are one
        // fewer per source.
        let copies_per_source = rows * columns - 1.0;
        let produced = copies_per_source * sources.len() as f64;
        check_array_cap(produced, "ARRAYRECT")?;

        // A 1×1 array produces no copies: the source already occupies the only
        // cell. 0 is a result, reported explicitly, never a silent success.
        if copies_per_source <= 0.0 {
            diagnostics.push(array_no_copies_diagnostic("ARRAYRECT"));
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        // Refuse the whole command if any source geometry cannot be translated
        // (the existing `Unsupported` surface), never dropping an entity silently.
        let probe = Transform3::translation(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        for source in &sources {
            transform_geometry(&source.geometry, &probe)
                .map_err(|error| array_transform_refusal("ARRAYRECT", source, error))?;
            push_array_style_diagnostic(drawing, source, &mut diagnostics);
        }

        let base_order = next_draw_order(drawing);
        let mut copies: Vec<(EntityId, DbEntity)> = Vec::with_capacity(produced as usize);
        let mut index = 0usize;
        // Row-major over the grid; the source's own cell (0, 0) is skipped so
        // `rows × columns − 1` copies are inserted.
        for row in 0..rows as usize {
            for column in 0..columns as usize {
                if row == 0 && column == 0 {
                    continue;
                }
                let transform = Transform3::translation(Point3 {
                    x: column as f64 * column_spacing,
                    y: row as f64 * row_spacing,
                    z: 0.0,
                });
                for source in &sources {
                    copies.push(array_copy(
                        drawing,
                        source,
                        &transform,
                        base_order + index as i64,
                    )?);
                    index += 1;
                }
            }
        }

        let label = "array rect";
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

        diagnostics.push(array_diagnostic("ARRAYRECT", copies.len()));
        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// ARRAYPOLAR: insert independent copies of the selection around `center`.
    ///
    /// **Angular placement** (AutoCAD's documented `Fill`/`Items` relationship):
    /// the fill angle spans the first and the last item, so the step between
    /// consecutive items is `fillAngle / (items − 1)` and item `i` sits at
    /// `i · step` counter-clockwise from the base point's direction (the base
    /// point is the selection's **bounding-box lower-left**). A **full turn**
    /// (`|fillAngle| == 360`) is the one exception: it closes on itself, so the
    /// step is `fillAngle / items` and the last item never duplicates the
    /// source's own position. This is pinned numerically by the contract tests
    /// (`180° / 3 items` ⇒ `0°/90°/180°`, `360° / 4 items` ⇒ `0°/90°/180°/270°`).
    /// With `rotateItems = true` each copy is **rotated about the centre** by its
    /// own angle; with `false` each copy is **translated only** to its angular
    /// position, its own orientation unchanged. The step rule is the same in both
    /// cases: `rotateItems` decides orientation only, never position.
    ///
    /// **Copy count** (ADR 0016 decision D): `items` is the total **including the
    /// source object**, which sits at its own direction and is not duplicated, so
    /// the array inserts `items − 1` copies. The item whose angle offset is 0 (item
    /// 0) is skipped. A 1-item "array" therefore produces **0 copies**; that is an
    /// explicit diagnostic, never a silent success.
    ///
    /// Refusals (nothing written): a non-finite centre; a centre coincident with
    /// the base point (no direction); non-integer or `< 1` items; a fill angle
    /// outside `0 < |angle| <= 360`; an empty selection; source geometry that
    /// cannot be transformed (the existing `Unsupported` surface); and a total
    /// produced copy count above [`MAX_ARRAY_ENTITIES`].
    pub(crate) fn array_polar(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ArrayPolar { refs, center } = &command.payload else {
            return Err(CadError::InvalidInput(
                "ArrayPolar needs an ArrayPolar { refs, center } payload".into(),
            ));
        };
        let center = *center;
        if !is_finite_point(center) {
            return Err(CadError::InvalidInput(
                "ARRAYPOLAR centre must be finite".into(),
            ));
        }
        let items = array_count(session, ToolParameter::ArrayItems, "ARRAYPOLAR")?;
        let fill_angle = array_fill_angle(session)?;
        let rotate_items = array_flag(session, ToolParameter::ArrayRotateItems);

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
            refs,
            "array",
            "ARRAYPOLAR",
            "array",
            false,
        )?;

        // The base point is the selection's bounding-box lower-left. Without a
        // computable box there is no direction to place around, so the command is
        // refused rather than fabricating one.
        let base = selection_lower_left(&sources, "ARRAYPOLAR")?;
        let dx = base.x - center.x;
        let dy = base.y - center.y;
        let radius = dx.hypot(dy);
        if !radius.is_finite() || radius <= MIN_ARRAY_RADIUS {
            return Err(CadError::InvalidInput(
                "ARRAYPOLAR centre must differ from the selection base point".into(),
            ));
        }
        let base_angle = dy.atan2(dx);
        let fill_radians = fill_angle.to_radians();
        // `fillAngle / (items - 1)` over a partial fill, `fillAngle / items` over a
        // full turn (see the method doc). `items` is validated `>= 1`; a 1-item
        // array has already returned above when it produces no copies, so the
        // divisor can only be 1 or more here.
        let full_turn = (fill_angle.abs() - FULL_TURN_DEGREES).abs() <= 1e-9;
        let step_divisor = if full_turn {
            items
        } else {
            (items - 1.0).max(1.0)
        };

        // `items` includes the source's own position (item 0), so the copies are
        // one fewer per source.
        let copies_per_source = items - 1.0;
        let produced = copies_per_source * sources.len() as f64;
        check_array_cap(produced, "ARRAYPOLAR")?;

        // A 1-item array produces no copies: the source already sits at the only
        // angle. 0 is a result, reported explicitly, never a silent success.
        if copies_per_source <= 0.0 {
            diagnostics.push(array_no_copies_diagnostic("ARRAYPOLAR"));
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        // Refuse the whole command if any source geometry cannot take the copy
        // transform (a proper rotation for rotateItems, a translation otherwise).
        let probe = if rotate_items {
            rotation_transform(center, 0.0)
        } else {
            Transform3::translation(Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            })
        };
        for source in &sources {
            transform_geometry(&source.geometry, &probe)
                .map_err(|error| array_transform_refusal("ARRAYPOLAR", source, error))?;
            push_array_style_diagnostic(drawing, source, &mut diagnostics);
        }

        let base_order = next_draw_order(drawing);
        let mut copies: Vec<(EntityId, DbEntity)> = Vec::with_capacity(produced as usize);
        let mut index = 0usize;
        // Item 0 (angle offset 0) is the source's own position and is skipped, so
        // `items − 1` copies are inserted.
        for item in 1..items as usize {
            let delta = item as f64 * fill_radians / step_divisor;
            let transform = if rotate_items {
                rotation_transform(center, delta)
            } else {
                let angle = base_angle + delta;
                let target = Point3 {
                    x: center.x + radius * angle.cos(),
                    y: center.y + radius * angle.sin(),
                    z: base.z,
                };
                Transform3::translation(Point3 {
                    x: target.x - base.x,
                    y: target.y - base.y,
                    z: 0.0,
                })
            };
            for source in &sources {
                copies.push(array_copy(
                    drawing,
                    source,
                    &transform,
                    base_order + index as i64,
                )?);
                index += 1;
            }
        }

        let label = "array polar";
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

        diagnostics.push(array_diagnostic("ARRAYPOLAR", copies.len()));
        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
