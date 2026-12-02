//! `INTERFERENCECHECK`: bounded, read-only AABB interference screening.
//!
//! Two whole selected exact bodies and/or meshes are bounded by their display
//! geometry. Disjoint axis-aligned boxes **prove** the pair cannot interfere.
//! Overlapping boxes are only a **candidate**: exact solid/mesh boolean
//! interference is NOT IMPLEMENTED, and the report says so instead of claiming a
//! penetration that was never computed.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The AABB of one point stream; `None` for an empty or non-finite stream.
fn bounds<'a>(points: impl Iterator<Item = &'a Point3>) -> Option<(Point3, Point3)> {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    let mut any = false;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return None;
        }
        any = true;
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    any.then_some((min, max))
}

/// The world AABB of one selectable body or mesh row.
fn entity_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    match &entity.geometry {
        // The display cache is already in world space (the same cache the
        // renderer and section views use), so no placement is re-applied here.
        SemanticGeometry::Body3d(body) => bounds(
            body.display
                .mesh
                .vertices
                .iter()
                .chain(body.display.edges.iter().flatten()),
        ),
        SemanticGeometry::Mesh(mesh) => bounds(mesh.vertices.iter()),
        _ => None,
    }
}

impl Application {
    /// `INTERFERENCECHECK`: AABB-screen exactly two selected bodies/meshes.
    pub(crate) fn interference_check(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "interference.invalid_payload",
                "INTERFERENCECHECK takes no payload; select two bodies/meshes",
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.len() != 2 {
            return Err(invalid(
                "interference.selection",
                format!(
                    "INTERFERENCECHECK needs exactly two selected bodies or meshes, got {}",
                    references.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let mut rows = Vec::with_capacity(2);
        for reference in &references {
            if reference.document != command.document {
                return Err(invalid(
                    "interference.foreign_document",
                    "a selected body belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "interference.not_addressable",
                    "INTERFERENCECHECK reads whole body/mesh rows, never a block member or face/edge",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "interference.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let (min, max) = entity_bounds(entity).ok_or_else(|| {
                invalid(
                    "interference.not_solid",
                    format!(
                        "entity {} is not a body or mesh with a finite display box",
                        entity.id.0
                    ),
                )
            })?;
            rows.push((entity.id, min, max));
        }
        if rows[0].0 == rows[1].0 {
            return Err(invalid(
                "interference.same_entity",
                "select two different bodies/meshes",
            ));
        }
        let tolerance = 1e-9;
        let (a, b) = (&rows[0], &rows[1]);
        let id_a = rows[0].0 .0;
        let id_b = rows[1].0 .0;
        let separated = a.1.x > b.2.x + tolerance
            || b.1.x > a.2.x + tolerance
            || a.1.y > b.2.y + tolerance
            || b.1.y > a.2.y + tolerance
            || a.1.z > b.2.z + tolerance
            || b.1.z > a.2.z + tolerance;
        let mut diagnostics = Vec::with_capacity(3);
        for (id, min, max) in &rows {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "interference.bounds".into(),
                message: format!(
                    "INTERFERENCECHECK: entity {} AABB min=({:.6}, {:.6}, {:.6}) \
                     max=({:.6}, {:.6}, {:.6})",
                    id.0, min.x, min.y, min.z, max.x, max.y, max.z
                ),
            });
        }
        if separated {
            diagnostics.push(Diagnostic {
                object: None,
                code: "interference.none".into(),
                message: format!(
                    "INTERFERENCECHECK: entities {} and {} are AABB-disjoint, so they cannot \
                     interfere (an exact boolean check is unnecessary)",
                    id_a, id_b
                ),
            });
        } else {
            let overlap_min = Point3 {
                x: a.1.x.max(b.1.x),
                y: a.1.y.max(b.1.y),
                z: a.1.z.max(b.1.z),
            };
            let overlap_max = Point3 {
                x: a.2.x.min(b.2.x),
                y: a.2.y.min(b.2.y),
                z: a.2.z.min(b.2.z),
            };
            diagnostics.push(Diagnostic {
                object: None,
                code: "interference.candidate".into(),
                message: format!(
                    "INTERFERENCECHECK: entities {} and {} have overlapping AABBs \
                     min=({:.6}, {:.6}, {:.6}) max=({:.6}, {:.6}, {:.6}); this is a candidate \
                     only, exact boolean interference is NOT IMPLEMENTED",
                    id_a,
                    id_b,
                    overlap_min.x,
                    overlap_min.y,
                    overlap_min.z,
                    overlap_max.x,
                    overlap_max.y,
                    overlap_max.z
                ),
            });
        }
        Ok(CommandOutcome {
            objects: rows.iter().map(|(id, _, _)| ObjectId(id.0)).collect(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
