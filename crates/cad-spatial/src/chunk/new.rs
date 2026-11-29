#![allow(unused_imports, unused_macros)]
use super::*;

impl ChunkGridIndex {
    pub fn new() -> Self {
        ChunkGridIndex {
            layout: GridLayout::empty(),
            chunks: Vec::new(),
            oversized: Vec::new(),
            entry_count: 0,
            built: false,
        }
    }

    /// Build from `(payload, bounds)` pairs.
    ///
    /// Rejects a non-finite or inverted box with [`CadError::InvalidInput`];
    /// a caller that cannot prove a box must not offer one (it belongs in an
    /// always-candidate list instead).
    pub fn build(entries: &[(u32, Bounds3)]) -> CadResult<Self> {
        for (_, bounds) in entries {
            validate_bounds(bounds)?;
        }
        let mut index = Self::new();
        index.layout(entries);
        Ok(index)
    }

    /// Number of indexed (bounded) entries.
    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// Number of entries kept in the oversized list.
    pub fn oversized_count(&self) -> usize {
        self.oversized.len()
    }

    /// Number of chunks in the top-level grid.
    pub fn chunk_count(&self) -> usize {
        self.layout.cell_count()
    }

    /// Number of chunks that hold a non-empty local R-tree. A diagnostic for
    /// tests and evidence.
    pub fn rstar_chunks(&self) -> usize {
        self.chunks
            .iter()
            .filter(|tree| tree.as_ref().is_some_and(|t| t.size() > 0))
            .count()
    }

    /// Entries stored in one chunk's local index (0 for an empty chunk). A
    /// diagnostic for tests and evidence.
    pub fn chunk_entry_count(&self, chunk: usize) -> usize {
        self.chunks
            .get(chunk)
            .and_then(|tree| tree.as_ref())
            .map_or(0, |tree| tree.size())
    }

    /// Total entries stored across the two-level structure (chunk locals plus
    /// the oversized list). With the loose-bound rule this equals
    /// [`Self::entry_count`]: no entry is duplicated across cells. A diagnostic
    /// for tests and evidence.
    pub fn stored_entry_count(&self) -> usize {
        self.chunks
            .iter()
            .flatten()
            .map(|tree| tree.size())
            .sum::<usize>()
            + self.oversized.len()
    }

    /// How many chunks' local trees hold `payload` (0, 1, or — only if the
    /// loose-bound rule were broken — more). A diagnostic for tests.
    pub fn chunk_placements(&self, payload: u32) -> usize {
        self.chunks
            .iter()
            .flatten()
            .filter(|tree| tree.iter().any(|e| e.payload == payload))
            .count()
    }

    /// Grid origin (X/Y); a diagnostic for tests and evidence.
    pub fn grid_origin(&self) -> Point3 {
        self.layout.origin()
    }

    /// Grid cell size (X/Y); a diagnostic for tests and evidence.
    pub fn cell_size(&self) -> f64 {
        self.layout.cell
    }

    /// Grid dimensions `(cols, rows)`; a diagnostic for tests and evidence.
    pub fn grid_dimensions(&self) -> (usize, usize) {
        (self.layout.cols, self.layout.rows)
    }

