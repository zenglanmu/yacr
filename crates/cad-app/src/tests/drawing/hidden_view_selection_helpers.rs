//! Shared builders and assertions for the `DRAWVIEW ... HIDDEN` copy-layer
//! selection contract tests (`hidden_view_selection`).

#![allow(unused_imports, unused_macros)]
use super::view_curves_helpers::*;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PaperViewport};

pub(crate) fn box_mesh() -> Mesh {
    let mut mesh = Mesh::default();
    for z in [0.0, 10.0] {
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            mesh.vertices.push(point3(x, y, z));
        }
    }
    mesh.triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
        [0, 1, 5],
        [0, 5, 4],
        [3, 7, 6],
        [3, 6, 2],
    ];
    mesh
}

/// Box mesh (4 visible + 4 hidden FRONT runs), a Point marker that keeps
/// `VIEW_TOP` non-empty without an HLR edge, and one model LINE whose FRONT
/// projection is the diagonal `(20, 0, 0)-(30, 0, 10)` -> paper `(20, 0)-(30, 10)`
/// (length sqrt(200) = 14.14) outside the box's occluders, so it stays visible.
pub(crate) fn hidden_fixture() -> Vec<DbEntity> {
    vec![
        entity(10, "AcDbEntity", SemanticGeometry::Mesh(box_mesh()), 1),
        entity(
            20,
            "AcDbEntity",
            SemanticGeometry::Point(point3(50.0, 50.0, 0.0)),
            2,
        ),
        entity(
            30,
            "AcDbLine",
            SemanticGeometry::Line {
                start: point3(20.0, 0.0, 0.0),
                end: point3(30.0, 0.0, 10.0),
            },
            3,
        ),
    ]
}

pub(crate) fn hidden_input(direction: &str) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale: 1.0,
        rotate: None,
        hidden: true,
    })
}

pub(crate) fn hidden_view(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
) -> CommandOutcome {
    run(app, session, CommandId::DrawView, hidden_input(direction))
        .unwrap_or_else(|error| panic!("DRAWVIEW {direction} HIDDEN: {error}"))
}

pub(crate) fn active_layout(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("the active space must be a paper sheet, got {other:?}"),
    }
}

pub(crate) fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

pub(crate) fn viewport_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> Box<cad_representation::layout::ViewportTransform> {
    let row = drawing(app)
        .layout(active_layout(session))
        .expect("layout")
        .clone();
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

pub(crate) fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

pub(crate) fn entity_count(app: &Application) -> usize {
    drawing(app).entity_count()
}

pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<SelectionRef>>(),
    );
}

pub(crate) fn written_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing(app)
                .entity(EntityId(object.0))
                .expect("written entity exists")
                .clone()
        })
        .collect()
}

pub(crate) fn paper_texts(entities: &[DbEntity]) -> Vec<String> {
    entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn segment_close(
    a: (f64, f64, f64),
    b: (f64, f64, f64),
    c: (f64, f64, f64),
    d: (f64, f64, f64),
) -> bool {
    let same = |p: (f64, f64, f64), q: (f64, f64, f64)| {
        close(p.0, q.0) && close(p.1, q.1) && close(p.2, q.2)
    };
    (same(a, c) && same(b, d)) || (same(a, d) && same(b, c))
}

pub(crate) fn copy_line_id(
    app: &Application,
    layer_name: &str,
    a: (f64, f64, f64),
    b: (f64, f64, f64),
) -> u128 {
    let layer = layer_id(app, layer_name);
    drawing(app)
        .entities()
        .find(|entity| {
            entity.layer == layer
                && entity.space == SpaceId::Model
                && matches!(
                    &entity.geometry,
                    SemanticGeometry::Line { start, end }
                        if segment_close(
                            (start.x, start.y, start.z),
                            (end.x, end.y, end.z),
                            a,
                            b,
                        )
                )
        })
        .unwrap_or_else(|| panic!("missing copy line {a:?}-{b:?} on {layer_name}"))
        .id
        .0
}

pub(crate) fn line_matches(entity: &DbEntity, a: (f64, f64), b: (f64, f64)) -> bool {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return false;
    };
    let fwd = close(start.x, a.0) && close(start.y, a.1) && close(end.x, b.0) && close(end.y, b.1);
    let rev = close(start.x, b.0) && close(start.y, b.1) && close(end.x, a.0) && close(end.y, a.1);
    fwd || rev
}

