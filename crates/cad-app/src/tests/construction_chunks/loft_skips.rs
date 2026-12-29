
#[test]
fn loft_skips_a_construction_section() {
    let (mut app, mut session) = app_with(
        vec![square(SECTION_A, 5.0, 0.0), square(SECTION_B, 3.0, 5.0)],
        &[SECTION_A],
    );
    let refs = vec![ref_of(SECTION_A), ref_of(SECTION_B)];
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Loft),
                CommandPayload::ProfileRefs(refs),
            ),
        )
        .unwrap_err();
    let error = refusal_text(error);
    assert!(
        error.contains("loft.profile_count"),
        "a construction section is skipped, leaving one profile: {error}"
    );
}

#[test]
fn viewer_mode_refuses_the_construction_write() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[]);
    select(&mut app, &mut session, &[LINE_A, LINE_B]);
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    assert!(matches!(
        construction(&mut app, &mut session).unwrap_err(),
        CadError::PermissionDenied
    ));
    assert!(!construction_of(&app, LINE_A));
    assert!(!construction_of(&app, LINE_B));
}

#[test]
fn construction_survives_snapshot_reload_and_still_blocks_the_profile() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[LINE_A]);
    select(&mut app, &mut session, &[LINE_A, LINE_B, LINE_C, LINE_D]);
    construction(&mut app, &mut session).expect("all construction");
    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    assert!(snapshot.has_construction_geometry());
    let loaded = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    for id in [LINE_A, LINE_B, LINE_C, LINE_D] {
        assert!(loaded.entity_render_attributes(EntityId(id)).construction);
    }
    let (reloaded, _session) = app_with_drawing(loaded);
    assert!(
        !reloaded.closed_profile_selection(DocumentId(1), &rectangle_refs()),
        "the construction flags still exclude every edge after reload"
    );
}

#[test]
fn a_construction_line_path_sweeps_an_ordinary_line_ring_into_one_solid() {
    let mut entities = rectangle(0.0);
    entities.push(line(SWEEP_PATH_A, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)));
    entities.push(line(SWEEP_PATH_B, p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)));
    let (mut app, mut session) = app_with(entities, &[SWEEP_PATH_A, SWEEP_PATH_B]);
    choose(
        &mut session,
        &[LINE_A, LINE_B, LINE_C, LINE_D, SWEEP_PATH_A, SWEEP_PATH_B],
    );
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction LINE path");
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.applied"));
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_solid(&app));
    assert!(
        construction_of(&app, SWEEP_PATH_A) && construction_of(&app, SWEEP_PATH_B),
        "the source construction path rows stay marked"
    );
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(!has_solid(&app), "one undo removes the swept solid");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn a_construction_line_path_is_accepted_with_a_closed_polyline_profile() {
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_PATH_A, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)),
            line(SWEEP_PATH_B, p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)),
        ],
        &[SWEEP_PATH_A, SWEEP_PATH_B],
    );
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_PATH_A, SWEEP_PATH_B]);
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("closed profile + construction path");
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_solid(&app));
}

#[test]
fn a_mixed_construction_and_ordinary_line_chain_is_a_sweep_path() {
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_PATH_A, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 3.0)),
            line(SWEEP_PATH_B, p3(0.0, 0.0, 3.0), p3(0.0, 0.0, 6.0)),
        ],
        &[SWEEP_PATH_B],
    );
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_PATH_A, SWEEP_PATH_B]);
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("mixed construction path");
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_solid(&app));
    assert!(!construction_of(&app, SWEEP_PATH_A));
    assert!(construction_of(&app, SWEEP_PATH_B));
}

