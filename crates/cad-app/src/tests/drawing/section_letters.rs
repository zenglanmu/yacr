//! `SECTIONVIEW` section letters: the `SECTION <L>-<L>` label and the two
//! parent cut-marker labels use the next free letter of the whole document.
//! Every `SECTION_<n>` copy layer owned by a section viewport on any sheet
//! counts, so the first section is `SECTION A-A`, the first section on a later
//! sheet is `SECTION B-B`, undo gives the letter back, and a document with all
//! 26 letters A-Z already used refuses a new section with
//! `drawing.section_letter` and zero writes.

use super::*;
use crate::tests::inquiry::app_from_builder;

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

fn section_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in [
        ent(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(100.0, 0.0),
            },
            1,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: point(100.0, 0.0),
                end: point(100.0, 60.0),
            },
            2,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: point(100.0, 60.0),
                end: point(0.0, 60.0),
            },
            3,
        ),
        ent(
            4,
            SemanticGeometry::Line {
                start: point(0.0, 60.0),
                end: point(0.0, 0.0),
            },
            4,
        ),
    ] {
        b.insert_entity(entity).unwrap();
    }
    b.insert_entity(box_body(10)).unwrap();
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn cut(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start,
                end,
                hatch_angle_deg: None,
                hatch_scale: None,
                view_scale: None,
                pattern: None,
            }),
        },
    )
}

/// The horizontal cut across the middle of the section fixture's box body.
fn cut_middle(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    cut(app, session, [0.0, 30.0], [100.0, 30.0])
}

fn current_drawing(app: &Application) -> DrawingDatabase {
    (*app.workspace.documents[&DocumentId(1)].drawing).clone()
}

fn layout_by_name(app: &Application, name: &str) -> LayoutId {
    current_drawing(app)
        .layouts()
        .find(|layout| layout.name == name)
        .unwrap_or_else(|| panic!("layout {name}"))
        .id
}

fn section_layer_ids(drawing: &DrawingDatabase) -> Vec<LayerId> {
    let mut ids: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.to_ascii_uppercase().starts_with("SECTION_"))
        .map(|layer| layer.id)
        .collect();
    ids.sort();
    ids
}

/// Every paper TEXT on `layout` whose text starts with `SECTION `.
fn section_labels(drawing: &DrawingDatabase, layout: LayoutId) -> Vec<String> {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text.starts_with("SECTION ") => {
                Some(text.clone())
            }
            _ => None,
        })
        .collect()
}

/// The `(text, draw_order)` of every cut-marker label on `layout`, sorted by
/// draw order.
fn cutmark_labels(drawing: &DrawingDatabase, layout: LayoutId) -> Vec<(String, i64)> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("CUTMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<(String, i64)> = drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(layout) && mark_layers.contains(&entity.layer)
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
fn first_section_on_the_first_sheet_keeps_section_a_a_and_marker_a() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let sheet = layout_by_name(&app, "Sheet1");
    let outcome = cut_middle(&mut app, &mut session).expect("first section");
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0].message.contains("two A labels"),
        "the historical first-section diagnostic is unchanged: {}",
        outcome.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    assert_eq!(section_layer_ids(&drawing).len(), 1);
    assert_eq!(section_labels(&drawing, sheet), vec!["SECTION A-A"]);
    assert_eq!(
        cutmark_labels(&drawing, sheet),
        vec![("A".into(), 6110), ("A".into(), 6111)]
    );
}

#[test]
fn a_section_on_a_second_sheet_gets_section_b_b_and_marker_b() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let sheet_1 = layout_by_name(&app, "Sheet1");
    cut_middle(&mut app, &mut session).expect("section on sheet 1");
    execute(&mut app, &mut session, CommandId::NewSheet);
    let sheet_2 = layout_by_name(&app, "Sheet2");
    let outcome = cut_middle(&mut app, &mut session).expect("section on sheet 2");
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0].message.contains("two B labels"),
        "the second section names its own letter: {}",
        outcome.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    // One `SECTION_` layer per section view, on different sheets.
    let sections = section_layer_ids(&drawing);
    assert_eq!(sections.len(), 2);
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("CUTMARK_"))
            .count(),
        2
    );
    // Sheet 1 keeps its A section and A marker; sheet 2 carries B.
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
    // Each sheet has its own section viewport (base + section).
    assert_eq!(drawing.layout(sheet_1).expect("sheet 1").viewports.len(), 2);
    assert_eq!(drawing.layout(sheet_2).expect("sheet 2").viewports.len(), 2);
    // The second section's layers are frozen in every sheet-1 viewport.
    let second_section = sections[1];
    for viewport in &drawing.layout(sheet_1).expect("sheet 1").viewports {
        assert_eq!(
            viewport.layer_overrides.get(&second_section),
            Some(&true),
            "sheet 1 hides the section created on sheet 2"
        );
    }
    for viewport in &drawing.layout(sheet_2).expect("sheet 2").viewports {
        assert_eq!(
            viewport.layer_overrides.get(&sections[0]),
            Some(&true),
            "sheet 2 hides the section created on sheet 1"
        );
    }
}

