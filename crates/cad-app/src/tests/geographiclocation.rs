//! `GEOGRAPHICLOCATION`: bounded read/write of the stored document georeference
//! (`tables/georeference.json`, `.ymodel` minor 117).
//!
//! Contracts covered here: the bare/REPORT report is read-only; SET writes the
//! whole slot as one revision / one transaction / one undo step and undo/redo
//! are symmetric; RESET clears (and is a named no-op with nothing stored); an
//! identical SET is a named no-op; invalid fields and a stale document are
//! refused with zero writes/history; Viewer reads the report but cannot write.
//! No projection, coordinate transformation or GIS lookup is involved.

use super::*;
use crate::{GeoReferenceSpec, GeographicLocationCommand};
use cad_domain::georeference::{GeoReference, GeoReferenceAxis, GeoReferenceKind};
use cad_domain::TransactionId;

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    option: GeographicLocationCommand,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::GeographicLocation,
            CommandPayload::GeographicLocation(option),
        ),
    )
}

fn report(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::GeographicLocation, CommandPayload::None),
    )
}

fn code(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .first()
        .map_or("", |diagnostic| diagnostic.code.as_str())
}

fn message(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .first()
        .map_or("", |diagnostic| diagnostic.message.as_str())
}

fn invalid_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn full_spec() -> GeoReferenceSpec {
    GeoReferenceSpec {
        crs_name: "S-JTSK / Krovak East North".into(),
        epsg: Some(5514),
        kind: Some(GeoReferenceKind::Projected),
        unit: Some("m".into()),
        axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
        north_degrees: Some(90.0),
        up_direction: Some([0.0, 0.0, 1.0]),
        design_point: Some([1.0, 2.0, 3.0]),
        reference_point: Some([-742_900.0, -1_043_000.0, 0.0]),
        user_scale_factor: Some(2.5),
    }
}

#[test]
fn bare_geographiclocation_is_a_read_only_report() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = report(&mut app, &mut session).expect("report");
    assert_eq!(code(&outcome), "geographiclocation.report");
    assert!(
        message(&outcome).contains("no georeference is stored"),
        "{}",
        message(&outcome)
    );
    assert!(message(&outcome).contains("all fields unset"));
    // The explicit `REPORT` payload gives the same report.
    let explicit = run(&mut app, &mut session, GeographicLocationCommand::Report).expect("report");
    assert_eq!(message(&explicit), message(&outcome));
    assert_eq!(revision(&app), before, "the report writes nothing");
    assert_eq!(undo_depth(&app), 0);
    assert!(drawing(&app).georeference().is_none());
}