    fn layout(&mut self, entries: &[(u32, Bounds3)]) {
        self.entry_count = entries.len();
        self.oversized.clear();
        let mut min = Point3 {
            x: f64::INFINITY,
            y: f64::INFINITY,
            z: 0.0,
        };
        let mut max = Point3 {
            x: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
            z: 0.0,
        };
        for (_, b) in entries {
            min.x = min.x.min(b.min.x);
            min.y = min.y.min(b.min.y);
            max.x = max.x.max(b.max.x);
            max.y = max.y.max(b.max.y);
        }
        if entries.is_empty() || !min.x.is_finite() || !max.x.is_finite() {
            self.layout = GridLayout::empty();
            self.chunks.clear();
            self.built = true;
            return;
        }
        // Coarse, pick-specific sizing: the chunk count follows the entry count
        // and a target entries-per-chunk (with a floor for tiny scenes), not the
        // fixed 65 536-cell cap `GridSpatialIndex` uses. The grid arithmetic
        // itself is shared (`crate::grid`).
        let target =
            (entries.len() / TARGET_ENTRIES_PER_CHUNK).clamp(MIN_CHUNKS, MAX_CHUNKS) as f64;
        self.layout = grid::layout(
            min,
            max,
            target,
            GridSizing {
                extent_eps: MIN_CELL_EXTENT,
                cell_eps: MIN_CELL_EXTENT,
                max_dim: MAX_GRID_DIM,
            },
        );
        let cols = self.layout.cols;
        let cell = self.layout.cell;

        // Assign every entry to exactly one loose cell, or to the oversized
        // list when it does not fit one.
        let half = cell * LOOSE_HALF_CELL;
        let mut acc: Vec<Vec<ChunkEntry>> = vec![Vec::new(); self.layout.cell_count()];
        for (payload, bounds) in entries {
            let cx = 0.5 * (bounds.min.x + bounds.max.x);
            let cy = 0.5 * (bounds.min.y + bounds.max.y);
            let (c, r) = self.layout.cell_of(cx, cy);
            let (cell_lo_x, cell_lo_y) = self.layout.cell_origin(c, r);
            let fits = bounds.min.x >= cell_lo_x - half
                && bounds.max.x <= cell_lo_x + cell + half
                && bounds.min.y >= cell_lo_y - half
                && bounds.max.y <= cell_lo_y + cell + half;
            let entry = ChunkEntry::new(*payload, bounds);
            if fits {
                acc[r * cols + c].push(entry);
            } else {
                self.oversized.push(entry);
            }
        }
        // Build-once, immutable snapshot (ADR-0012 §7): each chunk becomes an
        // `rstar` R-tree built with `bulk_load`, immutable afterwards.
        self.chunks = acc
            .into_iter()
            .map(|entries| (!entries.is_empty()).then(|| build_chunk_tree(entries)))
            .collect();
        self.built = true;
    }

    /// The chunks whose *loose* cells overlap a query rectangle, as an
    /// inclusive cell range. The rectangle is expanded by the loose margin
    /// (half a cell) because an entry is found only in its own cell, and its
    /// loose cell may reach half a cell beyond that cell's edge.
    fn loose_cell_range(&self, lo: Point3, hi: Point3) -> (usize, usize, usize, usize) {
        let half = self.layout.cell * LOOSE_HALF_CELL;
        let (c0, r0) = self.layout.cell_of(lo.x - half, lo.y - half);
        let (c1, r1) = self.layout.cell_of(hi.x + half, hi.y + half);
        (c0, r0, c1, r1)
    }

