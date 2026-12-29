
#[test]
fn section_props_unifies_a_conic_and_a_bulged_polyline_exactly() {
    let (mut app, mut session) = app_with(vec![
        circle(10, 5.0),
        bulged_polyline_circle(20, 20.0, 0.0, 5.0),
    ]);
    session.selection.replace(vec![
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=157.079633",
        "Sx=196.349541",
        "Sy=1112.647398",
        "Zx=333.333333",
        "Zy=1570.796327",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the conic/polyline union is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact
            .message
            .contains("conic and line/arc boundary regions"),
        "{}",
        exact.message
    );
}
