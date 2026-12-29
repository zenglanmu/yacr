//! `SITESPLIT`: split one selected topographical surface by a vertical plane.
//!
//! The current selection must be exactly one whole top-level entity whose BIM
//! category is `toposurface` and whose geometry is a triangle `Mesh`. The
//! cutting line is given in the XY plane (`first` -> `second`); its vertical
//! plane is the half-space boundary `dot(p - first, n) = 0` with the left-hand
//! normal `n = normalize(-dy, dx, 0)`.
//!
//! Every source triangle is clipped with Sutherland–Hodgman into the two
//! closed half-spaces and each resulting polygon is fan-triangulated. The
//! positive side (the left of the directed line) becomes `"{base} 1"`, the
//! negative side `"{base} 2"`. Both new `AcDbSubDMesh` rows replace the source
//! row in one transaction / one revision / one undo step; undoing restores the
//! source row and its BIM block and removes both new rows.
//!
//! # Honest limits
//!
//! * The cutting plane is vertical in the XY sense only: the z coordinate of
//!   the line endpoints is ignored and the intersection keeps z linearly
//!   interpolated from the source triangle.
//! * `cad_domain::Mesh` stores only triangles; there is no polygonal face
//!   representation to convert. Invalid topology (an out-of-range triangle
//!   index or a non-finite vertex) is refused as `sitesplit.unsupported`.
//! * Clipped triangles are kept as an independent triangle soup per side:
//!   shared edges are duplicated, never welded. Areas are drawing units.
//! * A line that only touches a vertex or edge creates no triangle on the
//!   other side; that empty side is refused with `sitesplit.empty` before any
//!   write.
//! * A non-degenerate triangle with all three vertices on the cutting plane is
//!   assigned deterministically to the positive (left) side only; it is never
//!   duplicated into both halves. A surface lying wholly in the cut plane
//!   therefore leaves the negative side empty and is refused as
//!   `sitesplit.empty`.
//! * The selected mesh must be bare triangle geometry. Normals, face sources,
//!   vertex colours, UVs, a texture or PBR material are refused as
//!   `sitesplit.unsupported` instead of being silently dropped.

use super::*;

use cad_db::{BimElement, BimPatch, BimProperty, BimValue, DbEntity, DbObject};
use cad_domain::{Mesh, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::sync::Arc;

/// A vertex whose signed distance is within this tolerance is on the cut plane.
const ON_LINE_TOLERANCE: f64 = 1e-9;
/// Smallest signed-distance extent of an accepted cutting line (drawing units).
const LINE_TOLERANCE: f64 = 1e-12;
/// A clipped fan triangle is degenerate when its area is at most this fraction
/// of the source triangle's area.
const AREA_FRACTION: f64 = 1e-12;

/// The XY signed-distance function of the vertical plane through the line.
struct CutPlane {
    origin_x: f64,
    origin_y: f64,
    normal_x: f64,
    normal_y: f64,
}

impl CutPlane {
    /// Validate the XY endpoints and build the left-hand unit normal.
    fn new(first: Point3, second: Point3) -> CadResult<Self> {
        let finite = first.x.is_finite()
            && first.y.is_finite()
            && second.x.is_finite()
            && second.y.is_finite();
        let dx = second.x - first.x;
        let dy = second.y - first.y;
        let length = dx.hypot(dy);
        if !finite || !dx.is_finite() || !dy.is_finite() || !length.is_finite() {
            return Err(invalid(
                "sitesplit.line",
                "the cutting line endpoints must be finite XY points",
            ));
        }
        if length <= LINE_TOLERANCE {
            return Err(invalid(
                "sitesplit.line",
                format!(
                    "the cutting line ({}, {}) -> ({}, {}) has zero XY length",
                    first.x, first.y, second.x, second.y
                ),
            ));
        }
        Ok(Self {
            origin_x: first.x,
            origin_y: first.y,
            // Left-hand normal of the directed XY line: (-dy, dx) / length.
            normal_x: -dy / length,
            normal_y: dx / length,
        })
    }

    /// Signed XY distance; positive is the left side of first -> second.
    fn signed(&self, point: Point3) -> f64 {
        (point.x - self.origin_x) * self.normal_x + (point.y - self.origin_y) * self.normal_y
    }

    /// Signed distance with on-plane values snapped to exact zero so a vertex
    /// on the cut line never leaves a numerical sliver on the other side.
    fn snapped(&self, point: Point3) -> f64 {
        let distance = self.signed(point);
        if distance.abs() <= ON_LINE_TOLERANCE {
            0.0
        } else {
            distance
        }
    }
}

fn triangle_area(a: Point3, b: Point3, c: Point3) -> f64 {
    let ux = b.x - a.x;
    let uy = b.y - a.y;
    let uz = b.z - a.z;
    let vx = c.x - a.x;
    let vy = c.y - a.y;
    let vz = c.z - a.z;
    let cx = uy * vz - uz * vy;
    let cy = uz * vx - ux * vz;
    let cz = ux * vy - uy * vx;
    0.5 * (cx * cx + cy * cy + cz * cz).sqrt()
}

/// One clipped side before it is turned into a `Mesh`.
struct SplitMesh {
    vertices: Vec<Point3>,
    triangles: Vec<[u32; 3]>,
    area: f64,
}

impl SplitMesh {
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            area: 0.0,
        }
    }

    fn into_mesh(self) -> Mesh {
        Mesh {
            vertices: self.vertices,
            triangles: self.triangles,
            ..Mesh::default()
        }
    }
}

