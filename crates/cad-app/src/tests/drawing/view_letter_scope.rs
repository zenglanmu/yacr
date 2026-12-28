//! View-letter scope (round 290): only the `DETAIL_`/`SECTION_` copy layers
//! that a real `DETAILVIEW`/`SECTIONVIEW` viewport owns consume the next
//! label letter. User-created layers that merely share the generated prefix
//! (empty or with geometry, visible or hidden, frozen or unfrozen, or named
//! after an existing layer id) never do. The normal per-sheet detail sequence
//! (A, B, ...), the document-wide section sequence (A-A, B-B, ...), the 26
//! letter limits, marker labels/layer names, unrelated geometry/diagnostics,
//! and the sequence after a document snapshot/reinstall stay unchanged.

use super::*;
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use std::collections::BTreeMap;

fn line_entity(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: point(a.0, a.1),
            end: point(b.0, b.1),
        },
        id as i64,
    )
}

fn detail_builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
        (5, (70.0, 35.0), (80.0, 35.0)),
        (6, (80.0, 35.0), (80.0, 45.0)),
        (7, (80.0, 45.0), (70.0, 45.0)),
        (8, (70.0, 45.0), (70.0, 35.0)),
        (9, (0.0, 45.0), (100.0, 45.0)),
    ] {
        b.insert_entity(line_entity(id, a, c)).unwrap();
    }
    b
}

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn section_builder() -> DrawingDatabaseBuilder {
    let mut b = detail_builder();
    b.insert_entity(box_body(10)).unwrap();
    b
}

fn detail_app() -> (Application, SessionState) {
    let (app, session, _) = app_from_builder(detail_builder());
    (app, session)
}

fn section_app() -> (Application, SessionState) {
    let (app, session, _) = app_from_builder(section_builder());
    (app, session)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CommandOutcome {
    run(app, session, id, payload).expect("command")
}

fn make_drawing(app: &mut Application, session: &mut SessionState) {
    let outcome = execute(app, session, CommandId::MakeDrawing, CommandPayload::None);
    assert_eq!(outcome.diagnostics[0].code, "drawing.sheet_created");
}

fn create_layer(app: &mut Application, session: &mut SessionState, name: &str) -> LayerId {
    let outcome = execute(
        app,
        session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer(name.into()),
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.layer_created");
    current_drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("layer {name}"))
        .id
}

fn rename_layer(app: &mut Application, session: &mut SessionState, from: &str, to: &str) {
    let outcome = execute(
        app,
        session,
        CommandId::RenameLayer,
        CommandPayload::RenameLayer {
            layer: from.into(),
            name: to.into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius,
            scale: None,
        }),
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Rect {
            min: [x1, y1],
            max: [x2, y2],
            scale: None,
        }),
    )
}

fn cut_middle(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
}

fn current_drawing(app: &Application) -> DrawingDatabase {
    (*app.workspace.documents[&DocumentId(1)].drawing).clone()
}

fn sheet_id(app: &Application) -> LayoutId {
    current_drawing(app).layouts().next().expect("sheet").id
}

fn layout_by_name(app: &Application, name: &str) -> LayoutId {
    current_drawing(app)
        .layouts()
        .find(|layout| layout.name == name)
        .unwrap_or_else(|| panic!("layout {name}"))
        .id
}

fn paper_texts(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<(String, LayerId)> {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some((text.clone(), entity.layer)),
            _ => None,
        })
        .collect()
}

fn detail_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| *layer == LayerId(0))
        .map(|(text, _)| text)
        .filter(|text| text.starts_with("DETAIL "))
        .collect();
    labels.sort();
    labels
}

fn marker_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("DETAILMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| mark_layers.contains(layer))
        .map(|(text, _)| text)
        .collect();
    labels.sort();
    labels
}

fn section_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mut labels: Vec<String> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text.starts_with("SECTION ") => {
                Some(text.clone())
            }
            _ => None,
        })
        .collect();
    labels.sort();
    labels
}