    /// Tolerance-expanded ray candidates as ascending payloads.
    pub fn ray_candidates(&self, ray: &Ray3, tolerance: f64) -> CadResult<Vec<u32>> {
        validate_ray(ray)?;
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(CadError::InvalidInput(
                "spatial query tolerance must be finite and > 0".into(),
            ));
        }
        if !self.built || self.entry_count == 0 {
            return Ok(Vec::new());
        }
        let mut out: Vec<u32> = Vec::new();
        if let Some((lo, hi)) = self.query_region(ray, tolerance) {
            // Each visited chunk's local R-tree is queried with the X/Y envelope
            // of the query region. An entry whose 2D envelope does not meet that
            // region cannot pass the 3D tolerance-expanded test, so this only
            // removes work; the exact predicate still decides every candidate.
            let envelope = AABB::from_corners([lo.x, lo.y], [hi.x, hi.y]);
            let (c0, r0, c1, r1) = self.loose_cell_range(lo, hi);
            let cols = self.layout.cols;
            for r in r0..=r1 {
                for c in c0..=c1 {
                    let Some(tree) = &self.chunks[r * cols + c] else {
                        continue;
                    };
                    for entry in tree.locate_in_envelope_intersecting(envelope) {
                        self.test(entry, ray, tolerance, &mut out);
                    }
                }
            }
        }
        for entry in &self.oversized {
            self.test(entry, ray, tolerance, &mut out);
        }
        out.sort_unstable();
        out.dedup();
        Ok(out)
    }

    fn test(&self, entry: &ChunkEntry, ray: &Ray3, tolerance: f64, out: &mut Vec<u32>) {
        if ray_intersects_expanded_bounds(ray, entry.min, entry.max, tolerance) {
            out.push(entry.payload);
        }
    }

    /// The X/Y rectangle the ray's projection can touch, or `None` when it
    /// cannot reach the grid at all.
    ///
    /// A degenerate (X/Y-parallel) ray is a single point; otherwise the 2D ray
    /// is clipped to the grid rectangle expanded by `tolerance`, and the
    /// rectangle spanned by the clipped endpoints is returned. The rectangle is
    /// a conservative superset of the ray's swept region, so a hit is never
    /// outside it.
    fn query_region(&self, ray: &Ray3, tolerance: f64) -> Option<(Point3, Point3)> {
        let lo = Point3 {
            x: self.layout.origin_x - tolerance,
            y: self.layout.origin_y - tolerance,
            z: 0.0,
        };
        let hi = Point3 {
            x: self.layout.origin_x + self.layout.cols as f64 * self.layout.cell + tolerance,
            y: self.layout.origin_y + self.layout.rows as f64 * self.layout.cell + tolerance,
            z: 0.0,
        };
        let (ox, oy) = (ray.origin.x, ray.origin.y);
        let (dx, dy) = (ray.direction.x, ray.direction.y);
        let dxy = dx.hypot(dy);
        if dxy < MIN_RAY_DIRECTION {
            // An X/Y-parallel ray (the 2D orthographic pick ray) touches the
            // single X/Y point it passes through, expanded by the tolerance.
            if ox < lo.x || ox > hi.x || oy < lo.y || oy > hi.y {
                return None;
            }
            return Some((
                Point3 {
                    x: ox - tolerance,
                    y: oy - tolerance,
                    z: 0.0,
                },
                Point3 {
                    x: ox + tolerance,
                    y: oy + tolerance,
                    z: 0.0,
                },
            ));
        }
        let mut t0 = f64::NEG_INFINITY;
        let mut t1 = f64::INFINITY;
        for (o, d, l, h) in [(ox, dx, lo.x, hi.x), (oy, dy, lo.y, hi.y)] {
            if d == 0.0 {
                if o < l || o > h {
                    return None;
                }
                continue;
            }
            let a = (l - o) / d;
            let b = (h - o) / d;
            let near = a.min(b);
            let far = a.max(b);
            if near.is_finite() {
                t0 = t0.max(near);
            }
            if far.is_finite() {
                t1 = t1.min(far);
            }
            if t0 > t1 {
                return None;
            }
        }
        if !t0.is_finite() || !t1.is_finite() {
            // The projection is parallel to an axis and stays inside the band;
            // fall back to the whole grid so nothing is silently dropped.
            return Some((lo, hi));
        }
        let p0 = Point3 {
            x: ox + dx * t0,
            y: oy + dy * t0,
            z: 0.0,
        };
        let p1 = Point3 {
            x: ox + dx * t1,
            y: oy + dy * t1,
            z: 0.0,
        };
        // Expand the swept rectangle by the tolerance: a candidate may sit up
        // to `tolerance` off the ray's projection, which can fall in the
        // neighbouring chunk.
        Some((
            Point3 {
                x: p0.x.min(p1.x) - tolerance,
                y: p0.y.min(p1.y) - tolerance,
                z: 0.0,
            },
            Point3 {
                x: p0.x.max(p1.x) + tolerance,
                y: p0.y.max(p1.y) + tolerance,
                z: 0.0,
            },
        ))
    }
}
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
