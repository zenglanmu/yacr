#![allow(unused_imports, unused_macros)]
use super::*;

/// Rebuild a borrowed fragment with a new primitive, preserving all source/style
/// fields.
///
/// The model representation is built once and reused by every supported
/// viewport, so its fragments cannot be moved; the borrowing form is the one
/// the per-viewport pass uses.
pub(crate) fn fragment_like(fragment: &DisplayFragment, primitive: DisplayPrimitive) -> DisplayFragment {
    DisplayFragment {
        source: fragment.source.clone(),
        geometry_source: fragment.geometry_source.clone(),
        precision: fragment.precision.clone(),
        alpha: fragment.alpha,
        color: fragment.color,
        color_unresolved: fragment.color_unresolved,
        lineweight: fragment.lineweight,
        lineweight_unresolved: fragment.lineweight_unresolved,
        linetype: fragment.linetype.clone(),
        linetype_unresolved: fragment.linetype_unresolved,
        linetype_scale: fragment.linetype_scale,
        draw_order: fragment.draw_order,
        primitive,
    }
}
/// Append a diagnostic unless an identical one (same code, message and source
/// object) is already present.
///
/// The source object is part of the key so two different entities that emit the
/// same generic explanation are both reported; only a truly repeated diagnostic
/// is collapsed.
pub(crate) fn push_unique_diagnostic(
    out: &mut DisplayRepresentation,
    seen: &mut BTreeSet<(String, String, Option<ObjectId>)>,
    diagnostic: Diagnostic,
) {
    let key = (
        diagnostic.code.clone(),
        diagnostic.message.clone(),
        diagnostic.object,
    );
    if seen.insert(key) {
        out.diagnostics.push(diagnostic);
    }
}
/// Record a clip degradation on the paper build: weaken completeness and attach
/// a diagnostic naming the stable reason.
///
/// The same clip limitation is reported once per layout build, not once per
/// viewport: the first viewport that hits it is the one named in the message.
/// Completeness weakening stays unconditional (it is idempotent).
pub(crate) fn report_clip_degradation(
    out: &mut DisplayRepresentation,
    seen: &mut BTreeSet<(String, String)>,
    refusal: &ClipRefusal,
    layout_id: LayoutId,
    viewport_index: usize,
) {
    let reason = format!("{}: {}", refusal.reason, refusal.message);
    out.completeness = weaker(
        &out.completeness,
        &Completeness::Partial(vec![reason.clone()]),
    );
    if seen.insert((refusal.reason.to_string(), refusal.message.clone())) {
        out.diagnostics.push(Diagnostic {
            object: None,
            code: "representation.viewport_clip_partial".into(),
            message: format!("layout {} viewport {viewport_index}: {reason}", layout_id.0),
        });
    }
}
/// Record the stored-body-edge clip fallback on the paper build.
///
/// The viewport cut can only cut the body's triangles, so a clipped body piece
/// is drawn as a plain `Mesh` with its triangle-derived overlay. Completeness
/// weakens and one `representation.xclip_body_edges_derived` diagnostic is
/// attached per layout build (deduplicated by the same `seen` set the other clip
/// degradations use), rather than one per piece or per viewport.
pub(crate) fn report_body_edges_derived(
    out: &mut DisplayRepresentation,
    seen: &mut BTreeSet<(String, String)>,
    layout_id: LayoutId,
    viewport_index: usize,
) {
    let message = "stored body edges cannot be clipped exactly per region piece, so the clipped \
                   mesh draws its triangle-derived wireframe";
    out.completeness = weaker(
        &out.completeness,
        &Completeness::Partial(vec![message.to_string()]),
    );
    let key = (
        "representation.xclip_body_edges_derived".to_string(),
        message.to_string(),
    );
    if seen.insert(key) {
        out.diagnostics.push(Diagnostic {
            object: None,
            code: "representation.xclip_body_edges_derived".into(),
            message: format!(
                "layout {} viewport {viewport_index}: {message}",
                layout_id.0
            ),
        });
    }
}
/// Build the display representation for one paper-space layout (spec §3.3, F04).
///
/// This is an **on-demand** entry point: the host calls it when it switches to
/// the layout. Nothing here precomputes or caches representations for other
/// layouts, and no paper layout is built at import time; each call rebuilds only
/// the requested sheet from the database (the single authority).
///
/// The result contains, in this order:
///
/// 1. the layout's own paper-space entities, drawn as-is;
/// 2. for each **supported** rectangular viewport, the model-space entities
///    mapped onto the sheet and clipped to the viewport rectangle.
///
/// Each visible model entity is built **once** per call and the same
/// representation is reused by every supported viewport, so tessellation and
/// provider diagnostics are not repeated per viewport. Identical diagnostics
/// (same code, message and source object) are reported once; a clip limitation
/// shared by several viewports is reported once, naming the first viewport that
/// hit it.
///
/// A viewport's own [`cad_db::PaperViewport::layer_overrides`] are applied on
/// top of the caller's `visible` predicate: an entity whose layer is frozen
/// (`Some(&true)`) in that viewport contributes no geometry to it, while the
/// same layer still draws in a viewport that did not freeze it. The sheet's own
/// paper entities are never affected by a viewport override. The shared
/// `model_reps` fast path is kept: entities are built once and only the
/// per-viewport fragment pass filters, so a frozen layer costs no extra
/// tessellation.
///
/// A viewport whose state cannot be drawn exactly contributes no geometry and a
/// `Partial` report plus a `representation.viewport_unsupported` diagnostic
/// naming the stable reason — never a guessed transform. A layout that does not
/// exist is `Missing`. `visible` is the caller's layer-visibility predicate
/// (kept as a closure so this crate stays independent of `cad-app`).
///
/// For **line/fill** geometry each segment is clipped exactly (Liang–Barsky);
/// for a **mesh** each triangle is clipped exactly (Sutherland–Hodgman) with
/// per-vertex position, z, normal and colour interpolated at the new vertices;
/// for an **image** the unit-square quad is clipped and its texture coordinates
/// interpolated. When an image also carries an entity clip, that convex polygon
/// is intersected with the viewport rectangle (its UVs interpolated at the new
/// vertices) so the entity clip is never dropped or widened. Geometry the layer
/// window removes completely simply disappears. What cannot be clipped exactly
/// without faking it is kept unclipped and reported `Partial` with a stable
/// [`clip_reason`] code (an unshaped `Text` placeholder has no glyph geometry
/// until a font shapes it; a mesh with a bad index or non-finite vertex; a
/// non-convex entity image clip; an unexpanded instance) — never dropped
/// silently and never claimed as clipped.
pub fn build_paper_space(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    layout_id: LayoutId,
    context: &RepresentationContext,
    visible: &dyn Fn(&DbEntity) -> bool,
