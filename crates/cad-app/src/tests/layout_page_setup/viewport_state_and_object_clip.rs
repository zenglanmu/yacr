//! Layout viewport P1 contracts: `MVIEW LOCK|UNLOCK` / `HIDEPLOT ON|OFF`,
//! writable `viewport_locked` / `viewport_hide_plot` property rows, and the
//! `VPCLIP OBJECT` / `VPCLIP DELETE` boundary.
//!
//! Every accepted write is exactly one revision and one undo step; the
//! hide-plot flag is asserted to change the narrow plot rule's output (the
//! `cad-representation` plot builder), and every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};
use cad_domain::{SemanticGeometry, SpaceId};

fn entity_at(id: u128, geometry: SemanticGeometry, space: SpaceId, type_key: &str) -> DbEntity {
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

fn paper_polyline(id: u128, points: Vec<Point3>, bulges: Vec<f64>, closed: bool) -> DbEntity {
    entity_at(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width: 0.0,
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbPolyline",
    )
}

fn fixture_with(entities: Vec<DbEntity>, layouts: Vec<Layout>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for layout in layouts {
        builder.insert_layout(layout).unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().expect("valid fixture");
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

fn simple_sheet() -> (Application, SessionState) {
    fixture_with(
        vec![entity_at(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Model,
            "AcDbLine",
        )],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    )
}

fn mview(points: Vec<Point3>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        CommandPayload::Points(points),
    )
}

fn mview_state(locked: Option<bool>, hide_plot: Option<bool>, viewport: Option<usize>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        layout_payload(LayoutPayload::ViewportState {
            locked,
            hide_plot,
            off: None,
            viewport,
        }),
    )
}

fn mview_on_off(off: bool, viewport: Option<usize>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        layout_payload(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: None,
            off: Some(off),
            viewport,
        }),
    )
}

fn set_prop(key: &str, value: &str) -> Command {
    command(
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: key.into(),
            value: value.into(),
        },
    )
}

fn vpclip_object(viewport: Option<usize>) -> Command {
    command(
        CommandId::VpClip,
        layout_payload(LayoutPayload::ClipObject { viewport }),
    )
}

fn vpclip_delete() -> Command {
    command(
        CommandId::VpClip,
        layout_payload(LayoutPayload::ClipDelete { viewport: None }),
    )
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DOC,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DOC)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

/// The source entity ids the plot builder emits for one layout, using the same
/// narrow plot rule (`build_paper_space_plot`) the exporter uses.
fn plotted_ids(app: &Application) -> std::collections::BTreeSet<u128> {
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = cad_representation::RepresentationContext::new(
        DOC,
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DOC, 0),
    );
    let representation = cad_representation::build_paper_space_plot(
        &registry,
        drawing(app),
        LayoutId(1),
        &context,
        &|_| true,
    )
    .expect("plot representation");
    representation
        .fragments
        .iter()
        .map(|fragment| fragment.source.entity.0)
        .collect()
}

/// The source entity ids the display builder emits for one layout.
fn displayed_ids(app: &Application) -> std::collections::BTreeSet<u128> {
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = cad_representation::RepresentationContext::new(
        DOC,
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DOC, 0),
    );
    let representation = cad_representation::build_paper_space(
        &registry,
        drawing(app),
        LayoutId(1),
        &context,
        &|_| true,
    )
    .expect("display representation");
    representation
        .fragments
        .iter()
        .map(|fragment| fragment.source.entity.0)
        .collect()
}

