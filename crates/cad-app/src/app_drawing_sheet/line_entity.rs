
pub(crate) fn line_entity(
    id: EntityId,
    layout: LayoutId,
    a: (f64, f64),
    b: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}
/// Build the paper entities of one linear dimension: the dimension line, two end
/// ticks and the display value. `distance` is the model measurement to show.
pub(crate) fn linear_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    distance: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    {
        let mut push_line = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
            let id = candidate.allocate_entity_id();
            entities.push(line_entity(id, layout, a, b, 100 + entities.len() as i64));
        };
        push_line(candidate, start, end);
        let dx = end.0 - start.0;
        let dy = end.1 - start.1;
        let length = dx.hypot(dy);
        if length.is_finite() && length > 1e-9 {
            let (nx, ny) = (-dy / length * 2.0, dx / length * 2.0);
            for (px, py) in [start, end] {
                push_line(
                    candidate,
                    (px - nx * 0.5, py - ny * 0.5),
                    (px + nx * 0.5, py + ny * 0.5),
                );
            }
        }
    }
    let id = candidate.allocate_entity_id();
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: (start.0 + end.0) * 0.5,
            y: (start.1 + end.1) * 0.5 + 3.0,
            z: 0.0,
        },
        format!("{distance:.2}"),
        3.5,
        100 + entities.len() as i64,
    ));
    entities
}
/// Shared writer for radial paper dimensions: one leader LINE from `rim` to
/// `anchor`, followed by one `{prefix}{value:.2}` text on the same annotation
/// band. Both points are paper-space values.
pub(super) fn radial_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    rim: (f64, f64),
    anchor: (f64, f64),
    prefix: &str,
    value: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    let id = candidate.allocate_entity_id();
    entities.push(line_entity(
        id,
        layout,
        rim,
        anchor,
        100 + entities.len() as i64,
    ));
    let id = candidate.allocate_entity_id();
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: anchor.0,
            y: anchor.1,
            z: 0.0,
        },
        format!("{prefix}{value:.2}"),
        3.5,
        100 + entities.len() as i64,
    ));
    entities
}
/// Build the paper entities of one diameter dimension: one leader LINE from the
/// projected circle's 45° point to the text anchor and the `Ø` display text.
/// `center` and `paper_radius` are paper-space values; `diameter` is the model
/// measurement to show.
pub(crate) fn diameter_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    center: (f64, f64),
    paper_radius: f64,
    diameter: f64,
) -> Vec<DbEntity> {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        center.0 + paper_radius * diagonal,
        center.1 + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    radial_dimension_entities(candidate, layout, rim, anchor, "Ø", diameter)
}
/// Build the paper entities of one radius dimension: one leader LINE from the
/// projected arc midpoint `mid` to the text anchor `mid + (4, 4)` and the `R`
/// display text. `mid` is a paper-space value; `radius` is the model
/// measurement to show.
pub(crate) fn radius_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    mid: (f64, f64),
    radius: f64,
) -> Vec<DbEntity> {
    let anchor = (mid.0 + 4.0, mid.1 + 4.0);
    radial_dimension_entities(candidate, layout, mid, anchor, "R", radius)
}
/// The model-space XY bounds of every drawable row this build projects.
pub(crate) fn model_bounds(drawing: &DrawingDatabase) -> Option<(Point3, Point3)> {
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
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model {
            continue;
        }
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
                normal,
                major_axis,
                ratio,
                ..
            } => {
                if let Some((half_x, half_y)) = ellipse_xy_half_extent(*normal, *major_axis, *ratio)
                {
                    include(center.x - half_x, center.y - half_y);
                    include(center.x + half_x, center.y + half_y);
                }
            }
            SemanticGeometry::Spline { control_points, .. } => {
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

/// The XY half-extents of a (possibly tilted) model ellipse. Its
/// parameterisation is `center + major·cos t + minor·sin t` with
/// `minor = cross(normal, major_unit) * |major| * |ratio|` (the tessellator
/// convention), so the XY support is the root-sum-square of each projected
/// semiaxis component's two vector components.
fn ellipse_xy_half_extent(normal: Point3, major_axis: Point3, ratio: f64) -> Option<(f64, f64)> {
    let major_len = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
    if !major_len.is_finite() || major_len <= 1e-12 || !ratio.is_finite() {
        return None;
    }
    let major_unit = Point3 {
        x: major_axis.x / major_len,
        y: major_axis.y / major_len,
        z: major_axis.z / major_len,
    };
    let mut minor_dir = cad_geometry::cross(
        cad_geometry::normalize(normal),
        cad_geometry::normalize(major_unit),
    );
    if cad_geometry::length(minor_dir) < 1e-9 {
        minor_dir = cad_geometry::cross(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_unit,
        );
    }
    if cad_geometry::length(minor_dir) < 1e-9 {
        minor_dir = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
    }
    let minor = cad_geometry::scale(cad_geometry::normalize(minor_dir), major_len * ratio.abs());
    Some((major_axis.x.hypot(minor.x), major_axis.y.hypot(minor.y)))
}
