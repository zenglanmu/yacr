#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn status_reports_fixture_counts_and_honest_not_tracked_lines() {
    let (mut app, mut session, document) = status_fixture();
    let before = app
        .workspace
        .documents
        .get(&document)
        .unwrap()
        .drawing
        .clone();

    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Status, CommandPayload::None),
        )
        .expect("STATUS is admitted");

    assert_eq!(outcome.diagnostics[0].code, "status.summary");
    let summary = diagnostic(&outcome, "status.summary")[0];
    assert!(
        summary.contains("entities=4 (model=2 paper=1 block=1)"),
        "{summary}"
    );
    assert!(summary.contains(&format!("revision={}", before.revision().0)));

    let layers = diagnostic(&outcome, "status.layers")[0];
    assert!(layers.contains("layers=5"), "{layers}");
    assert!(layers.contains("off=1"), "{layers}");
    assert!(layers.contains("frozen=1"), "{layers}");
    assert!(layers.contains("locked=1"), "{layers}");

    let tables = diagnostic(&outcome, "status.tables")[0];
    assert!(tables.contains("blocks=1"), "{tables}");
    assert!(tables.contains("linetypes=1"), "{tables}");
    assert!(tables.contains("text_styles=1"), "{tables}");
    assert!(tables.contains("dimstyles=1"), "{tables}");
    assert!(tables.contains("mleader_styles=1"), "{tables}");
    assert!(tables.contains("layouts=1"), "{tables}");

    assert!(diagnostic(&outcome, "status.bounds")[0].contains("min="));
    assert!(diagnostic(&outcome, "status.active_layer")[0].contains("WALLS"));
    let session_line = diagnostic(&outcome, "status.session")[0];
    assert!(session_line.contains("mode=Work"), "{session_line}");
    assert!(session_line.contains("grid=false"), "{session_line}");
    assert!(session_line.contains("snap=false"), "{session_line}");
    assert!(session_line.contains("snap_grid=false"), "{session_line}");
    assert!(session_line.contains("ortho=false"), "{session_line}");
    assert!(session_line.contains("object_snap=true"), "{session_line}");
    assert!(diagnostic(&outcome, "status.zoom_history")[0].contains("zoom-history depth"));

    let not_tracked = diagnostic(&outcome, "status.not_tracked").join("\n");
    assert!(not_tracked.contains("creation/edit time"), "{not_tracked}");
    assert!(not_tracked.contains("memory usage"), "{not_tracked}");
    // The drawing limits and the insertion base point are **stored** header
    // values now (`BASE`/`LIMITS` write `$INSBASE`/`$LIMMIN`/`$LIMMAX`), so the
    // report names the absence of a value instead of claiming the model does not
    // exist. Nothing is defaulted into a value.
    let not_stored = diagnostic(&outcome, "status.not_stored").join("\n");
    assert!(not_stored.contains("$INSBASE"), "{not_stored}");
    assert!(
        !not_tracked.contains("limits and base point"),
        "{not_tracked}"
    );

    let after = app
        .workspace
        .documents
        .get(&document)
        .unwrap()
        .drawing
        .clone();
    assert_eq!(after.revision(), before.revision());
    assert!(!app.can_undo(&document));
}
#[test]
pub(crate) fn status_reports_empty_bounds_for_an_empty_drawing() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (mut app, mut session, _document) = app_from_builder(builder);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Status, CommandPayload::None),
        )
        .expect("STATUS reports an empty drawing");
    assert!(diagnostic(&outcome, "status.summary")[0].contains("entities=0"));
    assert!(diagnostic(&outcome, "status.bounds")[0].contains("empty"));
}
#[test]
pub(crate) fn status_is_allowed_in_viewer_mode() {
    let (mut app, _session, document) = status_fixture();
    let mut viewer = SessionState::new(document, AppMode::Viewer);
    assert!(app
        .execute(
            &mut viewer,
            command(CommandId::Status, CommandPayload::None)
        )
        .is_ok());
}
pub(crate) fn fs_fixture() -> (Application, SessionState, DocumentId) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(8),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    // seed
    builder
        .insert_entity(line(1, point(0.0, 0.0), point(10.0, 10.0)))
        .unwrap();
    // crossing
    builder
        .insert_entity(line(2, point(0.0, 10.0), point(10.0, 0.0)))
        .unwrap();
    // far away
    builder
        .insert_entity(line(3, point(100.0, 100.0), point(110.0, 110.0)))
        .unwrap();
    // shares the seed's (10, 10) endpoint
    builder
        .insert_entity(line(4, point(10.0, 10.0), point(20.0, 10.0)))
        .unwrap();
    // crosses the seed at (5, 5) but is on a hidden layer
    builder
        .insert_entity(entity(
            5,
            SemanticGeometry::Line {
                start: point(2.0, 8.0),
                end: point(8.0, 2.0),
            },
            LayerId(8),
            SpaceId::Model,
            "AcDbLine",
            None,
        ))
        .unwrap();
    app_from_builder(builder)
}
#[test]
pub(crate) fn fs_adds_only_directly_touching_visible_entities() {
    let (mut app, mut session, document) = fs_fixture();
    session.selection = SelectionSet::from_refs([model_ref(document, EntityId(1))]);
    let before = app
        .workspace
        .documents
        .get(&document)
        .unwrap()
        .drawing
        .clone();

    let outcome = app
        .execute(&mut session, command(CommandId::Fs, CommandPayload::None))
        .expect("FS is admitted");

    let applied = diagnostic(&outcome, "fs.applied");
    assert_eq!(applied.len(), 1);
    assert!(
        applied[0].contains("added 2 touching object(s)"),
        "{applied:?}"
    );
    assert!(session
        .selection
        .contains(&model_ref(document, EntityId(1))));
    assert!(session
        .selection
        .contains(&model_ref(document, EntityId(2))));
    assert!(session
        .selection
        .contains(&model_ref(document, EntityId(4))));
    assert!(
        !session
            .selection
            .contains(&model_ref(document, EntityId(3))),
        "the far line is not touched"
    );
    assert!(
        !session
            .selection
            .contains(&model_ref(document, EntityId(5))),
        "an entity on a hidden layer is excluded"
    );
    assert_eq!(session.selection.len(), 3, "seed retained, two added");

    let after = app
        .workspace
        .documents
        .get(&document)
        .unwrap()
        .drawing
        .clone();
    assert_eq!(after.revision(), before.revision());
    assert!(!app.can_undo(&document));
}
#[test]
pub(crate) fn fs_is_a_union_that_retains_the_seed() {
    let (mut app, mut session, document) = fs_fixture();
    // FS requires exactly one selected seed (see the refusal test below), so the
    // only "prior" ref it can retain is the seed itself. The result is still a
    // union, never a replacement: the seed stays selected and the touching
    // entities are appended.
    session.selection = SelectionSet::from_refs([model_ref(document, EntityId(1))]);
    let before = session.selection.clone();

    let outcome = app
        .execute(&mut session, command(CommandId::Fs, CommandPayload::None))
        .expect("FS is admitted");
    assert!(diagnostic(&outcome, "fs.applied")[0].contains("added 2 touching object(s)"));
    assert_eq!(session.selection.len(), 3);
    for prior in before.refs() {
        assert!(session.selection.contains(prior));
    }
}
#[test]
pub(crate) fn fs_with_nothing_touching_reports_fs_none_and_leaves_the_selection_unchanged() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(line(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    builder
        .insert_entity(line(2, point(50.0, 50.0), point(51.0, 50.0)))
        .unwrap();
    let (mut app, mut session, document) = app_from_builder(builder);
    session.selection = SelectionSet::from_refs([model_ref(document, EntityId(1))]);

    let outcome = app
        .execute(&mut session, command(CommandId::Fs, CommandPayload::None))
        .expect("FS reports no touch as a diagnostic, not an error");
    assert_eq!(diagnostic(&outcome, "fs.none").len(), 1);
    assert_eq!(session.selection.len(), 1);
    assert!(session
        .selection
        .contains(&model_ref(document, EntityId(1))));
}
#[test]
pub(crate) fn fs_refuses_empty_and_multi_object_selections() {
    let (mut app, mut session, document) = fs_fixture();
    let error = app
        .execute(&mut session, command(CommandId::Fs, CommandPayload::None))
        .expect_err("no seed is refused");
    assert!(error.to_string().contains("fs.selection"), "{error}");

    session.selection = SelectionSet::from_refs([
        model_ref(document, EntityId(1)),
        model_ref(document, EntityId(2)),
    ]);
    let error = app
        .execute(&mut session, command(CommandId::Fs, CommandPayload::None))
        .expect_err("more than one seed is refused");
    assert!(error.to_string().contains("fs.selection"), "{error}");
}
#[test]
pub(crate) fn fs_is_allowed_in_viewer_mode() {
    let (mut app, _session, document) = fs_fixture();
    let mut viewer = SessionState::new(document, AppMode::Viewer);
    viewer.selection = SelectionSet::from_refs([model_ref(document, EntityId(1))]);
    assert!(app
        .execute(&mut viewer, command(CommandId::Fs, CommandPayload::None))
        .is_ok());
    assert_eq!(viewer.selection.len(), 3);
}
#[test]
pub(crate) fn status_reports_the_current_space_tracked_modes_and_session_counts() {
    let (mut app, mut session, document) = status_fixture();
    session.selection = SelectionSet::from_refs([model_ref(document, EntityId(1))]);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Status, CommandPayload::None),
        )
        .expect("STATUS is admitted");

    let space = diagnostic(&outcome, "status.current_space")[0];
    assert!(space.contains("space=Model"), "{space}");
    assert!(space.contains("units="), "{space}");

    let usage = diagnostic(&outcome, "status.space_usage")[0];
    assert!(usage.contains("paper-space entities=1"), "{usage}");
    assert!(usage.contains("Layout1=1"), "the layout is named: {usage}");
    assert!(usage.contains("block-definition rows=1"), "{usage}");

    // Only layer 0 carries entities in the fixture; the table has five rows.
    let layer_usage = diagnostic(&outcome, "status.layer_usage")[0];
    assert!(
        layer_usage.contains("layers carrying entities=1 of 5"),
        "{layer_usage}"
    );

    let modes = diagnostic(&outcome, "status.modes")[0];
    assert!(modes.contains("pdmode="), "{modes}");
    assert!(modes.contains("pdsize="), "{modes}");
    assert!(modes.contains("ltscale="), "{modes}");
    assert!(modes.contains("measurement=distance"), "{modes}");
    assert!(modes.contains("backend="), "{modes}");
    assert!(modes.contains("undo=false"), "{modes}");
    assert!(modes.contains("redo=false"), "{modes}");

    let selection = diagnostic(&outcome, "status.selection")[0];
    assert!(selection.contains("selection=1"), "{selection}");
    assert!(selection.contains("hidden=0"), "{selection}");
}
#[test]
pub(crate) fn status_resolves_a_paper_space_current_space_through_the_layout_table() {
    let (mut app, mut session, _document) = status_fixture();
    session.active_space = SpaceId::Paper(LayoutId(7));
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Status, CommandPayload::None),
        )
        .expect("STATUS reports a paper space session");
    let space = diagnostic(&outcome, "status.current_space")[0];
    assert!(space.contains("space=Paper(Layout1)"), "{space}");
}