#[test]
fn a_construction_guide_is_accepted() {
    let guide = open_path(
        SWEEP_GUIDE,
        vec![
            p3(-1.0, -1.0, 0.0),
            p3(3.0, -1.0, 0.0),
            p3(3.0, 4.0, 0.0),
            p3(-1.0, 4.0, 0.0),
        ],
    );
    let mut entities = rectangle(0.0);
    entities.push(open_path(
        SWEEP_PATH_A,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)],
    ));
    entities.push(guide);
    let (mut app, mut session) = app_with(entities, &[SWEEP_GUIDE]);
    choose(
        &mut session,
        &[LINE_A, LINE_B, LINE_C, LINE_D, SWEEP_PATH_A, SWEEP_GUIDE],
    );
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction guide");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_mapped"));
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_solid(&app));
    assert!(
        construction_of(&app, SWEEP_GUIDE),
        "the guide row stays marked construction"
    );
}

#[test]
fn a_construction_arc_path_is_still_sampled_as_a_path() {
    let mut entities = rectangle(0.0);
    entities.push(arc_entity(SWEEP_ARC, std::f64::consts::FRAC_PI_4));
    let (mut app, mut session) = app_with(entities, &[SWEEP_ARC]);
    choose(&mut session, &[LINE_A, LINE_B, LINE_C, LINE_D, SWEEP_ARC]);
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction arc path");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(has_solid(&app));
    assert!(construction_of(&app, SWEEP_ARC));
}

#[test]
fn a_construction_profile_line_is_still_excluded_from_sweep() {
    let mut entities = rectangle(0.0);
    entities.push(open_path(
        SWEEP_PATH_A,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)],
    ));
    let (mut app, mut session) = app_with(entities, &[LINE_A]);
    choose(
        &mut session,
        &[LINE_A, LINE_B, LINE_C, LINE_D, SWEEP_PATH_A],
    );
    let before = revision(&app);
    let error = refusal_text(run_sweep(&mut app, &mut session).unwrap_err());
    assert!(
        error.contains("sweep.profile_degenerate"),
        "the remaining LINE rows no longer close the profile: {error}"
    );
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);
    assert!(!has_solid(&app));
}

#[test]
fn a_construction_only_profile_is_still_excluded_from_sweep() {
    let entities = vec![
        square(SWEEP_PROFILE, 2.0, 0.0),
        open_path(SWEEP_PATH_A, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]),
    ];
    let (mut app, mut session) = app_with(entities, &[SWEEP_PROFILE]);
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_PATH_A]);
    let before = revision(&app);
    let error = refusal_text(run_sweep(&mut app, &mut session).unwrap_err());
    assert!(
        error.contains("sweep.profile_missing"),
        "a construction-only closed profile is skipped: {error}"
    );
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);
    assert!(!has_solid(&app));
}

fn sweep_brep_points(app: &Application) -> Vec<Point3> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let mut points = Vec::new();
    for face in &body.exact_brep().expect("exact").shells[0].faces {
        for edge in &face.loops[0].edges {
            if let BrepCurve::Line { start, end } = edge {
                points.push(*start);
                points.push(*end);
            }
        }
    }
    points
}

fn sweep_face_count(app: &Application) -> usize {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    body.exact_brep().expect("exact").shells[0].faces.len()
}

fn sweep_has_point(app: &Application, target: Point3) -> bool {
    sweep_brep_points(app).iter().any(|point| {
        (point.x - target.x).abs() < 1e-9
            && (point.y - target.y).abs() < 1e-9
            && (point.z - target.z).abs() < 1e-9
    })
}

#[test]
fn a_construction_centerline_is_ignored_when_an_open_chain_is_the_path() {
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_CENTER, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 9.0)),
            open_path(
                SWEEP_PATH_A,
                vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 3.0), p3(0.0, 0.0, 5.0)],
            ),
        ],
        &[SWEEP_CENTER],
    );
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_CENTER, SWEEP_PATH_A]);
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction LINE is ignored");
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.applied"));
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        sweep_face_count(&app),
        10,
        "two caps + two 4-quad bands along the two-segment open chain"
    );
    let max_z = sweep_brep_points(&app)
        .iter()
        .fold(f64::NEG_INFINITY, |acc, point| acc.max(point.z));
    assert!(
        (max_z - 5.0).abs() < 1e-9,
        "the path is the five-unit open chain, not the nine-unit construction LINE"
    );
    assert!(
        construction_of(&app, SWEEP_CENTER),
        "the ignored construction row stays marked"
    );
}

