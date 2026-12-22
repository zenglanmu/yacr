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
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn tokens(values: &[&str]) -> CommandPayload {
    CommandPayload::LayerWalk(values.iter().map(|value| (*value).to_string()).collect())
}
pub(crate) fn viewport(scale: f64) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
            point(100.0, 50.0),
            point(0.0, 50.0),
        ],
        model_to_paper: Transform3::scale(scale),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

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
pub(crate) fn entity(
    id: u128,
    geometry: SemanticGeometry,
    space: SpaceId,
    type_key: &str,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: id as i64,
    }
}
pub(crate) fn text_geometry(height: f64, wrap_width: Option<f64>) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: "paper".into(),
        position: point(5.0, 5.0),
        style: StyleId(0),
        height,
        rotation: 0.0,
        font: Some("arial.ttf".into()),
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
}
pub(crate) fn insert_geometry(scale: f64) -> SemanticGeometry {
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = scale;
    matrix[1][1] = scale;
    matrix[0][3] = 40.0;
    matrix[1][3] = 25.0;
    SemanticGeometry::Insert {
        block: cad_domain::BlockId(0),
        transform: Transform3 { matrix },
        attributes: Vec::new(),
    }
}
/// The fixture: layer `0`/`WALLS`/`HIDDEN`/`2`, scale `1:100`, one paper layout
/// with `viewports` viewports of `viewport_scale`, plus the given entities and a
/// block definition so an `INSERT` validates.
pub(crate) fn fixture(
    viewports: usize,
    viewport_scale: f64,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(1), "WALLS"),
        (LayerId(2), "HIDDEN"),
        (LayerId(3), "2"),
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
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(0),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: (0..viewports).map(|_| viewport(viewport_scale)).collect(),
        })
        .unwrap();
    builder.set_plot_settings(plot_settings(1)).unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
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
    let mut session = SessionState::new(DOC, AppMode::Work);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}
pub(crate) fn empty_fixture(viewports: usize) -> (Application, SessionState) {
    fixture(viewports, 100.0, Vec::new())
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DOC].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DOC)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DOC].drawing.as_ref()
}
pub(crate) fn viewports(app: &Application) -> Vec<PaperViewport> {
    drawing(app)
        .layout(LayoutId(1))
        .expect("the fixture layout exists")
        .viewports
        .clone()
}
pub(crate) fn frozen(app: &Application, viewport: usize) -> Vec<LayerId> {
    viewports(app)[viewport]
        .layer_overrides
        .iter()
        .filter(|(_, frozen)| **frozen)
        .map(|(id, _)| *id)
        .collect()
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
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection.replace(ids.iter().map(|id| SelectionRef {
        document: DOC,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo replays the recorded step");
}
pub(crate) fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo replays the recorded step");
}
pub(crate) fn vplayer(values: &[&str]) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::VPlayer),
        tokens(values),
    )
}