#[test]
fn set_writes_one_revision_and_undo_redo_are_symmetric() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let entities = drawing(&app).entity_count();
    let layers: Vec<String> = drawing(&app).layers().map(|row| row.name.clone()).collect();

    let outcome = run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("set");
    assert_eq!(code(&outcome), "geographiclocation.saved");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    // Layers and entities are untouched.
    assert_eq!(drawing(&app).entity_count(), entities);
    assert_eq!(
        drawing(&app)
            .layers()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        layers
    );
    let stored = drawing(&app).georeference().expect("stored");
    assert!(stored.is_georeferenced);
    assert_eq!(
        stored.crs_name.as_deref(),
        Some("S-JTSK / Krovak East North")
    );
    assert_eq!(stored.epsg, Some(5514));
    assert_eq!(stored.kind, Some(GeoReferenceKind::Projected));
    assert_eq!(stored.unit.as_deref(), Some("m"));
    assert_eq!(
        stored.axes,
        Some([GeoReferenceAxis::East, GeoReferenceAxis::North])
    );
    assert_eq!(stored.design_point, [1.0, 2.0, 3.0]);
    assert_eq!(stored.reference_point, [-742_900.0, -1_043_000.0, 0.0]);
    assert!(
        (stored.north_direction[0] - 1.0).abs() < 1e-12 && stored.north_direction[1].abs() < 1e-12,
        "NORTH 90 is (sin 90, cos 90) = +X: {:?}",
        stored.north_direction
    );
    assert_eq!(stored.up_direction, [0.0, 0.0, 1.0]);
    assert_eq!(stored.user_scale_factor, 2.5);
    assert!(
        stored.definition.is_empty(),
        "definition is built at export"
    );
    assert_eq!(stored.wkt, None);
    assert_eq!(stored.horizontal_units, 0, "no unit code is guessed");
    assert_eq!(stored.scale_estimation_method, 1);

    // The report now describes the stored fields.
    let outcome = report(&mut app, &mut session).expect("report");
    let text = message(&outcome);
    for needle in [
        "is_georeferenced=true",
        "kind=projected",
        "crs_name=\"S-JTSK / Krovak East North\"",
        "epsg=5514",
        "unit=\"m\"",
        "axes=[east, north]",
        "datum=not separately modelled",
        "design_point=[1, 2, 3]",
        "reference_point=[-742900, -1043000, 0]",
        "north_direction=[1, 0] (90 deg clockwise from +Y)",
        "up_direction=[0, 0, 1]",
        "user_scale_factor=2.5",
        "definition=not stored",
        "wkt=none",
    ] {
        assert!(text.contains(needle), "{needle}: {text}");
    }

    // Undo restores the empty slot; redo restores the record.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(drawing(&app).georeference(), None);
    assert_eq!(undo_depth(&app), 0);
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert_eq!(drawing(&app).georeference(), Some(stored));
    assert_eq!(undo_depth(&app), 1);
}

#[test]
fn a_second_set_replaces_the_record_and_undo_restores_the_previous_one() {
    let (mut app, mut session) = application_with_document();
    run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("first set");
    let first = drawing(&app).georeference().expect("first record");
    let before = revision(&app);
    let second = GeoReferenceSpec {
        crs_name: "WGS 84".into(),
        epsg: Some(4326),
        kind: Some(GeoReferenceKind::Geographic),
        unit: Some("degree".into()),
        axes: Some([GeoReferenceAxis::North, GeoReferenceAxis::East]),
        north_degrees: None,
        up_direction: None,
        design_point: None,
        reference_point: None,
        user_scale_factor: None,
    };
    run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(second),
    )
    .expect("second set");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 2);
    let stored = drawing(&app).georeference().expect("second record");
    assert_eq!(stored.crs_name.as_deref(), Some("WGS 84"));
    assert_eq!(stored.epsg, Some(4326));
    assert_eq!(stored.kind, Some(GeoReferenceKind::Geographic));
    assert_eq!(stored.north_direction, [0.0, 1.0], "unspecified default");
    assert_eq!(stored.design_point, [0.0, 0.0, 0.0], "whole-record replace");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(drawing(&app).georeference(), Some(first));
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert_eq!(drawing(&app).georeference(), Some(stored));
}

#[test]
fn reset_clears_and_is_a_named_no_op_without_a_stored_record() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, GeographicLocationCommand::Reset)
        .expect("empty reset is a no-op");
    assert_eq!(code(&outcome), "geographiclocation.unchanged");
    assert!(message(&outcome).contains("no georeference is stored"));
    assert_eq!(revision(&app), before, "a no-op writes nothing");
    assert_eq!(undo_depth(&app), 0);

    run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("set");
    let record = drawing(&app).georeference().expect("stored");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, GeographicLocationCommand::Reset).expect("reset");
    assert_eq!(code(&outcome), "geographiclocation.cleared");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 2);
    assert!(drawing(&app).georeference().is_none());

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(drawing(&app).georeference(), Some(record));
}

