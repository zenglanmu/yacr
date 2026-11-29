//! `STRUCTURALMEMBER`: selected vertical lines become square weldment members.

use super::solids::unit_box;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

struct FakeMemberModeler;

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

fn vertical(id: u128, x: f64, y: f64, z0: f64, z1: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(x, y, z0),
            end: p3(x, y, z1),
        },
        id as i64,
    )
}

fn member_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn select(session: &mut SessionState, ids: &[u128]) {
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

fn member(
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
fn structuralmember_welds_vertical_lines_and_undoes_in_one_step() {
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
fn structuralmember_refuses_flat_lines_missing_selection_bad_sizes_and_no_modeler() {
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

fn endcap(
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
fn endcap_closes_selected_members_with_plates_and_refuses_non_members() {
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

fn gusset(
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
fn gusset_links_two_members_and_refuses_bad_selections_or_heights() {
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

fn weldbead(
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
fn weldbead_runs_between_two_members_and_refuses_bad_lengths() {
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

#[test]
fn structuralmember_welds_axis_aligned_x_and_y_lines() {
    let (mut app, mut session) = member_app(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 50.0),
                end: p3(60.0, 0.0, 50.0),
            },
            1,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 50.0),
                end: p3(0.0, 40.0, 50.0),
            },
            2,
        ),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    let outcome = member(&mut app, &mut session, 5.0).expect("transverse members");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(session.weldment_members.len(), 2);
    assert_eq!(session.weldment_members[0].line, EntityId(1));
    assert_eq!(session.weldment_members[1].line, EntityId(2));
    let bodies = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 2);
}

#[test]
fn structuralmember_accepts_a_skewed_line_with_a_perpendicular_section() {
    let (mut app, mut session) = member_app(vec![ent(
        1,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(60.0, 40.0, 80.0),
        },
        1,
    )]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1]);
    let outcome = member(&mut app, &mut session, 5.0).expect("skewed member");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weldment_members.len(), 1);
    assert_eq!(session.weldment_members[0].line, EntityId(1));
    let bodies = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 1);
}

#[allow(clippy::too_many_arguments)]
fn profile(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: &str,
    kind: &str,
    width: f64,
    second: f64,
    rename_to: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::WeldProfile,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::WeldProfile(crate::WeldProfileInput {
                action: action.into(),
                name: name.into(),
                kind: kind.into(),
                width,
                height: second,
                wall: second,
                rename_to: rename_to.into(),
            }),
        },
    )
}

fn profile_member(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::StructuralMember,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::StructuralMemberProfile(name.into()),
        },
    )
}

#[test]
fn weldprofile_catalog_drives_tube_members_and_rename() {
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(&mut app, &mut session, "ADD", "T40", "TUBE", 40.0, 4.0, "").expect("tube profile");
    assert_eq!(session.weld_profiles.len(), 1);
    assert_eq!(session.weld_profiles[0].wall, Some(4.0));
    select(&mut session, &[1]);
    let outcome = profile_member(&mut app, &mut session, "T40").expect("tube member");
    assert_eq!(outcome.objects.len(), 1);
    let member = &session.weldment_members[0];
    assert_eq!(member.profile.as_deref(), Some("T40"));
    assert_eq!(member.size, 40.0);
    // Rename updates the using member.
    profile(&mut app, &mut session, "RENAME", "T40", "", 0.0, 0.0, "T50").expect("rename");
    assert_eq!(session.weld_profiles[0].name, "T50");
    assert_eq!(session.weldment_members[0].profile.as_deref(), Some("T50"));
    // An in-use profile cannot be deleted; an unknown one is refused.
    let error =
        profile(&mut app, &mut session, "DELETE", "T50", "", 0.0, 0.0, "").expect_err("in use");
    assert!(
        format!("{error}").contains("weldment.profile_in_use"),
        "{error}"
    );
    let error = profile(
        &mut app,
        &mut session,
        "DELETE",
        "MISSING",
        "",
        0.0,
        0.0,
        "",
    )
    .expect_err("missing");
    assert!(
        format!("{error}").contains("weldment.profile_missing"),
        "{error}"
    );
    // Duplicate and invalid definitions are refused before any write.
    profile(&mut app, &mut session, "ADD", "R20", "RECT", 20.0, 30.0, "").expect("rect");
    let error = profile(&mut app, &mut session, "ADD", "R20", "RECT", 20.0, 30.0, "")
        .expect_err("duplicate");
    assert!(
        format!("{error}").contains("weldment.profile_exists"),
        "{error}"
    );
    let error = profile(&mut app, &mut session, "ADD", "BAD", "TUBE", 10.0, 6.0, "")
        .expect_err("wall too thick");
    assert!(
        format!("{error}").contains("weldment.profile_wall"),
        "{error}"
    );
    let error = profile_member(&mut app, &mut session, "UNKNOWN").expect_err("unknown profile");
    assert!(
        format!("{error}").contains("weldment.profile_missing"),
        "{error}"
    );
}