// ---------------------------------------------------------------- VPLAYER ---
#[test]
pub(crate) fn vplayer_freezes_one_viewport_and_round_trips_through_undo_redo() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = app
        .execute(&mut session, vplayer(&["FREEZE", "WALLS"]))
        .expect("VPLAYER FREEZE writes per-viewport state");
    assert_eq!(codes(&outcome), vec!["vplayer.frozen"]);
    assert!(outcome.diagnostics[0].message.contains("WALLS"));
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "exactly one undo step");
    assert_eq!(frozen(&app, 0), vec![LayerId(1)]);
    assert!(
        frozen(&app, 1).is_empty(),
        "the other viewport is untouched"
    );
    assert!(
        drawing(&app).layer(LayerId(1)).unwrap().visible,
        "the global layer table is never written"
    );

    undo(&mut app, &mut session);
    assert!(frozen(&app, 0).is_empty(), "undo restores the override map");
    redo(&mut app, &mut session);
    assert_eq!(frozen(&app, 0), vec![LayerId(1)], "redo reapplies it");
}
#[test]
pub(crate) fn vplayer_thaw_removes_the_override_and_the_repeat_is_a_named_no_op() {
    let (mut app, mut session) = empty_fixture(1);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN"]))
        .expect("freeze two layers");
    assert_eq!(frozen(&app, 0), vec![LayerId(1), LayerId(2)]);

    let outcome = app
        .execute(&mut session, vplayer(&["THAW", "WALLS"]))
        .expect("THAW removes one override");
    assert_eq!(codes(&outcome), vec!["vplayer.thawed"]);
    assert_eq!(frozen(&app, 0), vec![LayerId(2)]);

    let written = revision(&app);
    let depth = undo_depth(&app);
    let again = app
        .execute(&mut session, vplayer(&["THAW", "WALLS"]))
        .expect("a repeated THAW is a declared no-op");
    assert_eq!(codes(&again), vec!["vplayer.unchanged"]);
    assert_eq!(revision(&app), written, "no revision bump");
    assert_eq!(undo_depth(&app), depth, "no new undo step");

    let repeated_freeze = app
        .execute(&mut session, vplayer(&["FREEZE", "HIDDEN"]))
        .expect("an already-frozen layer is a declared no-op");
    assert_eq!(codes(&repeated_freeze), vec!["vplayer.unchanged"]);
}
#[test]
pub(crate) fn vplayer_explicit_index_targets_exactly_one_viewport() {
    let (mut app, mut session) = empty_fixture(3);
    // The bracket form is unambiguously the index, so it works even though the
    // fixture also has a layer named "2".
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[2]"]))
        .expect("an explicit index targets viewport 2");
    assert!(frozen(&app, 0).is_empty());
    assert!(frozen(&app, 1).is_empty());
    assert_eq!(frozen(&app, 2), vec![LayerId(1)]);

    // The bare form is the index only when no layer carries that name; "1" is
    // not a layer here.
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN", "1"]))
        .expect("a bare index targets viewport 1");
    assert_eq!(frozen(&app, 1), vec![LayerId(2)]);
    assert_eq!(frozen(&app, 2), vec![LayerId(1)], "viewport 2 is unchanged");
}
#[test]
pub(crate) fn vplayer_numeric_layer_name_is_a_layer_and_not_an_index() {
    // Layer `2` exists, so the trailing `2` must resolve as a layer name even
    // though it also parses as a viewport index.
    let (mut app, mut session) = empty_fixture(3);
    app.execute(&mut session, vplayer(&["FREEZE", "2"]))
        .expect("a numeric layer name freezes that layer");
    assert_eq!(frozen(&app, 0), vec![LayerId(3)], "layer `2` on viewport 0");
}
#[test]
pub(crate) fn vplayer_refusals_write_nothing() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);

    let unknown = refusal(app.execute(&mut session, vplayer(&["FREEZE", "NOPE"])));
    assert!(unknown.contains("vplayer.unknown_layer"), "{unknown}");

    let action = refusal(app.execute(&mut session, vplayer(&["FROZEN", "WALLS"])));
    assert!(action.contains("vplayer.invalid_argument"), "{action}");

    let empty = refusal(app.execute(&mut session, vplayer(&["FREEZE"])));
    assert!(empty.contains("vplayer.invalid_argument"), "{empty}");

    let index = refusal(app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "9"])));
    assert!(index.contains("vplayer.invalid_viewport"), "{index}");

    let whole_payload = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::VPlayer),
            CommandPayload::Points(vec![point(1.0, 2.0)]),
        ),
    ));
    assert!(
        whole_payload.contains("vplayer.invalid_argument"),
        "{whole_payload}"
    );

    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);

    // Model space has no per-viewport state to write.
    session.active_space = SpaceId::Model;
    let model = refusal(app.execute(&mut session, vplayer(&["FREEZE", "WALLS"])));
    assert!(model.contains("vplayer.paper_space_required"), "{model}");

    // A layout with no viewport refuses by name instead of silently succeeding.
    let (mut app, mut session) = empty_fixture(0);
    let none = refusal(app.execute(&mut session, vplayer(&["FREEZE", "WALLS"])));
    assert!(none.contains("vplayer.no_viewport"), "{none}");
}
#[test]
pub(crate) fn vplayer_report_is_read_only_and_viewer_legal() {
    let (mut app, mut session) = empty_fixture(2);
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN"]))
        .expect("seed one override");
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let before = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::VPlayer),
                CommandPayload::None,
            ),
        )
        .expect("the bare VPLAYER report is read-only");
    assert_eq!(
        codes(&outcome),
        vec!["vplayer.report", "vplayer.report", "vplayer.report.active"]
    );
    assert!(outcome.diagnostics[0].message.contains("HIDDEN"));
    assert_eq!(revision(&app), before);

    // The write form itself is Work-only even though the capability registry
    // still lists the selector as Viewer-legal (see the module docs).
    let denied = app
        .execute(&mut session, vplayer(&["FREEZE", "WALLS"]))
        .expect_err("a Viewer session must not write per-viewport state");
    assert!(matches!(denied, CadError::PermissionDenied), "{denied:?}");
}

// ------------------------------------------------- VPLAYER RESET / REMOVEOVERRIDES ---

fn mview_lock(viewport: Option<usize>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        CommandPayload::Layout(Box::new(LayoutPayload::ViewportState {
            locked: Some(true),
            hide_plot: None,
            off: None,
            viewport,
        })),
    )
}