#[test]
pub(crate) fn mview_off_hides_model_content_keeps_the_frame_and_undoes_as_one_step() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("MVIEW creates");
    let frame = viewports(&app)[0].frame.expect("MVIEW links a frame");
    assert!(displayed_ids(&app).contains(&1));
    assert!(plotted_ids(&app).contains(&1));
    assert!(displayed_ids(&app).contains(&frame.0));
    let before = revision(&app);

    let off = app
        .execute(&mut session, mview_on_off(true, None))
        .expect("MVIEW OFF");
    assert_eq!(codes(&off), vec!["mview.off"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(viewports(&app)[0].off);
    assert_eq!(viewports(&app)[0].frame, Some(frame), "frame stays linked");
    let display = displayed_ids(&app);
    assert!(
        !display.contains(&1),
        "off hides the model content from display: {display:?}"
    );
    assert!(
        display.contains(&frame.0),
        "the off viewport's frame stays visible: {display:?}"
    );
    let plot = plotted_ids(&app);
    assert!(
        !plot.contains(&1),
        "off hides the model content from plot: {plot:?}"
    );
    assert!(
        plot.contains(&frame.0),
        "the off viewport's frame still plots unless hidden separately: {plot:?}"
    );

    let depth = undo_depth(&app);
    let repeat = app
        .execute(&mut session, mview_on_off(true, None))
        .expect("repeating MVIEW OFF is a no-op");
    assert_eq!(codes(&repeat), vec!["mview.unchanged"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), depth);

    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].off, "undo restores the on state");
    assert!(displayed_ids(&app).contains(&1));
    redo(&mut app, &mut session);
    assert!(viewports(&app)[0].off, "redo restores off");

    let on = app
        .execute(&mut session, mview_on_off(false, Some(0)))
        .expect("MVIEW ON with an explicit index");
    assert_eq!(codes(&on), vec!["mview.on"]);
    assert!(!viewports(&app)[0].off);
    assert!(displayed_ids(&app).contains(&1));
    assert!(plotted_ids(&app).contains(&1));

    let unknown = refusal(app.execute(&mut session, mview_on_off(true, Some(9))));
    assert!(unknown.contains("mview.unknown_viewport"), "{unknown}");
    assert!(!viewports(&app)[0].off, "a refusal changes nothing");
}

#[test]
pub(crate) fn mview_lock_and_hide_plot_write_the_row_undo_and_change_the_plot() {
    let (mut app, mut session) = simple_sheet();
    let start = revision(&app);
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("MVIEW creates");
    let frame = viewports(&app)[0].frame.expect("MVIEW links a frame");
    let plotted_before = plotted_ids(&app);
    assert!(
        plotted_before.contains(&1),
        "model line plots: {plotted_before:?}"
    );
    assert!(
        plotted_before.contains(&frame.0),
        "frame plots: {plotted_before:?}"
    );

    let locked = app
        .execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK");
    assert_eq!(codes(&locked), vec!["mview.locked"]);
    assert_eq!(
        revision(&app),
        Revision(start.0 + 2),
        "one revision for the flag"
    );
    assert!(viewports(&app)[0].locked);
    assert_eq!(viewports(&app)[0].frame, Some(frame), "frame stays linked");
    assert_eq!(
        plotted_ids(&app),
        plotted_before,
        "lock does not change the plot"
    );

    let depth = undo_depth(&app);
    let repeat = app
        .execute(&mut session, mview_state(Some(true), None, None))
        .expect("repeating MVIEW LOCK is a no-op");
    assert_eq!(codes(&repeat), vec!["mview.unchanged"]);
    assert_eq!(revision(&app), Revision(start.0 + 2));
    assert_eq!(undo_depth(&app), depth, "no undo entry for a no-op");

    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].locked, "undo clears the lock");
    redo(&mut app, &mut session);
    assert!(viewports(&app)[0].locked, "redo restores the lock");

    let hidden = app
        .execute(&mut session, mview_state(None, Some(true), None))
        .expect("MVIEW HIDEPLOT ON");
    assert_eq!(codes(&hidden), vec!["mview.hide_plot_set"]);
    assert!(viewports(&app)[0].hide_plot);
    assert!(
        plotted_ids(&app).is_empty(),
        "hide_plot drops the frame and its model content from the plot"
    );
    // Display is unchanged: the row is stored, not hidden from the screen.
    let displayed = cad_representation::build_paper_space(
        &cad_representation::ProviderRegistry::with_default_provider(),
        drawing(&app),
        LayoutId(1),
        &cad_representation::RepresentationContext::new(
            DOC,
            cad_domain::TolerancePolicy::default(),
            cad_domain::TaskStamp::new(DOC, 0),
        ),
        &|_| true,
    )
    .expect("display representation");
    assert!(displayed
        .fragments
        .iter()
        .any(|fragment| fragment.source.entity.0 == 1));

    let shown = app
        .execute(&mut session, mview_state(None, Some(false), None))
        .expect("MVIEW HIDEPLOT OFF");
    assert_eq!(codes(&shown), vec!["mview.hide_plot_cleared"]);
    assert!(!viewports(&app)[0].hide_plot);
    assert_eq!(plotted_ids(&app), plotted_before, "plot is restored");
    undo(&mut app, &mut session);
    assert!(viewports(&app)[0].hide_plot, "undo restores hide_plot");
    assert!(plotted_ids(&app).is_empty());
}

