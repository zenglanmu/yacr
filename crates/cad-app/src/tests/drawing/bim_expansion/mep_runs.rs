//! MEP straight-run contracts, split out to keep the test file inside the limit.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
fn duct_and_cable_tray_create_rectangular_runs() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let duct = execute(
        &mut app,
        &mut session,
        CommandId::Duct,
        CommandPayload::Architecture(ArchCommand::Duct(DuctInput {
            start: p(0.0, 0.0, 1.0),
            end: p(3.0, 4.0, 1.0),
            width: 0.5,
            height: 0.3,
            name: None,
        })),
    )
    .expect("DUCT");
    let tray = execute(
        &mut app,
        &mut session,
        CommandId::CableTray,
        CommandPayload::Architecture(ArchCommand::CableTray(DuctInput {
            start: p(0.0, 0.0, 1.0),
            end: p(0.0, 5.0, 1.0),
            width: 0.2,
            height: 0.1,
            name: Some("Tray A".into()),
        })),
    )
    .expect("CABLETRAY");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    let duct_id = EntityId(duct.objects[0].0);
    let tray_id = EntityId(tray.objects[0].0);
    assert_body_row(&app, duct_id);
    assert_body_row(&app, tray_id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].curves, 4);
        assert_eq!(calls[0].distance, 5.0);
        assert!((calls[0].direction.x - 0.6).abs() < 1e-12);
        assert!((calls[0].direction.y - 0.8).abs() < 1e-12);
        assert_eq!(calls[1].curves, 4);
        assert_eq!(calls[1].distance, 5.0);
        assert_eq!(calls[1].direction, p(0.0, 1.0, 0.0));
    }
    let element = drawing(&app).bim_element(duct_id).expect("duct identity");
    assert_native_element(element, "duct", "Duct 1");
    assert!((real_in(element, "Dimensions", "Length") - 5.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Width") - 0.5).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 0.3).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Volume") - 0.75).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "duct");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Duct 1");
    assert!((real_in(element, "Identity Data", "StartZ") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "EndX") - 3.0).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "EndY") - 4.0).abs() < 1e-12);
    let tray_element = drawing(&app).bim_element(tray_id).expect("tray identity");
    assert_native_element(tray_element, "cable_tray", "Tray A");
    assert!((real_in(tray_element, "Dimensions", "Volume") - 0.1).abs() < 1e-12);
    assert_eq!(
        text_in(tray_element, "Identity Data", "Category"),
        "cable_tray"
    );
}

#[test]
fn pipe_and_conduit_create_circular_section_runs() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let pipe = execute(
        &mut app,
        &mut session,
        CommandId::Pipe,
        CommandPayload::Architecture(ArchCommand::Pipe(PipeInput {
            start: p(0.0, 0.0, 0.0),
            end: p(0.0, 0.0, 4.0),
            diameter: 0.5,
            name: None,
        })),
    )
    .expect("PIPE");
    let conduit = execute(
        &mut app,
        &mut session,
        CommandId::Conduit,
        CommandPayload::Architecture(ArchCommand::Conduit(PipeInput {
            start: p(0.0, 0.0, 0.0),
            end: p(3.0, 4.0, 0.0),
            diameter: 0.2,
            name: Some("Conduit A".into()),
        })),
    )
    .expect("CONDUIT");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    let pipe_id = EntityId(pipe.objects[0].0);
    let conduit_id = EntityId(conduit.objects[0].0);
    assert_body_row(&app, pipe_id);
    assert_body_row(&app, conduit_id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].curves, 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].distance, 4.0);
        let BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        } = &calls[0].profile[0]
        else {
            panic!("pipe profile must be one circle");
        };
        assert_eq!(*center, p(0.0, 0.0, 0.0));
        assert_eq!(*normal, p(0.0, 0.0, 1.0));
        assert!((*radius - 0.25).abs() < 1e-12);
        let u_len = (u_dir.x * u_dir.x + u_dir.y * u_dir.y + u_dir.z * u_dir.z).sqrt();
        assert!((u_len - 1.0).abs() < 1e-12);
        assert!((u_dir.x * normal.x + u_dir.y * normal.y + u_dir.z * normal.z).abs() < 1e-12);

        assert_eq!(calls[1].curves, 1);
        assert_eq!(calls[1].distance, 5.0);
        let BrepCurve::Circle {
            normal,
            u_dir,
            radius,
            ..
        } = &calls[1].profile[0]
        else {
            panic!("conduit profile must be one circle");
        };
        assert!((normal.x - 0.6).abs() < 1e-12 && (normal.y - 0.8).abs() < 1e-12);
        assert!((*radius - 0.1).abs() < 1e-12);
        let u_len = (u_dir.x * u_dir.x + u_dir.y * u_dir.y + u_dir.z * u_dir.z).sqrt();
        assert!((u_len - 1.0).abs() < 1e-12);
        assert!((u_dir.x * normal.x + u_dir.y * normal.y + u_dir.z * normal.z).abs() < 1e-12);
    }
    let element = drawing(&app).bim_element(pipe_id).expect("pipe identity");
    assert_native_element(element, "pipe", "Pipe 1");
    assert!((real_in(element, "Dimensions", "Length") - 4.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Diameter") - 0.5).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Radius") - 0.25).abs() < 1e-12);
    let expected_pipe = std::f64::consts::PI * 0.25 * 0.25 * 4.0;
    assert!((real_in(element, "Dimensions", "Volume") - expected_pipe).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "pipe");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Pipe 1");
    let conduit_element = drawing(&app)
        .bim_element(conduit_id)
        .expect("conduit identity");
    assert_native_element(conduit_element, "conduit", "Conduit A");
    let expected_conduit = std::f64::consts::PI * 0.1 * 0.1 * 5.0;
    assert!((real_in(conduit_element, "Dimensions", "Volume") - expected_conduit).abs() < 1e-12);
    assert_eq!(
        text_in(conduit_element, "Identity Data", "Category"),
        "conduit"
    );
}
