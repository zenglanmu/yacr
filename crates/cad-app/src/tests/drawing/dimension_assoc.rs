//! Bounded associative dimensions (R58): creation records the source, and
//! MOVE / STRETCH / GRIPSTRETCH / ERASE rebuild or degrade the dimension in the
//! same transaction and one undo step, with redo symmetric.
//!
//! Pinned contracts:
//!
//! * `DIMRADIUS`/`DIMDIAMETER` on a picked CIRCLE/ARC, `DIMARC` on a selected
//!   ARC and `DIMJOGGED` on a selected CIRCLE/ARC record the source association;
//!   the typed / explicit point forms stay non-associative;
//! * moving the source circle by MOVE (and its centre by STRETCH), changing its
//!   radius by a quadrant GRIP and stretching an arc endpoint rebuild the
//!   dimension in the **same transaction** (two changes, one revision, one undo
//!   step) with the named `dim.rebuilt` diagnostic, keeping style, layer, text
//!   override and the association record;
//! * erasing the source clears only the association record (geometry/text kept)
//!   and reports `dim.association_lost` with the reason; undo restores both rows;
//! * a non-associative dimension is never touched by a source edit;
//! * `DIMREASSOCIATE` attaches a record to one selected dimension and re-anchors
//!   it to one selected CIRCLE/ARC, keeping its text override.

#![allow(unused_imports, unused_macros)]
use super::dimension_radial::{
    approx, dimension, radial_app, radial_payload, radial_points, ARC_ID, CIRCLE_ID, LINE_ID,
};
use super::*;
use crate::grips::{GripId, GripKind};
use crate::GripStretchCommand;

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

fn window(a: Point3, b: Point3) -> [[f64; 2]; 2] {
    let vp = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    let size = vp.logical_size;
    let to_logical = |world: Point3| {
        vp.camera
            .world_to_screen(world, size)
            .expect("finite world point")
    };
    [to_logical(a), to_logical(b)]
}

fn grip_payload(entity: u128, kind: GripKind, to: Point3) -> CommandPayload {
    CommandPayload::GripStretch(Box::new(GripStretchCommand {
        id: GripId {
            entity: EntityId(entity),
            kind,
            index: 0,
        },
        to,
        others: Vec::new(),
    }))
}

#[test]
fn dimradius_records_its_circle_source_and_move_rebuilds_in_one_transaction() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let before = dimension(&app, out.objects[0]);
    assert_eq!(
        before.assoc(),
        Some(&DimensionAssociativity::new(
            EntityId(CIRCLE_ID),
            DimensionAssocAnchor::CenterRadius
        )),
        "an entity-picked radius dimension records its source circle"
    );
    let undo_before = undo_depth(&app);
    let revision_before = revision(&app);

    let moved = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(CIRCLE_ID)],
            delta: p3(2.0, 3.0, 0.0),
        },
    )
    .expect("MOVE circle");

    assert!(has_diagnostic(&moved, "dim.rebuilt"));
    assert!(!has_diagnostic(&moved, "dim.association_lost"));
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        2,
        "the circle and the dependent dimension are one transaction"
    );
    assert_eq!(revision(&app).0, revision_before.0 + 1);
    assert_eq!(undo_depth(&app), undo_before + 1);

    let after = stored_dimension(&app, dim_id);
    let (group10, group15, _) = radial_points(&after);
    assert_eq!(group10, p3(2.0, 3.0, 0.0), "the centre follows the circle");
    assert_eq!(
        group15,
        p3(2.0, 8.0, 0.0),
        "the leader keeps its +Y direction and takes the circle radius"
    );
    assert!(approx(after.measurement(), 5.0));
    assert_eq!(after.assoc(), before.assoc(), "association is kept");
    assert_eq!(after.style_name(), before.style_name());
    assert_eq!(after.text_override(), before.text_override());
    assert_eq!(after.definition().normal, before.definition().normal);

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
        "one undo restores the circle and the rebuilt dimension together"
    );
    match stored_entity(&app, CIRCLE_ID).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(0.0, 0.0, 0.0)),
        other => panic!("expected the restored circle, got {other:?}"),
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_dimension(&app, dim_id), after);
    match stored_entity(&app, CIRCLE_ID).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(2.0, 3.0, 0.0)),
        other => panic!("expected the redone circle, got {other:?}"),
    }
}