#[test]
pub(crate) fn maxactvp_sysvar_reports_and_writes_the_drawing_header_without_undo() {
    let (mut app, mut session) = simple_sheet();
    let report = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::SetVar("MAXACTVP".into())),
        )
        .expect("SETVAR MAXACTVP reports");
    assert_eq!(codes(&report), vec!["setvar.value"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("MAXACTVP = 64 (integer)"),
        "{}",
        report.diagnostics[0].message
    );

    let before = revision(&app);
    let depth = undo_depth(&app);
    let write = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::MaxActiveViewports(1)),
        )
        .expect("SETVAR MAXACTVP 1 writes the header");
    assert_eq!(codes(&write), vec!["drawing.maxactvp"]);
    assert_eq!(drawing(&app).max_act_viewports(), 1);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "one header revision"
    );
    assert_eq!(undo_depth(&app), depth, "header writes record no undo step");

    let repeat = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::MaxActiveViewports(1)),
        )
        .expect("matching MAXACTVP is a no-op");
    assert_eq!(codes(&repeat), vec!["drawing.maxactvp"]);
    assert!(
        repeat.diagnostics[0].message.contains("already stored"),
        "{}",
        repeat.diagnostics[0].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    let bad = refusal(app.execute(
        &mut session,
        command(CommandId::SetVar, CommandPayload::MaxActiveViewports(0)),
    ));
    assert!(bad.contains("maxactvp.out_of_range"), "{bad}");
    assert_eq!(
        drawing(&app).max_act_viewports(),
        1,
        "refusal writes nothing"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
}

#[test]
pub(crate) fn mview_state_options_target_current_or_explicit_and_refuse_stale_or_missing() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(0.0, 0.0), point(10.0, 10.0)]),
    )
    .unwrap();
    app.execute(
        &mut session,
        mview(vec![point(20.0, 20.0), point(30.0, 30.0)]),
    )
    .unwrap();
    assert_eq!(viewports(&app).len(), 2);

    // No explicit index: the marker default (viewport 0) is targeted.
    app.execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK targets viewport 0");
    assert!(viewports(&app)[0].locked);
    assert!(!viewports(&app)[1].locked);
    // The stored CVPORT marker retargets the no-index form.
    session.set_viewport_marker(LayoutId(1), 1);
    app.execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK targets the marker viewport");
    assert!(viewports(&app)[1].locked);
    // An explicit index always wins over the marker.
    app.execute(&mut session, mview_state(Some(false), None, Some(0)))
        .expect("MVIEW UNLOCK with an explicit index");
    assert!(!viewports(&app)[0].locked);
    assert!(viewports(&app)[1].locked);
    assert!(viewports(&app)
        .iter()
        .all(|viewport| viewport.frame.is_some()));

    let before = revision(&app);
    let depth = undo_depth(&app);
    let unknown = refusal(app.execute(&mut session, mview_state(Some(true), None, Some(9))));
    assert!(unknown.contains("mview.unknown_viewport"), "{unknown}");
    session.set_viewport_marker(LayoutId(1), 7);
    let stale = refusal(app.execute(&mut session, mview_state(Some(true), None, None)));
    assert!(
        stale.contains("mview.current_viewport_out_of_range"),
        "{stale}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);

    let (mut empty_app, mut empty_session) = simple_sheet();
    let none = refusal(empty_app.execute(&mut empty_session, mview_state(Some(true), None, None)));
    assert!(none.contains("mview.no_viewport"), "{none}");

    let (mut model_app, mut model_session) = simple_sheet();
    model_session.active_space = SpaceId::Model;
    let model = refusal(model_app.execute(&mut model_session, mview_state(Some(true), None, None)));
    assert!(model.contains("mview.paper_space_required"), "{model}");
}