/// Refuse a mesh the clipper cannot split exactly as a triangle mesh.
fn validate_triangle_mesh(mesh: &Mesh) -> CadResult<()> {
    if !mesh.normals.is_empty()
        || !mesh.face_sources.is_empty()
        || !mesh.colors.is_empty()
        || !mesh.uvs.is_empty()
        || mesh.texture.is_some()
        || mesh.pbr.is_some()
    {
        return Err(invalid(
            "sitesplit.unsupported",
            "the selected mesh carries normals, face sources, colours, UVs or a \
             texture/PBR material; SITESPLIT splits a bare triangle mesh only and will \
             not drop those attributes",
        ));
    }
    if !mesh
        .vertices
        .iter()
        .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite())
    {
        return Err(invalid(
            "sitesplit.unsupported",
            "the selected mesh has a non-finite vertex; only a finite triangle mesh can be split",
        ));
    }
    let count = mesh.vertices.len();
    for triangle in &mesh.triangles {
        if triangle.iter().any(|index| *index as usize >= count) {
            return Err(invalid(
                "sitesplit.unsupported",
                "the selected mesh has a triangle index outside its vertex list; only a \
                 triangle mesh can be split",
            ));
        }
    }
    // `Mesh` has no polygon-face field: every stored face is already a
    // triangle, so there is no non-triangular face to reject beyond the index
    // and finiteness checks above.
    Ok(())
}

/// The point where the segment `a -> b` crosses the plane, using the already
/// snapped signed distances `sa` and `sb` (which must have opposite signs).
fn intersection(a: Point3, sa: f64, b: Point3, sb: f64) -> Point3 {
    let t = sa / (sa - sb);
    Point3 {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
    }
}

/// Sutherland–Hodgman clip of one triangle to one closed half-space.
fn clip_triangle(points: [Point3; 3], signs: [f64; 3], keep_positive: bool) -> Vec<Point3> {
    let inside = |sign: f64| {
        if keep_positive {
            sign >= 0.0
        } else {
            sign <= 0.0
        }
    };
    let mut out: Vec<Point3> = Vec::with_capacity(4);
    let mut previous = points[2];
    let mut previous_sign = signs[2];
    let mut previous_inside = inside(previous_sign);
    for index in 0..3 {
        let current = points[index];
        let current_sign = signs[index];
        let current_inside = inside(current_sign);
        if current_inside {
            if !previous_inside && previous_sign * current_sign < 0.0 {
                out.push(intersection(previous, previous_sign, current, current_sign));
            }
            out.push(current);
        } else if previous_inside && previous_sign * current_sign < 0.0 {
            out.push(intersection(previous, previous_sign, current, current_sign));
        }
        previous = current;
        previous_sign = current_sign;
        previous_inside = current_inside;
    }
    out
}

/// Clip the whole source mesh to one closed half-space and triangulate every
/// clipped polygon by a fan from its first vertex.
fn clip_side(mesh: &Mesh, plane: &CutPlane, keep_positive: bool) -> SplitMesh {
    let mut result = SplitMesh::new();
    for triangle in &mesh.triangles {
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        let source_area = triangle_area(a, b, c);
        let tolerance = AREA_FRACTION * source_area;
        let signs = [plane.snapped(a), plane.snapped(b), plane.snapped(c)];
        if signs.iter().all(|sign| *sign == 0.0) {
            // A triangle lying wholly in the cutting plane has no preferred
            // geometric side. Give it to the positive half only: writing it to
            // both halves would duplicate its area and could hide the empty
            // side of a surface that merely coincides with the cut plane.
            if !keep_positive {
                continue;
            }
        }
        let polygon = clip_triangle([a, b, c], signs, keep_positive);
        if polygon.len() < 3 {
            continue;
        }
        let mut valid: Vec<[usize; 3]> = Vec::new();
        for index in 1..polygon.len() - 1 {
            let area = triangle_area(polygon[0], polygon[index], polygon[index + 1]);
            if !(area.is_finite() && area > tolerance) {
                continue;
            }
            valid.push([0, index, index + 1]);
            result.area += area;
        }
        if valid.is_empty() {
            continue;
        }
        // Append only vertices referenced by a surviving triangle, so a
        // degenerate fan triangle near a very narrow cut cannot leave an
        // unreferenced vertex counted by `VertexCount`.
        let mut used = vec![false; polygon.len()];
        for triangle in &valid {
            for index in triangle {
                used[*index] = true;
            }
        }
        let mut remap = vec![u32::MAX; polygon.len()];
        for (index, keep) in used.iter().enumerate() {
            if *keep {
                remap[index] = result.vertices.len() as u32;
                result.vertices.push(polygon[index]);
            }
        }
        for triangle in valid {
            result
                .triangles
                .push([remap[triangle[0]], remap[triangle[1]], remap[triangle[2]]]);
        }
    }
    result
}

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

