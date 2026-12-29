//! Round-3 read-only MEP reports: `CHECKSYSTEMS` and `SYSTEMBROWSER`.
//!
//! Both commands only read the document's BIM elements: every test asserts the
//! revision, entity count and undo depth stay untouched. Straight runs are
//! built through the real `DUCT` / `PIPE` / `CONDUIT` commands against the
//! fake extrude modeler, so the endpoints and psets are the ones the commands
//! actually wrote.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{assert_refusal, drawing, entity_count, execute, p, undo_depth};
use super::extrude_profile::{app_with, with_modeler};
use super::*;

fn duct(start: Point3, end: Point3, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Duct(DuctInput {
        start,
        end,
        width: 0.4,
        height: 0.2,
        name: Some(name.to_string()),
    }))
}

fn pipe(start: Point3, end: Point3, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Pipe(PipeInput {
        start,
        end,
        diameter: 0.2,
        name: Some(name.to_string()),
    }))
}

fn conduit(start: Point3, end: Point3, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Conduit(PipeInput {
        start,
        end,
        diameter: 0.1,
        name: Some(name.to_string()),
    }))
}

fn equipment(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::MechanicalEquipment(EquipmentInput {
        center: p(10.0, 0.0, 0.0),
        width: 1.0,
        depth: 1.0,
        height: 1.0,
        name: Some(name.to_string()),
    }))
}

fn wall(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Wall(WallInput {
        start: p(20.0, 0.0, 0.0),
        end: p(24.0, 0.0, 0.0),
        thickness: 0.2,
        height: 3.0,
        name: Some(name.to_string()),
    }))
}

fn assert_read_only(app: &Application, revision: Revision, entities: usize, undo: usize) {
    assert_eq!(drawing(app).revision(), revision, "read-only command");
    assert_eq!(entity_count(app), entities, "read-only command");
    assert_eq!(undo_depth(app), undo, "read-only command");
}

#[test]
fn checksystems_connects_shared_endpoints_and_reports_open_ends() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    for (id, payload) in [
        (
            CommandId::Duct,
            duct(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), "D1"),
        ),
        (
            CommandId::Duct,
            duct(p(2.0, 0.0, 0.0), p(4.0, 0.0, 0.0), "D2"),
        ),
        (
            CommandId::Pipe,
            pipe(p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), "P1"),
        ),
        (CommandId::MechanicalEquipment, equipment("AHU 1")),
    ] {
        execute(&mut app, &mut session, id, payload).expect("MEP element");
    }
    let revision = drawing(&app).revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CheckSystems,
        CommandPayload::None,
    )
    .expect("CHECKSYSTEMS");
    assert_read_only(&app, revision, entities, undo);
    assert_eq!(outcome.objects.len(), 3, "the three checked runs");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "checksystems.report",
            "checksystems.open_ends",
            "checksystems.unchecked"
        ]
    );
    let report = &outcome.diagnostics[0].message;
    assert!(report.contains("3 run(s) checked"), "{report}");
    assert!(report.contains("2 connected system(s)"), "{report}");
    assert!(report.contains("4 open end(s)"), "{report}");
    assert!(report.contains("1 isolated run(s)"), "{report}");
    assert!(report.contains("1 MEP element(s) not checked"), "{report}");
    assert!(
        report.contains("duct: 2 run(s), 1 system(s), 2 open end(s), 0 isolated"),
        "{report}"
    );
    assert!(
        report.contains("pipe: 1 run(s), 1 system(s), 2 open end(s), 1 isolated"),
        "{report}"
    );
    let open = &outcome.diagnostics[1].message;
    assert!(open.contains("4 open end(s)"), "{open}");
    assert!(open.contains("duct `D1` start (0, 0, 0)"), "{open}");
    assert!(open.contains("duct `D2` end (4, 0, 0)"), "{open}");
    assert!(open.contains("pipe `P1` start (0, 0, 0)"), "{open}");
    let unchecked = &outcome.diagnostics[2].message;
    assert!(unchecked.contains("1 MEP element(s)"), "{unchecked}");
}

#[test]
fn checksystems_connects_only_runs_of_the_same_category() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    // A duct end and a pipe start share a point; they must not be connected.
    execute(
        &mut app,
        &mut session,
        CommandId::Duct,
        duct(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), "D1"),
    )
    .expect("DUCT");
    execute(
        &mut app,
        &mut session,
        CommandId::Pipe,
        pipe(p(2.0, 0.0, 0.0), p(4.0, 0.0, 0.0), "P1"),
    )
    .expect("PIPE");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CheckSystems,
        CommandPayload::None,
    )
    .expect("CHECKSYSTEMS");
    let report = &outcome.diagnostics[0].message;
    assert!(report.contains("2 connected system(s)"), "{report}");
    assert!(report.contains("4 open end(s)"), "{report}");
    assert!(report.contains("2 isolated"), "{report}");
}

