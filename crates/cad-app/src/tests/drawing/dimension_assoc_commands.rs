//! R59 associative-dimension runtime control: `DIMREGEN` rebuilds every
//! associated dimension from its current source, `DIMDISASSOCIATE` clears the
//! association record of the selected dimensions, and `DIMASSOC` decides
//! whether a newly created entity-picked dimension records one.
//!
//! Pinned contracts:
//!
//! * `DIMREGEN` rebuilds a stale associated dimension from the current source
//!   in one transaction / one undo step (diagnostics `dim.rebuilt` + the
//!   `dim.regen` summary), undo/redo symmetric;
//! * a missing/invalid source clears only the association record (stored
//!   definition/display/text kept verbatim, `dim.association_lost`);
//! * no associated dimensions → `dimregen.none`; all already current →
//!   `dimregen.unchanged`; neither writes, bumps the revision or records undo;
//! * `DIMDISASSOCIATE` clears the selected associated dimensions' record while
//!   geometry/text/style/layer stay exactly as stored, skips non-associative
//!   dimensions with `dimdisassociate.not_associative`, and needs a selection;
//! * `DIMASSOC = 2` creates associative dimensions (R58), `0`/`1` create them
//!   non-associative with the named note, an explicit `DIMREASSOCIATE` still
//!   attaches a record at every value;
//! * both commands are Work-only (Viewer is refused by the shared gate).

#![allow(unused_imports, unused_macros)]
use super::dimension_radial::{
    approx, dimension, radial_app, radial_payload, radial_points, ARC_ID, CIRCLE_ID, LINE_ID,
};
use super::*;

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity exists")
}

fn stored_dimension(app: &Application, id: u128) -> DimensionGeometry {
    let entity = stored_entity(app, id);
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => (**dimension).clone(),
        other => panic!("expected a dimension, got {other:?}"),
    }
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|d| d.code.as_str() == code)
}

fn diagnostic_for(outcome: &CommandOutcome, id: u128, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|d| d.code.as_str() == code && d.object == Some(ObjectId(id)))
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn app_with_drawing(drawing: DrawingDatabase) -> Application {
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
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
    app
}

/// One associated radius dimension whose source circle moved/reshaped behind
/// its back (the stored definition still says centre (0,0), radius 5, leader +Y;
/// the circle now says centre (2,0), radius 7). `with_source` false omits the
/// source circle so the rebuild must degrade.
fn stale_radial_app(with_source: bool) -> (Application, SessionState, u128) {
    let source = with_source.then(|| SemanticGeometry::Circle {
        center: point(2.0, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 7.0,
    });
    stale_radial_app_with_source(source)
}

/// The same stale dimension, with an arbitrary source geometry inserted under
/// the associated source id (`None` = source missing).
fn stale_radial_app_with_source(
    source: Option<SemanticGeometry>,
) -> (Application, SessionState, u128) {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let dim_entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(dim_id))
        .cloned()
        .expect("the created dimension");

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    if let Some(geometry) = source {
        b.insert_entity(ent(CIRCLE_ID, geometry, 0)).unwrap();
    }
    b.insert_dim_style(cad_db::DimStyle {
        center_mark: 0.0,
        ..cad_db::DimStyle::standard_metric(DimStyleId(0))
    })
    .unwrap();
    b.insert_entity(dim_entity).unwrap();
    let drawing = b.finish().unwrap();
    let app = app_with_drawing(drawing);
    (app, SessionState::new(DocumentId(1), AppMode::Work), dim_id)
}

