
/// Whether a curve plane normal faces the active (XY) sheet view: the unit
/// normal is parallel to ±Z. Shared by the CIRCLE, ARC and ELLIPSE smart
/// dimensions.
pub(crate) fn normal_faces_view(normal: &Point3) -> bool {
    let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
    length.is_finite()
        && length > 1e-12
        && (normal.x / length).abs() <= 1e-9
        && (normal.y / length).abs() <= 1e-9
}

/// The first viewport this build can project, with its layer freeze map. The
/// freeze map only controls what the sheet displays; model-source visibility
/// is decided by the layer table and `is_model_source_layer` instead.
pub(crate) type SupportedView<'a> = (
    Box<cad_representation::layout::ViewportTransform>,
    &'a std::collections::BTreeMap<cad_domain::LayerId, bool>,
);

pub(crate) fn first_supported_view(layout_row: &cad_db::Layout) -> Option<SupportedView<'_>> {
    layout_row.viewports.iter().find_map(|viewport| {
        match cad_representation::layout::viewport_transform(viewport) {
            cad_representation::layout::ViewportState::Supported(transform) => {
                Some((transform, &viewport.layer_overrides))
            }
            _ => None,
        }
    })
}

/// Copy-geometry layer prefixes whose rows `DRAWSMARTDIM` can annotate through
/// the viewport that displays them: `DRAWVIEW` writes `VIEW_*`, `SECTIONVIEW`
/// `SECTION_*` and `DETAILVIEW` `DETAIL_*`. The parent-view marker layers
/// (`DETAILMARK_*`, `CUTMARK_*`) carry no view geometry of their own.
const DIMENSION_COPY_LAYER_PREFIXES: [&str; 3] = ["VIEW_", "SECTION_", "DETAIL_"];

/// True when a layer name starts with a copy-geometry prefix (ASCII
/// case-insensitive), matching the application-owned copy-layer rule.
pub(crate) fn is_dimension_copy_layer(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    DIMENSION_COPY_LAYER_PREFIXES
        .iter()
        .any(|prefix| upper.starts_with(prefix))
}

/// The supported viewport that displays exactly `selected` as its only
/// unfrozen copy-geometry layer (`VIEW_*`/`SECTION_*`/`DETAIL_*`).
///
/// A viewport shows its own copy layer and freezes the other views' copies in
/// `layer_overrides` (an absent key is visible). The selected layer must be
/// unfrozen and be the sole unfrozen copy layer of that viewport; ambiguous
/// (more than one) or unmapped copy layers decline so the caller keeps the
/// existing refusals.
pub(crate) fn copy_layer_viewport<'a>(
    drawing: &DrawingDatabase,
    layout_row: &'a cad_db::Layout,
    selected: cad_domain::LayerId,
) -> Option<SupportedView<'a>> {
    layout_row.viewports.iter().find_map(|viewport| {
        let cad_representation::layout::ViewportState::Supported(transform) =
            cad_representation::layout::viewport_transform(viewport)
        else {
            return None;
        };
        let unfrozen = |layer: cad_domain::LayerId| {
            !viewport
                .layer_overrides
                .get(&layer)
                .copied()
                .unwrap_or(false)
        };
        if !unfrozen(selected) {
            return None;
        }
        let mut copies = drawing
            .layers()
            .filter(|layer| is_dimension_copy_layer(&layer.name) && unfrozen(layer.id));
        let only = copies.next()?;
        if only.id != selected || copies.next().is_some() {
            return None;
        }
        Some((transform, &viewport.layer_overrides))
    })
}

/// Paper radius of the angle-dimension arc, in millimetres.
const ANGLE_ARC_RADIUS: f64 = 12.0;
/// Gap between the angle-dimension arc and its value text, in millimetres.
const ANGLE_TEXT_GAP: f64 = 3.0;
/// Two lines whose acute angle is below this (radians) are parallel: there is
/// no sector to dimension.
const ANGLE_PARALLEL_EPS: f64 = 1e-6;

/// The paper-space geometry of one two-line angle dimension.
struct PaperAngle {
    center: (f64, f64),
    start: f64,
    sweep: f64,
    degrees: f64,
}

/// Solve the intersection of the two paper-space lines and the acute-angle
/// sector between them. Both segments' projected endpoints were validated
/// earlier (finite, non-degenerate length, inside the view).
fn paper_angle(
    first: ((f64, f64), (f64, f64)),
    second: ((f64, f64), (f64, f64)),
) -> CadResult<PaperAngle> {
    let ((a1x, a1y), (b1x, b1y)) = first;
    let ((a2x, a2y), (b2x, b2y)) = second;
    let d1 = (b1x - a1x, b1y - a1y);
    let d2 = (b2x - a2x, b2y - a2y);
    let l1 = d1.0.hypot(d1.1);
    let l2 = d2.0.hypot(d2.1);
    let u1 = (d1.0 / l1, d1.1 / l1);
    let u2 = (d2.0 / l2, d2.1 / l2);
    let dot = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-1.0, 1.0);
    let theta = dot.abs().clamp(0.0, 1.0).acos();
    if !theta.is_finite() || theta < ANGLE_PARALLEL_EPS {
        return Err(invalid(
            "drawsmartdim.parallel",
            "the two lines are parallel; there is no angle to dimension",
        ));
    }
    // Line 1 is A1 + t * d1; cross both sides of A1 + t*d1 = A2 + s*d2 with d2.
    let denominator = d1.0 * d2.1 - d1.1 * d2.0;
    let offset = (a2x - a1x) * d2.1 - (a2y - a1y) * d2.0;
    let t = offset / denominator;
    let center = (a1x + t * d1.0, a1y + t * d1.1);
    // Pick the rays that enclose the acute sector: flip the second direction
    // when the raw directions disagree, so the two rays span `theta <= 90°`.
    let (r1, r2) = if dot >= 0.0 {
        (u1, u2)
    } else {
        (u1, (-u2.0, -u2.1))
    };
    let start = r1.1.atan2(r1.0);
    let sweep = (r1.0 * r2.1 - r1.1 * r2.0).atan2(r1.0 * r2.0 + r1.1 * r2.1);
    Ok(PaperAngle {
        center,
        start,
        sweep,
        degrees: theta.to_degrees(),
    })
}

/// Build the two paper entities of one angle dimension: an ARC on the same
/// annotation band as the other smart dimensions (layer 0, draw order 100)
/// and the `{degrees:.2}°` value TEXT just outside the arc (draw order 101,
/// height 3.5). The arc center is the paper intersection of the two lines and
/// its fixed radius is [`ANGLE_ARC_RADIUS`] mm. Returned in `[arc, text]` order.
fn angle_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: cad_domain::LayoutId,
    center: (f64, f64),
    start: f64,
    sweep: f64,
    degrees: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    let id = candidate.allocate_entity_id();
    entities.push(DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbArc".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id,
        layer: cad_domain::LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Arc {
            center: Point3 {
                x: center.0,
                y: center.1,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: ANGLE_ARC_RADIUS,
            start,
            sweep,
        },
        draw_order: 100,
    });
    let id = candidate.allocate_entity_id();
    let mid = start + sweep / 2.0;
    let offset = ANGLE_ARC_RADIUS + ANGLE_TEXT_GAP;
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: center.0 + offset * mid.cos(),
            y: center.1 + offset * mid.sin(),
            z: 0.0,
        },
        format!("{degrees:.2}\u{00B0}"),
        3.5,
        101,
    ));
    entities
}