fn cutmark_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<(String, i64)> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("CUTMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<(String, i64)> = drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(layout_id) && mark_layers.contains(&entity.layer)
        })
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some((text.clone(), entity.draw_order)),
            _ => None,
        })
        .collect();
    labels.sort_by_key(|(_, order)| *order);
    labels
}

#[test]
fn visible_user_detail_layers_do_not_consume_the_next_detail_letter() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let user_99 = create_layer(&mut app, &mut session, "DETAIL_99");
    let layout_id = sheet_id(&app);
    {
        let drawing = current_drawing(&app);
        let layer = drawing.layer(user_99).expect("user layer");
        assert!(layer.visible, "the user layer is globally visible");
        assert!(
            drawing.layout(layout_id).expect("sheet").viewports[0]
                .layer_overrides
                .get(&user_99)
                .is_none(),
            "the unfrozen user layer is absent from the base viewport overrides"
        );
    }
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert_eq!(first.diagnostics[0].code, "drawing.detail_created");
    assert!(
        first.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "a visible user DETAIL_99 layer does not shift the first detail: {}",
        first.diagnostics[0].message
    );
    assert!(!first.diagnostics[0].message.contains("B label"));
    let drawing = current_drawing(&app);
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    assert!(
        drawing.layer(user_99).expect("user layer").visible,
        "the user layer stays untouched"
    );

    // A second same-prefix user layer created after the first detail (while
    // the sheet has the base + detail viewports) still does not consume `B`.
    let user_98 = create_layer(&mut app, &mut session, "DETAIL_98");
    let second =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    assert_eq!(second.diagnostics[0].code, "drawing.detail_created");
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        second.diagnostics[0].message
    );
    assert!(!second.diagnostics[0].message.contains("A label"));
    let drawing = current_drawing(&app);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports.len(),
        3,
        "base + two detail viewports"
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAIL_")
                && layer.id != user_99
                && layer.id != user_98)
            .count(),
        2,
        "only the two generated detail copy layers exist"
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAILMARK_"))
            .count(),
        2
    );
    for layer_id in [user_99, user_98] {
        assert!(drawing.layer(layer_id).expect("user layer").visible);
        assert!(
            !drawing
                .layout(layout_id)
                .expect("sheet")
                .viewports
                .iter()
                .all(|viewport| viewport.layer_overrides.get(&layer_id) == Some(&true)),
            "the user layer was never made a viewport target"
        );
    }
}

#[test]
fn hidden_or_frozen_user_detail_layers_do_not_consume_letters() {
    // Layer-table `off` (hidden).
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let hidden = create_layer(&mut app, &mut session, "DETAIL_99");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "DETAIL_99".into(),
            key: "off".into(),
            value: "true".into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
    assert!(!current_drawing(&app).layer(hidden).expect("layer").visible);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // Layer-table `frozen`.
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let frozen = create_layer(&mut app, &mut session, "DETAIL_98");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "DETAIL_98".into(),
            key: "frozen".into(),
            value: "true".into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
    assert!(!current_drawing(&app).layer(frozen).expect("layer").visible);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // Frozen only in the base viewport: the new detail viewport freezes the
    // existing user layer too, so no viewport owns it.
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let viewport_frozen = create_layer(&mut app, &mut session, "DETAIL_97");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["DETAIL_97".into()],
            viewport: 0,
        })),
    );
    assert!(!outcome.diagnostics.is_empty());
    assert_eq!(
        current_drawing(&app)
            .layout(sheet_id(&app))
            .expect("sheet")
            .viewports[0]
            .layer_overrides
            .get(&viewport_frozen),
        Some(&true)
    );
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // A user layer with an entity that exists before MAKEDRAWING is frozen by
    // every generated viewport and never counts.
    let mut builder = detail_builder();
    builder
        .insert_layer(Layer {
            id: LayerId(99),
            name: "DETAIL_99".into(),
            visible: true,
        })
        .unwrap();
    let mut user_entity = line_entity(50, (10.0, 10.0), (20.0, 10.0));
    user_entity.layer = LayerId(99);
    builder.insert_entity(user_entity).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    make_drawing(&mut app, &mut session);
    let layout_id = sheet_id(&app);
    let drawing = current_drawing(&app);
    assert!(drawing.layer(LayerId(99)).expect("user layer").visible);
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports[0]
            .layer_overrides
            .get(&LayerId(99)),
        Some(&true),
        "the sheet base freezes the pre-existing DETAIL_ layer"
    );
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let drawing = current_drawing(&app);
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    assert!(
        drawing
            .entities()
            .any(|entity| entity.layer == LayerId(99) && entity.id == EntityId(50)),
        "the user layer's geometry is untouched"
    );
}

