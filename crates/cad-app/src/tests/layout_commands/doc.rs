#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const DOC: DocumentId = DocumentId(1);
pub(crate) fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DOC,
        viewport: ViewportId(1),
        payload,
    }
}
pub(crate) fn layout_payload(payload: LayoutPayload) -> CommandPayload {
    CommandPayload::Layout(Box::new(payload))
}
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn viewport() -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
            point(100.0, 50.0),
            point(0.0, 50.0),
        ],
        model_to_paper: Transform3::scale(100.0),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

/// A stored A4 page setup for one layout (210 x 297 mm, no rotation).
pub(crate) fn plot_settings(layout: u128) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: LayoutId(layout),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: cad_db::PlotMargins::uniform(5.0),
        rotation: cad_db::PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: cad_db::PlotType::Layout,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: cad_db::PlotProvenance::Imported,
    }
}
pub(crate) fn paper_entity(id: u128, layout: u128) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Paper(LayoutId(layout)),
        geometry: SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(10.0, 0.0)],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}
/// A document with layer `0`, `WALLS`, `HIDDEN`, a `1:100` scale, the given
/// paper layouts (each with one viewport and a stored A4 page setup unless
/// `viewports` is false), plus optional paper-space entities.
pub(crate) fn fixture_with_entities(
    layouts: &[(u128, &str, bool)],
    entities: &[(u128, u128)],
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(1), "WALLS"),
        (LayerId(2), "HIDDEN"),
    ] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_scale(Scale {
            id: ScaleId(1),
            name: "1:100".into(),
            paper_units: 1.0,
            drawing_units: 100.0,
        })
        .unwrap();
    for (id, name, has_viewport) in layouts {
        builder
            .insert_layout(Layout {
                id: LayoutId(*id),
                name: (*name).into(),
                viewports: if *has_viewport {
                    vec![viewport()]
                } else {
                    Vec::new()
                },
            })
            .unwrap();
        builder.set_plot_settings(plot_settings(*id)).unwrap();
    }
    for (id, layout) in entities {
        builder.insert_entity(paper_entity(*id, *layout)).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DOC, [800.0, 600.0]),
    );
    (app, SessionState::new(DOC, AppMode::Work))
}
pub(crate) fn fixture(layouts: &[(u128, &str, bool)]) -> (Application, SessionState) {
    fixture_with_entities(layouts, &[])
}
pub(crate) fn standard_fixture() -> (Application, SessionState) {
    fixture(&[(1, "Sheet1", true), (2, "Sheet2", true)])
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DOC].drawing.revision()
}
pub(crate) fn undo_available(app: &Application) -> bool {
    app.can_undo(&DOC)
}
pub(crate) fn redo_available(app: &Application) -> bool {
    app.can_redo(&DOC)
}
pub(crate) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DOC].drawing.as_ref()
}
pub(crate) fn layout_names(app: &Application) -> Vec<String> {
    drawing(app)
        .layouts()
        .map(|layout| layout.name.clone())
        .collect()
}
pub(crate) fn switch_to(app: &mut Application, session: &mut SessionState, name: &str) {
    app.execute(
        session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Set { name: name.into() }),
        ),
    )
    .expect("a known layout switches");
}
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo replays the recorded step");
}
pub(crate) fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo replays the recorded step");
}
pub(crate) fn refusal(result: CadResult<CommandOutcome>) -> String {
    match result {
        Err(CadError::Unsupported(message)) | Err(CadError::InvalidInput(message)) => message,
        Err(other) => panic!("expected a named refusal, got {other:?}"),
        Ok(outcome) => panic!("expected a refusal, got {outcome:?}"),
    }
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
#[test]
pub(crate) fn layout_list_reads_the_layout_table_without_writing() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::Layout, layout_payload(LayoutPayload::List)),
        )
        .expect("LAYOUT LIST is read-only");
    assert_eq!(codes(&outcome), vec!["layout.list", "layout.list"]);
    assert!(outcome.diagnostics[0].message.contains("Sheet1"));
    assert!(outcome.diagnostics[1].message.contains("Sheet2"));
    assert_eq!(revision(&app), before, "read-only");
    assert!(!undo_available(&app), "no undo entry");
}
#[test]
pub(crate) fn layout_set_switches_space_and_refuses_an_unknown_name() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    switch_to(&mut app, &mut session, "Sheet2");
    assert_eq!(session.active_space, SpaceId::Paper(LayoutId(2)));
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));

    let error = refusal(app.execute(
        &mut session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Set {
                name: "Nowhere".into(),
            }),
        ),
    ));
    assert!(error.contains("layout.unknown"), "{error}");
    assert_eq!(session.active_space, SpaceId::Paper(LayoutId(2)));
}
#[test]
pub(crate) fn layout_new_creates_one_undo_step_and_round_trips() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Layout,
                layout_payload(LayoutPayload::New {
                    name: "Sheet3".into(),
                }),
            ),
        )
        .expect("LAYOUT NEW creates the layout");
    assert_eq!(codes(&outcome), vec!["layout.created"]);
    let changes = outcome.changes.as_ref().expect("one ChangeSet");
    assert_eq!(changes.before, before);
    assert_eq!(
        changes.after,
        Revision(before.0 + 1),
        "exactly one revision"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(drawing(&app).layout(LayoutId(3)).is_some());
    assert!(undo_available(&app));
    assert!(
        crate::render_scene::layout_descriptors(drawing(&app))
            .iter()
            .any(|layout| layout.name == "Sheet3"),
        "the status projection includes the new layout"
    );

    undo(&mut app, &mut session);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 2),
        "undo is one revision"
    );
    assert!(drawing(&app).layout(LayoutId(3)).is_none());
    assert!(redo_available(&app));
    assert!(
        !crate::render_scene::layout_descriptors(drawing(&app))
            .iter()
            .any(|layout| layout.name == "Sheet3"),
        "the status projection excludes the undone layout"
    );

    redo(&mut app, &mut session);
    assert!(drawing(&app).layout(LayoutId(3)).is_some());
    assert_eq!(
        drawing(&app)
            .layout(LayoutId(3))
            .map(|layout| layout.name.clone()),
        Some("Sheet3".to_string())
    );
}
#[test]
pub(crate) fn layout_new_refuses_duplicates_and_illegal_names() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let new = |name: &str| layout_payload(LayoutPayload::New { name: name.into() });
    let duplicate = refusal(app.execute(&mut session, command(CommandId::Layout, new("sheet1"))));
    assert!(duplicate.contains("layout.duplicate_name"), "{duplicate}");
    let illegal = refusal(app.execute(&mut session, command(CommandId::Layout, new("Bad/Name"))));
    assert!(illegal.contains("layout.invalid_name"), "{illegal}");
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert!(!undo_available(&app));
}
#[test]
pub(crate) fn layout_rename_keeps_the_plot_settings_key_and_round_trips() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Layout,
                layout_payload(LayoutPayload::Rename {
                    old: "Sheet1".into(),
                    new: "Plan".into(),
                }),
            ),
        )
        .expect("LAYOUT RENAME renames the layout");
    assert_eq!(codes(&outcome), vec!["layout.renamed"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        drawing(&app)
            .layout(LayoutId(1))
            .map(|layout| layout.name.clone()),
        Some("Plan".to_string())
    );
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)),
        Some(&plot_settings(1)),
        "plot settings are keyed by id and survive the rename"
    );

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app)
            .layout(LayoutId(1))
            .map(|layout| layout.name.clone()),
        Some("Sheet1".to_string()),
        "undo restores the exact old name"
    );
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app)
            .layout(LayoutId(1))
            .map(|layout| layout.name.clone()),
        Some("Plan".to_string())
    );
}
#[test]
pub(crate) fn layout_rename_refuses_unknown_and_duplicate_names() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let rename = |old: &str, new: &str| {
        layout_payload(LayoutPayload::Rename {
            old: old.into(),
            new: new.into(),
        })
    };
    let unknown = refusal(app.execute(
        &mut session,
        command(CommandId::Layout, rename("Nowhere", "Sheet3")),
    ));
    assert!(unknown.contains("layout.unknown"), "{unknown}");
    let duplicate = refusal(app.execute(
        &mut session,
        command(CommandId::Layout, rename("Sheet1", "Sheet2")),
    ));
    assert!(duplicate.contains("layout.duplicate_name"), "{duplicate}");
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));
}
#[test]
pub(crate) fn layout_delete_removes_row_and_plot_settings_in_one_undo_step() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Layout,
                layout_payload(LayoutPayload::Delete {
                    name: "Sheet1".into(),
                }),
            ),
        )
        .expect("LAYOUT DELETE deletes the layout");
    assert_eq!(codes(&outcome), vec!["layout.deleted"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(drawing(&app).layout(LayoutId(1)).is_none());
    assert!(
        drawing(&app).plot_settings(LayoutId(1)).is_none(),
        "the plot settings cascade with the layout"
    );
    assert_eq!(layout_names(&app), vec!["Sheet2".to_string()]);

    undo(&mut app, &mut session);
    assert!(drawing(&app).layout(LayoutId(1)).is_some());
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)),
        Some(&plot_settings(1)),
        "undo restores the stored page setup"
    );
    redo(&mut app, &mut session);
    assert!(drawing(&app).layout(LayoutId(1)).is_none());
    assert!(drawing(&app).plot_settings(LayoutId(1)).is_none());
}
