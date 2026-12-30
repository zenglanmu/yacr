//! `SECTIONBOX`: one named 3D wireframe section-box reference frame.
//!
//! `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` creates a static axis-aligned
//! section box from two opposite corners. Both corners are normalised to
//! min/max on every axis, so either corner order (and mixed orders across
//! axes) produces the same box. The 3D extent is the explicit difference
//! (`x2 - x1`, `y2 - y1`, `z2 - z1`); all six coordinates must be finite and
//! at most `1_000_000` in magnitude, and every axis must have a positive
//! extent.
//!
//! Geometry is a light wireframe of twelve ordinary model-space `AcDbLine`
//! rows, so no exact solid modeler is needed. The edge order is deterministic
//! and fixed:
//!
//! 1. bottom rectangle at `z = min_z`, four edges walking the corners
//!    `min/min -> max/min -> max/max -> min/max -> min/min`;
//! 2. top rectangle at `z = max_z`, the same four-edge walk;
//! 3. four vertical edges, one per corner, from `z = min_z` to `z = max_z`
//!    in the corner order `(min_x, min_y)`, `(max_x, min_y)`,
//!    `(max_x, max_y)`, `(min_x, max_y)`.
//!
//! The first bottom edge carries the `section_box` BIM identity; all twelve
//! rows are inserted by the shared `insert_with_bim` funnel: Model space, the
//! session's active layer, consecutive `draw_order` values starting one past
//! the current maximum model draw order, one revision and one undo step. The
//! command is create-only: each run adds a new box and auto-names it
//! `auto_name(drawing, "section_box", "Section Box")` (`Section Box 1`,
//! `Section Box 2`, ...). There is no name parameter.
//!
//! # Honest limits
//!
//! * A section box is a **static reference frame**. It does not clip, crop
//!   or filter any view or section, does not hide geometry outside it, and is
//!   not linked to any viewport; automatic clipping integration is NOT
//!   IMPLEMENTED.
//! * The stored offsets are drawing units, never silently relabelled as
//!   metres.
//! * The 3D wireframe is a simple reference outline, not an exact B-rep body.

use super::*;

/// Largest absolute coordinate this bounded command accepts.
const MAX_SECTION_BOX_EXTENT: f64 = 1_000_000.0;

fn validate_coordinate(what: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_SECTION_BOX_EXTENT {
        return Err(invalid(
            "sectionbox.origin",
            format!(
                "the {what} coordinate must be finite and at most {MAX_SECTION_BOX_EXTENT} in \
                 magnitude, got {value}"
            ),
        ));
    }
    Ok(value)
}

fn edge(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}

impl Application {
    /// `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`: create a 3D section-box
    /// wireframe reference frame.
    pub(crate) fn section_box(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (raw_x1, raw_y1, raw_z1, raw_x2, raw_y2, raw_z2) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SectionBox(input)) => {
                (input.x1, input.y1, input.z1, input.x2, input.y2, input.z2)
            }
            _ => {
                return Err(invalid(
                    "sectionbox.payload",
                    "SECTIONBOX takes <x1> <y1> <z1> <x2> <y2> <z2>",
                ))
            }
        };
        let x1 = validate_coordinate("x1", raw_x1)?;
        let y1 = validate_coordinate("y1", raw_y1)?;
        let z1 = validate_coordinate("z1", raw_z1)?;
        let x2 = validate_coordinate("x2", raw_x2)?;
        let y2 = validate_coordinate("y2", raw_y2)?;
        let z2 = validate_coordinate("z2", raw_z2)?;
        let min_x = x1.min(x2);
        let max_x = x1.max(x2);
        let min_y = y1.min(y2);
        let max_y = y1.max(y2);
        let min_z = z1.min(z2);
        let max_z = z1.max(z2);
        let width = max_x - min_x;
        let height = max_y - min_y;
        let depth = max_z - min_z;
        if width <= 0.0 {
            return Err(invalid(
                "sectionbox.bounds",
                format!("x1 and x2 must differ; got x1={x1}, x2={x2}"),
            ));
        }
        if height <= 0.0 {
            return Err(invalid(
                "sectionbox.bounds",
                format!("y1 and y2 must differ; got y1={y1}, y2={y2}"),
            ));
        }
        if depth <= 0.0 {
            return Err(invalid(
                "sectionbox.bounds",
                format!("z1 and z2 must differ; got z1={z1}, z2={z2}"),
            ));
        }
        let drawing = self.drawing(command.document)?;
        let name = auto_name(drawing, "section_box", "Section Box");

        let psets = vec![
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "section_box"),
                    text_property("Name", &name),
                ],
            ),
            pset(
                "Dimensions",
                vec![
                    real_property("MinX", min_x),
                    real_property("MaxX", max_x),
                    real_property("MinY", min_y),
                    real_property("MaxY", max_y),
                    real_property("MinZ", min_z),
                    real_property("MaxZ", max_z),
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Depth", depth),
                ],
            ),
        ];
        let element = native_element("section_box", &name, psets);
        let corners = [
            (min_x, min_y),
            (max_x, min_y),
            (max_x, max_y),
            (min_x, max_y),
        ];
        let mut entries = Vec::with_capacity(12);
        // Bottom rectangle at z = min_z: C0->C1, C1->C2, C2->C3, C3->C0.
        for index in 0..4 {
            let (sx, sy) = corners[index];
            let (ex, ey) = corners[(index + 1) % 4];
            let entry = ArchitectureEntry::new(edge(
                Point3 {
                    x: sx,
                    y: sy,
                    z: min_z,
                },
                Point3 {
                    x: ex,
                    y: ey,
                    z: min_z,
                },
            ));
            // BIM identity hangs off the first bottom edge only.
            let entry = if index == 0 {
                entry.with_element(element.clone())
            } else {
                entry
            };
            entries.push(entry);
        }
        // Top rectangle at z = max_z, same edge walk.
        for index in 0..4 {
            let (sx, sy) = corners[index];
            let (ex, ey) = corners[(index + 1) % 4];
            entries.push(ArchitectureEntry::new(edge(
                Point3 {
                    x: sx,
                    y: sy,
                    z: max_z,
                },
                Point3 {
                    x: ex,
                    y: ey,
                    z: max_z,
                },
            )));
        }
        // Four vertical edges at the corner order C0..C3.
        for (x, y) in corners {
            entries.push(ArchitectureEntry::new(edge(
                Point3 { x, y, z: min_z },
                Point3 { x, y, z: max_z },
            )));
        }
        let mut outcome = self.insert_with_bim(session, command, entries, "sectionbox")?;
        let ids = outcome
            .objects
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "sectionbox.applied".into(),
            message: format!(
                "SECTIONBOX: created `{name}` min=({min_x}, {min_y}, {min_z}) \
                 max=({max_x}, {max_y}, {max_z}) width={width} height={height} depth={depth}; \
                 {} entities (ids: {ids}; static reference frame, section clipping NOT \
                 IMPLEMENTED)",
                outcome.objects.len()
            ),
        }];
        Ok(outcome)
    }
}
