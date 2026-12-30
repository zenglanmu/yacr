//! `SCOPEBOX`: one named rectangular scope-box reference entity.
//!
//! `SCOPEBOX <x1> <y1> <x2> <y2> [name]` creates a static axis-aligned scope
//! box. The two XY corners define the plan rectangle (normalised to min/max, so
//! either corner order works); the vertical extent runs from `z = 0` to
//! `z = height`, where `height = |y2 - y1|` — the same value the `Dimensions`
//! pset reports as `Height` (plan Y span) and `Height3D` (vertical span).
//!
//! Geometry is a light wireframe of ordinary model-space rows, so no exact
//! solid modeler is needed:
//!
//! * the bottom rectangle at `z = 0`: a closed `AcDbPolyline` with 4 vertices
//!   ordered `min/min -> max/min -> max/max -> min/max`, no bulges, unfilled;
//! * four vertical `AcDbLine` rows at those four corners running `z = 0` to
//!   `z = height`;
//! * the top rectangle at `z = height`: a second closed `AcDbPolyline` with
//!   the same XY vertices.
//!
//! The first row (the bottom polyline) carries the `scope_box` BIM identity;
//! all six rows are inserted by the shared `insert_with_bim` funnel: Model
//! space, the session's active layer (layer 0 by default), consecutive
//! `draw_order` values, one revision and one undo step. The command is
//! create-only: each run adds a new box and an explicit name never renames an
//! existing one; an omitted name uses `auto_name(drawing, "scope_box",
//! "Scope Box")`.
//!
//! # Honest limits
//!
//! * A scope box is a **static reference boundary**. It does not crop or filter
//!   any view, does not drive view visibility, and is not linked to any view;
//!   view-crop integration is NOT IMPLEMENTED.
//! * Width, height and the vertical extent are drawing units, never silently
//!   relabelled as metres.
//! * The 3D wireframe is a simple reference outline, not an exact B-rep body.

use super::*;

/// Largest absolute coordinate this bounded command accepts.
const MAX_SCOPE_BOX_EXTENT: f64 = 1_000_000.0;

fn validate_coordinate(what: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_SCOPE_BOX_EXTENT {
        return Err(invalid(
            "scopebox.origin",
            format!(
                "the {what} coordinate must be finite and at most {MAX_SCOPE_BOX_EXTENT} in \
                 magnitude, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// One closed, unfilled rectangular polyline at `z`, ordered
/// `min/min -> max/min -> max/max -> min/max`.
fn closed_rectangle(min_x: f64, min_y: f64, max_x: f64, max_y: f64, z: f64) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![
            Point3 {
                x: min_x,
                y: min_y,
                z,
            },
            Point3 {
                x: max_x,
                y: min_y,
                z,
            },
            Point3 {
                x: max_x,
                y: max_y,
                z,
            },
            Point3 {
                x: min_x,
                y: max_y,
                z,
            },
        ],
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

impl Application {
    /// `SCOPEBOX <x1> <y1> <x2> <y2> [name]`: create a named scope box.
    pub(crate) fn scope_box(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (raw_x1, raw_y1, raw_x2, raw_y2, raw_name) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ScopeBox(input)) => {
                (input.x1, input.y1, input.x2, input.y2, input.name.clone())
            }
            _ => {
                return Err(invalid(
                    "scopebox.payload",
                    "SCOPEBOX takes <x1> <y1> <x2> <y2> [name]",
                ))
            }
        };
        let x1 = validate_coordinate("x1", raw_x1)?;
        let y1 = validate_coordinate("y1", raw_y1)?;
        let x2 = validate_coordinate("x2", raw_x2)?;
        let y2 = validate_coordinate("y2", raw_y2)?;
        let min_x = x1.min(x2);
        let max_x = x1.max(x2);
        let min_y = y1.min(y2);
        let max_y = y1.max(y2);
        let width = max_x - min_x;
        let height = max_y - min_y;
        if width <= 0.0 {
            return Err(invalid(
                "scopebox.bounds",
                format!("x1 and x2 must differ; got x1={x1}, x2={x2}"),
            ));
        }
        if height <= 0.0 {
            return Err(invalid(
                "scopebox.bounds",
                format!("y1 and y2 must differ; got y1={y1}, y2={y2}"),
            ));
        }
        let drawing = self.drawing(command.document)?;
        let name = match raw_name.as_deref() {
            Some(name) => validate_name("scopebox.name", name)?,
            None => auto_name(drawing, "scope_box", "Scope Box"),
        };
        // The vertical span mirrors the accepted plan Y span; there is no
        // separate Z argument, and `Height3D` reports exactly this extent.
        let vertical = height;

        let psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("MinX", min_x),
                    real_property("MaxX", max_x),
                    real_property("MinY", min_y),
                    real_property("MaxY", max_y),
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Height3D", vertical),
                    real_property("MinZ", 0.0),
                    real_property("MaxZ", vertical),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "scope_box"),
                    text_property("Name", &name),
                    real_property("MinX", min_x),
                    real_property("MaxX", max_x),
                    real_property("MinY", min_y),
                    real_property("MaxY", max_y),
                ],
            ),
        ];
        let element = native_element("scope_box", &name, psets);
        let corners = [
            (min_x, min_y),
            (max_x, min_y),
            (max_x, max_y),
            (min_x, max_y),
        ];
        let mut entries = Vec::with_capacity(6);
        entries.push(
            ArchitectureEntry::new(closed_rectangle(min_x, min_y, max_x, max_y, 0.0))
                .with_element(element),
        );
        for (x, y) in corners {
            entries.push(ArchitectureEntry::new(SemanticGeometry::Line {
                start: Point3 { x, y, z: 0.0 },
                end: Point3 { x, y, z: vertical },
            }));
        }
        entries.push(ArchitectureEntry::new(closed_rectangle(
            min_x, min_y, max_x, max_y, vertical,
        )));
        let mut outcome = self.insert_with_bim(session, command, entries, "scopebox")?;
        let ids = outcome
            .objects
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "scopebox.applied".into(),
            message: format!(
                "SCOPEBOX: created `{name}` min=({min_x}, {min_y}) max=({max_x}, {max_y}) \
                 width={width} height={height} height3d={vertical}; {} entities (ids: {ids}; \
                 static reference boundary, view-crop integration NOT IMPLEMENTED)",
                outcome.objects.len()
            ),
        }];
        Ok(outcome)
    }
}