#[test]
fn undo_of_a_second_sheet_section_frees_the_letter_b_again() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let sheet_1 = layout_by_name(&app, "Sheet1");
    cut_middle(&mut app, &mut session).expect("section on sheet 1");
    execute(&mut app, &mut session, CommandId::NewSheet);
    let sheet_2 = layout_by_name(&app, "Sheet2");
    cut_middle(&mut app, &mut session).expect("section on sheet 2");
    assert_eq!(section_layer_ids(&current_drawing(&app)).len(), 2);

    execute(&mut app, &mut session, CommandId::Undo);
    let after_undo = current_drawing(&app);
    assert_eq!(
        section_layer_ids(&after_undo).len(),
        1,
        "undo removes the second section layer"
    );
    assert_eq!(
        after_undo
            .layers()
            .filter(|layer| layer.name.starts_with("CUTMARK_"))
            .count(),
        1
    );
    assert_eq!(
        after_undo.layout(sheet_2).expect("sheet 2").viewports.len(),
        1,
        "undo restores the one-viewport second sheet"
    );
    assert_eq!(
        section_labels(&after_undo, sheet_1),
        vec!["SECTION A-A"],
        "sheet 1 keeps its A section"
    );
    assert!(
        !section_labels(&after_undo, sheet_2)
            .iter()
            .any(|label| label == "SECTION B-B"),
        "no B label remains after undo"
    );
    assert!(cutmark_labels(&after_undo, sheet_2).is_empty());

    // A new section on sheet 2 counts the one remaining document section
    // layer, so it gets B again.
    let outcome = cut_middle(&mut app, &mut session).expect("new section on sheet 2");
    assert!(
        outcome.diagnostics[0].message.contains("two B labels"),
        "{}",
        outcome.diagnostics[0].message
    );
    let after_redo = current_drawing(&app);
    assert_eq!(section_layer_ids(&after_redo).len(), 2);
    assert_eq!(section_labels(&after_redo, sheet_2), vec!["SECTION B-B"]);
    assert_eq!(section_labels(&after_redo, sheet_1), vec!["SECTION A-A"]);
    assert_eq!(
        cutmark_labels(&after_redo, sheet_2),
        vec![("B".into(), 6110), ("B".into(), 6111)]
    );
}

#[test]
fn letters_advance_to_z_document_wide_and_the_27th_section_is_refused_without_writes() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for index in 0..26u8 {
        if index > 0 {
            execute(&mut app, &mut session, CommandId::NewSheet);
        }
        let sheet = layout_by_name(&app, &format!("Sheet{}", index + 1));
        let letter = (b'A' + index) as char;
        let outcome = cut_middle(&mut app, &mut session).expect("section");
        assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("two {letter} labels")),
            "sheet {} names {letter}: {}",
            index + 1,
            outcome.diagnostics[0].message
        );
        let current = current_drawing(&app);
        assert_eq!(section_layer_ids(&current).len(), index as usize + 1);
        assert_eq!(
            section_labels(&current, sheet),
            vec![format!("SECTION {letter}-{letter}")]
        );
    }
    let full = current_drawing(&app);
    assert_eq!(section_layer_ids(&full).len(), 26);

    // All 26 letters A-Z are used: the 27th sheet's section is a named error
    // before any copy, layer or entity write.
    execute(&mut app, &mut session, CommandId::NewSheet);
    let sheet_27 = layout_by_name(&app, "Sheet27");
    let before = current_drawing(&app);
    let revision = before.revision();
    let entity_count = before.entities().count();
    let layer_count = before.layers().count();
    let error = cut_middle(&mut app, &mut session).expect_err("27th section refused");
    let message = format!("{error}");
    assert!(
        message.contains("drawing.section_letter"),
        "the letter exhaustion is a named error: {message}"
    );
    assert!(
        message.contains(
            "this document already has 26 section labels; the section letter limit is A-Z"
        ),
        "{message}"
    );
    let after = current_drawing(&app);
    assert_eq!(after.revision(), revision, "zero writes on the refusal");
    assert_eq!(after.entities().count(), entity_count);
    assert_eq!(after.layers().count(), layer_count);
    assert_eq!(section_layer_ids(&after).len(), 26);
    assert_eq!(
        after.layout(sheet_27).expect("sheet 27").viewports.len(),
        1,
        "no section viewport was added"
    );
    assert!(section_labels(&after, sheet_27).is_empty());
    assert!(cutmark_labels(&after, sheet_27).is_empty());
}

#[test]
fn a_second_section_on_one_sheet_still_reports_section_exists_not_the_letter_limit() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut_middle(&mut app, &mut session).expect("first section");
    let before = current_drawing(&app);
    let error = cut_middle(&mut app, &mut session).expect_err("second section");
    assert!(
        format!("{error}").contains("drawing.section_exists"),
        "the per-sheet one-section rule is unchanged: {error}"
    );
    assert!(
        !format!("{error}").contains("drawing.section_letter"),
        "the letter error must not replace the per-sheet error: {error}"
    );
    assert_eq!(section_layer_ids(&current_drawing(&app)).len(), 1);
    assert_eq!(current_drawing(&app).revision(), before.revision());
}

#[test]
fn a_three_view_sheet_still_reports_section_limit() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "STANDARD".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("standard three-view sheet");
    let error = cut_middle(&mut app, &mut session).expect_err("no space");
    let message = format!("{error}");
    assert!(message.contains("drawing.section_limit"), "{message}");
    assert!(
        message.contains("this build places a section view beside at most one projected view"),
        "{message}"
    );
}
