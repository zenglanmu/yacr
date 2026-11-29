#![allow(unused_imports, unused_macros)]
use super::*;

/// The two element points at `vertex` that span the profile along `perp`, so a
/// cap/join is drawn across the whole multiline width.
pub(crate) fn profile_extremes(
    element_points: &[Vec<Point3>],
    vertex: usize,
    perp: Point3,
) -> Option<(Point3, Point3)> {
    let mut high: Option<(f64, Point3)> = None;
    let mut low: Option<(f64, Point3)> = None;
    for element in element_points {
        let Some(p) = element.get(vertex).copied() else {
            continue;
        };
        let s = p.x * perp.x + p.y * perp.y;
        if high.map(|(best, _)| s > best).unwrap_or(true) {
            high = Some((s, p));
        }
        if low.map(|(worst, _)| s < worst).unwrap_or(true) {
            low = Some((s, p));
        }
    }
    match (high, low) {
        (Some((_, a)), Some((_, b))) if cad_geometry::distance(a, b) > 1e-9 => Some((a, b)),
        _ => None,
    }
}
/// An approximate (sampled) semicircular cap from `a` to `b`, bulging along
/// `outward`. A degenerate direction collapses it to the straight profile line.
pub(crate) fn mline_arc_cap(
    a: Point3,
    b: Point3,
    outward: Point3,
    perp: Point3,
) -> SemanticGeometry {
    let center = Point3 {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
        z: (a.z + b.z) / 2.0,
    };
    let radius = cad_geometry::distance(a, b) / 2.0;
    let dir = cad_geometry::normalize(outward);
    let steps = 8usize;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = std::f64::consts::PI * i as f64 / steps as f64;
        points.push(cad_geometry::add(
            center,
            cad_geometry::add(
                cad_geometry::scale(perp, radius * t.cos()),
                cad_geometry::scale(dir, radius * t.sin()),
            ),
        ));
    }
    polyline_semantics(points, false)
}
/// Reconstruct an MLINE from an optional resolved `MLINESTYLE`.
///
/// Element offsets come from the style's elements when present, else from the
/// first vertex's `segments[0].parameters`. `justification` selects the offset
/// datum (the element that sits on the entity's vertex line) and `scale_factor`
/// scales the offsets. Square caps are drawn as a profile-crossing segment,
/// round/inner-arc caps as a sampled arc, and joins as cross-profile miters at
/// interior vertices when `DISPLAY_JOINTS` is set. `FILL_ON` fills, element
/// colours/linetypes, cap types with no matching flag, the `CLOSED` flag, the
/// style cap angles and `start_point` are enumerated, so the result is honestly
/// `Partial`.
pub(crate) fn mline_geometry(
    m: &acadrust::entities::MLine,
    style: Option<&acadrust::objects::MLineStyle>,
) -> (SemanticGeometry, Completeness) {
    use acadrust::entities::{MLineFlags, MLineJustification};

    let count = m.vertices.len();
    let scale = if m.scale_factor.is_finite() && m.scale_factor.abs() > 1e-9 {
        m.scale_factor
    } else {
        1.0
    };
    let directions = mline_directions(m);

    let (offsets, from_style) = match style {
        Some(style) if !style.elements.is_empty() => (
            style
                .elements
                .iter()
                .map(|e| e.offset)
                .collect::<Vec<f64>>(),
            true,
        ),
        _ => (
            m.vertices
                .iter()
                .find_map(|v| v.segments.first().map(|s| s.parameters.clone()))
                .unwrap_or_default(),
            false,
        ),
    };
    if offsets.is_empty() {
        let mut points: Vec<Point3> = m.vertices.iter().map(|v| p3(v.position)).collect();
        if let Some(first) = points.first().copied() {
            if cad_geometry::distance(p3(m.start_point), first) > 1e-9 {
                points.insert(0, p3(m.start_point));
            }
        }
        return (
            polyline_semantics(points, false),
            Completeness::Partial(vec![
                "mline drawn as its centerline; per-element offsets were unavailable".into(),
            ]),
        );
    }

    // Justification selects which element sits on the entity's vertex line.
    let max_offset = offsets.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min_offset = offsets.iter().copied().fold(f64::INFINITY, f64::min);
    let datum = match m.justification {
        MLineJustification::Top => max_offset,
        MLineJustification::Bottom => min_offset,
        MLineJustification::Zero => 0.0,
    };

    // World-space points per element (outer = element, inner = vertex).
    let element_points: Vec<Vec<Point3>> = offsets
        .iter()
        .map(|offset| {
            m.vertices
                .iter()
                .enumerate()
                .map(|(i, vertex)| {
                    let perp = Point3 {
                        x: -directions[i].y,
                        y: directions[i].x,
                        z: 0.0,
                    };
                    cad_geometry::add(
                        p3(vertex.position),
                        cad_geometry::scale(perp, (offset - datum) * scale),
                    )
                })
                .collect()
        })
        .collect();

    let mut children: Vec<SemanticGeometry> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();

    for points in &element_points {
        if points.len() >= 2 {
            children.push(polyline_semantics(points.clone(), false));
        }
    }

    if let Some(flags) = style.map(|s| s.flags) {
        if count >= 2 {
            let start_perp = Point3 {
                x: -directions[0].y,
                y: directions[0].x,
                z: 0.0,
            };
            let last = count - 1;
            let end_perp = Point3 {
                x: -directions[last].y,
                y: directions[last].x,
                z: 0.0,
            };
            if !m.flags.contains(MLineFlags::NO_START_CAPS) {
                if let Some((a, b)) = profile_extremes(&element_points, 0, start_perp) {
                    if flags.start_square_cap {
                        children.push(polyline_semantics(vec![a, b], false));
                    } else if flags.start_round_cap {
                        children.push(mline_arc_cap(
                            a,
                            b,
                            cad_geometry::scale(directions[0], -1.0),
                            start_perp,
                        ));
                        reasons.push("start round cap approximated as a sampled arc".into());
                    } else if flags.start_inner_arcs_cap {
                        children.push(mline_arc_cap(
                            a,
                            b,
                            cad_geometry::scale(directions[0], -1.0),
                            start_perp,
                        ));
                        reasons.push("start inner-arcs cap approximated as one arc".into());
                    }
                }
            }
            if !m.flags.contains(MLineFlags::NO_END_CAPS) {
                if let Some((a, b)) = profile_extremes(&element_points, last, end_perp) {
                    if flags.end_square_cap {
                        children.push(polyline_semantics(vec![a, b], false));
                    } else if flags.end_round_cap {
                        children.push(mline_arc_cap(a, b, directions[last], end_perp));
                        reasons.push("end round cap approximated as a sampled arc".into());
                    } else if flags.end_inner_arcs_cap {
                        children.push(mline_arc_cap(a, b, directions[last], end_perp));
                        reasons.push("end inner-arcs cap approximated as one arc".into());
                    }
                }
            }
        }
        if flags.display_joints && count >= 3 {
            for (i, direction) in directions.iter().enumerate().take(count - 1).skip(1) {
                let perp = Point3 {
                    x: -direction.y,
                    y: direction.x,
                    z: 0.0,
                };
                if let Some((a, b)) = profile_extremes(&element_points, i, perp) {
                    children.push(polyline_semantics(vec![a, b], false));
                }
            }
            reasons.push(
                "mline joins drawn as cross-profile miters; the exact miter is approximated".into(),
            );
        } else if !flags.display_joints {
            reasons.push("mline joins are not drawn (MLINESTYLE DISPLAY_JOINTS not set)".into());
        }
        if flags.fill_on {
            reasons.push("MLINESTYLE fill between elements is not applied".into());
        }
    } else {
        reasons.push("mline caps and joins are not drawn (no MLINESTYLE object)".into());
    }

    if from_style {
        reasons.push(
            "mline element offsets taken from the MLINESTYLE object; caps and joins are approximated"
                .into(),
        );
    } else {
        reasons.push(
            "mline element offsets taken from the first vertex's segment parameters; the \
             MLINESTYLE object was unavailable"
                .into(),
        );
    }
    reasons.push("mline element colours and linetypes are not carried into geometry".into());
    if m.flags.contains(MLineFlags::CLOSED) {
        reasons.push("mline CLOSED flag is ignored; the mline is drawn open".into());
    }
    reasons.push("MLINESTYLE start_angle/end_angle cap angles are not applied".into());
    reasons.push(
        "MLine.start_point is not applied; the styled path starts at the first vertex".into(),
    );

    if children.is_empty() {
        let mut points: Vec<Point3> = m.vertices.iter().map(|v| p3(v.position)).collect();
        if let Some(first) = points.first().copied() {
            if cad_geometry::distance(p3(m.start_point), first) > 1e-9 {
                points.insert(0, p3(m.start_point));
            }
        }
        return (
            polyline_semantics(points, false),
            Completeness::Partial(reasons),
        );
    }

    (
        SemanticGeometry::Compound(children),
        Completeness::Partial(reasons),
    )
}
impl ImporterBuilder<'_> {
    /// An MLINE reconstructed with its `MLINESTYLE` object, resolved on demand
    /// from the document's objects section by `style_handle` (styles are not a
    /// typed table). Falls back to the per-vertex parameters when no style is
    /// found. Kept `Partial`: fills, element colours/linetypes and cap shapes
    /// are approximated or enumerated.
    pub(crate) fn mline_semantics(
        &self,
        m: &acadrust::entities::MLine,
    ) -> (SemanticGeometry, Completeness) {
        let style = m
            .style_handle
            .and_then(|handle| match self.acad.objects.get(&handle) {
                Some(acadrust::objects::ObjectType::MLineStyle(style)) => Some(style),
                _ => None,
            });
        mline_geometry(m, style)
    }
}
/// The frame rectangle of an OLE2FRAME. The embedded object is not decoded, so
/// the frame is drawn and the content reported `Partial`.
pub(crate) fn ole2frame_semantics(
    f: &acadrust::entities::Ole2Frame,
) -> (SemanticGeometry, Completeness) {
    let a = p3(f.upper_left_corner);
    let b = p3(f.lower_right_corner);
    let points = vec![
        Point3 {
            x: a.x,
            y: a.y,
            z: a.z,
        },
        Point3 {
            x: b.x,
            y: a.y,
            z: a.z,
        },
        Point3 {
            x: b.x,
            y: b.y,
            z: b.z,
        },
        Point3 {
            x: a.x,
            y: b.y,
            z: a.z,
        },
    ];
    (
        polyline_semantics(points, true),
        Completeness::Partial(vec![
            "OLE object frame drawn; embedded content is not decoded".into(),
        ]),
    )
}
/// A view border rectangle (paper coordinates), honouring its rotation/scale
/// about its own centre.
pub(crate) fn view_border_semantics(
    v: &acadrust::entities::ViewBorder,
) -> (SemanticGeometry, Completeness) {
    let cx = (v.min[0] + v.max[0]) / 2.0;
    let cy = (v.min[1] + v.max[1]) / 2.0;
    let (sin, cos) = v.rotation_angle.sin_cos();
    let corner = |x: f64, y: f64| {
        let (dx, dy) = ((x - cx) * v.scale, (y - cy) * v.scale);
        Point3 {
            x: cx + dx * cos - dy * sin,
            y: cy + dx * sin + dy * cos,
            z: 0.0,
        }
    };
    let points = vec![
        corner(v.min[0], v.min[1]),
        corner(v.max[0], v.min[1]),
        corner(v.max[0], v.max[1]),
        corner(v.min[0], v.max[1]),
    ];
    (
        polyline_semantics(points, true),
        Completeness::Partial(vec!["view border rectangle only".into()]),
    )
}
/// A section symbol as the polyline through its points plus the end line.
pub(crate) fn section_symbol_semantics(
    s: &acadrust::entities::SectionSymbol,
) -> (SemanticGeometry, Completeness) {
    let mut children: Vec<SemanticGeometry> = Vec::new();
    let points: Vec<Point3> = s.points.iter().map(|p| p3(p.point)).collect();
    if points.len() >= 2 {
        children.push(polyline_semantics(points, false));
    }
    let a = Point3 {
        x: s.end_a[0],
        y: s.end_a[1],
        z: 0.0,
    };
    let b = Point3 {
        x: s.end_b[0],
        y: s.end_b[1],
        z: 0.0,
    };
    if let Some(line) = line_between(a, b) {
        children.push(line);
    }
    if children.is_empty() {
        return (
            SemanticGeometry::Opaque {
                type_key: "AcDbSectionSymbol".into(),
                version: 1,
                payload: Vec::new(),
            },
            Completeness::Partial(vec!["section symbol has no drawable points".into()]),
        );
    }
    (
        SemanticGeometry::Compound(children),
        Completeness::Partial(vec![
            "section symbol geometry drawn; labels/arrows are approximated".into(),
        ]),
    )
}
/// An underlay reference: its clip boundary when present. The referenced PDF/
/// DWF/DGN content is external and is not loaded, so this is `Partial`.
pub(crate) fn underlay_semantics(
    u: &acadrust::entities::Underlay,
) -> (SemanticGeometry, Completeness) {
    let boundary: Vec<Point3> = u.world_clip_boundary().iter().map(|p| p3(*p)).collect();
    if boundary.len() >= 3 {
        return (
            polyline_semantics(boundary, true),
            Completeness::Partial(vec![
                "underlay clip boundary drawn; external content is not loaded".into(),
            ]),
        );
    }
    (
        SemanticGeometry::Opaque {
            type_key: "AcDbUnderlayReference".into(),
            version: 1,
            payload: Vec::new(),
        },
        Completeness::Partial(vec![
            "underlay has no clip boundary; external content is not loaded".into(),
        ]),
    )
}
