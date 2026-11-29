#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone)]
pub struct SpatialEntry {
    pub source: SelectionRef,
    pub bounds: Bounds3,
}
/// A precise pick: the selected object, the world point, and the depth.
#[derive(Debug, Clone, PartialEq)]
pub struct PickHit {
    /// Exact identity of the hit: `document + entity + instance + sub_element`.
    /// The sub-element is resolved from the geometry (see
    /// [`pick::GeometryHit::sub_element`]).
    pub source: SelectionRef,
    pub point: Point3,
    /// Distance along the unit pick ray; the primary hit ordering.
    pub distance: f64,
    /// Perpendicular distance from the ray; the tie-break at equal depth.
    pub offset: f64,
    pub precision: Precision,
    pub geometry_source: GeometrySource,
    /// Machine key explaining why `source.sub_element` is `None` for geometry
    /// that is *sub-element-addressable* (a mesh face). `None` when the
    /// geometry has no sub-element concept at all (lines, curves, points) or
    /// when a sub-element was resolved. Never translated prose.
    pub sub_element_reason: Option<&'static str>,
}
pub trait SpatialIndex {
    fn rebuild(&mut self, entries: &[SpatialEntry]) -> CadResult<()>;
    fn update(&mut self, inserted: &[SpatialEntry], removed: &[SelectionRef]) -> CadResult<()>;
    fn query_bounds(&self, bounds: &Bounds3) -> CadResult<Vec<SelectionRef>>;
    fn ray_candidates(&self, ray: &Ray3) -> CadResult<Vec<SelectionRef>>;
}
/// Grid-based spatial index.
///
/// Bounds must be finite and ordered on every axis; zero extent is allowed.
/// Rays follow [`validate_ray`]. Invalid input returns [`CadError::InvalidInput`],
/// including queries against an empty index, and rejected rebuilds or updates
/// leave the previous index unchanged.
pub struct GridSpatialIndex {
    entries: Vec<SpatialEntry>,
    /// Shared X/Y grid arithmetic (see [`grid`]).
    layout: grid::GridLayout,
    cells: Vec<Vec<u32>>,
    built: bool,
}
impl Default for GridSpatialIndex {
    fn default() -> Self {
        GridSpatialIndex {
            entries: Vec::new(),
            layout: grid::GridLayout::empty(),
            cells: Vec::new(),
            built: false,
        }
    }
}
impl GridSpatialIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    fn layout(&mut self, target_cells: usize) {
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
        for e in &self.entries {
            min = Point3 {
                x: min.x.min(e.bounds.min.x),
                y: min.y.min(e.bounds.min.y),
                z: min.z.min(e.bounds.min.z),
            };
            max = Point3 {
                x: max.x.max(e.bounds.max.x),
                y: max.y.max(e.bounds.max.y),
                z: max.z.max(e.bounds.max.z),
            };
        }
        if !min.x.is_finite() || !max.x.is_finite() {
            self.layout = grid::GridLayout::empty();
            self.cells.clear();
            self.built = true;
            return;
        }
        // The shared grid arithmetic; `GridSpatialIndex` keeps its own (fine)
        // sizing inputs so its behaviour is unchanged by the extraction.
        self.layout = grid::layout(
            min,
            max,
            target_cells.max(1) as f64,
            grid::GridSizing {
                extent_eps: 1e-6,
                cell_eps: grid::MIN_CELL_EXTENT,
                max_dim: 1024,
            },
        );
        self.cells = vec![Vec::new(); self.layout.cell_count()];
        let cols = self.layout.cols;
        for (i, e) in self.entries.iter().enumerate() {
            let (c0, r0) = self.layout.cell_of(e.bounds.min.x, e.bounds.min.y);
            let (c1, r1) = self.layout.cell_of(e.bounds.max.x, e.bounds.max.y);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    self.cells[r * cols + c].push(i as u32);
                }
            }
        }
        self.built = true;
    }

    fn query_cells(&self, b: &Bounds3) -> Vec<SelectionRef> {
        if !self.built || self.cells.is_empty() {
            return Vec::new();
        }
        let (c0, r0) = self.layout.cell_of(b.min.x, b.min.y);
        let (c1, r1) = self.layout.cell_of(b.max.x, b.max.y);
        let cols = self.layout.cols;
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                for &idx in &self.cells[r * cols + c] {
                    if seen.insert(idx) {
                        let e = &self.entries[idx as usize];
                        if intersects(&e.bounds, b) {
                            out.push(e.source.clone());
                        }
                    }
                }
            }
        }
        out
    }
}
impl SpatialIndex for GridSpatialIndex {
    fn rebuild(&mut self, entries: &[SpatialEntry]) -> CadResult<()> {
        for entry in entries {
            validate_bounds(&entry.bounds)?;
        }
        self.entries = entries.to_vec();
        let target = (entries.len() / 4).clamp(16, 65536);
        self.layout(target);
        Ok(())
    }

