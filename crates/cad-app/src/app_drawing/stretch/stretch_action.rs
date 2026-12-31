#![allow(unused_imports, unused_macros)]
use super::*;

/// The planned action for one in-window entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StretchAction {
    /// Translate the whole entity by the displacement: a fully enclosed entity, or a
    /// partially enclosed `INSERT` whose insertion point is inside the window (a
    /// block reference moves rigidly, see the module doc).
    Move,
    /// Partially enclosed `LINE`/`POLYLINE`/`SPLINE`/`ARC`/`DIMENSION`: move only
    /// the in-window vertices, control points, endpoints or definition points.
    Stretch,
    /// Partially enclosed `HATCH`: stretch the boundary loop vertices inside the
    /// window (or follow an associative rebuild when an associated source
    /// changed in the same command); resolved after every other entity so the
    /// associated-source check sees the post-stretch geometry.
    HatchStretch,
    /// Partially enclosed, not stretchable: unchanged plus the named diagnostic
    /// (the stable `drawing.stretch.<reason>` suffix).
    Unchanged(&'static str),
}
impl Application {
    /// STRETCH the entities inside a crossing window (ADR 0016 decision E).
    ///
    /// The window is either the two canvas-logical corners (`rect_logical`) or
    /// the canvas-logical free-form polygon/lasso vertex list
    /// (`polygon_logical`), mapped through the active viewport's orthographic
    /// plan view exactly like `BoxSelect`; the effective translation is
    /// `delta − base`. Every input is validated and the enclosure classification
    /// is resolved for the whole drawing **before** any write, so a refusal
    /// changes nothing (the database transaction is all-or-nothing and no history
    /// is recorded).
    ///
    /// Refusals (nothing written): a non-finite window corner/vertex / base /
    /// displacement point; a degenerate window (zero width/height or a polygon
    /// with fewer than three vertices or zero area); a zero displacement
    /// (`delta == base`, nothing to do); a non-model space or non-plan view; a
    /// visible tree the pick builder cannot enumerate (opaque geometry,
    /// cyclic/depth-limited INSERTs, missing block members); and any in-window
    /// entity that cannot be handled (TEXT, or a kind with no per-vertex edit and
    /// no declared move-only rule).
    pub(crate) fn stretch_entities(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (rect_logical, polygon_logical) = match &command.payload {
            CommandPayload::Stretch { rect_logical, .. } => (Some(*rect_logical), None),
            CommandPayload::StretchPolygon(polygon) => {
                (None, Some(polygon.polygon_logical.as_slice()))
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "StretchEntities needs a Stretch { rect_logical, base, delta } or a \
                     StretchPolygon { polygon_logical, base, delta } payload"
                        .into(),
                ));
            }
        };
        let (base, delta) = match &command.payload {
            CommandPayload::Stretch { base, delta, .. } => (*base, *delta),
            CommandPayload::StretchPolygon(polygon) => (polygon.base, polygon.delta),
            _ => unreachable!("the payload was matched above"),
        };
        if let Some(rect_logical) = rect_logical {
            if !rect_logical.iter().flatten().all(|value| value.is_finite()) {
                return Err(CadError::InvalidInput(
                    "STRETCH window corners must be finite".into(),
                ));
            }
        }
        if polygon_logical
            .is_some_and(|polygon| polygon.iter().flatten().any(|value| !value.is_finite()))
        {
            return Err(CadError::InvalidInput(
                "STRETCH crossing polygon vertices must be finite".into(),
            ));
        }
        if !is_finite_point(base) || !is_finite_point(delta) {
            return Err(CadError::InvalidInput(
                "STRETCH base and displacement points must be finite".into(),
            ));
        }

        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        if document.id != document_id {
            return Err(CadError::StaleResult);
        }
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(
                "STRETCH currently supports model space only".into(),
            ));
        }
        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let size = viewport.logical_size;
        if !size.iter().all(|value| value.is_finite() && *value > 0.0) {
            return Err(CadError::InvalidInput(
                "STRETCH viewport size must be finite and positive".into(),
            ));
        }
        let tol = stretch_tolerance();
        // The plan mapping is the same one picking/box-selection use. A
        // perspective/3D view has no plan mapping: 3D STRETCH is NOT IMPLEMENTED.
        let window = if let Some(rect_logical) = rect_logical {
            let first = viewport
                .screen_to_world(rect_logical[0], size)
                .ok_or_else(|| {
                    CadError::Unsupported("STRETCH requires the orthographic plan view".into())
                })?;
            let second = viewport
                .screen_to_world(rect_logical[1], size)
                .ok_or_else(|| {
                    CadError::Unsupported("STRETCH requires the orthographic plan view".into())
                })?;
            let rect = Rect::from_corners(first, second);
            if !rect.width().is_finite()
                || !rect.height().is_finite()
                || rect.width() <= tol
                || rect.height() <= tol
            {
                return Err(CadError::InvalidInput(
                    "STRETCH window must be non-degenerate (zero width or height)".into(),
                ));
            }
            StretchWindow::Rect(rect)
        } else {
            let polygon_logical = polygon_logical.expect("a payload variant was matched");
            let mut vertices: Vec<(f64, f64)> = Vec::with_capacity(polygon_logical.len());
            for logical in polygon_logical {
                let world = viewport.screen_to_world(*logical, size).ok_or_else(|| {
                    CadError::Unsupported("STRETCH requires the orthographic plan view".into())
                })?;
                vertices.push((world.x, world.y));
            }
            polygon_window(vertices)?
        };
        let translation = Point3 {
            x: delta.x - base.x,
            y: delta.y - base.y,
            z: delta.z - base.z,
        };
        let displacement_length = (translation.x * translation.x
            + translation.y * translation.y
            + translation.z * translation.z)
            .sqrt();
        if !is_finite_point(translation)
            || !displacement_length.is_finite()
            || displacement_length <= tol
        {
            return Err(CadError::InvalidInput(
                "STRETCH displacement must be non-zero and finite (nothing to do)".into(),
            ));
        }

        self.stretch_windows(session, command, vec![window], translation)
    }
}
