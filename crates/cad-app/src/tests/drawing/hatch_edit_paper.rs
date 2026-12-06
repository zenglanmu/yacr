//! HATCHEDIT in **paper layouts** (AutoCAD 2026).
//!
//! The edit path treats a paper-layout hatch like a model-space one: the target
//! and every boundary source must live in one space (model space or one
//! `LayoutId`), each run is one transaction / one undo step, and a mixed
//! model/paper selection is the named `hatchedit.space_mismatch` refusal that
//! writes nothing. A block-definition row is `hatchedit.block_space`.

#![allow(unused_imports, unused_macros)]
use super::hatch::{circle, run, square, undo_depth, user_defined};
use super::*;

use crate::HatchEditOption;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPattern, HatchPatternType,
    HatchPlane, HatchStyle,
};

/// A drawing with layer `0`, the given layouts and the given entities in their
/// own spaces.
fn paper_app(
    layouts: &[u128],
    entities: Vec<(u128, SemanticGeometry, SpaceId)>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for id in layouts {
        builder
            .insert_layout(Layout {
                id: LayoutId(*id),
                name: format!("Sheet{id}"),
                viewports: Vec::new(),
            })
            .unwrap();
    }
    for (index, (id, geometry, space)) in entities.into_iter().enumerate() {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: crate::app_drawing::class_name(&geometry).to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(id),
                layer: LayerId(0),
                space,
                geometry,
                draw_order: index as i64,
            })
            .unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0x87; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

fn square_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}

fn solid_hatch() -> SemanticGeometry {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![square_loop()],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    SemanticGeometry::Hatch(Box::new(hatch))
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn edit(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    option: HatchEditOption,
) -> CadResult<CommandOutcome> {
    select(session, ids);
    execute(
        app,
        session,
        CommandId::HatchEdit,
        CommandPayload::HatchEdit(option),
    )
}

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .unwrap_or_else(|| panic!("entity {id} does not exist"))
}

