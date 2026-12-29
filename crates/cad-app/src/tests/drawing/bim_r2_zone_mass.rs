//! `MASSINSITU`: round-2 mass profile extrude contracts.
//!
//! Split from `bim_r2_zone.rs` for the file-size limit; the shared zone
//! fixture helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r2_zone::{
    add_closed_rect, add_ground_level, add_rows, app, assert_native_element, assert_refusal, circle,
    drawing, entity_count, execute, p, real_in, ref_of, same_point, select_rect, text_in,
    undo_depth,
};
use super::extrude_profile::with_modeler;
use super::*;
use cad_domain::BrepCurve;

fn body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

#[test]
fn mass_insitu_extrudes_profile_and_undoes() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    add_closed_rect(&mut app, 1201, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1201);
    let undo_before = undo_depth(&app);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: Some("Mass A".into()),
        })),
    )
    .expect("MASSINSITU");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1, "one new entity");
    assert_eq!(outcome.objects.len(), 1, "one mass body");
    assert_eq!(outcome.diagnostics[0].code, "mass.created");
    let mass_id = EntityId(outcome.objects[0].0);
    body_row(&app, mass_id);
    let element = drawing(&app).bim_element(mass_id).expect("mass identity");
    assert_native_element(element, "mass", "Mass A");
    for (name, expected) in [("Height", 2.0), ("Area", 12.0), ("Volume", 24.0)] {
        let actual = real_in(element, "Dimensions", name);
        assert!((actual - expected).abs() < 1e-12, "{name}: {actual}");
    }
    assert_eq!(text_in(element, "Identity Data", "Category"), "mass");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Mass A");
    assert_eq!(text_in(element, "Level", "Name"), "Ground");
    assert!(real_in(element, "Level", "BaseOffset").abs() < 1e-12);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        let call = &calls[0];
        assert_eq!(call.curves, 4);
        assert!((call.distance - 2.0).abs() < 1e-12);
        assert!(same_point(call.direction, p(0.0, 0.0, 1.0)));
        assert_eq!(call.profile.len(), 4);
        for (index, curve) in call.profile.iter().enumerate() {
            let BrepCurve::Line { start, end } = curve else {
                panic!("the mass profile must be straight");
            };
            let BrepCurve::Line { start: next, .. } = &call.profile[(index + 1) % 4] else {
                panic!("the mass profile must be straight");
            };
            assert!(same_point(*end, *next), "the mass profile must close");
            assert!(start.z.abs() < 1e-12 && end.z.abs() < 1e-12);
        }
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(mass_id).is_none());
    assert!(drawing(&app).bim_element(mass_id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(drawing(&app).entity(mass_id).is_some());
    assert_eq!(undo_depth(&app), undo_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let auto = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: None,
        })),
    )
    .expect("MASSINSITU auto");
    assert_eq!(auto.diagnostics[0].code, "mass.created");
    let auto_element = drawing(&app)
        .bim_element(EntityId(auto.objects[0].0))
        .expect("auto mass identity");
    assert_native_element(auto_element, "mass", "Mass 1");
    assert!((real_in(auto_element, "Dimensions", "Volume") - 24.0).abs() < 1e-12);
}

#[test]
fn mass_insitu_refuses_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    macro_rules! refuse {
        ($payload:expr, $marker:expr) => {
            assert_refusal(&mut app, &mut session, CommandId::Mass, $payload, $marker)
        };
    }
    add_closed_rect(&mut app, 1401, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1401);
    let mass = |height: f64, name: Option<&str>| {
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height,
            name: name.map(str::to_string),
        }))
    };
    for height in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        refuse!(mass(height, Some("Mass A")), "mass.height");
    }
    refuse!(CommandPayload::None, "mass.payload");
    let wrong = CommandPayload::Architecture(ArchCommand::BimZone(RoomInput {
        name: "Zone".into(),
    }));
    refuse!(wrong, "mass.payload");
    refuse!(mass(2.0, Some("   ")), "mass.name");
    session.selection = SelectionSet::from_refs(Vec::<SelectionRef>::new());
    refuse!(mass(2.0, Some("Mass A")), "mass.selection");
    session.selection = SelectionSet::from_refs((0..3u128).map(|index| ref_of(1401 + index)));
    refuse!(mass(2.0, Some("Mass A")), "mass.profile");
    add_rows(&mut app, vec![circle(1450)]);
    session.selection = SelectionSet::from_refs(std::iter::once(ref_of(1450)));
    refuse!(mass(2.0, Some("Mass A")), "mass.profile");
    assert!(
        calls.lock().unwrap().is_empty(),
        "refusals never reach the modeler"
    );
}

#[test]
fn mass_insitu_refuses_without_a_solid_modeler() {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 1501, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1501);
    let before = drawing(&app).revision();
    let entities = entity_count(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: Some("Mass A".into()),
        })),
    )
    .expect_err("no modeler");
    let text = match error {
        CadError::Unsupported(text) => text,
        other => panic!("expected Unsupported, got {other:?}"),
    };
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), 0);
}
