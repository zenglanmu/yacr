//! Concept-domain face inference: a point captured over a mesh face lands on
//! that face's plane, and later points stay on the same plane until the cursor
//! is over another face (SketchUp's sticky "on face" inference).
//!
//! Only a **drawing** capture in the **concept** application domain is affected.
//! The pick path is the same one click-select and hover use, so a face that
//! cannot be picked cannot invent an inference plane. The inference is session
//! state: it never writes the document, and it is cleared when a new tool starts
//! or the capture is cancelled.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{ApplicationDomain, DocumentId, EntityId, Point3, SemanticGeometry};

/// One mesh face the capture has inferred.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FaceInference {
    pub(crate) document: DocumentId,
    pub(crate) entity: EntityId,
    pub(crate) key: String,
    pub(crate) normal: Point3,
    pub(crate) origin: Point3,
}

impl HostCore {
    /// Drop the sticky face; a new tool or a cancel starts clean.
    pub(super) fn clear_face_inference(&self) {
        self.face_inference.borrow_mut().take();
    }

    /// Project a captured point onto the inferred face plane.
    ///
    /// The `logical` point is the pixel the user indicated, `world` is the
    /// work-plane point the session would otherwise capture. A hit on a mesh
    /// face installs (or switches) the sticky plane and returns the exact hit
    /// point; later points are the camera ray's intersection with that plane, so
    /// snapping to a vertex/edge still runs afterwards in `capture_tool_point`.
    pub(super) fn face_inference_point(
        &self,
        logical: [f64; 2],
        world: Point3,
    ) -> CadResult<Point3> {
        if !self.face_inference_enabled() {
            return Ok(world);
        }
        if let Some(hit) = self.pick_hit_at(logical)? {
            if let Some(face) = self.face_from_hit(&hit) {
                let same = self
                    .face_inference
                    .borrow()
                    .as_ref()
                    .is_some_and(|stored| stored == &face);
                *self.face_inference.borrow_mut() = Some(face);
                if !same {
                    return Ok(hit.point);
                }
            }
        }
        if let Some(face) = self.face_inference.borrow().clone() {
            if let Some(point) = self.intersect_face(&face, logical) {
                return Ok(point);
            }
        }
        Ok(self.pick_hit_at(logical)?.map_or(world, |hit| hit.point))
    }

    fn face_inference_enabled(&self) -> bool {
        let controller = self.controller.borrow();
        // This slice deliberately shares the session snap toggle: OSNAP off
        // means raw work-plane points (the construction evidence relies on it),
        // and only the LINE capture has arbitrary-3D semantics to project. A
        // +Z-constrained RECTANG/POLYGON must keep its work plane.
        controller.effective_application_domain() == Some(ApplicationDomain::Concept)
            && controller.session.snap_enabled()
            && matches!(
                controller.session.draw_kind(),
                Some(cad_app::DrawToolKind::Line)
            )
    }

    fn face_from_hit(&self, hit: &cad_app::picking::PickHit) -> Option<FaceInference> {
        let sub = hit.source.sub_element.as_ref()?;
        // An edge pick is still on the surface, but it does not name the face
        // plane; the edge/vertex snap handles that click instead.
        if sub.source_key.starts_with("mesh:edge:") {
            return None;
        }
        let controller = self.controller.borrow();
        let document = controller
            .application
            .workspace
            .documents
            .get(&hit.source.document)?;
        let entity = document.drawing.entity(hit.source.entity)?;
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            return None;
        };
        let (normal, origin) = mesh_face_plane(mesh, &sub.source_key)?;
        Some(FaceInference {
            document: hit.source.document,
            entity: hit.source.entity,
            key: sub.source_key.clone(),
            normal,
            origin,
        })
    }

    fn intersect_face(&self, face: &FaceInference, logical: [f64; 2]) -> Option<Point3> {
        let controller = self.controller.borrow();
        if face.document != controller.document_id {
            return None;
        }
        let document = controller
            .application
            .workspace
            .documents
            .get(&face.document)?;
        let entity = document.drawing.entity(face.entity)?;
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            return None;
        };
        if !mesh
            .face_sources
            .iter()
            .any(|source| source.as_ref().is_some_and(|id| id.source_key == face.key))
        {
            return None;
        }
        let viewport = controller
            .application
            .workspace
            .viewports
            .get(&controller.viewport_id)?;
        let ray = viewport
            .camera
            .screen_to_ray(logical, viewport.logical_size)?;
        let denominator = dot(ray.direction, face.normal);
        if denominator.abs() <= 1e-12 {
            return None;
        }
        let distance = dot(sub(face.origin, ray.origin), face.normal) / denominator;
        if !distance.is_finite() || distance < 0.0 {
            return None;
        }
        Some(add(ray.origin, mul(ray.direction, distance)))
    }
}

/// The plane of one `face_sources` region, or `None` when the region is not a
/// single planar disk. The averaged normal is only trusted after every region
/// vertex is checked against it.
fn mesh_face_plane(mesh: &cad_domain::Mesh, key: &str) -> Option<(Point3, Point3)> {
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let mut origin: Option<Point3> = None;
    let mut points: Vec<Point3> = Vec::new();
    for (triangle, source) in mesh.triangles.iter().zip(mesh.face_sources.iter()) {
        if source.as_ref().map(|id| id.source_key.as_str()) != Some(key) {
            continue;
        }
        let a = *mesh.vertices.get(triangle[0] as usize)?;
        let b = *mesh.vertices.get(triangle[1] as usize)?;
        let c = *mesh.vertices.get(triangle[2] as usize)?;
        normal = add(normal, cross(sub(b, a), sub(c, a)));
        origin.get_or_insert(a);
        points.extend([a, b, c]);
    }
    let origin = origin?;
    let length = dot(normal, normal).sqrt();
    if length <= 1e-12 {
        return None;
    }
    let normal = mul(normal, 1.0 / length);
    let scale = mesh.vertices.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    if points
        .iter()
        .any(|point| dot(sub(*point, origin), normal).abs() > 1e-6 * scale)
    {
        return None;
    }
    Some((normal, origin))
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn mul(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
