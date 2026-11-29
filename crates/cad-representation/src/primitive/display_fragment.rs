#![allow(unused_imports, unused_macros)]
use super::*;

/// A primitive plus the source reference needed for picking after batching.
pub struct DisplayFragment {
    pub source: SelectionRef,
    pub geometry_source: GeometrySource,
    /// How exact the fragment's geometry is. Proxy-cache geometry is a
    /// vendor-provided approximation with no exposed error bound; analytic
    /// geometry is the source representation itself.
    pub precision: Precision,
    /// Effective per-entity opacity in `[0, 1]` (1.0 opaque, 0.0 transparent).
    ///
    /// `build` cannot resolve transparency (it only sees the entity), so it
    /// emits `1.0`; [`ProviderRegistry::build_expanded`] writes the value
    /// [`resolve_alpha`] derives from the stored provenance: an explicit
    /// opacity, `ByBlock` inheritance through INSERT expansion, or the owning
    /// layer's [`cad_db::LayerAttributes::opacity`] for `ByLayer`. The scene
    /// carries this straight into `RenderBatch::alpha` after
    /// `cad_scene::sanitize_alpha` (NaN → opaque, otherwise clamped to `[0, 1]`),
    /// which is the single sanitising point the explicit and `ByLayer` values
    /// share.
    pub alpha: f32,
    /// Resolved display colour as normalized sRGB in `[0, 1]` per channel.
    ///
    /// `build`/`from_tessellation` only see one entity, so they emit
    /// [`DEFAULT_RENDER_COLOR`] and set [`Self::color_unresolved`];
    /// [`ProviderRegistry::build_expanded`] replaces it with the entity's own
    /// resolved colour — an explicit value, `ByBlock` inheritance, or the owning
    /// layer's colour for `ByLayer` (see [`resolve_color`]). Alpha stays in
    /// [`Self::alpha`] so the two channels cannot diverge.
    ///
    /// The one provider case that is **not** replaced is a provider that resolved
    /// a **primitive's own** concrete colour: it emits that value with
    /// `color_unresolved == false`, and `build_expanded` keeps it. That is the
    /// per-cell appearance channel of a TABLE (one entity, several colours); an
    /// entity without such an override is unaffected, because every provider
    /// fragment starts unresolved.
    pub color: [f32; 3],
    /// `true` when the source colour was symbolic and no concrete value was
    /// available, so `color` is a fallback: a `ByBlock` with no enclosing INSERT,
    /// or the database-less `build` path.
    pub color_unresolved: bool,
    /// Resolved lineweight in millimetres (see [`DEFAULT_LINEWEIGHT_MM`]).
    ///
    /// `build`/`from_tessellation` only see one entity and emit the default
    /// (flagged unresolved); [`ProviderRegistry::build_expanded`] resolves the
    /// stored provenance: an explicit weight, `ByBlock` inheritance, or the
    /// owning layer's weight for `ByLayer` (see [`resolve_lineweight`]).
    ///
    /// A provider-resolved per-primitive weight (a table cell's border
    /// lineweight) is emitted with `lineweight_unresolved == false` and kept,
    /// mirroring [`Self::color`]. The renderer carries the value but draws every
    /// line at one pixel (`render.lineweight_not_drawn`).
    pub lineweight: f32,
    /// `true` when the source lineweight was symbolic and no concrete value was
    /// available, so `lineweight` is a fallback: a `ByBlock` with no enclosing
    /// INSERT, a `ByLayer` whose layer row carries no weight of its own, or the
    /// database-less `build` path.
    pub lineweight_unresolved: bool,
    /// Resolved dash pattern. An empty `elements` list means continuous.
    ///
    /// An explicit entity pattern is carried as stored. A `ByBlock` inherits the
    /// enclosing reference's pattern; a `ByLayer` resolves the owning layer's
    /// linetype **name** against the drawing's linetype table at expansion time
    /// (see [`resolve_linetype`]), so a layer linetype edit is visible without an
    /// entity write. `build` has no database access so it emits
    /// [`LinetypePattern::continuous`]. This field is carried onto the scene
    /// batch for diagnostics and, for line geometry, drives the arc-length dash
    /// subdivision performed by [`ProviderRegistry::build_expanded`].
    pub linetype: LinetypePattern,
    /// `true` when the source linetype was symbolic (`ByLayer`/`ByBlock`) and
    /// no concrete pattern was available — including a layer linetype name this
    /// drawing's table does not define — so the fragment is drawn continuous.
    pub linetype_unresolved: bool,
    /// Entity linetype scale factor, applied with the drawing's global LTSCALE
    /// when subdividing. Sanitised through `cad_db::sanitize_linetype_scale`
    /// (a non-finite/non-positive factor becomes `1.0`). It is the entity's own
    /// group `48` value for **every** provenance: the explicit variant's stored
    /// scale, and `cad_db::EntityRenderAttributes::linetype_scale` for a
    /// symbolic (`ByLayer`/`ByBlock`) one, so `ByLayer` + `2.0` dashes exactly
    /// like an explicit linetype with `scale = 2.0`.
    pub linetype_scale: f32,
    /// Display order of the source entity, i.e. the same key `cad-db` sorts a
    /// space by (`DbEntity::draw_order`). Larger values paint later.
    ///
    /// Threaded here so the scene can carry it onto
    /// `RenderBatch::draw_order`/[`crate::DisplayPrimitive::Mask`] batches
    /// instead of emitting a constant. The renderer still paints every mask in
    /// its final pass (ADR 0022 D2); this field only removes the data loss so a
    /// follow-up can interleave masks with geometry at their real order.
    ///
    /// INSERT expansion makes every child fragment inherit the **INSERT's**
    /// order, because the database orders by the INSERT entity, not by the
    /// block's children.
    pub draw_order: i64,
    pub primitive: DisplayPrimitive,
}
/// Resolve an entity's stored colour against the enclosing INSERT's resolved
/// colour and the owning layer's colour.
///
/// An explicit sRGB value is concrete and passed through unchanged — no
/// rounding and no palette lookup, so the stored bytes reach the renderer
/// exactly. `ByBlock` inherits the enclosing block reference's colour when one
/// is threaded down, otherwise it is unresolved and the fallback default is used
/// (never a fabricated source colour). `ByLayer` resolves to `layer_color`: the
/// owning layer's [`cad_db::LayerAttributes::color`] `.rgb`, read from the layer
/// table by the caller at draw time, so editing a layer colour recolours its
/// `ByLayer` entities on the next expansion with no entity write at all.
pub fn resolve_color(
    color: EntityColor,
    parent: Option<[f32; 3]>,
    layer_color: [u8; 3],
) -> ([f32; 3], bool) {
    let srgb = |rgb: [u8; 3]| {
        [
            rgb[0] as f32 / 255.0,
            rgb[1] as f32 / 255.0,
            rgb[2] as f32 / 255.0,
        ]
    };
    match color {
        EntityColor::Explicit(rgb) => (srgb(rgb), false),
        EntityColor::ByBlock => match parent {
            Some(parent) => (parent, false),
            None => (DEFAULT_RENDER_COLOR, true),
        },
        EntityColor::ByLayer => (srgb(layer_color), false),
    }
}
/// Resolve an entity's stored transparency against the enclosing INSERT's
/// resolved opacity and the owning layer's opacity, mirroring [`resolve_color`].
///
/// * `Explicit(opacity)`: a concrete source value, passed through unchanged.
/// * `ByBlock`: the enclosing block reference's already-resolved opacity, which
///   the caller threads down; at the model root the chain starts at `1.0`, so
///   "nothing to inherit" is opaque rather than a fabricated value.
/// * `ByLayer`: `layer_opacity`, the owning layer's
///   [`cad_db::LayerAttributes::opacity`], read from the layer table by the
///   caller at draw time, so a layer opacity edit changes its `ByLayer` entities
///   on the next expansion with no entity write. A layer with no stored
///   attribute row goes through
///   [`cad_db::DrawingDatabase::layer_attributes`]'s documented
///   `LayerAttributes::default()` fallback, which is fully opaque.
///
/// No arm clamps or sanitises here: an explicit and a `ByLayer` value reach the
/// fragment exactly as stored, and `cad_scene::sanitize_alpha` (non-finite →
/// opaque, otherwise clamp to `[0, 1]`) is the one sanitising point both share,
/// so the two paths cannot diverge.
pub fn resolve_alpha(transparency: EntityTransparency, parent: f32, layer_opacity: f32) -> f32 {
    match transparency {
        EntityTransparency::Explicit(opacity) => opacity,
        EntityTransparency::ByBlock => parent,
        EntityTransparency::ByLayer => layer_opacity,
    }
}
/// Resolve an entity's stored lineweight (millimetres) against an enclosing
/// block reference's resolved value and the owning layer's stored weight,
/// mirroring [`resolve_color`].
///
/// * `Explicit(mm)`: a concrete source weight, passed through (only sanitised:
///   non-finite becomes `0`, negatives clamp to `0`).
/// * `Default`: acadrust's explicit "default" weight (DWG/DXF `370` = `-3`), a
///   real source value, so it resolves to [`DEFAULT_LINEWEIGHT_MM`].
/// * `ByBlock`: inherits the enclosing INSERT's resolved weight; at the model
///   root there is nothing to inherit, so the default is used **and flagged**.
/// * `ByLayer`: the owning layer's [`cad_db::LayerAttributes::lineweight`], read
///   from the layer table by the caller at draw time (so editing a layer weight
///   takes effect on the next expansion with no entity write):
///   - `Hundredths(v)`: the source's 1/100 mm integer, so `v / 100` mm exactly —
///     no rounding is invented here;
///   - `Default` (`-3`): [`DEFAULT_LINEWEIGHT_MM`], a value the layer record
///     really carries;
///   - `ByLayer` **on the layer record**: degenerate — a layer whose own
///     lineweight is `ByLayer` has no weight to give — so the default is used
///     with the unresolved flag set rather than claiming a source value.
///
/// A layer with no stored attribute row goes through
/// [`cad_db::DrawingDatabase::layer_attributes`]'s documented
/// `LayerAttributes::default()` fallback, whose `lineweight` is
/// `LayerLineWeight::ByLayer`, so a missing row lands in that last sub-bullet:
/// the documented default value plus the unresolved flag, and no second default
/// invented here.
pub fn resolve_lineweight(
    weight: EntityLineWeight,
    parent: Option<f32>,
    layer_weight: LayerLineWeight,
) -> (f32, bool) {
    match weight {
        EntityLineWeight::Explicit(mm) => (if mm.is_finite() { mm.max(0.0) } else { 0.0 }, false),
        EntityLineWeight::Default => (DEFAULT_LINEWEIGHT_MM, false),
        EntityLineWeight::ByBlock => match parent {
            Some(parent) => (parent, false),
            None => (DEFAULT_LINEWEIGHT_MM, true),
        },
        EntityLineWeight::ByLayer => match layer_weight {
            LayerLineWeight::Hundredths(hundredths) => (hundredths as f32 / 100.0, false),
            LayerLineWeight::Default => (DEFAULT_LINEWEIGHT_MM, false),
            LayerLineWeight::ByLayer => (DEFAULT_LINEWEIGHT_MM, true),
        },
    }
}
/// Resolve an entity's stored linetype against an enclosing INSERT's resolved
/// pattern/scale and the owning layer's pattern, mirroring [`resolve_color`].
///
/// Returns the concrete pattern, whether it is unresolved (drawn continuous),
/// and the linetype scale to apply.
///
/// * `Explicit`: a concrete source pattern, passed through with the factor stored
///   inside the variant (that copy stays authoritative for this path).
/// * `ByBlock`: inherits the enclosing block reference's pattern **and** its
///   resolved scale when one is threaded down, otherwise it is unresolved
///   (continuous).
/// * `ByLayer`: `layer_pattern` is the caller's lookup of the owning layer's
///   [`cad_db::LayerAttributes::linetype`] **name** in the drawing's linetype
///   table (DXF group `6` is a name, not a pattern). `Some` is that named
///   pattern, so the entity follows a layer linetype edit on the next expansion
///   with no entity write; `None` means the drawing defines no entry under that
///   name (or the layer names nothing), so the line is drawn continuous **and**
///   flagged unresolved rather than an invented pattern being fabricated.
///
/// `entity_scale` is the entity's own linetype scale (`EntityRenderAttributes::
/// linetype_scale`, DXF group `48`) and applies to the symbolic variants: a
/// `ByLayer` entity with `2.0` renders like an explicit linetype with
/// `scale = 2.0`, which is what makes a symbolic provenance faithful. A
/// `ByBlock` child multiplies it into the inherited parent scale (`1.0`, the
/// default, is the identity, so a child whose group `48` was absent renders at
/// exactly the parent's resolved scale). Every factor goes through
/// [`cad_db::sanitize_linetype_scale`], the one sanitisation rule, so a corrupt
/// value degrades to `1.0` instead of erasing the dashes. The drawing's
/// `$LTSCALE` is applied later, by [`subdivide_dashes`].
pub fn resolve_linetype(
    linetype: EntityLineType,
    entity_scale: f64,
    parent: Option<(&LinetypePattern, f32)>,
    layer_pattern: Option<&LinetypePattern>,
) -> (LinetypePattern, bool, f32) {
    let entity_scale = cad_db::sanitize_linetype_scale(entity_scale) as f32;
    match linetype {
        EntityLineType::Explicit {
            pattern,
            scale,
            name: _,
        } => {
            // Unchanged: the variant's own scale (sanitised by the same rule) is
            // the whole factor, exactly as before the attribute field existed.
            (
                pattern,
                false,
                cad_db::sanitize_linetype_scale(scale) as f32,
            )
        }
        EntityLineType::ByBlock => match parent {
            Some((parent, parent_scale)) => (parent.clone(), false, parent_scale * entity_scale),
            None => (LinetypePattern::continuous(), true, entity_scale),
        },
        EntityLineType::ByLayer => match layer_pattern {
            Some(pattern) => (pattern.clone(), false, entity_scale),
            None => (LinetypePattern::continuous(), true, entity_scale),
        },
    }
}
/// Subdivide a world-space polyline into dash sub-polylines.
///
/// The pattern is scaled by `scale * global_scale`. When the pattern is
/// continuous, degenerate, all-gap or the scale is invalid, the input is
/// returned unchanged together with an optional reason string so the caller can
/// report a `Partial` completeness. `None` means "continuous, nothing to
/// report" (the exact/expected case); `Some(reason)` means the caller asked for
/// dashes but they could not be produced exactly.
///
/// Runs shorter than two distinct points are dropped; a dot collapses to
/// nothing (a hairline renderer has no length to draw).
pub fn subdivide_dashes(
    points: &[Point3],
    pattern: &LinetypePattern,
    scale: f64,
    global_scale: f64,
) -> (Vec<Vec<Point3>>, Option<String>) {
    if pattern.is_continuous() {
        return (vec![points.to_vec()], None);
    }
    let combined = scale * global_scale;
    match cad_geometry::dash_polyline(points, &pattern.elements, combined) {
        cad_geometry::DashOutcome::Dashed(runs) => (runs, None),
        cad_geometry::DashOutcome::Continuous(issue) => {
            (vec![points.to_vec()], Some(issue.reason().to_string()))
        }
    }
}
/// Precision implied by how a fragment's geometry was produced.
///
/// `KernelMesh` is deliberately *not* analytic: a kernel tessellation is an
/// approximation whose bound is carried by the tessellation result, not known
/// from the source tag alone. Use [`precision_for_kernel_mesh`] when the result
/// (and therefore the error bound) is available.
pub fn precision_for_source(source: &GeometrySource) -> Precision {
    match source {
        GeometrySource::ProxyCache | GeometrySource::KernelMesh => {
            Precision::Approximate { error_bound: None }
        }
        GeometrySource::Analytic | GeometrySource::DirectMesh | GeometrySource::UserPoints => {
            Precision::Analytic
        }
    }
}
/// Precision carried by a kernel tessellation: exact for planar facets, bounded
/// for a curved approximation. Never invented here — the kernel reports it.
pub fn precision_for_kernel_mesh(mesh: &TessellationMesh) -> Precision {
    mesh.precision.clone()
}