fn set_real_property(properties: &mut Vec<BimProperty>, name: &str, value: f64) {
    if let Some(property) = properties.iter_mut().find(|property| property.name == name) {
        match &mut property.value {
            BimValue::Real { value: slot, .. } => *slot = value,
            _ => {
                property.value = BimValue::Real {
                    value,
                    ifc_type: None,
                    unit: None,
                };
            }
        }
    } else {
        properties.push(real_property(name, value));
    }
}

fn set_integer_property(properties: &mut Vec<BimProperty>, name: &str, value: i64) {
    if let Some(property) = properties.iter_mut().find(|property| property.name == name) {
        property.value = BimValue::Integer(value);
    } else {
        properties.push(integer_property(name, value));
    }
}

fn set_text_property(properties: &mut Vec<BimProperty>, name: &str, value: &str) {
    if let Some(property) = properties.iter_mut().find(|property| property.name == name) {
        property.value = BimValue::Text(value.to_string());
    } else {
        properties.push(text_property(name, value));
    }
}

/// Clone the source element and update only this split surface's measured
/// properties and display name. Every other pset/property and all BIM metadata
/// (`source`, `evidence`, `level`, `element_type`, `material`, ...) is kept, so
/// the derived rows do not claim a provenance the source never had.
fn split_element(source: &BimElement, name: &str, part: &SplitMesh) -> BimElement {
    let mut element = source.clone();
    element.name = Some(name.to_string());
    let dimensions_index = match element
        .psets
        .iter()
        .position(|set| set.name == "Dimensions")
    {
        Some(index) => index,
        None => {
            element.psets.push(pset("Dimensions", Vec::new()));
            element.psets.len() - 1
        }
    };
    let dimensions = &mut element.psets[dimensions_index];
    set_real_property(&mut dimensions.properties, "Area", part.area);
    set_integer_property(
        &mut dimensions.properties,
        "VertexCount",
        part.vertices.len() as i64,
    );
    set_integer_property(
        &mut dimensions.properties,
        "TriangleCount",
        part.triangles.len() as i64,
    );
    let identity_index = match element
        .psets
        .iter()
        .position(|set| set.name == "Identity Data")
    {
        Some(index) => index,
        None => {
            element.psets.push(pset("Identity Data", Vec::new()));
            element.psets.len() - 1
        }
    };
    let identity = &mut element.psets[identity_index];
    if !identity
        .properties
        .iter()
        .any(|property| property.name == "Category")
    {
        identity
            .properties
            .push(text_property("Category", "toposurface"));
    }
    set_text_property(&mut identity.properties, "Name", name);
    element
}

/// The base surface name: explicit non-blank input, else the source element
/// name, else `TopoSurface`. Surrounding whitespace is trimmed so the two new
/// names are deterministic.
fn base_name(requested: Option<&str>, element: &BimElement) -> CadResult<String> {
    if let Some(name) = requested {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return validate_name("sitesplit.name", trimmed);
        }
    }
    if let Some(name) = element.name.as_deref() {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return validate_name("sitesplit.name", trimmed);
        }
    }
    Ok("TopoSurface".to_string())
}

