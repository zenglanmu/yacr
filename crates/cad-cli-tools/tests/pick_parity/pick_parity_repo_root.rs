#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
pub(crate) fn fixture_paths() -> Vec<PathBuf> {
    if let Ok(raw) = std::env::var("YACR_PICK_PARITY_DWGS") {
        return raw
            .split(':')
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .collect();
    }
    let root = repo_root().join("fixtures").join("unpublic");
    [
        root.join("debug-default-fonts.dwg"),
        root.join("complex-test.dwg"),
    ]
    .into_iter()
    .filter(|path| path.is_file())
    .collect()
}
pub(crate) fn grid() -> (u32, u32) {
    let raw = std::env::var("YACR_PICK_PARITY_GRID").unwrap_or_default();
    let mut parts = raw.split('x');
    let cols = parts.next().and_then(|v| v.parse().ok()).unwrap_or(12);
    let rows = parts.next().and_then(|v| v.parse().ok()).unwrap_or(9);
    (cols.max(1), rows.max(1))
}
/// The batch class a pick key belongs to. Keys are `1 + batch ordinal` (see
/// `PickTable`), so the class table is indexed by the batch order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BatchClass {
    Lines,
    MeshEdges,
    /// A `Mesh` batch with no wireframe overlay: the tessellated glyph class,
    /// which the renderer flat-merges.
    GlyphMesh,
    /// A `Mesh` batch with a wireframe overlay (a solid), whose overlay the
    /// renderer instances.
    SolidMesh,
    /// An analytic SDF conic batch (slice B).
    Conics,
}
impl BatchClass {
    pub(crate) fn of(batch: &cad_scene::RenderBatch) -> Self {
        match batch.topology {
            RenderTopology::Lines => BatchClass::Lines,
            RenderTopology::MeshEdges => BatchClass::MeshEdges,
            RenderTopology::Mesh if batch.edges.is_empty() => BatchClass::GlyphMesh,
            RenderTopology::Mesh => BatchClass::SolidMesh,
            RenderTopology::Conics => BatchClass::Conics,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            BatchClass::Lines => "lines",
            BatchClass::MeshEdges => "mesh-edges",
            BatchClass::GlyphMesh => "glyph-mesh",
            BatchClass::SolidMesh => "solid-mesh",
            BatchClass::Conics => "conics",
        }
    }
}
#[derive(Default, Clone, Copy)]
pub(crate) struct Tally {
    pub(crate) samples: usize,
    pub(crate) both_miss: usize,
    pub(crate) gpu_only: usize,
    pub(crate) cpu_only: usize,
    pub(crate) agree: usize,
    pub(crate) conflict: usize,
}
impl Tally {
    pub(crate) fn merge(&mut self, other: &Tally) {
        self.samples += other.samples;
        self.both_miss += other.both_miss;
        self.gpu_only += other.gpu_only;
        self.cpu_only += other.cpu_only;
        self.agree += other.agree;
        self.conflict += other.conflict;
    }

    /// Agreement over the samples both sides hit: the only rate that can expose a
    /// mis-pick. `None` when the two never both hit.
    pub(crate) fn agreement_rate(&self) -> Option<f64> {
        let mutual = self.agree + self.conflict;
        (mutual > 0).then(|| self.agree as f64 / mutual as f64)
    }
}
pub(crate) struct Conflict {
    pub(crate) x: u32,
    pub(crate) y: u32,
    /// `ranking` (the CPU can see the GPU's entity too, it just preferred
    /// another) or `unexplained` (the GPU named an entity the CPU cannot see at
    /// that pixel with the same tolerance).
    pub(crate) kind: &'static str,
    pub(crate) gpu: String,
    pub(crate) cpu: String,
    pub(crate) class: &'static str,
}
pub(crate) struct FixtureParity {
    pub(crate) path: String,
    pub(crate) adapter: String,
    pub(crate) id_format: String,
    pub(crate) batches: usize,
    pub(crate) samples: usize,
    pub(crate) overall: Tally,
    pub(crate) per_class: Vec<(&'static str, Tally)>,
    pub(crate) conflicts: Vec<Conflict>,
    pub(crate) unexplained: usize,
    pub(crate) unpickable: usize,
    pub(crate) gpu_pick_ms: f64,
}
pub(crate) fn fit_view(delta: &SceneDelta, width: u32, height: u32) -> Option<(Point3, f64)> {
    let mut fit: Option<(f64, f64, f64, f64)> = None;
    for batch in &delta.added {
        let ox = batch.local_origin.x;
        let oy = batch.local_origin.y;
        for vertex in &batch.vertices {
            let x = ox + f64::from(vertex[0]);
            let y = oy + f64::from(vertex[1]);
            if !x.is_finite() || !y.is_finite() {
                continue;
            }
            fit = Some(match fit {
                None => (x, y, x, y),
                Some((min_x, min_y, max_x, max_y)) => {
                    (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
                }
            });
        }
    }
    let (min_x, min_y, max_x, max_y) = fit?;
    let span_x = (max_x - min_x).abs();
    let span_y = (max_y - min_y).abs();
    let world_per_px = (span_x / (f64::from(width) * 0.9))
        .max(span_y / (f64::from(height) * 0.9))
        .max(1e-9);
    Some((
        Point3 {
            x: (min_x + max_x) / 2.0,
            y: (min_y + max_y) / 2.0,
            z: 0.0,
        },
        world_per_px,
    ))
}