pub(crate) fn assert_has_line(entities: &[DbEntity], a: (f64, f64), b: (f64, f64), what: &str) {
    assert!(
        entities.iter().any(|entity| line_matches(entity, a, b)),
        "{what}: expected LINE ({a:?})-({b:?})"
    );
}

pub(crate) fn assert_has_text(entities: &[DbEntity], expected: &str, at: (f64, f64), what: &str) {
    let found = entities.iter().any(|entity| match &entity.geometry {
        SemanticGeometry::Text { text, position, .. } => {
            text == expected && close(position.x, at.0) && close(position.y, at.1)
        }
        _ => false,
    });
    assert!(found, "{what}: expected text {expected:?} at {at:?}");
}

pub(crate) fn assert_inside(
    entities: &[DbEntity],
    transform: &cad_representation::layout::ViewportTransform,
    what: &str,
) {
    let ([x0, y0], [x1, y1]) = transform.paper_bounds();
    let inside =
        |x: f64, y: f64| x >= x0 - 1e-6 && x <= x1 + 1e-6 && y >= y0 - 1e-6 && y <= y1 + 1e-6;
    for entity in entities {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert!(inside(start.x, start.y), "{what}: line start outside clip");
                assert!(inside(end.x, end.y), "{what}: line end outside clip");
            }
            SemanticGeometry::Text { position, .. } => {
                assert!(inside(position.x, position.y), "{what}: text outside clip");
            }
            SemanticGeometry::Arc { center, .. } | SemanticGeometry::Circle { center, .. } => {
                assert!(inside(center.x, center.y), "{what}: centre outside clip");
            }
            other => panic!("{what}: unexpected written geometry {other:?}"),
        }
    }
}

/// The `DRAWMODELITEMS` paper dimension line and value-text anchor for one
/// flattened model line (6 mm normal offset, 1.6 mm text offset, A4 sheet).
pub(crate) fn expected_dimension_line(
    transform: &cad_representation::layout::ViewportTransform,
    start: Point3,
    end: Point3,
) -> ((f64, f64), (f64, f64), (f64, f64)) {
    let a = transform.model_to_paper(Point3 {
        x: start.x,
        y: start.y,
        z: 0.0,
    });
    let b = transform.model_to_paper(Point3 {
        x: end.x,
        y: end.y,
        z: 0.0,
    });
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "projected fixture line must not be degenerate"
    );
    let (tx, ty) = (-dy / length, dx / length);
    let mut nx = tx * 6.0;
    let mut ny = ty * 6.0;
    let on_sheet = |x: f64, y: f64| (0.0..=297.0).contains(&x) && (0.0..=210.0).contains(&y);
    if !on_sheet(a.x + nx, a.y + ny) || !on_sheet(b.x + nx, b.y + ny) {
        nx = -nx;
        ny = -ny;
    }
    let first = (a.x + nx, a.y + ny);
    let second = (b.x + nx, b.y + ny);
    assert!(
        on_sheet(first.0, first.1) && on_sheet(second.0, second.1),
        "fixture dimension line must fit on the A4 sheet"
    );
    let text = (
        (first.0 + second.0) * 0.5 + tx * 1.6,
        (first.1 + second.1) * 0.5 + ty * 1.6,
    );
    (first, second, text)
}

/// A synthetic sheet with layer rows, one layout and model-space rows. The
/// session starts on the sheet.
pub(crate) fn sheet_with(
    layers: &[(LayerId, &str, bool)],
    viewports: Vec<PaperViewport>,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder
            .insert_layer(Layer {
                id: *id,
                name: (*name).into(),
                visible: *visible,
            })
            .unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

/// A rectangular paper viewport covering `clip`; `frozen` layers are frozen
/// and every other layer stays unfrozen. The stored planar scale is 2, so a
/// model point `(x, y)` maps to paper `(x / 2, y / 2)`.
pub(crate) fn rect_viewport(clip: ((f64, f64), (f64, f64)), frozen: &[LayerId]) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point3(clip.0 .0, clip.0 .1, 0.0),
            point3(clip.1 .0, clip.0 .1, 0.0),
            point3(clip.1 .0, clip.1 .1, 0.0),
            point3(clip.0 .0, clip.1 .1, 0.0),
        ],
        model_to_paper: Transform3::scale(2.0),
        completeness: Completeness::Complete,
        layer_overrides: frozen.iter().map(|id| (*id, true)).collect(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

pub(crate) fn copy_line_entity(id: u128, layer: LayerId, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point3(a.0, a.1, 0.0),
            end: point3(b.0, b.1, 0.0),
        },
        draw_order: 0,
    }
}

