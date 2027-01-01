use cad_db::{
    DbEntity, DbObject, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow,
    PaperViewport,
};
use cad_domain::{
    CadError, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use cad_history::{
    drawing_patch, layer_patch, layout_patch, linetype_patch, DrawingPatch, DrawingUndoRecord,
};

/// Maximum candidate edge segments fed to one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_EDGES: usize = 2_000;
/// Maximum occlusion triangles fed to one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_TRIANGLES: usize = 4_000;
/// Maximum `edges * triangles` pair count for one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_PAIRS: usize = 1_000_000;
/// Maximum visible + hidden output LINE segments written by one request.
pub(crate) const MAX_HIDDEN_SEGMENTS: usize = 5_000;
/// Maximum total viewports (the top view plus four projected side views).
const MAX_VIEWPORTS: usize = 5;
/// The projected directions that accept `HIDDEN`: five orthographic views and
/// three axonometric views.
const HIDDEN_DIRECTIONS: [&str; 8] = [
    "FRONT",
    "RIGHT",
    "LEFT",
    "BACK",
    "BOTTOM",
    "ISO",
    "DIMETRIC",
    "TRIMETRIC",
];

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Whether `direction` is one of the eight projected `DRAWVIEW` directions
/// that accept `HIDDEN`.
pub(crate) fn is_hidden_direction(direction: &str) -> bool {
    HIDDEN_DIRECTIONS.contains(&direction)
}

/// The stable refusal for `HIDDEN` on `STANDARD` (three-view layout).
pub(crate) fn hidden_standard_refusal() -> CadError {
    invalid(
        "drawing.view_hidden",
        "hidden lines apply to projected views (FRONT, RIGHT, LEFT, BACK, BOTTOM, ISO, DIMETRIC, \
         TRIMETRIC) only",
    )
}

/// Validate a `DRAWVIEW ... HIDDEN` argument combination that the host owns.
/// Returns `None` when `hidden` is false, for an unknown direction (so the
/// historical `drawing.view_unsupported` refusal still wins) and for every
/// projected direction. `STANDARD` keeps `drawing.view_hidden`.
pub(crate) fn hidden_argument_error(hidden: bool, direction: &str) -> Option<CadError> {
    if !hidden {
        return None;
    }
    (direction == "STANDARD").then(hidden_standard_refusal)
}

/// The visible + hidden output runs of one bounded HLR pass, in paper
/// coordinates (paper x/y from the view axes, z = 0).
pub(crate) struct HiddenLines {
    pub(crate) visible: Vec<SemanticGeometry>,
    pub(crate) hidden: Vec<SemanticGeometry>,
}

fn scene_extent(scene: &geom::Scene) -> Option<f64> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut include = |point: Point3| {
        if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            min[2] = min[2].min(point.z);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
            max[2] = max[2].max(point.z);
        }
    };
    for triangle in &scene.triangles {
        include(triangle[0]);
        include(triangle[1]);
        include(triangle[2]);
    }
    for (a, b) in &scene.edges {
        include(*a);
        include(*b);
    }
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    let extent = dx.hypot(dy).hypot(dz);
    (extent.is_finite() && extent > 0.0).then_some(extent)
}

fn budget_error(edges: usize, triangles: usize) -> CadError {
    invalid(
        "drawing.view_hlr_budget",
        format!(
            "hidden-line removal budget exceeded: {edges} edge segments x {triangles} triangles \
             (limits: {MAX_HIDDEN_EDGES} edges, {MAX_HIDDEN_TRIANGLES} triangles, \
             {MAX_HIDDEN_PAIRS} edge-triangle pairs)"
        ),
    )
}

fn segments_budget_error(visible: usize, hidden: usize) -> CadError {
    invalid(
        "drawing.view_hlr_budget",
        format!(
            "hidden-line output budget exceeded: {visible} visible + {hidden} hidden segments \
             (limit: {MAX_HIDDEN_SEGMENTS} segments); the view was not written"
        ),
    )
}

fn lines_from_runs(runs: &[Vec<[f64; 2]>]) -> Vec<SemanticGeometry> {
    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for run in runs {
        for pair in run.windows(2) {
            let (mut a, mut b) = (pair[0], pair[1]);
            if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() {
                continue;
            }
            if (b[0] - a[0]).hypot(b[1] - a[1]) <= 1.0e-12 {
                continue;
            }
            if (b[0], b[1]) < (a[0], a[1]) {
                std::mem::swap(&mut a, &mut b);
            }
            segments.push((a, b));
        }
    }
    segments.sort_by(|left, right| {
        left.0[0]
            .total_cmp(&right.0[0])
            .then_with(|| left.0[1].total_cmp(&right.0[1]))
            .then_with(|| left.1[0].total_cmp(&right.1[0]))
            .then_with(|| left.1[1].total_cmp(&right.1[1]))
    });
    segments
        .into_iter()
        .map(|(a, b)| SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: 0.0,
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: 0.0,
            },
        })
        .collect()
}