#[test]
fn user_layer_named_after_an_existing_layer_id_and_unused_in_viewports_does_not_count() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let layout_id = sheet_id(&app);
    let detail_id = current_drawing(&app)
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id;
    let mark_id = LayerId(detail_id.0 + 1);
    assert!(current_drawing(&app)
        .layers()
        .any(|layer| layer.id == mark_id && layer.name == format!("DETAILMARK_{}", mark_id.0)));

    // A user layer named after its own id, unfrozen by both existing
    // viewports: no single viewport owns it.
    let own = create_layer(&mut app, &mut session, "USER_TEMP");
    rename_layer(
        &mut app,
        &mut session,
        "USER_TEMP",
        &format!("DETAIL_{}", own.0),
    );
    // A second user layer named after the existing marker layer's id (an
    // existing layer id), also unfrozen by both viewports.
    let other = create_layer(&mut app, &mut session, "USER_TEMP2");
    rename_layer(
        &mut app,
        &mut session,
        "USER_TEMP2",
        &format!("DETAIL_{}", mark_id.0),
    );
    {
        let drawing = current_drawing(&app);
        let viewports = &drawing.layout(layout_id).expect("sheet").viewports;
        for layer_id in [own, other] {
            assert!(drawing.layer(layer_id).expect("user layer").visible);
            let visible_in = viewports
                .iter()
                .filter(|viewport| viewport.layer_overrides.get(&layer_id) != Some(&true))
                .count();
            assert_eq!(
                visible_in, 2,
                "the user layer is unfrozen in both existing viewports and targeted by none"
            );
        }
    }
    let second =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    assert_eq!(second.diagnostics[0].code, "drawing.detail_created");
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        second.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
    for layer_id in [own, other] {
        assert!(drawing.layer(layer_id).expect("user layer").visible);
    }
}

#[test]
fn normal_detail_and_section_sequences_stay_a_b_with_user_layers_present() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    create_layer(&mut app, &mut session, "DETAIL_99");
    let layout_id = sheet_id(&app);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("detail A");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let second = detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("detail B");
    assert!(second.diagnostics[0]
        .message
        .contains("boundary rectangle and B label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(
        marker_labels(&current_drawing(&app), layout_id),
        vec!["A", "B"]
    );

    let (mut app, mut session) = section_app();
    make_drawing(&mut app, &mut session);
    create_layer(&mut app, &mut session, "SECTION_99");
    let sheet_1 = layout_by_name(&app, "Sheet1");
    let first = cut_middle(&mut app, &mut session).expect("section A-A");
    assert_eq!(first.diagnostics[0].code, "drawing.section_created");
    assert!(
        first.diagnostics[0].message.contains("two A labels"),
        "a visible user SECTION_99 layer neither blocks the sheet nor shifts the letter: {}",
        first.diagnostics[0].message
    );
    assert_eq!(
        section_labels(&current_drawing(&app), sheet_1),
        vec!["SECTION A-A"]
    );
    execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    );
    let sheet_2 = layout_by_name(&app, "Sheet2");
    let user_section = create_layer(&mut app, &mut session, "USER_SECTION");
    rename_layer(
        &mut app,
        &mut session,
        "USER_SECTION",
        &format!("SECTION_{}", user_section.0),
    );
    let second = cut_middle(&mut app, &mut session).expect("section B-B");
    assert_eq!(second.diagnostics[0].code, "drawing.section_created");
    assert!(
        second.diagnostics[0].message.contains("two B labels"),
        "{}",
        second.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    assert_eq!(section_labels(&drawing, sheet_1), vec!["SECTION A-A"]);
    assert_eq!(section_labels(&drawing, sheet_2), vec!["SECTION B-B"]);
    assert_eq!(
        cutmark_labels(&drawing, sheet_1),
        vec![("A".into(), 6110), ("A".into(), 6111)]
    );
    assert_eq!(
        cutmark_labels(&drawing, sheet_2),
        vec![("B".into(), 6110), ("B".into(), 6111)]
    );
}