#[test]
fn an_identical_set_is_a_named_no_op() {
    let (mut app, mut session) = application_with_document();
    run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("set");
    let before = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("same set");
    assert_eq!(code(&outcome), "geographiclocation.unchanged");
    assert!(
        message(&outcome).contains("already holds these values"),
        "{}",
        message(&outcome)
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 1, "no duplicate history step");
}

#[test]
fn viewer_reads_the_report_but_cannot_set_or_reset() {
    let (mut app, mut session) = application_with_document();
    run(
        &mut app,
        &mut session,
        GeographicLocationCommand::Set(full_spec()),
    )
    .expect("set");
    let before = revision(&app);
    let record = drawing(&app).georeference().expect("stored");
    session.switch_mode(AppMode::Viewer).expect("viewer");
    let outcome = report(&mut app, &mut session).expect("Viewer may read");
    assert!(message(&outcome).contains("S-JTSK / Krovak East North"));
    assert!(matches!(
        run(
            &mut app,
            &mut session,
            GeographicLocationCommand::Set(full_spec())
        )
        .unwrap_err(),
        CadError::PermissionDenied
    ));
    assert!(matches!(
        run(&mut app, &mut session, GeographicLocationCommand::Reset).unwrap_err(),
        CadError::PermissionDenied
    ));
    assert_eq!(revision(&app), before, "Viewer writes nothing");
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(drawing(&app).georeference(), Some(record));
}

#[test]
fn invalid_field_values_are_refused_with_zero_writes() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let mut bad_specs: Vec<(GeoReferenceSpec, &str)> = Vec::new();
    let mut blank = full_spec();
    blank.crs_name = "   ".into();
    bad_specs.push((blank, "geographiclocation.crs_name"));
    let mut long_name = full_spec();
    long_name.crs_name = "x".repeat(257);
    bad_specs.push((long_name, "geographiclocation.crs_name"));
    let mut zero_epsg = full_spec();
    zero_epsg.epsg = Some(0);
    bad_specs.push((zero_epsg, "geographiclocation.epsg"));
    let mut blank_unit = full_spec();
    blank_unit.unit = Some("  ".into());
    bad_specs.push((blank_unit, "geographiclocation.unit"));
    let mut long_unit = full_spec();
    long_unit.unit = Some("u".repeat(65));
    bad_specs.push((long_unit, "geographiclocation.unit"));
    let mut zero_scale = full_spec();
    zero_scale.user_scale_factor = Some(0.0);
    bad_specs.push((zero_scale, "geographiclocation.scale"));
    let mut negative_scale = full_spec();
    negative_scale.user_scale_factor = Some(-1.0);
    bad_specs.push((negative_scale, "geographiclocation.scale"));
    let mut nan_scale = full_spec();
    nan_scale.user_scale_factor = Some(f64::NAN);
    bad_specs.push((nan_scale, "geographiclocation.scale"));
    let mut infinite_north = full_spec();
    infinite_north.north_degrees = Some(f64::INFINITY);
    bad_specs.push((infinite_north, "geographiclocation.north"));
    let mut nan_design = full_spec();
    nan_design.design_point = Some([f64::NAN, 0.0, 0.0]);
    bad_specs.push((nan_design, "geographiclocation.design"));
    let mut nan_reference = full_spec();
    nan_reference.reference_point = Some([0.0, f64::INFINITY, 0.0]);
    bad_specs.push((nan_reference, "geographiclocation.reference"));
    let mut nan_up = full_spec();
    nan_up.up_direction = Some([0.0, 0.0, f64::NAN]);
    bad_specs.push((nan_up, "geographiclocation.up"));

    for (spec, marker) in bad_specs {
        let text = invalid_text(
            run(&mut app, &mut session, GeographicLocationCommand::Set(spec)).unwrap_err(),
        );
        assert!(text.starts_with(marker), "{marker}: {text}");
        assert!(text.contains("nothing was written"), "{text}");
        assert_eq!(revision(&app), before, "{marker} wrote the document");
        assert_eq!(undo_depth(&app), 0);
        assert!(drawing(&app).georeference().is_none());
    }
}

