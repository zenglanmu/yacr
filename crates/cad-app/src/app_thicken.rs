//! `THICKEN`: offset one exact planar sheet body into a closed solid.
//!
//! The supported target is a `BodyKind::Sheet` with **one** planar face whose
//! single outer loop is a closed sequence of straight-line edges (no holes). The
//! solid is built exactly as a prism: the sheet polygon, a copy offset by the
//! typed distance along the outward normal, and one quad per edge. The source
//! sheet row is replaced by the new `AcDb3dSolid` in one transaction / one undo.
//!
//! Deliberate subset (NOT IMPLEMENTED): curved faces, inner loops (holes),
//! multi-face sheets, non-sequential loops, direction reversal and an offset of
//! an arbitrary solid face. Those are refused by name, never approximated.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use cad_db::{DbEntity, DbObject};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, Completeness, EntityId, Mesh, ObjectId, Point3,
    Precision, Revision, SemanticGeometry,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

/// Largest accepted wall thickness, matching the other bounded distances.
const MAX_THICKEN: f64 = 1_000_000.0;
/// Vertex-coincidence tolerance for the sheet loop.
const LOOP_TOLERANCE: f64 = 1e-9;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn scale(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| scale(v, 1.0 / length))
}

/// One planar polygon extracted from a sheet face.
struct SheetPolygon {
    points: Vec<Point3>,
    normal: Point3,
}

/// Read the single planar straight-line face of a sheet body.
fn sheet_polygon(body: &Body3d) -> CadResult<SheetPolygon> {
    if body.kind != BodyKind::Sheet {
        return Err(invalid(
            "thicken.not_sheet",
            "THICKEN offsets a sheet (surface) body; this row is not a sheet",
        ));
    }
    let brep = body.exact_brep().ok_or_else(|| {
        invalid(
            "thicken.no_exact",
            "the selected sheet has no exact B-Rep to offset",
        )
    })?;
    if brep.shells.len() != 1 || brep.shells[0].faces.len() != 1 {
        return Err(invalid(
            "thicken.unsupported_face",
            "THICKEN supports one planar face on one shell",
        ));
    }
    let face = &brep.shells[0].faces[0];
    let BrepSurface::Plane { normal, .. } = &face.surface else {
        return Err(invalid(
            "thicken.unsupported_face",
            "the sheet face is not planar",
        ));
    };
    if face.loops.len() != 1 {
        return Err(invalid(
            "thicken.unsupported_face",
            "a sheet face with inner loops (holes) is not supported",
        ));
    }
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let mut points: Vec<Point3> = Vec::new();
    let mut previous_end: Option<Point3> = None;
    for (index, edge) in face.loops[0].edges.iter().enumerate() {
        let BrepCurve::Line { start, end } = edge else {
            return Err(invalid(
                "thicken.unsupported_face",
                format!("edge {index} is not a straight line"),
            ));
        };
        let start = placement.apply(*start);
        let end = placement.apply(*end);
        if let Some(previous) = previous_end {
            let gap = sub(previous, start);
            if gap.x.hypot(gap.y).hypot(gap.z) > LOOP_TOLERANCE {
                return Err(invalid(
                    "thicken.unsupported_face",
                    format!("edge {index} is not connected to the previous edge"),
                ));
            }
        }
        let span = sub(end, start);
        if dot(span, span) <= 1e-18 {
            return Err(invalid(
                "thicken.unsupported_face",
                format!("edge {index} has zero length"),
            ));
        }
        points.push(start);
        previous_end = Some(end);
    }
    if points.len() < 3 {
        return Err(invalid(
            "thicken.unsupported_face",
            "the sheet loop has fewer than three vertices",
        ));
    }
    let first = points[0];
    let gap = sub(previous_end.expect("at least one edge"), first);
    if gap.x.hypot(gap.y).hypot(gap.z) > LOOP_TOLERANCE {
        return Err(invalid(
            "thicken.unsupported_face",
            "the sheet loop is not closed",
        ));
    }
    let signed = if face.reversed { -1.0 } else { 1.0 };
    let normal =
        normalized(scale(placement.apply_direction(*normal), signed)).ok_or_else(|| {
            invalid(
                "thicken.unsupported_face",
                "the sheet face normal is not a usable direction",
            )
        })?;
    // A CCW polygon around the outward normal.
    let mut area = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..points.len() {
        area = add(
            area,
            cross(points[index], points[(index + 1) % points.len()]),
        );
    }
    if dot(area, normal).abs() <= 1e-12 {
        return Err(invalid(
            "thicken.unsupported_face",
            "the sheet polygon is degenerate",
        ));
    }
    if dot(area, normal) < 0.0 {
        points.reverse();
    }
    Ok(SheetPolygon { points, normal })
}