#[test]
fn dimregen_rebuilds_a_stale_associated_dimension_in_one_transaction_and_undoes_symmetrically() {
    let (mut app, mut session, dim_id) = stale_radial_app(true);
    let before = stored_dimension(&app, dim_id);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .expect("DIMREGEN");

    assert!(has_diagnostic(&out, "dim.rebuilt"));
    assert!(has_diagnostic(&out, "dim.regen"));
    assert!(diagnostic_for(&out, dim_id, "dim.rebuilt"));
    assert_eq!(
        out.changes.as_ref().expect("change set").changes.len(),
        1,
        "one rebuilt dimension is one entity change"
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(out.objects, vec![ObjectId(dim_id)]);

    let after = stored_dimension(&app, dim_id);
    let (group10, group15, _) = radial_points(&after);
    assert_eq!(
        group10,
        p3(2.0, 0.0, 0.0),
        "the centre follows the current circle centre"
    );
    assert_eq!(
        group15,
        p3(2.0, 7.0, 0.0),
        "the stored +Y leader direction is kept and takes the new radius"
    );
    assert!(approx(after.measurement(), 7.0));
    assert_eq!(after.assoc(), before.assoc(), "the association is kept");
    assert_eq!(after.style_name(), before.style_name());
    assert_eq!(after.text_override(), before.text_override());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_dimension(&app, dim_id),
        before,
        "one undo restores the stale dimension row"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(
        stored_dimension(&app, dim_id),
        after,
        "redo re-applies the rebuilt dimension"
    );
}

#[test]
fn dimregen_clears_only_the_record_when_the_source_is_missing_and_keeps_the_old_geometry() {
    let (mut app, mut session, dim_id) = stale_radial_app(false);
    let before = stored_dimension(&app, dim_id);
    let before_entity = stored_entity(&app, dim_id);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .expect("DIMREGEN");

    assert!(has_diagnostic(&out, "dim.association_lost"));
    assert!(has_diagnostic(&out, "dim.regen"));
    assert!(diagnostic_for(&out, dim_id, "dim.association_lost"));
    let lost = out
        .diagnostics
        .iter()
        .find(|d| d.code == "dim.association_lost")
        .expect("the loss is named");
    assert!(
        lost.message.contains("no longer exists"),
        "the reason is in the message: {}",
        lost.message
    );
    assert_eq!(out.changes.as_ref().expect("change set").changes.len(), 1);
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let after = stored_dimension(&app, dim_id);
    assert!(after.assoc().is_none(), "the association is cleared");
    assert_eq!(
        after.definition(),
        before.definition(),
        "the stored definition is kept verbatim"
    );
    assert_eq!(
        after.display(),
        before.display(),
        "the display is kept verbatim"
    );
    assert_eq!(after.measurement(), before.measurement());
    assert_eq!(after.style_name(), before.style_name());
    let after_entity = stored_entity(&app, dim_id);
    assert_eq!(after_entity.layer, before_entity.layer);
    assert_eq!(after_entity.space, before_entity.space);
    assert_eq!(after_entity.draw_order, before_entity.draw_order);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_dimension(&app, dim_id),
        before,
        "undo restores the association record with the old geometry"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_dimension(&app, dim_id).assoc().is_none());
}

#[test]
fn dimregen_clears_only_the_record_when_the_source_no_longer_yields_a_frame() {
    let (mut app, mut session, dim_id) =
        stale_radial_app_with_source(Some(SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        }));
    let before = stored_dimension(&app, dim_id);
    let revision_before = revision(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .expect("DIMREGEN");

    assert!(has_diagnostic(&out, "dim.association_lost"));
    assert!(diagnostic_for(&out, dim_id, "dim.association_lost"));
    let lost = out
        .diagnostics
        .iter()
        .find(|d| d.code == "dim.association_lost")
        .expect("the loss is named");
    assert!(
        lost.message.contains("not a CIRCLE or ARC"),
        "the reason is in the message: {}",
        lost.message
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    let after = stored_dimension(&app, dim_id);
    assert!(after.assoc().is_none());
    assert_eq!(after.definition(), before.definition());
    assert_eq!(after.display(), before.display());
}

#[test]
fn dimregen_without_associations_and_when_already_current_is_a_named_noop() {
    // No associated dimension in the drawing at all.
    let (mut app, mut session) = radial_app(0.0);
    let revision_before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .expect("DIMREGEN on an empty drawing");
    assert_eq!(out.diagnostics[0].code, "dimregen.none");
    assert!(out.changes.is_none());
    assert!(out.objects.is_empty());
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), 0);

    // One associated dimension that already matches its source.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let before = stored_dimension(&app, dim_id);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .expect("DIMREGEN when already current");
    assert_eq!(out.diagnostics[0].code, "dimregen.unchanged");
    assert!(out.changes.is_none());
    assert!(out.objects.is_empty());
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored_dimension(&app, dim_id), before);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::Points(Vec::new()),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimregen.payload"), "{error}");
}