pub(crate) fn copy_circle_entity(
    id: u128,
    layer: LayerId,
    center: (f64, f64),
    radius: f64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: point3(center.0, center.1, 0.0),
            normal: point3(0.0, 0.0, 1.0),
            radius,
        },
        draw_order: 0,
    }
}

pub(crate) fn model_line_entity(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    copy_line_entity(id, LayerId(0), a, b)
}

pub(crate) fn center_mark_payload(
    arm: Option<crate::CenterArm>,
    slot: Option<crate::SlotCenterMode>,
) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
        arm,
        slot,
    }))
}

pub(crate) fn center_line_payload() -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
        extension: 0.0,
        gap: 0.0,
    }))
}

pub(crate) fn center_mark(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::CenterMark),
        payload,
    )
}

pub(crate) fn center_line(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
    )
}

pub(crate) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    code: &str,
    message: &str,
    what: &str,
) {
    let before_revision = revision(app);
    let before_count = entity_count(app);
    let error = run(app, session, id, payload)
        .err()
        .unwrap_or_else(|| panic!("{what}: command must be refused"));
    let text = format!("{error}");
    assert!(text.contains(code), "{what}: expected {code}, got {text}");
    assert!(
        text.contains(message),
        "{what}: expected {message:?}, got {text}"
    );
    assert_eq!(
        revision(app),
        before_revision,
        "{what}: refusal writes nothing"
    );
    assert_eq!(
        entity_count(app),
        before_count,
        "{what}: refusal writes nothing"
    );
}

pub(crate) fn owner_layers(
    layer_names: &[&str],
    frozen: &[LayerId],
    selected: LayerId,
) -> Option<(LayerId, Option<LayerId>)> {
    let layers: Vec<(LayerId, &str, bool)> = layer_names
        .iter()
        .enumerate()
        .map(|(index, name)| (LayerId(index as u128), *name, true))
        .collect();
    let (app, session) = sheet_with(
        &layers,
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), frozen)],
        vec![],
    );
    let drawing = drawing(&app);
    let layout = drawing.layout(active_layout(&session))?;
    crate::app_drawing_view_owner::copy_layer_view(drawing, layout, selected)
        .map(|(_, layers)| (layers.visible, layers.hidden))
}

pub(crate) fn first_layout(app: &Application) -> cad_db::Layout {
    drawing(app).layouts().next().expect("sheet").clone()
}

pub(crate) fn frozen(viewport: &cad_db::PaperViewport, layer: LayerId) -> bool {
    viewport
        .layer_overrides
        .get(&layer)
        .copied()
        .unwrap_or(false)
}

pub(crate) fn pair_entities(app: &Application, direction: &str) -> Vec<DbEntity> {
    let mut rows = layer_entities(drawing(app), &format!("VIEW_{direction}"));
    rows.extend(layer_entities(
        drawing(app),
        &format!("VIEW_HIDDEN_{direction}"),
    ));
    rows
}

pub(crate) fn bounds_of_rows(rows: &[DbEntity]) -> (Point3, Point3) {
    crate::app_drawing_view::bounds_of(rows).expect("pair bounds")
}

pub(crate) fn box_only_fixture() -> Vec<DbEntity> {
    vec![
        entity(10, "AcDbEntity", SemanticGeometry::Mesh(box_mesh()), 1),
        entity(
            20,
            "AcDbEntity",
            SemanticGeometry::Point(point3(50.0, 50.0, 0.0)),
            2,
        ),
    ]
}

pub(crate) fn box_points() -> Vec<Point3> {
    let mut points = Vec::new();
    for z in [0.0, 10.0] {
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            points.push(point3(x, y, z));
        }
    }
    points
}