#[test]
fn a_circle_quadrant_grip_rebuilds_an_associated_diameter_dimension() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimDiameter,
        radial_payload(CIRCLE_ID, point(6.0, 0.0)),
    )
    .expect("DIMDIAMETER");
    let dim_id = out.objects[0].0;
    let before = dimension(&app, out.objects[0]);
    assert_eq!(
        before.assoc().map(|a| a.anchor()),
        Some(DimensionAssocAnchor::CenterRadius)
    );
    assert_eq!(
        before.assoc().map(|a| a.source()),
        Some(EntityId(CIRCLE_ID))
    );
    let (group10, group15, _) = radial_points(&before);
    assert_eq!(group10, p3(-5.0, 0.0, 0.0));
    assert_eq!(group15, p3(5.0, 0.0, 0.0));
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(CIRCLE_ID, GripKind::Quadrant, p3(8.0, 0.0, 0.0)),
    )
    .expect("GRIPSTRETCH quadrant");

    assert_eq!(undo_depth(&app), undo_before + 1);
    assert!(has_diagnostic(&outcome, "dim.rebuilt"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the circle radius and the dependent dimension are one transaction"
    );
    let after = stored_dimension(&app, dim_id);
    let (group10, group15, _) = radial_points(&after);
    assert_eq!(group10, p3(-8.0, 0.0, 0.0));
    assert_eq!(group15, p3(8.0, 0.0, 0.0));
    assert!(approx(after.measurement(), 16.0));
    assert_eq!(after.assoc(), before.assoc());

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
    assert_eq!(stored_dimension(&app, dim_id), after);
}

#[test]
fn dimarc_on_a_selected_arc_rebuilds_when_the_arc_endpoint_is_stretched() {
    let (mut app, mut session) = radial_app(0.0);
    select(&mut session, &[ARC_ID]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimArc),
        CommandPayload::None,
    )
    .expect("DIMARC on the selected arc");
    let dim_id = out.objects[0].0;
    let before = dimension(&app, out.objects[0]);
    assert_eq!(
        before.assoc(),
        Some(&DimensionAssociativity::new(
            EntityId(ARC_ID),
            DimensionAssocAnchor::CenterRadiusAngles
        ))
    );

    // The arc runs centre (10,0), radius 4, start 0, sweep 1.5; the start point
    // is (14,0). Stretch that endpoint up by (0,2).
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: window(p3(13.0, -1.0, 0.0), p3(15.0, 1.0, 0.0)),
            base: p3(14.0, 0.0, 0.0),
            delta: p3(0.0, 2.0, 0.0),
        },
    )
    .expect("STRETCH arc endpoint");

    assert!(has_diagnostic(&outcome, "dim.rebuilt"));
    let SemanticGeometry::Arc { start, sweep, .. } = stored_entity(&app, ARC_ID).geometry else {
        panic!("expected the stretched arc");
    };
    assert!(start > 0.0, "the start angle moved: {start}");
    let after = stored_dimension(&app, dim_id);
    match after.kind() {
        DimensionKind::ArcLength {
            radius,
            start_angle,
            end_angle,
            ..
        } => {
            assert!(approx(radius, 4.0));
            assert!(approx(start_angle, start), "{start_angle} vs {start}");
            assert!(approx(end_angle, start + sweep), "{end_angle}");
        }
        other => panic!("expected arc length, got {other:?}"),
    }
    assert!(
        approx(after.measurement(), 4.0 * sweep),
        "{}",
        after.measurement()
    );
    assert_eq!(after.assoc(), before.assoc());
    assert_eq!(after.style_name(), before.style_name());

    // Undo restores the arc and the dimension together; redo reapplies both.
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
    assert_eq!(stored_dimension(&app, dim_id), after);
}

