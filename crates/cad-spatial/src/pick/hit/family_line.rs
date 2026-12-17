#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const FAMILY_LINE: usize = 0;
pub(crate) const FAMILY_POLYLINE: usize = 1;
pub(crate) const FAMILY_CIRCLE: usize = 2;
pub(crate) const FAMILY_ARC: usize = 3;
pub(crate) const FAMILY_ELLIPSE: usize = 4;
pub(crate) const FAMILY_SPLINE: usize = 5;
pub(crate) const FAMILY_POINT: usize = 6;
pub(crate) const FAMILY_MESH: usize = 7;
pub(crate) const FAMILY_INSERT: usize = 8;
pub(crate) const FAMILY_OPAQUE: usize = 9;
pub(crate) const FAMILY_COMPOUND: usize = 10;
pub(crate) const FAMILY_TEXT: usize = 11;
pub(crate) const FAMILY_SHAPE: usize = 12;
pub(crate) const FAMILY_MASK: usize = 13;
pub(crate) const FAMILY_IMAGE: usize = 14;
pub(crate) const FAMILY_BODY: usize = 15;
pub(crate) const FAMILY_POINTCLOUD: usize = 16;
pub(crate) const PICK_FAMILIES: [&str; 17] = [
    "line",
    "polyline",
    "circle",
    "arc",
    "ellipse",
    "spline",
    "point",
    "mesh",
    "insert",
    "opaque",
    "compound",
    "text",
    "shape",
    "mask",
    "image",
    "body",
    "pointcloud",
];
pub(crate) struct PickProfile {
    visits: [usize; PICK_FAMILIES.len()],
    pub(crate) culls: [usize; PICK_FAMILIES.len()],
    pub(crate) narrow: [usize; PICK_FAMILIES.len()],
    total_visits: usize,
    bounds_samples: usize,
    bounds_ns: u128,
    precise_samples: usize,
    precise_ns: u128,
}
impl Default for PickProfile {
    fn default() -> Self {
        Self {
            visits: [0; PICK_FAMILIES.len()],
            culls: [0; PICK_FAMILIES.len()],
            narrow: [0; PICK_FAMILIES.len()],
            total_visits: 0,
            bounds_samples: 0,
            bounds_ns: 0,
            precise_samples: 0,
            precise_ns: 0,
        }
    }
}
impl PickProfile {
    pub(crate) fn visit(&mut self, family: usize) -> bool {
        self.visits[family] += 1;
        self.total_visits += 1;
        self.total_visits % 64 == 1
    }

    pub(crate) fn bounds_sample(&mut self, elapsed: std::time::Duration) {
        self.bounds_samples += 1;
        self.bounds_ns += elapsed.as_nanos();
    }

    pub(crate) fn precise_sample(&mut self, elapsed: std::time::Duration) {
        self.precise_samples += 1;
        self.precise_ns += elapsed.as_nanos();
    }

    pub(crate) fn log(&self) {
        let families = PICK_FAMILIES
            .iter()
            .enumerate()
            .filter(|(index, _)| self.visits[*index] != 0)
            .map(|(index, name)| {
                format!(
                    "{name}={}/{}/{}",
                    self.visits[index], self.culls[index], self.narrow[index]
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        eprintln!(
            "YACR_PROFILE_PICK spatial families=visits/culls/narrow[{families}] sample_every=64 bounds_samples={} bounds_sample_ms={:.3} precise_samples={} precise_sample_ms={:.3}",
            self.bounds_samples,
            self.bounds_ns as f64 / 1_000_000.0,
            self.precise_samples,
            self.precise_ns as f64 / 1_000_000.0,
        );
    }
}
pub(crate) fn pick_profile_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("YACR_PROFILE_PICK").is_some())
}
/// The stable profile/report name of a geometry's pick family.
///
/// Exposed to the crate's tests so the family a body is charged to (`"body"`,
/// never `"mesh"`) is asserted directly instead of inferred from a profile log.
#[cfg(test)]
pub(crate) fn geometry_family_name(geometry: &SemanticGeometry) -> &'static str {
    PICK_FAMILIES[geometry_family(geometry)]
}
pub(crate) fn geometry_family(geometry: &SemanticGeometry) -> usize {
    match geometry {
        SemanticGeometry::Line { .. } => FAMILY_LINE,
        SemanticGeometry::Polyline { .. } => FAMILY_POLYLINE,
        SemanticGeometry::Circle { .. } => FAMILY_CIRCLE,
        SemanticGeometry::Arc { .. } => FAMILY_ARC,
        SemanticGeometry::Ellipse { .. } => FAMILY_ELLIPSE,
        SemanticGeometry::Spline { .. } => FAMILY_SPLINE,
        SemanticGeometry::Point(_) => FAMILY_POINT,
        SemanticGeometry::Mesh(_) => FAMILY_MESH,
        SemanticGeometry::Insert { .. } => FAMILY_INSERT,
        SemanticGeometry::Opaque { .. } => FAMILY_OPAQUE,
        SemanticGeometry::Compound(_) => FAMILY_COMPOUND,
        // A dimension is picked like a compound: recurse into its display
        // children (ADR 0017 A.8).
        SemanticGeometry::Dimension(_) => FAMILY_COMPOUND,
        // A hatch is picked like a compound: its display holds the boundary
        // polylines and the fill mesh, so clicking inside the fill hits the
        // mesh (ADR 0018 A.2/E).
        SemanticGeometry::Hatch(_) => FAMILY_COMPOUND,
        // A multileader is picked like the compound it used to be: any leader
        // path, arrowhead, dogleg or text hit selects the whole entity
        // (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(_) => FAMILY_COMPOUND,
        // A table is picked like the compound it used to be: a grid-line or
        // cell-text hit selects the whole entity.
        SemanticGeometry::Table(_) => FAMILY_COMPOUND,
        SemanticGeometry::Text { .. } => FAMILY_TEXT,
        // ADR-0055: an `ATTDEF` picks through its text box.
        SemanticGeometry::AttributeDefinition(_) => FAMILY_TEXT,
        SemanticGeometry::Shape { .. } => FAMILY_SHAPE,
        SemanticGeometry::Mask { .. } => FAMILY_MASK,
        SemanticGeometry::Image { .. } => FAMILY_IMAGE,
        // A body is its own family: reporting it as `mesh` would hide that the
        // exact B-rep is what the body *is*, and the display cache is only a
        // tessellation of it.
        SemanticGeometry::Body3d(_) => FAMILY_BODY,
        SemanticGeometry::PointCloud { .. } => FAMILY_POINTCLOUD,
    }
}
/// Test one geometry item at its accumulated world transform.
///
/// Validates its options and ray, and never reports a hit for geometry it
/// cannot test (opaque payloads and unexpanded inserts are `Unsupported`).
pub fn hit_geometry(
    ray: &Ray3,
    geometry: &SemanticGeometry,
    transform: &Transform3,
    options: &PickOptions,
) -> CadResult<PickOutcome> {
    validate_ray(ray)?;
    options.validate()?;
    let params = TessellationParams {
        tolerance: options.tolerance,
        max_segments: MAX_PICK_SEGMENTS,
        ..TessellationParams::default()
    };
    let mut bounds_cache = PickBoundsCache::new();
    hit_validated(
        ray,
        geometry,
        transform,
        options,
        params,
        None,
        &mut bounds_cache,
    )
}
