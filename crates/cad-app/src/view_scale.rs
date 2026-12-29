
/// Largest accepted `DRAWVIEW ... SCALE <factor>`.
pub(crate) const VIEW_SCALE_MAX: f64 = 1000.0;

/// A `DRAWVIEW` request: the direction token, the paper scale applied to the
/// view's fit (default `1.0`) and an optional in-paper rotation of the requested
/// projected copy in degrees (default none; `Some(0.0)` is the same as none).
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingViewInput {
    pub direction: String,
    /// Paper-per-model multiplier for the viewport (`(0, 1000]`).
    pub scale: f64,
    /// In-paper rotation of the requested projected copy, in degrees about the
    /// copy's own pre-rotation projected bounds centre. Any finite value is
    /// accepted; it only applies to a single projected view, not `STANDARD`.
    pub rotate: Option<f64>,
    /// Write visible + hidden lines for a projected view
    /// (`FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` or `ISO`/`DIMETRIC`/`TRIMETRIC`);
    /// refused for `STANDARD`. `ROTATE` may accompany it.
    pub hidden: bool,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Validate the requested view scale; `drawing.view_scale` names the refusal.
fn view_scale(scale: f64) -> CadResult<f64> {
    if !(scale.is_finite() && scale > 0.0 && scale <= VIEW_SCALE_MAX) {
        return Err(invalid(
            "drawing.view_scale",
            format!("the view scale must be finite, greater than 0 and at most 1000; got {scale}"),
        ));
    }
    Ok(scale)
}

/// The model→paper fit for one axis-aligned clip.
pub(crate) fn fit_transform(
    min: Point3,
    max: Point3,
    clip_min: (f64, f64),
    clip_max: (f64, f64),
) -> Transform3 {
    fit_transform_scaled(min, max, clip_min, clip_max, 1.0)
}

/// The fit for one clip with an explicit view scale: the paper-per-model scale
/// is multiplied by `scale`, so a `SCALE 2` view draws twice as large on paper
/// and the stored paper→model matrix diagonal is divided by `scale`. The view
/// stays centred on its clip. `scale == 1.0` is bit-identical to
/// [`fit_transform`].
pub(crate) fn fit_transform_scaled(
    min: Point3,
    max: Point3,
    clip_min: (f64, f64),
    clip_max: (f64, f64),
    scale: f64,
) -> Transform3 {
    let model_w = (max.x - min.x).max(1e-9);
    let model_h = (max.y - min.y).max(1e-9);
    let view_w = clip_max.0 - clip_min.0;
    let view_h = clip_max.1 - clip_min.1;
    let mut paper_per_model = (view_w / model_w).min(view_h / model_h) * 0.9;
    if scale != 1.0 {
        paper_per_model *= scale;
    }
    let model_per_paper = 1.0 / paper_per_model;
    let view_center = Point3 {
        x: (min.x + max.x) * 0.5,
        y: (min.y + max.y) * 0.5,
        z: 0.0,
    };
    let paper_center = Point3 {
        x: (clip_min.0 + clip_max.0) * 0.5,
        y: (clip_min.1 + clip_max.1) * 0.5,
        z: 0.0,
    };
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = model_per_paper;
    matrix[1][1] = model_per_paper;
    matrix[0][3] = view_center.x - paper_center.x * model_per_paper;
    matrix[1][3] = view_center.y - paper_center.y * model_per_paper;
    Transform3 { matrix }
}

pub(crate) fn clip(min: (f64, f64), max: (f64, f64)) -> Vec<Point3> {
    vec![
        Point3 {
            x: min.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: max.1,
            z: 0.0,
        },
        Point3 {
            x: min.0,
            y: max.1,
            z: 0.0,
        },
    ]
}

/// Freeze `layers` in every viewport of every **other** layout, so a copy layer
/// created for one sheet never leaks into a second sheet's views.
pub(crate) fn freeze_layers_in_other_layouts(
    drawing: &DrawingDatabase,
    keep: LayoutId,
    layers: &[LayerId],
) -> Vec<(LayoutId, LayoutRow, LayoutRow)> {
    let mut changed = Vec::new();
    for layout in drawing.layouts() {
        if layout.id == keep {
            continue;
        }
        let mut after = layout.clone();
        let mut touched = false;
        for viewport in &mut after.viewports {
            for layer in layers {
                if viewport.layer_overrides.insert(*layer, true).is_none() {
                    touched = true;
                }
            }
        }
        if touched {
            let plot = drawing.plot_settings(layout.id).cloned();
            changed.push((
                layout.id,
                LayoutRow {
                    layout: layout.clone(),
                    plot: plot.clone(),
                },
                LayoutRow {
                    layout: after,
                    plot,
                },
            ));
        }
    }
    changed
}

/// Drop the model depth so the copy is a true paper-plane projection.
pub(crate) fn flatten(mut geometry: SemanticGeometry) -> SemanticGeometry {
    match &mut geometry {
        SemanticGeometry::Line { start, end } => {
            start.z = 0.0;
            end.z = 0.0;
        }
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                point.z = 0.0;
            }
        }
        SemanticGeometry::Ellipse {
            center, major_axis, ..
        } => {
            center.z = 0.0;
            major_axis.z = 0.0;
        }
        SemanticGeometry::Spline { control_points, .. } => {
            for point in control_points {
                point.z = 0.0;
            }
        }
        SemanticGeometry::Point(point) => point.z = 0.0,
        _ => {}
    }
    geometry
}

/// The paper-plane bounds of `entities` (called on the projected copies).
/// A SPLINE uses its flattened control polygon as a conservative axis-aligned
/// box (the control hull contains the curve; this is not the exact curve AABB).
pub(crate) fn bounds_of(entities: &[DbEntity]) -> Option<(Point3, Point3)> {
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
    let mut grew = false;
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min.x = min.x.min(x);
            min.y = min.y.min(y);
            max.x = max.x.max(x);
            max.y = max.y.max(y);
            grew = true;
        }
    };
    for entity in entities {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                include(start.x, start.y);
                include(end.x, end.y);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for point in points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                include(center.x - radius, center.y - radius);
                include(center.x + radius, center.y + radius);
            }
            SemanticGeometry::Ellipse {
                center,
                major_axis,
                ratio,
                ..
            } => {
                // Paper-plane ellipse: the minor vector is `ratio * J(major)`
                // (normal +Z), so the axis-aligned support is the two
                // component-wise roots of the semi-axis squares.
                let ratio = ratio.abs();
                let half_x = major_axis.x.hypot(major_axis.y * ratio);
                let half_y = major_axis.y.hypot(major_axis.x * ratio);
                include(center.x - half_x, center.y - half_y);
                include(center.x + half_x, center.y + half_y);
            }
            SemanticGeometry::Spline { control_points, .. } => {
                // Conservative control-hull box (the flattened control points
                // are the projected copy's polygon).
                for point in control_points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Point(point) => include(point.x, point.y),
            SemanticGeometry::Body3d(body) => {
                for point in &body.display.mesh.vertices {
                    include(point.x, point.y);
                }
            }
            _ => {}
        }
    }
    grew.then_some((min, max))
}
