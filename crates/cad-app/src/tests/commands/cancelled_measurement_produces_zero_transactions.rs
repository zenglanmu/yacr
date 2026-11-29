#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn cancelled_measurement_produces_zero_transactions() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::MeasureTool(MeasurementToolKind::Angle),
        ),
    )
    .unwrap();
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::Points(vec![point(1.0, 0.0)]),
        ),
    )
    .unwrap();
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::CancelMeasurement, CommandPayload::None),
        )
        .unwrap();
    assert!(outcome.changes.is_none());
    assert!(matches!(session.tool, ToolState::Idle));
    assert!(session.measurement_preview().is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before
    );
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn confirm_before_enough_points_is_rejected_without_changes() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::MeasureTool(MeasurementToolKind::Area),
        ),
    )
    .unwrap();
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
        ),
    )
    .unwrap();
    assert!(matches!(
        app.execute(
            &mut session,
            command(CommandId::ConfirmMeasurement, CommandPayload::None),
        ),
        Err(CadError::InvalidInput(_))
    ));
    // The in-progress tool and its captured point survive the rejection.
    assert_eq!(
        session.measurement_preview().map(|p| p.points.len()),
        Some(1)
    );
}
#[test]
pub(crate) fn undo_to_empty_still_allows_redo_and_refresh_is_pure() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(
            CommandId::CreateLine,
            CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 0.0)]),
        ),
    )
    .unwrap();
    assert_eq!(
        app.history_availability(&DocumentId(1)),
        HistoryAvailability {
            can_undo: true,
            can_redo: false
        }
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    // Undo to empty: undo disabled, but redo must stay available (U11).
    let availability = app.history_availability(&DocumentId(1));
    assert!(!availability.can_undo);
    assert!(availability.can_redo);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(app.can_redo(&DocumentId(1)));

    // A pure refresh repeats the same snapshot and changes nothing.
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    assert_eq!(
        app.history_availability(&DocumentId(1)),
        app.history_availability(&DocumentId(1))
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        entity_count
    );

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .unwrap();
    let availability = app.history_availability(&DocumentId(1));
    assert!(availability.can_undo);
    assert!(!availability.can_redo);
}
#[test]
pub(crate) fn the_protractor_captures_vertex_first_and_measures_the_angle_at_it() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::MeasureTool(MeasurementToolKind::Protractor),
        ),
    )
    .unwrap();
    // SketchUp's order: the vertex first, then one point on each ray.
    app.execute(
        &mut session,
        command(
            CommandId::Measure,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
        ),
    )
    .unwrap();
    let preview = session.measurement_preview().expect("preview");
    assert_eq!(preview.kind, MeasurementToolKind::Protractor);
    assert_eq!(
        preview.status_line(),
        "protractor: pick a point on the first ray"
    );
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Measure,
                CommandPayload::Points(vec![point(1.0, 0.0), point(0.0, 1.0)]),
            ),
        )
        .unwrap();
    let record = outcome.measurement.expect("auto-completed record");
    assert_eq!(record.algorithm, MeasurementAlgorithm::Angle3Points);
    // `Angle3Points` records degrees (the display formatter takes them as-is).
    assert!(
        (record.value - 90.0).abs() < 1e-9,
        "a right angle at the vertex: {}",
        record.value
    );
    // The engine measures at its second point, so the record's inputs are the
    // adapted order (ray, vertex, ray); the capture order is preserved only for
    // display.
    assert_eq!(record.inputs[1], point(0.0, 0.0));
    assert!(matches!(session.tool, ToolState::Idle));
}