#[test]
fn checksystems_treats_a_closed_loop_as_closed_and_an_open_document_as_empty() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    for (start, end, name) in [
        (p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), "C1"),
        (p(2.0, 0.0, 0.0), p(2.0, 2.0, 0.0), "C2"),
        (p(2.0, 2.0, 0.0), p(0.0, 0.0, 0.0), "C3"),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::Conduit,
            conduit(start, end, name),
        )
        .expect("CONDUIT");
    }
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CheckSystems,
        CommandPayload::None,
    )
    .expect("CHECKSYSTEMS");
    let report = &outcome.diagnostics[0].message;
    assert!(report.contains("3 run(s) checked"), "{report}");
    assert!(report.contains("1 connected system(s)"), "{report}");
    assert!(report.contains("0 open end(s)"), "{report}");
    assert!(report.contains("0 isolated"), "{report}");
    assert!(outcome
        .diagnostics
        .iter()
        .all(|row| row.code != "checksystems.open_ends"));

    let (mut app, mut session) = app_with(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CheckSystems,
        CommandPayload::None,
    )
    .expect("empty CHECKSYSTEMS");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "checksystems.report");
    assert!(outcome.diagnostics[0]
        .message
        .contains("no straight run with declared start/end coordinates"));
    assert!(outcome.objects.is_empty());
}

#[test]
fn systembrowser_groups_mep_elements_by_discipline_and_ignores_others() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    for (id, payload) in [
        (
            CommandId::Duct,
            duct(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), "D1"),
        ),
        (
            CommandId::Duct,
            duct(p(2.0, 0.0, 0.0), p(4.0, 0.0, 4.0), "D2"),
        ),
        (
            CommandId::Pipe,
            pipe(p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), "P1"),
        ),
        (
            CommandId::Conduit,
            conduit(p(0.0, 2.0, 0.0), p(3.0, 2.0, 0.0), "C1"),
        ),
        (CommandId::MechanicalEquipment, equipment("AHU 1")),
        (CommandId::Wall, wall("Wall 1")),
    ] {
        execute(&mut app, &mut session, id, payload).expect("element");
    }
    let revision = drawing(&app).revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SystemBrowser,
        CommandPayload::None,
    )
    .expect("SYSTEMBROWSER");
    assert_read_only(&app, revision, entities, undo);
    assert_eq!(outcome.objects.len(), 5, "all MEP elements, not the wall");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "systembrowser.discipline",
            "systembrowser.discipline",
            "systembrowser.discipline",
            "systembrowser.report"
        ]
    );
    let mechanical = &outcome.diagnostics[0].message;
    assert!(
        mechanical.starts_with("SYSTEMBROWSER Mechanical:"),
        "{mechanical}"
    );
    assert!(mechanical.contains("duct (2): D1, D2"), "{mechanical}");
    assert!(
        mechanical.contains("mechanical_equipment (1): AHU 1"),
        "{mechanical}"
    );
    let plumbing = &outcome.diagnostics[1].message;
    assert!(
        plumbing.starts_with("SYSTEMBROWSER Plumbing:"),
        "{plumbing}"
    );
    assert!(plumbing.contains("pipe (1): P1"), "{plumbing}");
    let electrical = &outcome.diagnostics[2].message;
    assert!(
        electrical.starts_with("SYSTEMBROWSER Electrical:"),
        "{electrical}"
    );
    assert!(electrical.contains("conduit (1): C1"), "{electrical}");
    let report = &outcome.diagnostics[3].message;
    assert!(report.contains("5 MEP element(s)"), "{report}");
    assert!(report.contains("4 system group(s)"), "{report}");
    assert!(report.contains("1 other BIM element(s)"), "{report}");

    let (mut app, mut session) = app_with(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SystemBrowser,
        CommandPayload::None,
    )
    .expect("empty SYSTEMBROWSER");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "systembrowser.empty");
    assert!(outcome.diagnostics[0]
        .message
        .contains("no MEP elements in this document"));
}

#[test]
fn the_reports_refuse_a_non_empty_payload_without_writing() {
    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::CheckSystems,
        plate_payload_for_refusal(),
        "checksystems.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::SystemBrowser,
        plate_payload_for_refusal(),
        "systembrowser.payload",
    );
}

fn plate_payload_for_refusal() -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Plate(PlateInput {
        first: p(0.0, 0.0, 0.0),
        second: p(2.0, 1.0, 0.0),
        thickness: 0.25,
        name: None,
    }))
}
