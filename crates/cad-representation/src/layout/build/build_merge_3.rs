#![allow(unused_imports, unused_macros)]
use super::*;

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
    let mut diagnostic_seen: BTreeSet<(String, String, Option<ObjectId>)> = BTreeSet::new();
    let mut clip_seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut unsupported_seen: BTreeSet<(String, String)> = BTreeSet::new();

    // 1. The sheet's own geometry, already in paper coordinates.
    for entity in database.layout_entities(layout_id) {
        if !visible(entity) {
            continue;
        }
        let rep = registry.build_expanded(database, entity, context)?;
        merge(&mut out, &mut diagnostic_seen, rep);
    }

    // 2. Resolve each viewport once. An unsupported viewport contributes no
    // model geometry; identical unsupported reasons across viewports are
    // reported once, naming the first such viewport.
    let mut supported_viewports = Vec::new();
    for (index, viewport) in layout.viewports.iter().enumerate() {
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
            .filter(|entity| visible(entity))
            .filter(|entity| {
                supported_viewports.iter().any(|(index, _)| {
                    layout.viewports[*index].layer_overrides.get(&entity.layer) != Some(&true)
                })
            })
            .map(|entity| {
                registry
                    .build_expanded(database, entity, context)
                    .map(|rep| (entity.layer, rep))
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
            if overrides.get(layer) == Some(&true) {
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
pub(crate) fn merge(
    out: &mut DisplayRepresentation,
    seen: &mut BTreeSet<(String, String, Option<ObjectId>)>,
    rep: DisplayRepresentation,
) {
    out.completeness = weaker(&out.completeness, &rep.completeness);
    for diagnostic in rep.diagnostics {
        push_unique_diagnostic(out, seen, diagnostic);
    }
    out.fragments.extend(rep.fragments);
}
pub(crate) fn weaker(a: &Completeness, b: &Completeness) -> Completeness {
    fn rank(c: &Completeness) -> u8 {
        match c {
            Completeness::Complete => 3,
            Completeness::Partial(_) => 1,
            Completeness::Missing(_) => 0,
            Completeness::Unverified => 2,
        }
    }
    if rank(a) <= rank(b) {
        a.clone()
    } else {
        b.clone()
    }
}
