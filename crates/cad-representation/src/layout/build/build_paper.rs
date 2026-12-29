#![allow(unused_imports, unused_macros)]
// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
use super::*;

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
/// An **off** viewport (`PaperViewport::off`) contributes no model content but
/// keeps its paper-space frame visible. The display build also applies the
/// drawing's `$MAXACTVP` limit to the number of on viewports that show model
/// content (in layout order); over-limit viewports keep their frames and are
/// named by one `representation.viewport_inactive_maxactvp` diagnostic.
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
) -> CadResult<DisplayRepresentation> {
    build_paper_space_with(registry, database, layout_id, context, visible, false, true)
}

/// [`build_paper_space`] with the `VPLAYEROVERRIDESMODE` gate made explicit.
///
/// `viewport_layer_overrides` is the resolved `VPLAYEROVERRIDESMODE` value:
/// `true` (`1`, the default) applies each viewport's per-layer freeze
/// overrides on top of `visible`; `false` (`0`) ignores the stored overrides
/// for this display build without deleting them from the drawing.
pub fn build_paper_space_with_viewport_overrides(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    layout_id: LayoutId,
    context: &RepresentationContext,
    visible: &dyn Fn(&DbEntity) -> bool,
    viewport_layer_overrides: bool,
) -> CadResult<DisplayRepresentation> {
    build_paper_space_with(
        registry,
        database,
        layout_id,
        context,
        visible,
        false,
        viewport_layer_overrides,
    )
}

/// The **plot** variant of [`build_paper_space`] for the narrow frame-scoped
/// layer rules (minor 63).
///
/// Display and plot differ in exactly two places, and only for entities seen
/// **through a viewport frame**:
///
/// * a viewport row with `hide_plot` contributes no model content, and its
///   linked `AcDbViewport` frame entity is omitted from the sheet;
/// * an off viewport (`off`) contributes no model content (its frame stays
///   visible unless `hide_plot`/its layer removes it);
/// * a model-space layer whose layer row says "do not plot" (`plottable ==
///   false`) contributes no geometry inside every viewport.
///
/// Paper-space entities are **not** filtered by the layer Plot column. On top of
/// the caller's predicate, the plot keeps only fragments whose source is
/// effectively visible from the drawing's own state (the shared
/// [`crate::entity_effectively_visible`] / [`crate::reference_effectively_visible`]
/// helpers): global off/frozen layers, baked `invisible` top-level entities and
/// block members on an effectively hidden layer are dropped, with a layer-`0`
/// member following its containing `INSERT`'s layer. Display output is
/// unchanged (`visible` remains display's caller predicate). Per-viewport
/// freeze (`layer_overrides`) remains the same as display. `$MAXACTVP` is
/// deliberately **not** applied here: it limits the display only and has no
/// effect on the number of plotted viewports.
pub fn build_paper_space_plot(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    layout_id: LayoutId,
    context: &RepresentationContext,
    visible: &dyn Fn(&DbEntity) -> bool,
) -> CadResult<DisplayRepresentation> {
    build_paper_space_with(registry, database, layout_id, context, visible, true, true)
}

/// [`build_paper_space_plot`] with the `VPLAYEROVERRIDESMODE` gate made explicit.
///
/// `viewport_layer_overrides` is the resolved `VPLAYEROVERRIDESMODE` value:
/// `true` (`1`, the default) applies the per-viewport freeze overrides to the
/// plot; `false` (`0`) plots the layers the viewport would show without the
/// overrides, while the stored override rows are left untouched.
pub fn build_paper_space_plot_with_viewport_overrides(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    layout_id: LayoutId,
    context: &RepresentationContext,
    visible: &dyn Fn(&DbEntity) -> bool,
    viewport_layer_overrides: bool,
) -> CadResult<DisplayRepresentation> {
    build_paper_space_with(
        registry,
        database,
        layout_id,
        context,
        visible,
        true,
        viewport_layer_overrides,
    )
}