#[test]
fn cut_list_groups_members_by_section_and_sums_their_lengths() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(60.0, 0.0, 0.0),
            },
            2,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: p3(0.0, 40.0, 0.0),
                end: p3(0.0, 70.0, 0.0),
            },
            3,
        ),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(
        &mut app,
        &mut session,
        "ADD",
        "T40x4",
        "TUBE",
        40.0,
        4.0,
        "",
    )
    .expect("profile");
    select(&mut session, &[1, 2]);
    profile_member(&mut app, &mut session, "T40x4").expect("tube members");
    select(&mut session, &[3]);
    member(&mut app, &mut session, 5.0).expect("square member");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let rows = crate::weldment_cut_rows(&session.weldment_members, &drawing);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].section, "SQUARE 5");
    assert_eq!(rows[0].kind, "square");
    assert_eq!(rows[0].quantity, 1);
    assert!((rows[0].length - 30.0).abs() < 1e-9);
    assert_eq!(rows[1].section, "T40x4");
    assert_eq!(rows[1].kind, "profile");
    assert_eq!(rows[1].quantity, 2);
    assert!((rows[1].length - 160.0).abs() < 1e-9);
    assert!((rows[1].size - 40.0).abs() < 1e-9);
}

fn endtrim(
    app: &mut Application,
    session: &mut SessionState,
    angle: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::EndTrim,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::EndTrim(angle),
        },
    )
}

#[test]
fn endtrim_cuts_square_members_at_a_fixed_angle() {
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1]);
    member(&mut app, &mut session, 5.0).expect("member");
    let body = session.weldment_members[0].entity;
    select(&mut session, &[body.0]);
    let outcome = endtrim(&mut app, &mut session, 20.0).expect("trim");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.weldment_members[0].end_trim, Some(20.0));
    // A second trim and a profile member are refused.
    let error = endtrim(&mut app, &mut session, 10.0).expect_err("already trimmed");
    assert!(
        format!("{error}").contains("weldment.trim_exists"),
        "{error}"
    );
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(
        &mut app,
        &mut session,
        "ADD",
        "T40x4",
        "TUBE",
        40.0,
        4.0,
        "",
    )
    .expect("profile");
    select(&mut session, &[1]);
    profile_member(&mut app, &mut session, "T40x4").expect("profile member");
    let member = session.weldment_members[0].entity;
    select(&mut session, &[member.0]);
    let error = endtrim(&mut app, &mut session, 20.0).expect_err("profile member");
    assert!(
        format!("{error}").contains("weldment.trim_profile"),
        "{error}"
    );
    // Angle bounds and non-member selections are refused.
    for angle in [0.0, 61.0, f64::NAN] {
        let error = endtrim(&mut app, &mut session, angle).expect_err("bounds");
        assert!(
            format!("{error}").contains("weldment.trim_angle"),
            "{error}"
        );
    }
    select(&mut session, &[1]);
    let error = endtrim(&mut app, &mut session, 20.0).expect_err("line is not a member");
    assert!(format!("{error}").contains("weldment.member"), "{error}");
}

fn symbol(
    app: &mut Application,
    session: &mut SessionState,
    kind: &str,
    length: f64,
    angle: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::WeldSymbol,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::WeldSymbol {
                kind: kind.into(),
                length,
                angle,
            },
        },
    )
}

#[test]
fn weldsymbol_records_the_typed_symbol_and_prints_a_paper_annotation() {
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
    weldbead(&mut app, &mut session, 6.0, 40.0).expect("weld");
    let weld = session.weldment_welds[0].entity.0;
    // The annotation needs a sheet.
    select(&mut session, &[weld]);
    let error = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect_err("no sheet");
    assert!(
        format!("{error}").contains("drawing.sheet_missing"),
        "{error}"
    );
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("sheet");
    let outcome = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect("symbol");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weld_symbols.len(), 1);
    assert_eq!(session.weld_symbols[0].member, EntityId(weld));
    assert_eq!(session.weld_symbols[0].kind, "FILLET");
    let texts: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        texts.iter().any(|text| text == "FILLET L40.00 A45"),
        "{texts:?}"
    );
    // Duplicates, non-weld selections and invalid values are refused.
    let error = symbol(&mut app, &mut session, "SQUARE", 20.0, 0.0).expect_err("duplicate");
    assert!(
        format!("{error}").contains("weldment.symbol_exists"),
        "{error}"
    );
    select(&mut session, &[members[0]]);
    let error = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect_err("not weld");
    assert!(
        format!("{error}").contains("weldment.weld_member"),
        "{error}"
    );
    let weld_id = session.weldment_welds[0].entity.0;
    select(&mut session, &[weld_id]);
    for (kind, length, angle, code) in [
        ("BAD", 40.0, 45.0, "weldment.symbol_kind"),
        ("FILLET", 0.0, 45.0, "weldment.symbol_length"),
        ("FILLET", 40.0, 91.0, "weldment.symbol_angle"),
    ] {
        let error = symbol(&mut app, &mut session, kind, length, angle).expect_err("invalid");
        assert!(format!("{error}").contains(code), "{error}");
    }
}
