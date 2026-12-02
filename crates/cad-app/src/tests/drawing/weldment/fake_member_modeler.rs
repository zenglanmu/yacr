#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) struct FakeMemberModeler;
impl SolidModeler for FakeMemberModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.fake-weldment".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: false,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: true,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        match request.operation {
            SolidOperation::ExtrudeProfile {
                profile, distance, ..
            } => {
                assert!(
                    matches!(profile.len(), 3 | 4),
                    "square member or triangle gusset"
                );
                assert!(distance > 0.0);
            }
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "a tube subtracts its core");
            }
            ref other => panic!("unexpected weldment operation: {other:?}"),
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}
pub(crate) fn vertical(id: u128, x: f64, y: f64, z0: f64, z1: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(x, y, z0),
            end: p3(x, y, z1),
        },
        id as i64,
    )
}
pub(crate) fn member_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(
        ids.iter()
            .map(|id| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*id),
                instance: cad_domain::InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<_>>(),
    );
}
pub(crate) fn member(
    app: &mut Application,
    session: &mut SessionState,
    size: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::StructuralMember,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::StructuralMember(size),
        },
    )
}
#[test]
pub(crate) fn structuralmember_welds_vertical_lines_and_undoes_in_one_step() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app
        .history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0);
    let outcome = member(&mut app, &mut session, 5.0).expect("members");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(session.weldment_members.len(), 2);
    assert_eq!(session.weldment_members[0].line, EntityId(1));
    assert_eq!(session.weldment_members[0].size, 5.0);
    let bodies = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 2, "two member bodies");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        cad_domain::Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(cad_history::History::undo_depth)
            .unwrap_or(0),
        undo_before + 1,
        "one undo step"
    );
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
            .count(),
        0,
        "undo removes the bodies"
    );
    assert_eq!(
        session.weldment_members.len(),
        2,
        "the member rows are session metadata (documented)"
    );
}
#[test]
pub(crate) fn structuralmember_refuses_flat_lines_missing_selection_bad_sizes_and_no_modeler() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(10.0, 10.0, 10.0),
                end: p3(10.0, 10.0, 10.0),
            },
            2,
        ),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    let error = member(&mut app, &mut session, 5.0).expect_err("no selection");
    assert!(format!("{error}").contains("weldment.selection"), "{error}");
    select(&mut session, &[2]);
    let error = member(&mut app, &mut session, 5.0).expect_err("degenerate");
    assert!(format!("{error}").contains("weldment.axis"), "{error}");
    select(&mut session, &[1]);
    for size in [0.0, -1.0, 500.0, f64::NAN] {
        let error = member(&mut app, &mut session, size).expect_err("size");
        assert!(format!("{error}").contains("weldment.size"), "{error}");
    }
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    select(&mut session, &[1]);
    let error = member(&mut app, &mut session, 5.0).expect_err("no modeler");
    assert!(
        format!("{error}").contains("unsupported-runtime: solid-modeler"),
        "{error}"
    );
}
pub(crate) fn endcap(
    app: &mut Application,
    session: &mut SessionState,
    thickness: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::EndCap,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::EndCap(thickness),
        },
    )
}
#[test]
pub(crate) fn endcap_closes_selected_members_with_plates_and_refuses_non_members() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    let outcome = endcap(&mut app, &mut session, 3.0).expect("end caps");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(session.weldment_caps.len(), 2);
    assert_eq!(session.weldment_caps[0].thickness, 3.0);
    assert_eq!(session.weldment_caps[0].member, EntityId(members[0]));
    // A non-member selection is refused.
    select(&mut session, &[1]);
    let error = endcap(&mut app, &mut session, 3.0).expect_err("line is not a member");
    assert!(format!("{error}").contains("weldment.member"), "{error}");
    // Size bounds are refused before any write.
    select(&mut session, &members);
    for thickness in [0.0, 60.0, f64::NAN] {
        let error = endcap(&mut app, &mut session, thickness).expect_err("thickness");
        assert!(format!("{error}").contains("weldment.thickness"), "{error}");
    }
    session.selection = SelectionSet::from_refs(Vec::new());
    let error = endcap(&mut app, &mut session, 3.0).expect_err("no selection");
    assert!(format!("{error}").contains("weldment.selection"), "{error}");
}
pub(crate) fn gusset(
    app: &mut Application,
    session: &mut SessionState,
    height: f64,
    thickness: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Gusset,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Gusset { height, thickness },
        },
    )
}
#[test]
pub(crate) fn gusset_links_two_members_and_refuses_bad_selections_or_heights() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    let outcome = gusset(&mut app, &mut session, 40.0, 4.0).expect("gusset");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weldment_gussets.len(), 1);
    assert_eq!(session.weldment_gussets[0].height, 40.0);
    assert_eq!(session.weldment_gussets[0].thickness, 4.0);
    assert_eq!(session.weldment_gussets[0].member_a, EntityId(members[0]));
    assert_eq!(session.weldment_gussets[0].member_b, EntityId(members[1]));
    // Exactly two distinct members are required.
    select(&mut session, &[members[0]]);
    let error = gusset(&mut app, &mut session, 40.0, 4.0).expect_err("one member");
    assert!(
        format!("{error}").contains("weldment.gusset_selection"),
        "{error}"
    );
    select(&mut session, &[members[0], members[0]]);
    let error = gusset(&mut app, &mut session, 40.0, 4.0).expect_err("same member");
    assert!(
        format!("{error}").contains("weldment.gusset_selection"),
        "{error}"
    );
    select(&mut session, &[1, members[1]]);
    let error = gusset(&mut app, &mut session, 40.0, 4.0).expect_err("line is not a member");
    assert!(format!("{error}").contains("weldment.member"), "{error}");
    // Height may not exceed the shorter member, and the values stay bounded.
    select(&mut session, &members);
    let error = gusset(&mut app, &mut session, 120.0, 4.0).expect_err("too tall");
    assert!(
        format!("{error}").contains("weldment.gusset_height"),
        "{error}"
    );
    for (height, thickness, code) in [
        (0.0, 4.0, "weldment.gusset_height"),
        (40.0, 0.0, "weldment.thickness"),
        (40.0, 90.0, "weldment.thickness"),
    ] {
        let error = gusset(&mut app, &mut session, height, thickness).expect_err("bounds");
        assert!(format!("{error}").contains(code), "{error}");
    }
}
pub(crate) fn weldbead(
    app: &mut Application,
    session: &mut SessionState,
    leg: f64,
    length: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::WeldBead,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::WeldBead { leg, length },
        },
    )
}
#[test]
pub(crate) fn weldbead_runs_between_two_members_and_refuses_bad_lengths() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    let outcome = weldbead(&mut app, &mut session, 6.0, 40.0).expect("weld");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weldment_welds.len(), 1);
    assert_eq!(session.weldment_welds[0].leg, 6.0);
    assert_eq!(session.weldment_welds[0].length, 40.0);
    assert_eq!(session.weldment_welds[0].member_b, EntityId(members[1]));
    for (leg, length, code) in [
        (0.0, 40.0, "weldment.weld_leg"),
        (60.0, 40.0, "weldment.weld_leg"),
        (6.0, 0.0, "weldment.weld_length"),
        (6.0, 41.0, "weldment.weld_length"),
    ] {
        let error = weldbead(&mut app, &mut session, leg, length).expect_err("bounds");
        assert!(format!("{error}").contains(code), "{error}");
    }
    select(&mut session, &[members[0]]);
    let error = weldbead(&mut app, &mut session, 6.0, 40.0).expect_err("one member");
    assert!(
        format!("{error}").contains("weldment.weld_selection"),
        "{error}"
    );
    select(&mut session, &[members[0], members[0]]);
    let error = weldbead(&mut app, &mut session, 6.0, 40.0).expect_err("same");
    assert!(
        format!("{error}").contains("weldment.weld_selection"),
        "{error}"
    );
    // A member whose base starts higher cannot carry a base weld.
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 10.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let ids: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &ids);
    let error = weldbead(&mut app, &mut session, 6.0, 40.0).expect_err("different base");
    assert!(format!("{error}").contains("weldment.weld_base"), "{error}");
}