    fn update(&mut self, inserted: &[SpatialEntry], removed: &[SelectionRef]) -> CadResult<()> {
        // Reject the entire change before removing any existing entries.
        for entry in inserted {
            validate_bounds(&entry.bounds)?;
        }
        if !removed.is_empty() {
            let removed: std::collections::BTreeSet<_> = removed.iter().map(source_key).collect();
            self.entries
                .retain(|e| !removed.contains(&source_key(&e.source)));
        }
        self.entries.extend(inserted.iter().map(|e| SpatialEntry {
            source: e.source.clone(),
            bounds: e.bounds,
        }));
        let target = (self.entries.len() / 4).clamp(16, 65536);
        self.layout(target);
        Ok(())
    }

    fn query_bounds(&self, bounds: &Bounds3) -> CadResult<Vec<SelectionRef>> {
        validate_bounds(bounds)?;
        Ok(self.query_cells(bounds))
    }

    fn ray_candidates(&self, ray: &Ray3) -> CadResult<Vec<SelectionRef>> {
        validate_ray(ray)?;
        if !self.built || self.entries.is_empty() {
            return Ok(Vec::new());
        }
        // Broad phase: entries whose AABB the ray passes within a generous
        // radius. Precise hit tests happen against the actual geometry later.
        let mut out = Vec::new();
        for e in &self.entries {
            if ray_hits_aabb(ray, &e.bounds) {
                out.push(e.source.clone());
            }
        }
        Ok(out)
    }
}
/// Bounds may have zero extent, but every axis must be finite and ordered.
pub(crate) fn validate_bounds(bounds: &Bounds3) -> CadResult<()> {
    for (min, max) in [
        (bounds.min.x, bounds.max.x),
        (bounds.min.y, bounds.max.y),
        (bounds.min.z, bounds.max.z),
    ] {
        if !min.is_finite() || !max.is_finite() {
            return Err(CadError::InvalidInput(
                "spatial bounds are not finite".into(),
            ));
        }
        if min > max {
            return Err(CadError::InvalidInput("spatial bounds are inverted".into()));
        }
    }
    Ok(())
}
pub(crate) fn source_key(s: &SelectionRef) -> (DocumentId, EntityId, Vec<(EntityId, String)>) {
    (
        s.document,
        s.entity,
        s.instance.0.iter().map(|id| (*id, String::new())).collect(),
    )
}
pub(crate) fn intersects(a: &Bounds3, b: &Bounds3) -> bool {
    a.min.x <= b.max.x
        && a.max.x >= b.min.x
        && a.min.y <= b.max.y
        && a.max.y >= b.min.y
        && a.min.z <= b.max.z
        && a.max.z >= b.min.z
}
/// Slab test for a ray against an axis-aligned box.
pub(crate) fn ray_hits_aabb(ray: &Ray3, b: &Bounds3) -> bool {
    let mut tmin = f64::NEG_INFINITY;
    let mut tmax = f64::INFINITY;
    for axis in 0..3 {
        let (o, d, lo, hi) = match axis {
            0 => (ray.origin.x, ray.direction.x, b.min.x, b.max.x),
            1 => (ray.origin.y, ray.direction.y, b.min.y, b.max.y),
            _ => (ray.origin.z, ray.direction.z, b.min.z, b.max.z),
        };
        if d.abs() < 1e-12 {
            if o < lo || o > hi {
                return false;
            }
        } else {
            let mut t1 = (lo - o) / d;
            let mut t2 = (hi - o) / d;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    tmax >= 0.0
}
/// Placeholder kept for hosts that have not installed a real index.
pub struct PendingSpatialIndex;
impl SpatialIndex for PendingSpatialIndex {
    fn rebuild(&mut self, _: &[SpatialEntry]) -> CadResult<()> {
        Err(CadError::NotImplemented("spatial.rebuild"))
    }
    fn update(&mut self, _: &[SpatialEntry], _: &[SelectionRef]) -> CadResult<()> {
        Err(CadError::NotImplemented("spatial.update"))
    }
    fn query_bounds(&self, _: &Bounds3) -> CadResult<Vec<SelectionRef>> {
        Err(CadError::NotImplemented("spatial.query_bounds"))
    }
    fn ray_candidates(&self, _: &Ray3) -> CadResult<Vec<SelectionRef>> {
        Err(CadError::NotImplemented("spatial.ray_candidates"))
    }
}
