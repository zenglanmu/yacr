
#[test]
fn concentric_refuses_whole_components_and_non_cylindrical_references_by_name() {
    // Whole component INSERTs: no sub-element references.
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, component_database());
    select(&mut controller, &[(30, None), (31, None)]);
    let error = concentric(&mut controller).expect_err("whole components");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Whole body entities without a sub-element are refused the same way.
    let mut controller = concentric_controller();
    select(&mut controller, &[(100, None), (101, None)]);
    let error = concentric(&mut controller).expect_err("whole bodies");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Two cylinders: planar/planar, edge/edge, face/edge and cylinder/edge.
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(10.0, 5.0, 7.0), p(20.0, 5.0, 7.0));
    let mut controller = concentric_controller();
    let cases: [[(u128, Option<&str>); 2]; 4] = [
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
        [(100, Some(a_edge.as_str())), (101, Some(b_edge.as_str()))],
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/0")), (101, Some(b_edge.as_str()))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = concentric(&mut controller).expect_err("non-cylindrical references");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
    }
}

#[test]
fn concentric_refuses_a_scalar_and_viewer_mode() {
    let mut controller = concentric_controller();
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Concentric,
            value: Some(5.0),
        }),
    )
    .expect_err("a scalar");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.value")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs([
        SelectionRef {
            document,
            entity: EntityId(100),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            }),
        },
        SelectionRef {
            document,
            entity: EntityId(101),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            }),
        },
    ]);
    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = concentric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