fn plain_viewport(overrides: BTreeMap<LayerId, bool>) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(210.0, 0.0),
            point(210.0, 297.0),
            point(0.0, 297.0),
        ],
        model_to_paper: Transform3::identity(),
        completeness: Completeness::Complete,
        layer_overrides: overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

/// A drawing with `detail_count` generated `DETAIL_` copy layers and
/// `section_count` generated `SECTION_` copy layers, each owned by its own
/// appended viewport, plus same-prefix user layers (visible, hidden, and
/// own-id named) that no viewport targets.
fn letter_scope_drawing(detail_count: usize, section_count: usize) -> (DrawingDatabase, Layout) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut all_layers: Vec<LayerId> = Vec::new();
    let mut detail_copies: Vec<LayerId> = Vec::new();
    let mut section_copies: Vec<LayerId> = Vec::new();
    let mut next_id = 1u128;
    for _ in 0..detail_count {
        let copy = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: copy,
                name: format!("DETAIL_{}", copy.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(copy);
        detail_copies.push(copy);
        next_id += 1;
        let mark = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: mark,
                name: format!("DETAILMARK_{}", mark.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(mark);
        next_id += 1;
    }
    for _ in 0..section_count {
        let copy = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: copy,
                name: format!("SECTION_{}", copy.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(copy);
        section_copies.push(copy);
        next_id += 1;
        let mark = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: mark,
                name: format!("CUTMARK_{}", mark.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(mark);
        next_id += 1;
    }
    // User layers: two ordinary same-prefix layers (one hidden), and two
    // generated-looking own-id names that no viewport targets.
    for (id, name, visible) in [
        (500u128, "DETAIL_99", true),
        (501, "DETAIL_98", false),
        (502, "DETAIL_502", true),
        (503, "SECTION_99", true),
        (504, "SECTION_98", false),
        (505, "SECTION_505", true),
    ] {
        builder
            .insert_layer(Layer {
                id: LayerId(id),
                name: name.into(),
                visible,
            })
            .unwrap();
    }

    let mut viewports = Vec::new();
    // Base viewport: freezes every generated layer; user layers stay absent.
    let base: BTreeMap<LayerId, bool> = all_layers.iter().map(|layer| (*layer, true)).collect();
    viewports.push(plain_viewport(base));
    for copy in detail_copies.iter().chain(section_copies.iter()) {
        let mut overrides: BTreeMap<LayerId, bool> =
            all_layers.iter().map(|layer| (*layer, true)).collect();
        overrides.remove(copy);
        viewports.push(plain_viewport(overrides));
    }
    let layout = Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports,
    };
    builder.insert_layout(layout.clone()).unwrap();
    (builder.finish().expect("database"), layout)
}

#[test]
fn letter_limits_ignore_user_layers_and_still_refuse_at_26() {
    let (drawing, layout) = letter_scope_drawing(25, 25);
    let detail_letter = crate::app_drawing_view_letter_scope::next_detail_letter(&drawing, &layout)
        .expect("25 detail views leave Z");
    assert_eq!(detail_letter, 'Z');
    let section_letter = crate::app_drawing_view_letter_scope::next_section_letter(&drawing)
        .expect("25 sections leave Z");
    assert_eq!(section_letter, 'Z');

    let (drawing, layout) = letter_scope_drawing(26, 26);
    let detail_error = crate::app_drawing_view_letter_scope::next_detail_letter(&drawing, &layout)
        .expect_err("26 detail views exhaust A-Z");
    let detail_message = format!("{detail_error}");
    assert!(
        detail_message.contains("drawing.detail_letter"),
        "{detail_message}"
    );
    assert!(
        detail_message
            .contains("this sheet already has 26 detail labels; the detail letter limit is A-Z"),
        "{detail_message}"
    );
    let section_error = crate::app_drawing_view_letter_scope::next_section_letter(&drawing)
        .expect_err("26 sections exhaust A-Z");
    let section_message = format!("{section_error}");
    assert!(
        section_message.contains("drawing.section_letter"),
        "{section_message}"
    );
    assert!(
        section_message.contains(
            "this document already has 26 section labels; the section letter limit is A-Z"
        ),
        "{section_message}"
    );
}

fn host_with_builder(builder: DrawingDatabaseBuilder) -> HostController {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().expect("database"));
    host
}

fn host_run(host: &mut HostController, id: CommandId, payload: CommandPayload) -> CommandOutcome {
    let document = host.document_id;
    let viewport = host.viewport_id;
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn host_drawing(host: &HostController) -> DrawingDatabase {
    (*host.application.workspace.documents[&host.document_id].drawing).clone()
}

#[test]
fn detail_letter_scope_survives_snapshot_reinstall() {
    let mut source = host_with_builder(detail_builder());
    host_run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_run(
        &mut source,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DETAIL_99".into()),
    );
    let first = host_run(
        &mut source,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
            scale: None,
        }),
    );
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let snapshot = source.snapshot_document().expect("snapshot");

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-letters.ymodel".into()),
        )
        .expect("install");
    let drawing = host_drawing(&reopened);
    let layout_id = drawing.layouts().next().expect("sheet").id;
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert!(
        drawing
            .layers()
            .find(|layer| layer.name == "DETAIL_99")
            .is_some_and(|layer| layer.visible),
        "the user DETAIL_99 layer survives the snapshot"
    );
    reopened.session.active_space = SpaceId::Paper(layout_id);

    host_run(
        &mut reopened,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DETAIL_98".into()),
    );
    let second = host_run(
        &mut reopened,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Rect {
            min: [60.0, 30.0],
            max: [90.0, 50.0],
            scale: None,
        }),
    );
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "after reopen the second detail still gets B: {}",
        second.diagnostics[0].message
    );
    let drawing = host_drawing(&reopened);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
}