fn build_paper_space_with(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    layout_id: LayoutId,
    context: &RepresentationContext,
    visible: &dyn Fn(&DbEntity) -> bool,
    plot: bool,
    viewport_layer_overrides: bool,
) -> CadResult<DisplayRepresentation> {
    let Some(layout) = database.layout(layout_id) else {
        return Ok(DisplayRepresentation {
            fragments: Vec::new(),
            completeness: Completeness::Missing(vec![format!(
                "layout {} does not exist",
                layout_id.0
            )]),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "layout.missing".into(),
                message: format!("layout {} does not exist", layout_id.0),
            }],
        });
    };

    let mut out = DisplayRepresentation {
        fragments: Vec::new(),
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
    };
    // Resolved once per build: the plot filter walks block-member effective
    // layers through this scope (one layer-table scan, never per fragment).
    let root_scope = database.root_layer_scope();
    // Top-level entities: display keeps the caller's predicate only, while the
    // plot also requires the shared effective visibility (global off/frozen
    // layers and baked `invisible`). Block members are filtered per fragment.
    let visible_entity = |entity: &DbEntity| {
        visible(entity) && (!plot || crate::entity_effectively_visible(database, entity))
    };
    let mut diagnostic_seen: BTreeSet<(String, String, Option<ObjectId>)> = BTreeSet::new();
    let mut clip_seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut unsupported_seen: BTreeSet<(String, String)> = BTreeSet::new();

    // 1. The sheet's own geometry, already in paper coordinates.
    let hidden_plot_frames: BTreeSet<EntityId> = if plot {
        layout
            .viewports
            .iter()
            .filter(|viewport| viewport.hide_plot)
            .filter_map(|viewport| viewport.frame)
            .collect()
    } else {
        BTreeSet::new()
    };
    for entity in database.layout_entities(layout_id) {
        if !visible_entity(entity) {
            continue;
        }
        if plot && hidden_plot_frames.contains(&entity.id) {
            continue;
        }
        let mut rep = registry.build_expanded(database, entity, context)?;
        if plot {
            retain_effectively_visible_fragments(database, root_scope, &mut rep);
        }
        merge(&mut out, &mut diagnostic_seen, rep);
    }

    // 2. Resolve each viewport once. An unsupported viewport contributes no
    // model geometry; identical unsupported reasons across viewports are
    // reported once, naming the first such viewport.
    let mut supported_viewports = Vec::new();
    // Display-only active-viewport budget (`$MAXACTVP`): the first N on
    // viewports (layout order) show model content; the rest stay framed but
    // blank. Plotting is explicitly not limited by `$MAXACTVP`.
    let max_active = usize::from(database.max_act_viewports());
    let mut active_count = 0usize;
    let mut inactive_over_cap: Vec<usize> = Vec::new();
    for (index, viewport) in layout.viewports.iter().enumerate() {
        // An off viewport hides only the model content seen through it; its
        // paper-space frame is drawn above like every other sheet entity.
        if viewport.off {
            continue;
        }
        // A hide-plot viewport contributes neither model content nor its frame
        // to the plot; its unsupported state is not relevant to the page.
        if plot && viewport.hide_plot {
            continue;
        }
        if !plot {
            if active_count >= max_active {
                inactive_over_cap.push(index);
                continue;
            }
            active_count += 1;
        }
        match viewport_transform(viewport) {
            ViewportState::Supported(t) => supported_viewports.push((index, t)),
            ViewportState::Unsupported(why) => {
                // The sheet itself is still drawable, so the layout is Partial,
                // not Missing; the viewport's content is simply absent.
                out.completeness = weaker(
                    &out.completeness,
                    &Completeness::Partial(vec![why.to_string()]),
                );
                let key = (
                    "representation.viewport_unsupported".to_string(),
                    why.to_string(),
                );
                if unsupported_seen.insert(key) {
                    out.diagnostics.push(Diagnostic {
                        object: None,
                        code: "representation.viewport_unsupported".into(),
                        message: format!("layout {} viewport {index}: {why}", layout_id.0),
                    });
                }
            }
        }
    }
    if !inactive_over_cap.is_empty() {
        let indices = inactive_over_cap
            .iter()
            .map(|index| index.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        out.diagnostics.push(Diagnostic {
            object: None,
            code: "representation.viewport_inactive_maxactvp".into(),
            message: format!(
                "layout {}: MAXACTVP {max_active} limits the display to the first {max_active} \
                 on viewport(s); viewport(s) {indices} contribute no model content (their frames \
                 remain, and plotting is not limited by MAXACTVP)",
                layout_id.0
            ),
        });
    }

    // 3. Build each visible model entity once, only when at least one supported
    // viewport can actually show it. With no supported viewport the model
    // contributes no geometry and no diagnostics, exactly as before. A layer
    // frozen in *every* supported viewport is skipped here (nothing can show
    // it), but a layer frozen in only some of them is still built once and
    // filtered per viewport below, so the shared-rep fast path survives.
    let model_reps: Vec<(LayerId, DisplayRepresentation)> = if supported_viewports.is_empty() {
        Vec::new()
    } else {
        database
            .model_space()
            .into_iter()
            .filter(|entity| visible_entity(entity))
            // Narrow Plot rule: only model content seen through a viewport
            // frame is governed by the layer's Plot column; paper-space
            // entities above keep their own rule.
            .filter(|entity| !plot || database.layer_attributes(entity.layer).plottable)
            .filter(|entity| {
                supported_viewports.iter().any(|(index, _)| {
                    !viewport_layer_overrides
                        || layout.viewports[*index].layer_overrides.get(&entity.layer)
                            != Some(&true)
                })
            })
            .map(|entity| {
                registry
                    .build_expanded(database, entity, context)
                    .map(|mut rep| {
                        if plot {
                            retain_effectively_visible_fragments(database, root_scope, &mut rep);
                        }
                        (entity.layer, rep)
                    })
            })
            .collect::<CadResult<Vec<_>>>()?
    };

    for (_, rep) in &model_reps {
        out.completeness = weaker(&out.completeness, &rep.completeness);
        for diagnostic in rep.diagnostics.iter().cloned() {
            push_unique_diagnostic(&mut out, &mut diagnostic_seen, diagnostic);
        }
    }

    // 4. Each supported viewport's window into model space, reusing the model
    // representations above and dropping the layers this viewport froze.
    // Output order is sheet, viewport, model entity, fragment.
    for (index, transform) in &supported_viewports {
        let index = *index;
        let transform = transform.as_ref();
        let overrides = &layout.viewports[index].layer_overrides;
        let matrix = transform.as_transform3();
        let clip = &transform.paper_clip;
        for (layer, rep) in &model_reps {
            if viewport_layer_overrides && overrides.get(layer) == Some(&true) {
                continue;
            }
            for fragment in &rep.fragments {
                let transformed = fragment.primitive.transformed(&matrix);
                match transformed {
                    DisplayPrimitive::LineSegments(points) => {
                        if points.len() % 2 != 0 {
                            return Err(CadError::InvalidInput(
                                "line segments require endpoint pairs".into(),
                            ));
                        }
                        let mut clipped = Vec::new();
                        for pair in points.as_chunks::<2>().0 {
                            for run in clip_polyline(pair, clip) {
                                clipped.extend(run);
                            }
                        }
                        if !clipped.is_empty() {
                            out.fragments.push(fragment_like(
                                fragment,
                                DisplayPrimitive::LineSegments(std::sync::Arc::from(
                                    clipped.into_boxed_slice(),
                                )),
                            ));
                        }
                    }
                    DisplayPrimitive::Lines(points) => {
                        for run in clip_polyline(&points, clip) {
                            out.fragments.push(fragment_like(
                                fragment,
                                DisplayPrimitive::Lines(std::sync::Arc::from(
                                    run.into_boxed_slice(),
                                )),
                            ));
                        }
                    }
                    DisplayPrimitive::Points(points) => {
                        // A point is an isolated location, not a segment: keep
                        // each point inside the viewport window unchanged and
                        // drop only points outside it.
                        if points
                            .iter()
                            .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
                        {
                            let refusal = ClipRefusal::new(
                                clip_reason::POINTS_UNCLIPPABLE,
                                "point coordinates are not finite and cannot be clipped exactly",
                            );
                            report_clip_degradation(
                                &mut out,
                                &mut clip_seen,
                                &refusal,
                                layout_id,
                                index,
                            );
                            out.fragments
                                .push(fragment_like(fragment, DisplayPrimitive::Points(points)));
                        } else {
                            let kept: Vec<Point3> = points
                                .iter()
                                .copied()
                                .filter(|p| clip.contains([p.x, p.y]))
                                .collect();
                            if !kept.is_empty() {
                                out.fragments.push(fragment_like(
                                    fragment,
                                    DisplayPrimitive::Points(std::sync::Arc::from(
                                        kept.into_boxed_slice(),
                                    )),
                                ));
                            }
                        }
                    }
                    DisplayPrimitive::Mesh(mesh)
                    | DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
                        let overlay = matches!(&fragment.primitive, DisplayPrimitive::Mesh(_));
                        match clip_mesh(&mesh, clip) {
                            Ok(Some(clipped)) => {
                                out.fragments.push(fragment_like(
                                    fragment,
                                    if overlay {
                                        DisplayPrimitive::Mesh(std::sync::Arc::new(clipped))
                                    } else {
                                        DisplayPrimitive::MeshWithoutEdgeOverlay(
                                            std::sync::Arc::new(clipped),
                                        )
                                    },
                                ));
                            }
                            // Every triangle lies outside the window: an exact
                            // omission, not a degradation.
                            Ok(None) => {}
                            Err(refusal) => {
                                report_clip_degradation(
                                    &mut out,
                                    &mut clip_seen,
                                    &refusal,
                                    layout_id,
                                    index,
                                );
                                out.fragments.push(fragment_like(
                                    fragment,
                                    if overlay {
                                        DisplayPrimitive::Mesh(mesh)
                                    } else {
                                        DisplayPrimitive::MeshWithoutEdgeOverlay(mesh)
                                    },
                                ));
                            }
                        }
                    }
                    DisplayPrimitive::MeshWithStoredEdges { mesh, edges, .. } => {
                        // A body's stored edge set has no exact per-piece
                        // viewport cut: `clip_mesh` cuts the triangles only.
                        // A body whose every mesh vertex and stored edge
                        // endpoint is inside the window cannot be cut, so it
                        // keeps the variant (and its stored edges) with no
                        // diagnostic. Otherwise each surviving piece is emitted
                        // as a plain `Mesh`, whose documented overlay is derived
                        // from the clipped triangles, and the loss is reported
                        // once — never stored edges *and* a derived overlay on
                        // the same piece.
                        if clip.holds_all_points(mesh.vertices.iter().chain(edges.iter())) {
                            out.fragments.push(fragment_like(
                                fragment,
                                DisplayPrimitive::MeshWithStoredEdges {
                                    mesh,
                                    edges,
                                    derive_when_empty: true,
                                },
                            ));
                            continue;
                        }
                        match clip_mesh(&mesh, clip) {
                            Ok(Some(clipped)) => {
                                report_body_edges_derived(
                                    &mut out,
                                    &mut clip_seen,
                                    layout_id,
                                    index,
                                );
                                out.fragments.push(fragment_like(
                                    fragment,
                                    DisplayPrimitive::Mesh(std::sync::Arc::new(clipped)),
                                ));
                            }
                            // Every triangle lies outside the window: an exact
                            // omission, not a degradation.
                            Ok(None) => {}
                            Err(refusal) => {
                                // The clipper refused (missing index or
                                // non-finite vertex): keep the whole original
                                // primitive, stored edges included.
                                report_clip_degradation(
                                    &mut out,
                                    &mut clip_seen,
                                    &refusal,
                                    layout_id,
                                    index,
                                );
                                out.fragments.push(fragment_like(
                                    fragment,
                                    DisplayPrimitive::MeshWithStoredEdges {
                                        mesh,
                                        edges,
                                        derive_when_empty: true,
                                    },
                                ));
                            }
                        }
                    }
                    DisplayPrimitive::Text {
                        text,
                        origin,
                        font,
                        height,
                    } => {
                        // Glyph geometry exists only once a font shapes the
                        // text. An unshaped placeholder cannot be clipped here,
                        // so it is kept and reported, never dropped or faked.
                        let refusal = ClipRefusal::new(
                            clip_reason::TEXT_FONT_DEPENDENT,
                            "unshaped text glyph geometry depends on a font; the viewport cannot clip it exactly",
                        );
                        report_clip_degradation(
                            &mut out,
                            &mut clip_seen,
                            &refusal,
                            layout_id,
                            index,
                        );
                        out.fragments.push(fragment_like(
                            fragment,
                            DisplayPrimitive::Text {
                                text,
                                origin,
                                font,
                                height,
                            },
                        ));
                    }
                    DisplayPrimitive::Image {
                        resource,
                        transform: local,
                        clip: entity_clip,
                        adjust,
                    } => match visible_image(&local, entity_clip.as_deref(), clip) {
                        // Nothing of the image lies inside the window: an exact
                        // omission, not a degradation.
                        Ok(ImageRegion::Empty) => {}
                        Ok(ImageRegion::Whole { entity }) => {
                            out.fragments.push(fragment_like(
                                fragment,
                                DisplayPrimitive::Image {
                                    resource,
                                    transform: local,
                                    clip: entity,
                                    adjust,
                                },
                            ));
                        }
                        Ok(ImageRegion::Pieces(pieces)) => {
                            // Each piece is one convex, non-degenerate visible
                            // region carrying its own interpolated UVs, so the
                            // union over the fragments is exactly the visible
                            // texture area — also when a concave clip splits one
                            // image into several pieces.
                            for piece in pieces {
                                out.fragments.push(fragment_like(
                                    fragment,
                                    DisplayPrimitive::Image {
                                        resource: resource.clone(),
                                        transform: local,
                                        clip: Some(std::sync::Arc::from(piece.into_boxed_slice())),
                                        adjust,
                                    },
                                ));
                            }
                        }
                        Err(refusal) => {
                            // A non-convex entity clip or a non-finite quad: keep
                            // the original primitive and report, never silently
                            // widen, drop or fake the region.
                            report_clip_degradation(
                                &mut out,
                                &mut clip_seen,
                                &refusal,
                                layout_id,
                                index,
                            );
                            out.fragments.push(fragment_like(
                                fragment,
                                DisplayPrimitive::Image {
                                    resource,
                                    transform: local,
                                    clip: entity_clip,
                                    adjust,
                                },
                            ));
                        }
                    },
                    DisplayPrimitive::Conic(conic) => {
                        match clip_conic(&conic, clip) {
                            Ok(pieces) => {
                                for piece in pieces {
                                    out.fragments.push(fragment_like(
                                        fragment,
                                        DisplayPrimitive::Conic(std::sync::Arc::new(piece)),
                                    ));
                                }
                            }
                            Err(refusal) => {
                                // Non-finite geometry: keep it whole and report,
                                // exactly like the other unclippable classes.
                                report_clip_degradation(
                                    &mut out,
                                    &mut clip_seen,
                                    &refusal,
                                    layout_id,
                                    index,
                                );
                                out.fragments
                                    .push(fragment_like(fragment, DisplayPrimitive::Conic(conic)));
                            }
                        }
                    }
                    other => {
                        // An unexpanded instance has no geometry to clip; keep
                        // it and report rather than fake a windowed version.
                        let refusal = ClipRefusal::new(
                            clip_reason::UNSUPPORTED_PRIMITIVE,
                            "this primitive cannot be clipped against the viewport window",
                        );
                        report_clip_degradation(
                            &mut out,
                            &mut clip_seen,
                            &refusal,
                            layout_id,
                            index,
                        );
                        out.fragments.push(fragment_like(fragment, other));
                    }
                }
            }
        }
    }

    Ok(out)
}

/// Plot-only filter: drop fragments whose source reference is not effectively
/// visible from the drawing's own layer state.
///
/// The shared [`crate::reference_effectively_visible`] helper hides global
/// off/frozen layers, baked `invisible` top-level entities and block members
/// whose effective layer is hidden (a layer-`0` member follows its containing
/// `INSERT`'s layer). Display calls this variant with `plot == false`, so its
/// caller-supplied `visible` closure remains the only display predicate.
fn retain_effectively_visible_fragments(
    database: &DrawingDatabase,
    root: cad_db::LayerScope,
    representation: &mut DisplayRepresentation,
) {
    representation
        .fragments
        .retain(|fragment| crate::reference_effectively_visible(database, root, &fragment.source));
}