#[test]
pub(crate) fn property_rows_edit_locked_and_hide_plot_on_the_viewport_row() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let frame = viewports(&app)[0].frame.unwrap();
    select(&mut session, &[frame.0]);
    let properties = SelectionProperties::extract(drawing(&app), &session.selection);
    let find = |key: &str| {
        properties
            .rows
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("row {key}"))
    };
    assert!(find("viewport_locked").editable);
    assert!(find("viewport_hide_plot").editable);
    assert!(find("viewport_off").editable);
    assert!(!find("viewport_layout").editable);
    assert!(!find("layer").editable);

    let before = revision(&app);
    let outcome = app
        .execute(&mut session, set_prop("viewport_locked", "true"))
        .expect("property write locks the viewport row");
    assert_eq!(codes(&outcome), vec!["drawing.property.set"]);
    assert!(viewports(&app)[0].locked);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let properties = SelectionProperties::extract(drawing(&app), &session.selection);
    assert!(properties
        .rows
        .iter()
        .any(|row| row.key == "viewport_locked" && row.value.as_deref() == Some("true")));

    let repeat = app
        .execute(&mut session, set_prop("viewport_locked", "true"))
        .expect("a matching value is a named no-op");
    assert_eq!(codes(&repeat), vec!["property.unchanged"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));

    app.execute(&mut session, set_prop("viewport_hide_plot", "true"))
        .expect("property write stores hide_plot");
    assert!(viewports(&app)[0].hide_plot);
    assert!(plotted_ids(&app).is_empty(), "hide_plot changes the plot");
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].hide_plot);
    assert!(plotted_ids(&app).contains(&frame.0));
    app.execute(&mut session, set_prop("viewport_off", "true"))
        .expect("property write stores off");
    assert!(viewports(&app)[0].off);
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].off);
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].locked, "undo restores the locked flag");

    let after = revision(&app);
    let depth = undo_depth(&app);
    let invalid = refusal(app.execute(&mut session, set_prop("viewport_locked", "yes")));
    assert!(invalid.contains("property.invalid_value"), "{invalid}");
    let read_only = refusal(app.execute(&mut session, set_prop("layer", "0")));
    assert!(read_only.contains("viewport.read_only"), "{read_only}");

    select(&mut session, &[1]);
    let not_frame = refusal(app.execute(&mut session, set_prop("viewport_locked", "true")));
    assert!(
        not_frame.contains("property.viewport_target"),
        "{not_frame}"
    );

    session.selection = SelectionSet::default();
    let empty = refusal(app.execute(&mut session, set_prop("viewport_locked", "true")));
    assert!(empty.contains("property.selection_empty"), "{empty}");
    assert_eq!(revision(&app), after, "refusals write nothing");
    assert_eq!(undo_depth(&app), depth, "refusals record no undo step");

    // A frame entity with no linked viewport row has no row to write.
    let unlinked = entity_at(
        30,
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbViewport",
    );
    let (mut unlinked_app, mut unlinked_session) = fixture_with(
        vec![unlinked],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    select(&mut unlinked_session, &[30]);
    let error =
        refusal(unlinked_app.execute(&mut unlinked_session, set_prop("viewport_locked", "true")));
    assert!(error.contains("viewport.frame_unlinked"), "{error}");
    assert_eq!(revision(&unlinked_app), Revision(0));
}