pub(crate) fn fixture_points() -> Vec<Point3> {
    let mut points = box_points();
    points.push(point3(20.0, 0.0, 0.0));
    points.push(point3(30.0, 0.0, 10.0));
    points
}

pub(crate) fn projected_bounds(points: &[Point3], direction: &str) -> (Point3, Point3) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in points {
        let (x, y) = projected(direction, *point);
        min.0 = min.0.min(x);
        min.1 = min.1.min(y);
        max.0 = max.0.max(x);
        max.1 = max.1.max(y);
    }
    (point3(min.0, min.1, 0.0), point3(max.0, max.1, 0.0))
}

pub(crate) fn fixture_center(direction: &str) -> (f64, f64) {
    let (min, max) = projected_bounds(&fixture_points(), direction);
    ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5)
}

pub(crate) fn rotation_transform(degrees: f64, center: (f64, f64)) -> cad_domain::Transform3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut matrix = cad_domain::Transform3::identity().matrix;
    matrix[0][0] = cos;
    matrix[0][1] = -sin;
    matrix[0][3] = center.0 - cos * center.0 + sin * center.1;
    matrix[1][0] = sin;
    matrix[1][1] = cos;
    matrix[1][3] = center.1 - sin * center.0 - cos * center.1;
    cad_domain::Transform3 { matrix }
}

pub(crate) fn rotate_about(point: (f64, f64), degrees: f64, center: (f64, f64)) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    (
        center.0 + cos * dx - sin * dy,
        center.1 + sin * dx + cos * dy,
    )
}

pub(crate) fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
}

pub(crate) fn assert_zero_write(
    app: &Application,
    revision_before: Revision,
    viewports: usize,
    layers: usize,
) {
    assert_eq!(
        drawing(app).revision(),
        revision_before,
        "refusal writes nothing"
    );
    assert_eq!(
        first_layout(app).viewports.len(),
        viewports,
        "viewport count"
    );
    assert_eq!(drawing(app).layers().count(), layers, "layer count");
}

pub(crate) fn assert_record(
    app: &Application,
    document: DocumentId,
    layout: LayoutId,
    layer: LayerId,
    want: (f64, (f64, f64)),
) {
    let got = app
        .drawing_view_rotations
        .get(&(document, layout, layer))
        .copied()
        .unwrap_or_else(|| panic!("missing rotation record for layer {}", layer.0));
    assert!(
        close(got.0, want.0) && close(got.1 .0, want.1 .0) && close(got.1 .1, want.1 .1),
        "rotation record got {got:?}, want {want:?}"
    );
}

pub(crate) fn line_direction(entity: &DbEntity) -> (f64, f64) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("expected LINE, got {:?}", entity.geometry);
    };
    (end.x - start.x, end.y - start.y)
}

pub(crate) fn parallel_pair(visible: &[DbEntity], hidden: &[DbEntity]) -> (u128, u128) {
    for visible_row in visible {
        let dv = line_direction(visible_row);
        let nv = dv.0.hypot(dv.1);
        if nv <= 1.0e-12 {
            continue;
        }
        for hidden_row in hidden {
            let dh = line_direction(hidden_row);
            let nh = dh.0.hypot(dh.1);
            if nh <= 1.0e-12 {
                continue;
            }
            if (dv.0 * dh.1 - dv.1 * dh.0).abs() <= 1.0e-9 * nv * nh {
                // CENTERLINE also needs an overlapping paper-space projection
                // along the shared direction, otherwise it refuses with
                // `centerline.no_overlap`; pick a pair that actually overlaps.
                let unit = (dv.0 / nv, dv.1 / nv);
                let span = |row: &DbEntity| -> Option<(f64, f64)> {
                    match &row.geometry {
                        SemanticGeometry::Line { start, end } => {
                            let t0 = start.x * unit.0 + start.y * unit.1;
                            let t1 = end.x * unit.0 + end.y * unit.1;
                            Some((t0.min(t1), t0.max(t1)))
                        }
                        _ => None,
                    }
                };
                if let (Some((v0, v1)), Some((h0, h1))) = (span(visible_row), span(hidden_row)) {
                    if v0.max(h0) + 1.0e-9 < v1.min(h1) {
                        return (visible_row.id.0, hidden_row.id.0);
                    }
                }
            }
        }
    }
    panic!("fixture needs one parallel visible/hidden copy line pair");
}