fn generate_hidden_lines(drawing: &DrawingDatabase, direction: &str) -> CadResult<HiddenLines> {
    hidden_lines_filtered(drawing, direction, |entity| {
        is_model_source_layer(drawing, entity.layer)
    })
}

/// The bounded HLR pass restricted to the model-space entities accepted by
/// `include` (the source predicate `geom::collect_filtered` applies). This is
/// the same classification `DRAWVIEW ... HIDDEN` runs; `VIEWBASE`/`VIEWPROJ`/
/// `VIEWUPDATE` pass a selected-source-id predicate so a base view only draws
/// the entities it was created from.
pub(crate) fn hidden_lines_filtered(
    drawing: &DrawingDatabase,
    direction: &str,
    include: impl Fn(&DbEntity) -> bool,
) -> CadResult<HiddenLines> {
    let Some(axes) = hidden_axes_any(direction) else {
        return Err(invalid(
            "drawing.view_unsupported",
            format!("hidden lines are not available for {direction}"),
        ));
    };
    hidden_lines_with_axes(drawing, &axes, include)
}

/// [`hidden_lines_filtered`] with an explicit frame (the caller supplies the
/// `ViewAxes` for the recorded direction).
pub(crate) fn hidden_lines_with_axes(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    include: impl Fn(&DbEntity) -> bool,
) -> CadResult<HiddenLines> {
    hidden_pass(drawing, axes, include, false).map(|(lines, _, _)| lines)
}

/// [`hidden_lines_with_axes`] plus the display-triangle occlusion grid of the
/// same scene, for the `FLATSHOT` exact-curve classification. One collection,
/// the same budgets and the same refusals as the plain HLR pass; the returned
/// [`hlr::CurveOccluders`] answers whole-curve visibility with the same
/// triangles/depth rule `classify` uses for its sampled edge segments.
pub(crate) fn hidden_lines_with_axes_and_classifier(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    include: impl Fn(&DbEntity) -> bool,
) -> CadResult<(HiddenLines, hlr::CurveOccluders, Vec<(Point3, Point3)>)> {
    let (lines, classifier, edges) = hidden_pass(drawing, axes, include, true)?;
    Ok((
        lines,
        classifier.expect("the classifier is built when requested"),
        edges,
    ))
}

fn hidden_pass(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    include: impl Fn(&DbEntity) -> bool,
    with_classifier: bool,
) -> CadResult<(
    HiddenLines,
    Option<hlr::CurveOccluders>,
    Vec<(Point3, Point3)>,
)> {
    let axes = *axes;
    let scene = geom::collect_filtered(drawing, &axes, include, &mut |_, _| {}, &|| false)
        .ok_or(CadError::Cancelled)?;
    if scene.edges.is_empty() && scene.triangles.is_empty() {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no drawable geometry",
        ));
    }
    if scene.edges.len() > MAX_HIDDEN_EDGES
        || scene.triangles.len() > MAX_HIDDEN_TRIANGLES
        || scene.edges.len().saturating_mul(scene.triangles.len()) > MAX_HIDDEN_PAIRS
    {
        return Err(budget_error(scene.edges.len(), scene.triangles.len()));
    }
    let Some(extent) = scene_extent(&scene) else {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no finite drawable geometry",
        ));
    };
    let Some(output) = hlr::classify(
        &scene.edges,
        &axes,
        &scene.triangles,
        extent,
        true,
        &mut |_, _| {},
        &|| false,
    ) else {
        return Err(CadError::Cancelled);
    };
    if output.visible.len().saturating_add(output.hidden.len()) > MAX_HIDDEN_SEGMENTS {
        return Err(segments_budget_error(
            output.visible.len(),
            output.hidden.len(),
        ));
    }
    let visible = lines_from_runs(&output.visible);
    let hidden = lines_from_runs(&output.hidden);
    if visible.len().saturating_add(hidden.len()) > MAX_HIDDEN_SEGMENTS {
        return Err(segments_budget_error(visible.len(), hidden.len()));
    }
    if visible.is_empty() && hidden.is_empty() {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no drawable geometry",
        ));
    }
    let classifier =
        with_classifier.then(|| hlr::CurveOccluders::new(&axes, &scene.triangles, extent));
    Ok((
        HiddenLines { visible, hidden },
        classifier,
        scene.edges,
    ))
}

/// The HLR frame for one accepted `HIDDEN` direction. The six axis-aligned
/// views keep `from_direction`; the axonometric views take the `u`/`v`/depth
/// rows of the same `projection_rotation` the plain `DRAWVIEW` path uses.
fn hidden_axes(direction: &str) -> Option<ViewAxes> {
    if !is_hidden_direction(direction) {
        return None;
    }
    ViewAxes::from_direction(direction).or_else(|| ViewAxes::from_view_rotation(direction))
}