impl Application {
    /// `SITESPLIT <x1> <y1> <x2> <y2> [name]`: split the selected topo surface.
    pub(crate) fn build_site_split(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (first, second, requested_name) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SiteSplit(input)) => {
                (input.first, input.second, input.name.as_deref())
            }
            _ => {
                return Err(invalid(
                    "sitesplit.payload",
                    "SITESPLIT takes first/second cutting-line points and an optional name",
                ))
            }
        };
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "sitesplit.selection",
                format!(
                    "select exactly one whole toposurface mesh first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let reference = &refs[0];
        if reference.document != command.document {
            return Err(invalid(
                "sitesplit.foreign",
                "the selected toposurface belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "sitesplit.selection",
                "SITESPLIT reads a whole top-level entity, never a block member or sub-element",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "sitesplit.selection",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if source.space != SpaceId::Model {
            return Err(invalid(
                "sitesplit.space",
                format!(
                    "entity {} is not in model space; SITESPLIT reads model-space \
                     toposurfaces only",
                    source.id.0
                ),
            ));
        }
        let Some(element) = drawing.bim_element(source.id).cloned() else {
            return Err(invalid(
                "sitesplit.not_toposurface",
                format!(
                    "entity {} carries no BIM identity; SITESPLIT needs a `toposurface` element",
                    source.id.0
                ),
            ));
        };
        if element.category.as_deref() != Some("toposurface") {
            return Err(invalid(
                "sitesplit.not_toposurface",
                format!(
                    "entity {} is BIM category {:?}, not `toposurface`",
                    source.id.0, element.category
                ),
            ));
        }
        let SemanticGeometry::Mesh(mesh) = &source.geometry else {
            return Err(invalid(
                "sitesplit.not_mesh",
                format!(
                    "entity {} ({}) is not a mesh; SITESPLIT only splits topographical meshes",
                    source.id.0, source.object.type_key
                ),
            ));
        };
        validate_triangle_mesh(mesh)?;
        let plane = CutPlane::new(first, second)?;
        let left = clip_side(mesh, &plane, true);
        let right = clip_side(mesh, &plane, false);
        if left.triangles.is_empty() || right.triangles.is_empty() {
            return Err(invalid(
                "sitesplit.empty",
                format!(
                    "the cutting line ({}, {}) -> ({}, {}) leaves one side empty ({} / {} \
                     triangles); SITESPLIT creates no empty surface",
                    first.x,
                    first.y,
                    second.x,
                    second.y,
                    left.triangles.len(),
                    right.triangles.len()
                ),
            ));
        }
        if !(left.area.is_finite() && left.area > 0.0 && right.area.is_finite() && right.area > 0.0)
        {
            return Err(invalid(
                "sitesplit.unsupported",
                "the clipped triangle areas are not finite positive numbers",
            ));
        }

        let base = base_name(requested_name, &element)?;
        let first_name = validate_name("sitesplit.name", &format!("{base} 1"))?;
        let second_name = validate_name("sitesplit.name", &format!("{base} 2"))?;
        let first_triangle_count = left.triangles.len();
        let second_triangle_count = right.triangles.len();
        let first_element = split_element(&element, &first_name, &left);
        let second_element = split_element(&element, &second_name, &right);
        let left_mesh = left.into_mesh();
        let right_mesh = right.into_mesh();

        let base_order = drawing
            .entities()
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut candidate = drawing;
        let transaction = crate::app_drawing::next_transaction_id();
        let first_id = candidate.allocate_entity_id();
        let second_id = candidate.allocate_entity_id();
        let first_entity = DbEntity {
            object: DbObject {
                id: ObjectId(first_id.0),
                type_key: source.object.type_key.clone(),
                revision: Revision(0),
                source_handle: None,
            },
            id: first_id,
            layer: source.layer,
            space: source.space.clone(),
            geometry: SemanticGeometry::Mesh(left_mesh),
            draw_order: base_order,
        };
        let second_entity = DbEntity {
            object: DbObject {
                id: ObjectId(second_id.0),
                type_key: source.object.type_key.clone(),
                revision: Revision(0),
                source_handle: None,
            },
            id: second_id,
            layer: source.layer,
            space: source.space.clone(),
            geometry: SemanticGeometry::Mesh(right_mesh),
            draw_order: base_order.saturating_add(1),
        };
        let change_set = candidate.apply_entity_changes_with_bim(
            "sitesplit",
            transaction,
            vec![
                (source.id, None),
                (first_id, Some(first_entity.clone())),
                (second_id, Some(second_entity.clone())),
            ],
            &[
                (source.id, None),
                (first_id, Some(first_element.clone())),
                (second_id, Some(second_element.clone())),
            ],
        )?;
        let original_name = element
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("unnamed");
        self.publish_candidate_with_bim(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "sitesplit".to_string(),
                patches: vec![
                    drawing_patch(source.id, Some(source.clone()), None),
                    drawing_patch(first_id, None, Some(first_entity.clone())),
                    drawing_patch(second_id, None, Some(second_entity.clone())),
                ],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            vec![
                BimPatch {
                    id: source.id,
                    before: Some(element.clone()),
                    after: None,
                },
                BimPatch {
                    id: first_id,
                    before: None,
                    after: Some(first_element.clone()),
                },
                BimPatch {
                    id: second_id,
                    before: None,
                    after: Some(second_element.clone()),
                },
            ],
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(first_id.0), ObjectId(second_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(first_id.0)),
                code: "sitesplit.created".into(),
                message: format!(
                    "SITESPLIT: split `{original_name}` by line ({}, {}) -> ({}, {}) into \
                     `{first_name}` ({first_triangle_count} triangles) and `{second_name}` \
                     ({second_triangle_count} triangles)",
                    first.x, first.y, second.x, second.y
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