/// One planar face from an outward-wound vertex cycle.
fn plane_face(id: u32, cycle: &[Point3]) -> CadResult<BrepFace> {
    let origin = cycle[0];
    let u_dir = normalized(sub(cycle[1], origin))
        .ok_or_else(|| invalid("thicken.unsupported_face", "a face edge has zero length"))?;
    let normal =
        normalized(cross(sub(cycle[1], origin), sub(cycle[2], origin))).ok_or_else(|| {
            invalid(
                "thicken.unsupported_face",
                "a face cycle is collinear or degenerate",
            )
        })?;
    Ok(BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    })
}

/// Build the prism B-Rep and its display mesh.
fn prism(sheet: &SheetPolygon, distance: f64) -> CadResult<(BrepData, Mesh)> {
    let count = sheet.points.len();
    let top: Vec<Point3> = sheet
        .points
        .iter()
        .map(|point| add(*point, scale(sheet.normal, distance)))
        .collect();
    let mut faces = Vec::with_capacity(count + 2);
    let mut bottom_cycle = sheet.points.clone();
    bottom_cycle.reverse();
    faces.push(plane_face(0, &bottom_cycle)?);
    faces.push(plane_face(1, &top)?);
    for index in 0..count {
        let next = (index + 1) % count;
        faces.push(plane_face(
            (index + 2) as u32,
            &[
                sheet.points[index],
                sheet.points[next],
                top[next],
                top[index],
            ],
        )?);
    }

    let mut vertices = sheet.points.clone();
    vertices.extend(top.iter().copied());
    let mut triangles = Vec::with_capacity((count - 2) * 2 + count * 2);
    for index in 1..count - 1 {
        triangles.push([0, (index + 1) as u32, index as u32]);
        triangles.push([
            count as u32,
            (count + index) as u32,
            (count + index + 1) as u32,
        ]);
    }
    for index in 0..count {
        let next = (index + 1) % count;
        triangles.push([index as u32, next as u32, (count + next) as u32]);
        triangles.push([index as u32, (count + next) as u32, (count + index) as u32]);
    }
    let mesh = Mesh {
        vertices,
        triangles,
        ..Mesh::default()
    };
    Ok((
        BrepData {
            shells: vec![BrepShell { id: 0, faces }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        mesh,
    ))
}

impl Application {
    /// `THICKEN <distance>`: offset one planar sheet body into a closed solid.
    pub(crate) fn thicken(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let distance = match &command.payload {
            CommandPayload::Thicken(distance) => *distance,
            CommandPayload::None => session
                .tool_parameter(ToolParameter::ThickenDistance)
                .number()
                .ok_or_else(|| invalid("thicken.distance", "the wall thickness is not set"))?,
            _ => {
                return Err(invalid(
                    "thicken.invalid_payload",
                    "THICKEN takes a distance",
                ))
            }
        };
        if !(distance.is_finite() && distance > 0.0 && distance <= MAX_THICKEN) {
            return Err(invalid(
                "thicken.distance",
                format!(
                    "the wall thickness must be finite and in (0, {MAX_THICKEN}], got {distance}"
                ),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(invalid(
                "thicken.selection",
                format!(
                    "THICKEN needs exactly one selected sheet body, got {}",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid(
                "thicken.foreign_document",
                "the selected sheet belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "thicken.not_addressable",
                "THICKEN reads a whole sheet row, never a block member or sub-element",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "thicken.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        let SemanticGeometry::Body3d(body) = &source.geometry else {
            return Err(invalid(
                "thicken.not_body",
                format!("entity {} is not a body", source.id.0),
            ));
        };
        let sheet = sheet_polygon(body)?;
        let (brep, mesh) = prism(&sheet, distance)?;

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let new_id = candidate.allocate_entity_id();
        let solid = DbEntity {
            object: DbObject {
                id: ObjectId(new_id.0),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: new_id,
            layer: source.layer,
            space: source.space.clone(),
            geometry: SemanticGeometry::Body3d(Box::new(Body3d {
                kind: BodyKind::Solid,
                exact: BodyExact::Exact(Box::new(brep)),
                display: BodyDisplay {
                    mesh,
                    edges: Vec::new(),
                    tolerance: None,
                    precision: Precision::Analytic,
                    completeness: Completeness::Complete,
                },
            })),
            draw_order: source.draw_order,
        };
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("thicken", transaction)?;
            staged.delete_entity(source.id)?;
            staged.insert_entity(solid.clone())?;
            staged.commit()?
        };
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "thicken".into(),
                patches: vec![
                    drawing_patch(source.id, Some(source.clone()), None),
                    drawing_patch(new_id, None, Some(solid.clone())),
                ],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(new_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(new_id.0)),
                code: "thicken.applied".into(),
                message: format!(
                    "THICKEN: offset a {}-vertex planar sheet by {distance} into a closed solid \
                     (curved faces, holes and direction reversal are NOT IMPLEMENTED; the sheet \
                     row was replaced)",
                    sheet.points.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