fn stored_hatch(app: &Application, id: u128) -> HatchGeometry {
    match &stored_entity(app, id).geometry {
        SemanticGeometry::Hatch(hatch) => (**hatch).clone(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}

fn pattern(hatch: &HatchGeometry) -> &HatchPattern {
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        panic!("expected a pattern fill, got {:?}", hatch.fill());
    };
    pattern
}

fn undo(app: &mut Application, session: &mut SessionState) {
    execute(app, session, CommandId::Undo, CommandPayload::None).unwrap();
}

#[test]
fn hatchedit_paper_layout_pattern_edit_survives_one_undo_and_leaves_model_alone() {
    let (mut app, mut session) = paper_app(
        &[1],
        vec![
            (1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
            (2, square(2, 20.0, 30.0, 0.0).1, SpaceId::Model),
        ],
    );
    user_defined(&mut session, 4.0, 30.0, true);
    let paper = run(&mut app, &mut session, &[1])
        .expect("HATCH in the paper layout")
        .objects[0]
        .0;
    let model = run(&mut app, &mut session, &[2])
        .expect("HATCH in model space")
        .objects[0]
        .0;
    assert_eq!(
        stored_entity(&app, paper).space,
        SpaceId::Paper(LayoutId(1)),
        "the target hatch lives in the layout"
    );
    assert_eq!(stored_entity(&app, model).space, SpaceId::Model);

    let paper_before = stored_hatch(&app, paper);
    let model_before = stored_hatch(&app, model);
    assert_eq!(pattern(&paper_before).name, "USER");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = edit(
        &mut app,
        &mut session,
        &[paper],
        HatchEditOption::Pattern("ANSI31".into()),
    )
    .expect("HATCHEDIT PATTERN edits the paper hatch");
    assert_eq!(out.objects, vec![ObjectId(paper)]);
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");

    let after = stored_hatch(&app, paper);
    assert_eq!(pattern(&after).name, "ANSI31");
    assert_eq!(after.pattern_type(), HatchPatternType::Predefined);
    assert_eq!(pattern(&after).scale, 4.0, "stored scale is kept");
    assert_eq!(after.loops(), paper_before.loops(), "loops preserved");
    assert_eq!(
        stored_hatch(&app, model),
        model_before,
        "the model-space hatch is untouched"
    );

    undo(&mut app, &mut session);
    assert_eq!(
        stored_hatch(&app, paper),
        paper_before,
        "UNDO restores the paper hatch"
    );
    assert_eq!(
        stored_hatch(&app, model),
        model_before,
        "UNDO leaves the model-space hatch alone"
    );
}

#[test]
fn hatchedit_paper_layout_scale_edit_survives_one_undo() {
    let (mut app, mut session) = paper_app(
        &[1],
        vec![(1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Paper(LayoutId(1)))],
    );
    user_defined(&mut session, 2.0, 0.0, false);
    let id = run(&mut app, &mut session, &[1])
        .expect("HATCH in the paper layout")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(pattern(&before).scale, 2.0);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = edit(&mut app, &mut session, &[id], HatchEditOption::Scale(5.0))
        .expect("HATCHEDIT SCALE edits the paper hatch");
    assert_eq!(out.objects, vec![ObjectId(id)]);
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let after = stored_hatch(&app, id);
    assert_eq!(pattern(&after).scale, 5.0);
    assert_eq!(after.loops(), before.loops());

    undo(&mut app, &mut session);
    assert_eq!(stored_hatch(&app, id), before);
}

#[test]
fn hatchedit_paper_layout_boundary_edits_append_and_remove_in_one_undo_step() {
    // ADDBOUNDARIES: the layout's circle becomes a second stored loop.
    let (mut app, mut session) = paper_app(
        &[1],
        vec![
            (1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
            (
                2,
                circle(2, 20.0, 0.0, 0.0, 5.0).1,
                SpaceId::Paper(LayoutId(1)),
            ),
        ],
    );
    let id = run(&mut app, &mut session, &[1])
        .expect("HATCH in the paper layout")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(before.loops().len(), 1);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = edit(
        &mut app,
        &mut session,
        &[id, 2],
        HatchEditOption::AddBoundaries,
    )
    .expect("ADDBOUNDARIES appends the paper circle loop");
    assert_eq!(out.objects, vec![ObjectId(id)]);
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let after = stored_hatch(&app, id);
    assert_eq!(after.loops().len(), 2);
    assert_eq!(
        &after.loops()[..1],
        before.loops(),
        "the stored loop is kept in order"
    );

    undo(&mut app, &mut session);
    assert_eq!(
        stored_hatch(&app, id).loops(),
        before.loops(),
        "UNDO restores the paper loop set"
    );

    // REMOVEBOUNDARIES: a two-loop paper hatch drops the matching loop.
    let (mut app, mut session) = paper_app(
        &[1],
        vec![
            (1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
            (2, square(2, 20.0, 30.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
        ],
    );
    let id = run(&mut app, &mut session, &[1, 2])
        .expect("HATCH from two paper boundaries")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(before.loops().len(), 2);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = edit(
        &mut app,
        &mut session,
        &[id, 2],
        HatchEditOption::RemoveBoundaries,
    )
    .expect("REMOVEBOUNDARIES matches the second paper boundary");
    assert_eq!(out.objects, vec![ObjectId(id)]);
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(stored_hatch(&app, id).loops().len(), 1);

    undo(&mut app, &mut session);
    assert_eq!(
        stored_hatch(&app, id).loops(),
        before.loops(),
        "UNDO restores the removed paper loop"
    );
}

#[test]
fn hatchedit_mixed_model_and_paper_selection_refuses_with_space_mismatch() {
    let (mut app, mut session) = paper_app(
        &[1],
        vec![
            (1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Model),
            (2, square(2, 20.0, 30.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
        ],
    );
    let model = run(&mut app, &mut session, &[1])
        .expect("model HATCH")
        .objects[0]
        .0;
    let paper = run(&mut app, &mut session, &[2])
        .expect("paper HATCH")
        .objects[0]
        .0;
    let model_before = stored_hatch(&app, model);
    let paper_before = stored_hatch(&app, paper);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // Model target + paper boundary source.
    let error = edit(
        &mut app,
        &mut session,
        &[model, 2],
        HatchEditOption::AddBoundaries,
    )
    .expect_err("a model target plus a paper boundary must refuse");
    assert!(
        format!("{error:?}").contains("hatchedit.space_mismatch"),
        "{error:?}"
    );

    // Paper target + model boundary source.
    let error = edit(
        &mut app,
        &mut session,
        &[paper, 1],
        HatchEditOption::AddBoundaries,
    )
    .expect_err("a paper target plus a model boundary must refuse");
    assert!(
        format!("{error:?}").contains("hatchedit.space_mismatch"),
        "{error:?}"
    );

    assert_eq!(revision(&app), revision_before, "refusals write nothing");
    assert_eq!(undo_depth(&app), undo_before, "no transaction was opened");
    assert_eq!(stored_hatch(&app, model), model_before);
    assert_eq!(stored_hatch(&app, paper), paper_before);
}

#[test]
fn hatchedit_multiple_targets_spanning_two_layouts_refuse_with_space_mismatch() {
    let (mut app, mut session) = paper_app(
        &[1, 2],
        vec![
            (1, square(1, 0.0, 10.0, 0.0).1, SpaceId::Paper(LayoutId(1))),
            (2, square(2, 20.0, 30.0, 0.0).1, SpaceId::Paper(LayoutId(2))),
        ],
    );
    let first = run(&mut app, &mut session, &[1])
        .expect("HATCH on Sheet1")
        .objects[0]
        .0;
    let second = run(&mut app, &mut session, &[2])
        .expect("HATCH on Sheet2")
        .objects[0]
        .0;
    let first_before = stored_hatch(&app, first);
    let second_before = stored_hatch(&app, second);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let error = edit(
        &mut app,
        &mut session,
        &[first, second],
        HatchEditOption::Style(HatchStyle::Outer),
    )
    .expect_err("targets in two layouts must refuse");
    assert!(
        format!("{error:?}").contains("hatchedit.space_mismatch"),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored_hatch(&app, first), first_before);
    assert_eq!(stored_hatch(&app, second), second_before);
}

#[test]
fn hatchedit_refuses_a_block_space_hatch_by_name() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(0),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Block(BlockId(0)),
            geometry: solid_hatch(),
            draw_order: 0,
        })
        .unwrap();
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0x88; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let error = edit(
        &mut app,
        &mut session,
        &[1],
        HatchEditOption::Style(HatchStyle::Outer),
    )
    .expect_err("a block-definition hatch must refuse");
    assert!(
        format!("{error:?}").contains("hatchedit.block_space"),
        "{error:?}"
    );

    // A block-instance reference keeps its existing `not_addressable` refusal.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(1)]),
        sub_element: None,
    }]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchEdit,
        CommandPayload::HatchEdit(HatchEditOption::Style(HatchStyle::Outer)),
    )
    .expect_err("a block-instance reference must refuse");
    assert!(
        format!("{error:?}").contains("hatchedit.not_addressable"),
        "{error:?}"
    );

    assert_eq!(revision(&app), revision_before, "refusals write nothing");
    assert_eq!(undo_depth(&app), undo_before, "no transaction was opened");
}