#[test]
fn a_foreign_document_is_stale_and_a_wrong_payload_is_refused() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let mut stale = command(
        CommandId::GeographicLocation,
        CommandPayload::GeographicLocation(GeographicLocationCommand::Set(full_spec())),
    );
    stale.document = DocumentId(99);
    assert_eq!(
        app.execute(&mut session, stale).unwrap_err(),
        CadError::StaleResult
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(drawing(&app).georeference().is_none());

    // A foreign payload variant handed to the handler is refused by name.
    let wrong = command(
        CommandId::GeographicLocation,
        CommandPayload::PaintMaterial("x".into()),
    );
    let text = invalid_text(
        app.geographiclocation_command(&mut session, &wrong)
            .unwrap_err(),
    );
    assert!(
        text.contains("GEOGRAPHICLOCATION takes REPORT, RESET, CLEAR or SET"),
        "{text}"
    );
    assert!(text.contains("nothing was written"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app).georeference().is_none());
}

#[test]
fn the_report_describes_a_stored_record_with_definition_and_wkt() {
    let (mut app, mut session) = application_with_document();
    let record = GeoReference {
        is_georeferenced: true,
        kind: Some(GeoReferenceKind::Projected),
        crs_name: Some("S-JTSK / Krovak East North".into()),
        epsg: Some(5514),
        unit: Some("m".into()),
        axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
        wkt: Some("PROJCS[\"S-JTSK / Krovak East North\"]".into()),
        definition: "<Dictionary/>".into(),
        design_point: [-742_925.25, -1_043_020.5, 0.0],
        reference_point: [-742_900.0, -1_043_000.0, 0.0],
        north_direction: [0.0, 1.0],
        up_direction: [0.0, 0.0, 1.0],
        horizontal_unit_scale: 1.0,
        vertical_unit_scale: 1.0,
        horizontal_units: 6,
        vertical_units: 6,
        scale_estimation_method: 1,
        user_scale_factor: 1.0,
        sea_level_correction: false,
        sea_level_elevation: 0.0,
        coordinate_projection_radius: 0.0,
    };
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        std::sync::Arc::make_mut(&mut document.drawing)
            .apply_georeference(
                Some(record.clone()),
                TransactionId(900),
                "seed imported georeference",
            )
            .expect("seed");
    }
    let outcome = report(&mut app, &mut session).expect("report");
    let text = message(&outcome);
    for needle in [
        "horizontal_units=6",
        "vertical_units=6",
        "horizontal_unit_scale=1",
        "vertical_unit_scale=1",
        "definition=stored (13 chars)",
        "wkt=present (36 chars)",
        "north_direction=[0, 1] (0 deg clockwise from +Y)",
        "design_point=[-742925.25, -1043020.5, 0]",
    ] {
        assert!(text.contains(needle), "{needle}: {text}");
    }
}

#[test]
fn a_command_for_an_unopened_document_is_refused_without_writing() {
    let (mut app, _) = application_with_document();
    let mut session = SessionState::new(DocumentId(99), AppMode::Work);
    for payload in [
        CommandPayload::None,
        CommandPayload::GeographicLocation(GeographicLocationCommand::Set(full_spec())),
        CommandPayload::GeographicLocation(GeographicLocationCommand::Reset),
    ] {
        let mut cmd = command(CommandId::GeographicLocation, payload);
        cmd.document = DocumentId(99);
        let text = match app.execute(&mut session, cmd).unwrap_err() {
            CadError::InvalidInput(text) => text,
            other => panic!("expected a named refusal, got {other:?}"),
        };
        assert!(text.contains("document not open"), "{text}");
    }
    // Nothing was created for the foreign id, and the open document is unchanged.
    assert!(app.workspace.documents.get(&DocumentId(99)).is_none());
    assert!(drawing(&app).georeference().is_none());
}