#[test]
pub(crate) fn vpclip_object_writes_the_selected_polyline_clip_and_syncs_the_frame() {
    let triangle = vec![point(20.0, 20.0), point(70.0, 20.0), point(45.0, 60.0)];
    let boundary_geometry = SemanticGeometry::Polyline {
        points: triangle.clone(),
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    };
    let (mut app, mut session) = fixture_with(
        vec![paper_polyline(20, triangle.clone(), Vec::new(), true)],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let original = viewports(&app)[0].clone();
    let frame = original.frame.expect("MVIEW links a frame");
    let original_frame_geometry = drawing(&app).entity(frame).unwrap().geometry.clone();

    select(&mut session, &[20]);
    let before = revision(&app);
    let outcome = app
        .execute(&mut session, vpclip_object(None))
        .expect("VPCLIP OBJECT writes the selected polyline boundary");
    assert_eq!(codes(&outcome), vec!["vpclip.applied_object"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let written = viewports(&app)[0].clone();
    assert_eq!(written.clip, triangle, "the selected ring becomes the clip");
    assert_eq!(written.frame, Some(frame), "the frame link is kept");
    assert_eq!(
        drawing(&app).entity(frame).unwrap().geometry,
        boundary_geometry,
        "the linked frame entity's boundary is synced in the same step"
    );
    assert_eq!(
        drawing(&app).entity(EntityId(20)).unwrap().geometry,
        boundary_geometry,
        "the selected boundary object is kept unchanged"
    );
    assert_eq!(
        outcome.objects,
        vec![ObjectId(frame.0)],
        "the outcome reports the updated frame"
    );

    undo(&mut app, &mut session);
    assert_eq!(viewports(&app)[0], original, "undo restores the clip");
    assert_eq!(
        drawing(&app).entity(frame).unwrap().geometry,
        original_frame_geometry,
        "undo restores the frame geometry too"
    );
    redo(&mut app, &mut session);
    assert_eq!(viewports(&app)[0].clip, triangle);
}

#[test]
pub(crate) fn vpclip_object_and_delete_refuse_unsupported_inputs_without_writing() {
    let triangle = vec![point(20.0, 20.0), point(70.0, 20.0), point(45.0, 60.0)];
    let entities = vec![
        entity_at(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Model,
            "AcDbLine",
        ),
        paper_polyline(21, triangle.clone(), Vec::new(), false),
        paper_polyline(22, triangle.clone(), vec![0.5, 0.0, 0.0], true),
        entity_at(
            23,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Paper(LayoutId(1)),
            "AcDbLine",
        ),
        paper_polyline(24, triangle.clone(), Vec::new(), true),
        paper_polyline(25, triangle, Vec::new(), true),
    ];
    let (mut app, mut session) = fixture_with(
        entities,
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);

    let none = refusal(app.execute(&mut session, vpclip_object(None)));
    assert!(none.contains("vpclip.object_no_selection"), "{none}");

    select(&mut session, &[24, 25]);
    let multiple = refusal(app.execute(&mut session, vpclip_object(None)));
    assert!(
        multiple.contains("vpclip.object_multiple_selection"),
        "{multiple}"
    );

    for (entity, expected) in [
        (21, "vpclip.object_open_polyline"),
        (22, "vpclip.object_bulge_not_implemented"),
        (23, "vpclip.object_unsupported_geometry"),
        (1, "vpclip.object_wrong_space"),
    ] {
        select(&mut session, &[entity]);
        let error = refusal(app.execute(&mut session, vpclip_object(None)));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }

    let delete = refusal(app.execute(&mut session, vpclip_delete()));
    assert!(delete.contains("vpclip.delete_not_implemented"), "{delete}");
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert_eq!(undo_depth(&app), depth, "refusals record no undo step");
}

#[test]
pub(crate) fn locked_viewport_refuses_scale_alignment_and_sync_writes() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(0.0, 0.0), point(10.0, 10.0)]),
    )
    .unwrap();
    app.execute(
        &mut session,
        mview(vec![point(20.0, 20.0), point(30.0, 30.0)]),
    )
    .unwrap();
    app.execute(&mut session, mview_state(Some(true), None, Some(0)))
        .expect("lock viewport 0");
    let before = revision(&app);
    let scale = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:50".into(),
                viewport: Some(0),
            }),
        ),
    ));
    assert!(scale.contains("vpscale.viewport_locked"), "{scale}");
    assert_eq!(revision(&app), before);

    // An unlocked viewport still scales normally.
    app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:50".into(),
                viewport: Some(1),
            }),
        ),
    )
    .expect("the unlocked viewport scales");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(viewports(&app)[1].model_to_paper.matrix[0][0], 50.0);

    let align = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::AlignSpace),
            CommandPayload::Points(vec![
                point(0.0, 0.0),
                point(0.0, 0.0),
                point(0.0, 10.0),
                point(0.0, 10.0),
            ]),
        ),
    ));
    assert!(align.contains("alignspace.viewport_locked"), "{align}");

    app.execute(&mut session, mview_state(Some(true), None, Some(1)))
        .expect("lock viewport 1");
    let sync = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::VpSync),
            CommandPayload::None,
        ),
    ));
    assert!(sync.contains("vpsync.viewport_locked"), "{sync}");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 2),
        "the two refusals wrote nothing"
    );
}