#[test]
pub(crate) fn vplayer_reset_removes_only_the_named_override_and_round_trips_through_undo_redo() {
    let (mut app, mut session) = empty_fixture(2);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN", "[0]"]))
        .expect("seed two overrides in viewport 0");
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[1]"]))
        .expect("seed one override in viewport 1");
    let before = revision(&app);
    let depth = undo_depth(&app);

    let outcome = app
        .execute(&mut session, vplayer(&["RESET", "WALLS"]))
        .expect("VPLAYER RESET removes WALLS from the active viewport");
    assert_eq!(codes(&outcome), vec!["vplayer.reset"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "exactly one undo step");
    assert_eq!(
        frozen(&app, 0),
        vec![LayerId(2)],
        "only the named override is reset; HIDDEN stays frozen"
    );
    assert_eq!(
        frozen(&app, 1),
        vec![LayerId(1)],
        "the other viewport is untouched"
    );
    assert!(
        drawing(&app).layer(LayerId(1)).unwrap().visible,
        "the global layer table is never written"
    );

    undo(&mut app, &mut session);
    assert_eq!(frozen(&app, 0), vec![LayerId(1), LayerId(2)]);
    redo(&mut app, &mut session);
    assert_eq!(frozen(&app, 0), vec![LayerId(2)]);
}

#[test]
pub(crate) fn vplayer_reset_targets_an_explicit_viewport_and_is_a_named_no_op_when_absent() {
    let (mut app, mut session) = empty_fixture(3);
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN", "[2]"]))
        .expect("seed viewport 2");
    let outcome = app
        .execute(&mut session, vplayer(&["RESET", "HIDDEN", "[2]"]))
        .expect("explicit index targets viewport 2");
    assert_eq!(codes(&outcome), vec!["vplayer.reset"]);
    assert!(frozen(&app, 2).is_empty());

    let written = revision(&app);
    let depth = undo_depth(&app);
    let again = app
        .execute(&mut session, vplayer(&["RESET", "HIDDEN", "[2]"]))
        .expect("an absent override is a declared no-op");
    assert_eq!(codes(&again), vec!["vplayer.unchanged"]);
    assert_eq!(revision(&app), written, "no revision bump");
    assert_eq!(undo_depth(&app), depth, "no new undo step");

    // A numeric layer name stays addressable: layer `2` is reset, not viewport 2.
    app.execute(&mut session, vplayer(&["FREEZE", "2", "[0]"]))
        .expect("freeze the layer named 2");
    app.execute(&mut session, vplayer(&["RESET", "2"]))
        .expect("RESET resolves layer `2` before the viewport index");
    assert!(frozen(&app, 0).is_empty());
}

#[test]
pub(crate) fn vplayer_removeoverrides_clears_the_active_viewport_only_by_default() {
    let (mut app, mut session) = empty_fixture(2);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN", "[0]"]))
        .expect("seed viewport 0");
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[1]"]))
        .expect("seed viewport 1");
    let before = revision(&app);
    let depth = undo_depth(&app);

    let outcome = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES"]))
        .expect("REMOVEOVERRIDES clears the active viewport");
    assert_eq!(codes(&outcome), vec!["vplayer.overrides_removed"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "exactly one undo step");
    assert!(frozen(&app, 0).is_empty(), "active viewport is cleared");
    assert_eq!(
        frozen(&app, 1),
        vec![LayerId(1)],
        "another viewport keeps its overrides"
    );
    assert!(drawing(&app).layer(LayerId(1)).unwrap().visible);

    undo(&mut app, &mut session);
    assert_eq!(frozen(&app, 0), vec![LayerId(1), LayerId(2)]);
    redo(&mut app, &mut session);
    assert!(frozen(&app, 0).is_empty());
}

#[test]
pub(crate) fn vplayer_removeoverrides_all_and_explicit_index_are_one_layout_patch() {
    let (mut app, mut session) = empty_fixture(3);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[0]"]))
        .expect("seed viewport 0");
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN", "[1]"]))
        .expect("seed viewport 1");
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN", "[2]"]))
        .expect("seed viewport 2");

    let depth = undo_depth(&app);
    let one = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES", "[1]"]))
        .expect("explicit index clears one viewport");
    assert_eq!(codes(&one), vec!["vplayer.overrides_removed"]);
    assert_eq!(undo_depth(&app), depth + 1);
    assert_eq!(frozen(&app, 0), vec![LayerId(1)]);
    assert!(frozen(&app, 1).is_empty());
    assert_eq!(frozen(&app, 2), vec![LayerId(1), LayerId(2)]);

    let depth = undo_depth(&app);
    let all = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES", "ALL"]))
        .expect("ALL clears every viewport of the active layout");
    assert_eq!(codes(&all), vec!["vplayer.overrides_removed"]);
    assert_eq!(
        undo_depth(&app),
        depth + 1,
        "every viewport is cleared by one layout patch / one undo step"
    );
    for index in 0..3 {
        assert!(frozen(&app, index).is_empty(), "viewport {index} is clear");
    }
    assert!(drawing(&app).layer(LayerId(1)).unwrap().visible);
    assert!(drawing(&app).layer(LayerId(2)).unwrap().visible);
}

#[test]
pub(crate) fn vplayer_removeoverrides_without_overrides_is_a_named_no_op() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);
    let depth = undo_depth(&app);
    for tokens in [
        vec!["REMOVEOVERRIDES"],
        vec!["REMOVEOVERRIDES", "ALL"],
        vec!["REMOVEOVERRIDES", "[1]"],
    ] {
        let outcome = app
            .execute(&mut session, vplayer(&tokens))
            .expect("no override is a declared no-op");
        assert_eq!(codes(&outcome), vec!["vplayer.unchanged"], "{tokens:?}");
    }
    assert_eq!(revision(&app), before, "no revision bump");
    assert_eq!(undo_depth(&app), depth, "no new undo step");
}