#[test]
fn stretching_an_enclosed_circle_rebuilds_the_radius_dimension_and_erase_loses_the_association() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let _before = dimension(&app, out.objects[0]);

    // The crossing window hits the circle's curve and encloses its centre:
    // STRETCH moves the circle as a whole. The window also crosses the
    // dimension's leader, but an associated dimension whose source is edited in
    // the same STRETCH is not stretched point-by-point — the shared write path
    // rebuilds it from the post-stretch circle in the same transaction.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: window(p3(-1.0, -6.0, 0.0), p3(1.0, 6.0, 0.0)),
            base: p3(0.0, 0.0, 0.0),
            delta: p3(3.0, 0.0, 0.0),
        },
    )
    .expect("STRETCH circle");
    assert!(has_diagnostic(&outcome, "dim.rebuilt"));
    let stretched = stored_dimension(&app, dim_id);
    let (group10, group15, _) = radial_points(&stretched);
    assert_eq!(group10, p3(3.0, 0.0, 0.0));
    assert_eq!(group15, p3(3.0, 5.0, 0.0));

    // ERASE the source: only the association record is cleared; the stored
    // dimension geometry and text stay verbatim and the loss is named.
    select(&mut session, &[CIRCLE_ID]);
    let erased = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE circle");
    let lost = erased
        .diagnostics
        .iter()
        .find(|d| d.code == "dim.association_lost")
        .expect("the loss is named");
    assert!(
        lost.message.contains("no longer exists"),
        "the reason is in the message: {}",
        lost.message
    );
    assert_eq!(
        erased.changes.as_ref().expect("change set").changes.len(),
        2,
        "the erased circle and the cleared association are one transaction"
    );
    let after = stored_dimension(&app, dim_id);
    assert!(after.assoc().is_none(), "the association is cleared");
    assert_eq!(
        after.definition(),
        stretched.definition(),
        "the stored definition is kept verbatim"
    );
    assert_eq!(
        after.display(),
        stretched.display(),
        "the display is kept verbatim"
    );
    assert_eq!(after.measurement(), stretched.measurement());

    // Undo restores the source and the association record together.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_dimension(&app, dim_id), stretched);
    match stored_entity(&app, CIRCLE_ID).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(3.0, 0.0, 0.0)),
        other => panic!("expected the restored circle, got {other:?}"),
    }
    assert_eq!(
        stored_dimension(&app, dim_id).assoc(),
        stretched.assoc(),
        "undo restores the association record together with the source"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_dimension(&app, dim_id).assoc().is_none());
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(CIRCLE_ID))
            .is_none(),
        "redo re-erases the source"
    );
}

#[test]
fn a_non_associative_typed_dimension_is_never_rebuilt_by_a_source_edit() {
    let (mut app, mut session) = radial_app(0.0);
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
    let dim_id = out.objects[0].0;
    let before = dimension(&app, out.objects[0]);
    assert!(
        before.assoc().is_none(),
        "the typed payload form stays non-associative"
    );

    let moved = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(ARC_ID)],
            delta: p3(1.0, 1.0, 0.0),
        },
    )
    .expect("MOVE arc");
    assert!(!has_diagnostic(&moved, "dim.rebuilt"));
    assert!(!has_diagnostic(&moved, "dim.association_lost"));
    assert_eq!(
        moved.changes.as_ref().expect("change set").changes.len(),
        1,
        "only the arc moved"
    );
    assert_eq!(
        stored_dimension(&app, dim_id),
        before,
        "a non-associative dimension is untouched"
    );
}

#[test]
fn dimjogged_on_a_selected_circle_is_associative_and_follows_a_move() {
    let (mut app, mut session) = radial_app(0.0);
    select(&mut session, &[CIRCLE_ID]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimJogged),
        CommandPayload::DimJogged(Box::new(DimJoggedCommand {
            definition: None,
            chord: None,
            override_center: point(12.0, 0.0),
            jog_point: point(8.0, 0.0),
            jog_angle: std::f64::consts::FRAC_PI_4,
        })),
    )
    .expect("DIMJOGGED on the selected circle");
    let dim_id = out.objects[0].0;
    let before = dimension(&app, out.objects[0]);
    assert_eq!(
        before.assoc(),
        Some(&DimensionAssociativity::new(
            EntityId(CIRCLE_ID),
            DimensionAssocAnchor::CenterRadiusChord
        ))
    );

    let moved = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(CIRCLE_ID)],
            delta: p3(2.0, 3.0, 0.0),
        },
    )
    .expect("MOVE circle");
    assert!(has_diagnostic(&moved, "dim.rebuilt"));
    let after = stored_dimension(&app, dim_id);
    match &after.definition().points {
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => {
            assert_eq!(*definition, p3(2.0, 3.0, 0.0));
            assert_eq!(*chord, p3(7.0, 3.0, 0.0));
            assert_eq!(*override_center, p3(14.0, 3.0, 0.0));
            assert_eq!(*jog, p3(10.0, 3.0, 0.0));
        }
        other => panic!("expected large-radial points, got {other:?}"),
    }
    assert!(approx(after.measurement(), 5.0));
    assert_eq!(after.assoc(), before.assoc());
}