#[test]
fn dimdisassociate_clears_the_record_keeps_geometry_and_undoes_in_one_step() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let before = stored_dimension(&app, dim_id);
    let before_entity = stored_entity(&app, dim_id);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    select(&mut session, &[dim_id]);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .expect("DIMDISASSOCIATE");

    assert!(has_diagnostic(&out, "dimdisassociate.applied"));
    assert!(diagnostic_for(&out, dim_id, "dimdisassociate.cleared"));
    assert_eq!(out.changes.as_ref().expect("change set").changes.len(), 1);
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let after = stored_dimension(&app, dim_id);
    assert!(after.assoc().is_none(), "the association is cleared");
    assert_eq!(after.definition(), before.definition());
    assert_eq!(after.display(), before.display());
    assert_eq!(after.measurement(), before.measurement());
    assert_eq!(after.style_name(), before.style_name());
    assert_eq!(after.text_override(), before.text_override());
    let after_entity = stored_entity(&app, dim_id);
    assert_eq!(after_entity.layer, before_entity.layer);
    assert_eq!(after_entity.space, before_entity.space);
    assert_eq!(after_entity.draw_order, before_entity.draw_order);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_dimension(&app, dim_id), before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_dimension(&app, dim_id).assoc().is_none());
}

#[test]
fn dimdisassociate_skips_non_associative_dimensions_and_needs_a_dimension_selection() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let associated_id = out.objects[0].0;
    // A typed DIMARC is created non-associatively.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimArc),
        CommandPayload::DimArc(Box::new(DimArcCommand {
            center: point(10.0, 0.0),
            radius: 4.0,
            start_angle: 0.0,
            end_angle: 1.5,
        })),
    )
    .expect("typed DIMARC");
    let plain_id = out.objects[0].0;
    let plain_before = stored_dimension(&app, plain_id);
    assert!(plain_before.assoc().is_none());

    // Empty selection is refused by name and writes nothing.
    session.selection.clear();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimdisassociate.selection"),
        "{error}"
    );
    // A non-dimension selection is refused by name and writes nothing.
    select(&mut session, &[CIRCLE_ID]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimdisassociate.not_dimension"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);

    // Only non-associative dimensions: named no-op, no transaction.
    select(&mut session, &[plain_id]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .expect("DIMDISASSOCIATE with no association");
    assert_eq!(out.diagnostics[0].code, "dimdisassociate.unchanged");
    assert!(has_diagnostic(&out, "dimdisassociate.not_associative"));
    assert!(out.changes.is_none());
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);

    // Mixed selection: only the associated dimension changes; the plain one is
    // untouched and named in the diagnostics.
    select(&mut session, &[associated_id, plain_id]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .expect("DIMDISASSOCIATE mixed selection");
    assert_eq!(out.changes.as_ref().expect("change set").changes.len(), 1);
    assert!(stored_dimension(&app, associated_id).assoc().is_none());
    assert_eq!(stored_dimension(&app, plain_id), plain_before);
    assert!(diagnostic_for(
        &out,
        plain_id,
        "dimdisassociate.not_associative"
    ));
    assert!(diagnostic_for(
        &out,
        associated_id,
        "dimdisassociate.cleared"
    ));
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::Points(Vec::new()),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimdisassociate.payload"),
        "{error}"
    );
}

#[test]
fn dimregen_and_dimdisassociate_are_work_only() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    select(&mut session, &[dim_id]);
    let before = stored_dimension(&app, dim_id);
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    assert!(execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None
    )
    .is_err());
    assert!(execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None
    )
    .is_err());
    session.switch_mode(AppMode::Work).expect("Work");
    assert_eq!(
        stored_dimension(&app, dim_id),
        before,
        "the refused Viewer calls changed nothing"
    );
    assert!(stored_dimension(&app, dim_id).assoc().is_some());
}
