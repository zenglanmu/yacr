
#[test]
fn a_planar_face_sub_element_is_the_kernel_sweep_profile() {
    let (mut controller, _guard) = controller_with(vec![
        exact_box(10),
        polyline(20, vec![p(0.5, 0.5, 1.0), p(0.5, 0.5, 6.0)]),
    ]);
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs([
        face_ref(document, 10, "brep:face:0/1"),
        SelectionRef {
            document,
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = sweep(&mut controller);
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing.entity(EntityId(10)).is_some(), "source body stays");
    assert!(drawing.entity(EntityId(20)).is_some(), "path stays");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid" && entity.id != EntityId(10))
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 6);
}

#[test]
fn a_per_segment_twist_law_is_reported_by_name() {
    let (mut controller, _guard) = controller_with(vec![
        line(10, p(-2.0, -1.0, 0.0), p(2.0, -1.0, 0.0)),
        line(11, p(2.0, -1.0, 0.0), p(2.0, 1.0, 0.0)),
        line(12, p(2.0, 1.0, 0.0), p(-2.0, 1.0, 0.0)),
        line(13, p(-2.0, 1.0, 0.0), p(-2.0, -1.0, 0.0)),
        polyline(
            20,
            vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), p(3.0, 3.0, 1.0)],
        ),
    ]);
    controller
        .session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(90.0))
        .expect("sweepTwist");
    controller
        .session
        .set_tool_parameter(ToolParameter::SweepTwistLaw, ToolValue::Number(1.0))
        .expect("sweepTwistLaw");
    select(&mut controller, &[10, 11, 12, 13, 20]);
    let outcome = sweep(&mut controller);
    let message = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sweep.approx_twist")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("twist diagnostic");
    assert!(message.contains("per-segment"), "{message}");
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing
        .entities()
        .any(|entity| entity.object.type_key == "AcDb3dSolid"));
}
