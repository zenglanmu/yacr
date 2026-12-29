
#[test]
fn paper_centerline_refuses_bad_selections_and_wrong_spaces_by_name() {
    let (mut app, mut session) = fixture(vec![
        line_ent(
            1,
            p3(0.0, 90.0, 0.0),
            p3(100.0, 90.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            2,
            p3(20.0, 110.0, 0.0),
            p3(120.0, 110.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            3,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 10.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        circle(4, p3(5.0, 5.0, 0.0), 2.0, SpaceId::Paper(LayoutId(1))),
        line_ent(5, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
        line_ent(6, p3(0.0, 4.0, 0.0), p3(10.0, 4.0, 0.0), SpaceId::Model),
        line_ent(
            7,
            p3(0.0, 50.0, 0.0),
            p3(10.0, 50.0, 0.0),
            SpaceId::Paper(LayoutId(2)),
        ),
        line_ent(
            8,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            9,
            p3(20.0, 10.0, 0.0),
            p3(30.0, 10.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
        line_ent(
            10,
            p3(5.0, 5.0, 0.0),
            p3(5.0, 5.0, 0.0),
            SpaceId::Paper(LayoutId(1)),
        ),
    ]);
    let before = revision_of(&app);
    let count = entity_count(&app);
    for (ids, code) in [
        (vec![1u128], "centerline.selection"),
        (vec![1, 2, 3], "centerline.selection"),
        (vec![1, 4], "centerline.unsupported"),
        (vec![1, 5], "centerline.paper_space"),
        (vec![5, 6], "centerline.paper_space"),
        (vec![1, 7], "centerline.paper_space"),
        (vec![8, 9], "centerline.no_overlap"),
        (vec![10, 8], "centerline.degenerate"),
    ] {
        select(&mut session, &ids);
        let error = center_line(&mut app, &mut session, CommandPayload::None)
            .expect_err("refused centerline");
        let text = error.to_string();
        assert!(text.contains(code), "{ids:?}: expected {code}, got {text}");
    }
    // Wrong-space refusals name the offending row and the active sheet.
    for (ids, subject) in [
        (vec![1u128, 5], "entity 5 is not on sheet 1"),
        (vec![5, 6], "entity 5 is not on sheet 1"),
        (vec![1, 7], "entity 7 is not on sheet 1"),
    ] {
        select(&mut session, &ids);
        let error =
            center_line(&mut app, &mut session, CommandPayload::None).expect_err("wrong sheet");
        let text = error.to_string();
        assert!(text.contains("centerline.paper_space"), "{text}");
        assert!(text.contains(subject), "{text}");
    }
    assert_eq!(revision_of(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), count);
}

#[test]
fn center_mark_and_center_line_keep_the_model_space_branch_unchanged() {
    let (mut app, mut session) = fixture(vec![
        circle(1, p3(5.0, 5.0, 2.0), 10.0, SpaceId::Model),
        line_ent(2, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
        line_ent(3, p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0), SpaceId::Model),
    ]);
    session.active_space = SpaceId::Model;

    select(&mut session, &[1]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let entities = created(&app, &outcome);
    for entity in &entities {
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(
            entity.space,
            SpaceId::Model,
            "model branch writes model rows"
        );
    }
    let lines = paper_geometry_lines(&entities);
    assert!(lines.contains(&geometry_line(p3(4.0, 5.0, 2.0), p3(6.0, 5.0, 2.0))));
    assert!(lines.contains(&geometry_line(p3(5.0, 4.0, 2.0), p3(5.0, 6.0, 2.0))));

    select(&mut session, &[2, 3]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0"
    );
    let entities = created(&app, &outcome);
    assert_eq!(entities[0].space, SpaceId::Model);
    assert_eq!(
        entities[0].geometry,
        geometry_line(p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0))
    );
}