#[test]
pub(crate) fn vplayer_reset_and_removeoverrides_refusals_write_nothing_and_handle_locks() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);
    for (tokens, needle) in [
        (vec!["RESET"], "vplayer.invalid_argument"),
        (vec!["RESET", "[2]"], "vplayer.invalid_argument"),
        (vec!["RESET", "NOPE"], "vplayer.unknown_layer"),
        (vec!["RESET", "WALLS", "9"], "vplayer.invalid_viewport"),
        (vec!["REMOVEOVERRIDES", "WALLS"], "vplayer.invalid_argument"),
        (
            vec!["REMOVEOVERRIDES", "1", "2"],
            "vplayer.invalid_argument",
        ),
        (vec!["REMOVEOVERRIDES", "[x]"], "vplayer.invalid_argument"),
        (vec!["REMOVEOVERRIDES", "9"], "vplayer.invalid_viewport"),
    ] {
        let refused = refusal(app.execute(&mut session, vplayer(&tokens)));
        assert!(refused.contains(needle), "{tokens:?}: {refused}");
    }
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);

    // Model space has no per-viewport state.
    session.active_space = SpaceId::Model;
    let model = refusal(app.execute(&mut session, vplayer(&["REMOVEOVERRIDES"])));
    assert!(model.contains("vplayer.paper_space_required"), "{model}");
    session.active_space = SpaceId::Paper(LayoutId(1));

    // The write forms are Work-only.
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    for tokens in [
        vec!["RESET", "WALLS"],
        vec!["REMOVEOVERRIDES"],
        vec!["REMOVEOVERRIDES", "ALL"],
    ] {
        let denied = app
            .execute(&mut session, vplayer(&tokens))
            .expect_err("a Viewer session must not write per-viewport state");
        assert!(matches!(denied, CadError::PermissionDenied), "{denied:?}");
    }
    session.switch_mode(AppMode::Work).expect("Work is legal");

    // A missing/stale document is rejected by the shared command boundary.
    let mut stale = vplayer(&["REMOVEOVERRIDES"]);
    stale.document = DocumentId(99);
    let missing = app
        .execute(&mut session, stale)
        .expect_err("no document 99");
    assert_eq!(missing, CadError::StaleResult);

    // A layout without viewports refuses by name.
    let (mut app, mut session) = empty_fixture(0);
    let none = refusal(app.execute(&mut session, vplayer(&["REMOVEOVERRIDES"])));
    assert!(none.contains("vplayer.no_viewport"), "{none}");

    // A display-locked viewport still accepts the layer-state writes: the lock
    // protects the view transform, exactly as with FREEZE/THAW and LAYVPI.
    let (mut app, mut session) = empty_fixture(1);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS"]))
        .expect("seed one override");
    app.execute(&mut session, mview_lock(Some(0)))
        .expect("MVIEW LOCK sets the display lock");
    assert!(viewports(&app)[0].locked);
    let locked_reset = app
        .execute(&mut session, vplayer(&["RESET", "WALLS"]))
        .expect("RESET works on a display-locked viewport");
    assert_eq!(codes(&locked_reset), vec!["vplayer.reset"]);
    assert!(
        viewports(&app)[0].locked,
        "the lock flag itself is unchanged"
    );
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN"]))
        .expect("seed again");
    let locked_remove = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES"]))
        .expect("REMOVEOVERRIDES works on a display-locked viewport");
    assert_eq!(codes(&locked_remove), vec!["vplayer.overrides_removed"]);
    assert!(viewports(&app)[0].locked);
}

// ---------------------------------------------------------------- MVSETUP ---