#[test]
fn section_letter_scope_survives_snapshot_reinstall() {
    let mut source = host_with_builder(section_builder());
    host_run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_run(
        &mut source,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("SECTION_99".into()),
    );
    let cut = |host: &mut HostController| {
        host_run(
            host,
            CommandId::SectionView,
            CommandPayload::SectionView(crate::SectionViewInput {
                start: [0.0, 30.0],
                end: [100.0, 30.0],
                hatch_angle_deg: None,
                hatch_scale: None,
                view_scale: None,
                pattern: None,
            }),
        )
    };
    let first = cut(&mut source);
    assert!(first.diagnostics[0].message.contains("two A labels"));
    let snapshot = source.snapshot_document().expect("snapshot");

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-letters.ymodel".into()),
        )
        .expect("install");
    let sheet_1 = host_drawing(&reopened)
        .layouts()
        .find(|layout| layout.name == "Sheet1")
        .expect("sheet 1")
        .id;
    reopened.session.active_space = SpaceId::Paper(sheet_1);
    host_run(
        &mut reopened,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("SECTION_98".into()),
    );
    host_run(&mut reopened, CommandId::NewSheet, CommandPayload::None);
    let second = cut(&mut reopened);
    assert!(
        second.diagnostics[0].message.contains("two B labels"),
        "after reopen a section on a new sheet still gets B: {}",
        second.diagnostics[0].message
    );
    let drawing = host_drawing(&reopened);
    let sheet_2 = drawing
        .layouts()
        .find(|layout| layout.name == "Sheet2")
        .expect("sheet 2")
        .id;
    assert_eq!(section_labels(&drawing, sheet_1), vec!["SECTION A-A"]);
    assert_eq!(section_labels(&drawing, sheet_2), vec!["SECTION B-B"]);
}