/// The HLR frame for any modelled source-view direction: the six axis-aligned
/// directions (including the plan `TOP` the `DRAWVIEW` vocabulary does not
/// take) and the three axonometric ones.
pub(crate) fn hidden_axes_any(direction: &str) -> Option<ViewAxes> {
    if direction == "TOP" {
        return ViewAxes::from_direction("TOP");
    }
    hidden_axes(direction)
}

pub(crate) fn layer_row(id: LayerId, name: String, attributes: LayerAttributes) -> LayerRow {
    LayerRow {
        layer: Layer {
            id,
            name,
            visible: true,
        },
        attributes,
    }
}

/// The deterministic `DASHED` linetype this build creates when a drawing has
/// no matching row: the standard AutoCAD dashed pattern (0.5 dash, 0.25 gap),
/// stored in drawing units; `LinetypePattern::from_elements` computes the
/// 0.75 cycle.
const HIDDEN_DASHED_NAME: &str = "DASHED";
const HIDDEN_DASHED_ELEMENTS: [f64; 2] = [0.5, -0.25];

/// The `DASHED` linetype a hidden view references: the existing row's actual
/// name when one resolves ASCII case-insensitively (its pattern and spelling
/// are never touched), otherwise a new deterministic row installed with the
/// rest of the HIDDEN write in the same transaction.
pub(crate) struct HiddenDashedLinetype {
    /// The row name stored on the hidden layer (existing spelling or `DASHED`).
    pub(crate) name: String,
    /// The new row, when the drawing had no resolvable `DASHED` row.
    pub(crate) row: Option<cad_db::LineType>,
}

pub(crate) fn hidden_dashed_linetype(candidate: &mut DrawingDatabase) -> HiddenDashedLinetype {
    if let Some(existing) = candidate
        .linetypes()
        .find(|linetype| linetype.name.eq_ignore_ascii_case(HIDDEN_DASHED_NAME))
    {
        return HiddenDashedLinetype {
            name: existing.name.clone(),
            row: None,
        };
    }
    let id = candidate.allocate_linetype_id();
    let row = cad_db::LineType {
        id,
        name: HIDDEN_DASHED_NAME.to_string(),
        pattern: cad_domain::LinetypePattern::from_elements(HIDDEN_DASHED_ELEMENTS.iter().copied()),
        complex: false,
    };
    HiddenDashedLinetype {
        name: row.name.clone(),
        row: Some(row),
    }
}

/// The hidden layer always references the resolved/created `DASHED` row.
pub(crate) fn hidden_layer_attributes(linetype: &str) -> LayerAttributes {
    let mut attributes = LayerAttributes::default();
    attributes.linetype = linetype.to_string();
    attributes
}

fn view_line_entity(
    id: EntityId,
    layer: LayerId,
    geometry: SemanticGeometry,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order,
    }
}

fn side_entities(
    candidate: &mut DrawingDatabase,
    visible_layer: LayerId,
    hidden_layer: LayerId,
    lines: &HiddenLines,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    for (index, geometry) in lines.visible.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(view_line_entity(
            id,
            visible_layer,
            geometry.clone(),
            1000 + index as i64,
        ));
    }
    for (index, geometry) in lines.hidden.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(view_line_entity(
            id,
            hidden_layer,
            geometry.clone(),
            900 + index as i64,
        ));
    }
    entities
}

fn top_copy_entities(
    candidate: &mut DrawingDatabase,
    top_layer: LayerId,
) -> CadResult<(Vec<DbEntity>, SourceExpansionStats)> {
    let (source, stats) = view_source_entities_with_stats(candidate);
    let identity = Transform3::identity();
    let mut copies = Vec::new();
    for entity in &source {
        let Some(geometry) = project_geometry(&entity.geometry, &identity)? else {
            continue;
        };
        let id = candidate.allocate_entity_id();
        copies.push(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: copy_type_key(&entity.object.type_key, &entity.geometry, &geometry),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: top_layer,
            space: SpaceId::Model,
            geometry,
            draw_order: entity.draw_order,
        });
    }
    Ok((copies, stats))
}

fn layer_exists(drawing: &DrawingDatabase, name: &str) -> bool {
    drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case(name))
}

fn overrides_keeping(
    drawing: &DrawingDatabase,
    keep: LayerId,
    freeze_new: &[LayerId],
) -> std::collections::BTreeMap<LayerId, bool> {
    let mut overrides = std::collections::BTreeMap::new();
    for layer in drawing.layers() {
        if layer.id != keep {
            overrides.insert(layer.id, true);
        }
    }
    for layer in freeze_new {
        overrides.insert(*layer, true);
    }
    overrides
}
