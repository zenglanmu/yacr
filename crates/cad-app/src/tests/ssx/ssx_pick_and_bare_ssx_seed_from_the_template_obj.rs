#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn ssx_pick_and_bare_ssx_seed_from_the_template_object() {
    let (mut app, mut session) = app_with(Vec::new());

    // The first selected object is the template; the five modelled properties
    // are seeded and applied.
    session.selection = SelectionSet::from_refs(vec![model_ref(LINE_RED)]);
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::SelectMatchingProperties, CommandPayload::None),
        )
        .unwrap();
    assert_eq!(ids(&session), vec![11]);
    let echo = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "ssx.criteria")
        .expect("criteria echo");
    assert!(echo.message.contains("layer=WALLS"), "{}", echo.message);
    assert!(echo.message.contains("color=aci:1"), "{}", echo.message);
    assert!(echo.message.contains("ltype=DASHED"), "{}", echo.message);

    // `SSX PICK` is the explicit form of the same seed.
    session.selection = SelectionSet::from_refs(vec![model_ref(CIRCLE)]);
    run(&mut app, &mut session, SsxRequest::Pick).unwrap();
    assert_eq!(ids(&session), vec![12]);

    // An empty selection cannot seed anything.
    session.selection.clear();
    let error = run(&mut app, &mut session, SsxRequest::Pick).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.selection_required"))
    );

    // A block-instance member has no single entity row to read as a template.
    let mut reference = model_ref(LINE_RED);
    reference.instance = InstancePath(vec![INSERT]);
    session.selection = SelectionSet::from_refs(vec![reference]);
    let error = run(&mut app, &mut session, SsxRequest::Pick).unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref reason) if reason.starts_with("ssx.template_not_addressable"))
    );

    // A template ref whose entity no longer exists.
    session.selection = SelectionSet::from_refs(vec![model_ref(EntityId(999))]);
    let error = run(&mut app, &mut session, SsxRequest::Pick).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.template_missing"))
    );

    // The template must be in the current space (the paper line is not).
    session.active_space = SpaceId::Model;
    session.selection = SelectionSet::from_refs(vec![model_ref(EntityId(30))]);
    let error = run(&mut app, &mut session, SsxRequest::Pick).unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.template_space"))
    );
}
#[test]
pub(crate) fn ssx_is_current_space_only_and_never_selects_nested_block_members() {
    let (mut app, mut session) = app_with(Vec::new());

    // Model space: the block member (id 20) and the paper-space line (id 30)
    // are never candidates.
    run(
        &mut app,
        &mut session,
        set(SsxCriterion::Entity("LINE".into())),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![10, 11]);

    // The active paper layout is queried instead of model space.
    session.active_space = SpaceId::Paper(LayoutId(2));
    run(
        &mut app,
        &mut session,
        set(SsxCriterion::Entity("LINE".into())),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![30]);

    // Block space is a named refusal.
    session.active_space = SpaceId::Block(BlockId(1));
    let error = run(
        &mut app,
        &mut session,
        set(SsxCriterion::Entity("LINE".into())),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref reason) if reason.starts_with("ssx.block_space"))
    );
}
#[test]
pub(crate) fn ssx_refuses_unmodelled_criteria_by_name() {
    for (request, code) in [
        (
            set(SsxCriterion::Thickness(2.5)),
            "ssx.thickness_not_modelled",
        ),
        (
            set(SsxCriterion::Vector(Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            })),
            "ssx.vector_not_modelled",
        ),
        (set(SsxCriterion::Flag), "ssx.flag_not_modelled"),
    ] {
        let (mut app, mut session) = app_with(Vec::new());
        let before = revision(&app);
        let error = run(&mut app, &mut session, request).unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(ref reason) if reason.starts_with(code)),
            "expected {code}, got {error:?}"
        );
        assert!(session.selection.is_empty());
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
    }

    // The criterion can be cleared again, leaving an empty filter (refused).
    let (mut app, mut session) = app_with(Vec::new());
    run(&mut app, &mut session, set(SsxCriterion::Flag)).unwrap_err();
    let error = run(
        &mut app,
        &mut session,
        SsxRequest::Clear(SsxCriterionKind::Flag),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.starts_with("ssx.empty_filter"))
    );
}
#[test]
pub(crate) fn ssx_is_read_only() {
    let (mut app, mut session) = app_with(Vec::new());
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = run(
        &mut app,
        &mut session,
        set(SsxCriterion::Entity("CIRCLE".into())),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert!(outcome.objects.is_empty());
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(ids(&session), vec![12]);
}