#[test]
fn dimreassociate_attaches_one_dimension_to_one_source_and_keeps_its_text_override() {
    let (mut app, mut session) = radial_app(0.0);
    // An explicit DIMJOGGED is non-associative (definition (0,0), chord (0,10),
    // override centre (20,0), jog (10,5)).
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimJogged),
        CommandPayload::DimJogged(Box::new(DimJoggedCommand {
            definition: Some(point(0.0, 0.0)),
            chord: Some(point(0.0, 10.0)),
            override_center: point(20.0, 0.0),
            jog_point: point(10.0, 5.0),
            jog_angle: 0.0,
        })),
    )
    .expect("explicit DIMJOGGED");
    let dim_id = out.objects[0].0;
    assert!(dimension(&app, out.objects[0]).assoc().is_none());

    // A text override on the dimension stays through the re-association.
    select(&mut session, &[dim_id]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimEdit,
        CommandPayload::Dimension(Box::new(DimensionBatchPayload::Edit(DimEditCommand::Text(
            "OVR".into(),
        )))),
    )
    .expect("DIMEDIT TEXT");
    assert_eq!(
        stored_dimension(&app, dim_id).text_override(),
        Some("OVR"),
        "the override is stored"
    );

    // One dimension + one source: the association is attached and the dimension
    // is rebuilt from circle 1 (centre (0,0), radius 5).
    select(&mut session, &[dim_id, CIRCLE_ID]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect("DIMREASSOCIATE");
    assert!(has_diagnostic(&outcome, "dimreassociate.applied"));
    assert!(has_diagnostic(&outcome, "dimreassociate.associated"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        1
    );
    let after = stored_dimension(&app, dim_id);
    assert_eq!(
        after.assoc(),
        Some(&DimensionAssociativity::new(
            EntityId(CIRCLE_ID),
            DimensionAssocAnchor::CenterRadiusChord
        ))
    );
    assert!(
        approx(after.measurement(), 5.0),
        "rebuilt from the circle radius: {}",
        after.measurement()
    );
    assert_eq!(
        after.text_override(),
        Some("OVR"),
        "the text override is kept"
    );

    // The same selection again is a no-op with no transaction.
    let unchanged = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect("DIMREASSOCIATE again");
    assert!(has_diagnostic(&unchanged, "dimreassociate.unchanged"));
    assert!(unchanged.changes.is_none());

    // MOVE of the circle now rebuilds the re-associated dimension.
    let moved = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(CIRCLE_ID)],
            delta: p3(1.0, 0.0, 0.0),
        },
    )
    .expect("MOVE circle");
    assert!(has_diagnostic(&moved, "dim.rebuilt"));
    let after_move = stored_dimension(&app, dim_id);
    match &after_move.definition().points {
        DimensionPoints::LargeRadial { definition, .. } => {
            assert_eq!(*definition, p3(1.0, 0.0, 0.0));
        }
        other => panic!("expected large-radial points, got {other:?}"),
    }
}

#[test]
fn dimreassociate_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    let before_dimension = stored_dimension(&app, dim_id);

    // A payload is refused before anything is read.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::Points(vec![point(1.0, 2.0)]),
    )
    .expect_err("payload refused");
    assert!(
        format!("{error}").contains("DIMREASSOCIATE needs no payload"),
        "{error}"
    );

    // Only one reference selected.
    select(&mut session, &[dim_id]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect_err("needs one dimension and one source");
    assert!(
        format!("{error}").contains("dimreassociate.selection"),
        "{error}"
    );

    // Two sources, no dimension.
    select(&mut session, &[CIRCLE_ID, ARC_ID]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect_err("one dimension and one source");
    assert!(
        format!("{error}").contains("dimreassociate.selection"),
        "{error}"
    );

    // A LINE is not a source.
    select(&mut session, &[dim_id, LINE_ID]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect_err("a line is not a circle/arc source");
    assert!(
        format!("{error}").contains("dimreassociate.selection"),
        "{error}"
    );

    // An arc-length dimension needs an ARC source, not a CIRCLE.
    select(&mut session, &[ARC_ID]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimArc),
        CommandPayload::None,
    )
    .expect("DIMARC");
    let arc_dim_id = out.objects[0].0;
    let before_arc_dim = stored_dimension(&app, arc_dim_id);
    let revision_after_dimarc = revision(&app);
    select(&mut session, &[arc_dim_id, CIRCLE_ID]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect_err("arc-length needs an arc source");
    assert!(
        format!("{error}").contains("dimreassociate.rebuild"),
        "{error}"
    );

    assert_eq!(
        revision(&app),
        revision_after_dimarc,
        "the refusals write nothing"
    );
    assert_eq!(stored_dimension(&app, arc_dim_id), before_arc_dim);
    // The radius dimension keeps being associated with the circle it was created from.
    select(&mut session, &[dim_id, CIRCLE_ID]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimReassociate),
        CommandPayload::None,
    )
    .expect("re-associating to the same source is a named no-op");
    assert!(has_diagnostic(&outcome, "dimreassociate.unchanged"));
    assert_eq!(stored_dimension(&app, dim_id), before_dimension);
}