#[test]
fn an_ordinary_line_mixed_with_an_open_chain_is_still_ambiguous() {
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_PATH_B, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)),
            open_path(SWEEP_PATH_A, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]),
        ],
        &[],
    );
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_PATH_B, SWEEP_PATH_A]);
    let before = revision(&app);
    let error = refusal_text(run_sweep(&mut app, &mut session).unwrap_err());
    assert!(error.starts_with("sweep.ambiguous:"), "{error}");
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);
    assert!(!has_solid(&app));
}

#[test]
fn a_construction_centerline_is_ignored_with_a_guide_chain() {
    let guide = open_path(
        SWEEP_GUIDE,
        vec![
            p3(-1.0, -1.0, 0.0),
            p3(3.0, -1.0, 0.0),
            p3(3.0, 4.0, 0.0),
            p3(-1.0, 4.0, 0.0),
        ],
    );
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_CENTER, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 9.0)),
            open_path(SWEEP_PATH_A, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]),
            guide,
        ],
        &[SWEEP_CENTER],
    );
    choose(
        &mut session,
        &[SWEEP_PROFILE, SWEEP_CENTER, SWEEP_PATH_A, SWEEP_GUIDE],
    );
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction LINE ignored with guide");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_mapped"));
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        sweep_face_count(&app),
        10,
        "two caps + four side quads split into eight triangles by the guided sweep"
    );
    assert!(
        sweep_has_point(&app, p3(3.0, 4.0, 5.0)),
        "the second open chain is the guide and the first open chain is the path"
    );
    assert!(
        !sweep_has_point(&app, p3(0.0, 0.0, 9.0)),
        "the construction LINE is not the path"
    );
}

#[test]
fn a_construction_line_chain_still_sweeps_without_open_chains() {
    let (mut app, mut session) = app_with(
        vec![
            square(SWEEP_PROFILE, 2.0, 0.0),
            line(SWEEP_CENTER, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 2.5)),
            line(61, p3(0.0, 0.0, 2.5), p3(0.0, 0.0, 5.0)),
        ],
        &[SWEEP_CENTER, 61],
    );
    choose(&mut session, &[SWEEP_PROFILE, SWEEP_CENTER, 61]);
    let before = revision(&app);
    let outcome = run_sweep(&mut app, &mut session).expect("construction LINE chain path");
    assert_eq!(outcome.objects.len(), 1, "one swept solid");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        sweep_face_count(&app),
        10,
        "two caps + two 4-quad bands along the two construction LINE segments"
    );
    assert!(
        sweep_has_point(&app, p3(2.0, 2.0, 5.0)),
        "construction LINEs are still the path when no open chain is selected"
    );
    assert!(
        construction_of(&app, SWEEP_CENTER),
        "the centerline stays construction"
    );
    assert!(
        construction_of(&app, 61),
        "the second segment stays construction"
    );
}

#[test]
fn an_open_chain_without_a_closed_profile_still_refuses_profile_missing() {
    let (mut app, mut session) = app_with(
        vec![
            line(SWEEP_CENTER, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)),
            open_path(SWEEP_PATH_A, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]),
        ],
        &[SWEEP_CENTER],
    );
    choose(&mut session, &[SWEEP_CENTER, SWEEP_PATH_A]);
    let before = revision(&app);
    let error = refusal_text(run_sweep(&mut app, &mut session).unwrap_err());
    assert!(
        error.contains("sweep.profile_missing"),
        "without a closed profile the construction LINE is not a profile: {error}"
    );
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);
    assert!(!has_solid(&app));
}
