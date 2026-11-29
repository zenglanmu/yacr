#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn massprop_reports_a_circle_exactly_and_viewer_legal() {
    let (mut app, _) = app_with_objects();
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    assert!(!CommandId::MassProp.requires_work_mode());
    let before = revision(&app);
    select(&mut app, &mut session, &[CIRCLE_R2]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("MASSPROP is Viewer-legal");

    let object = diagnostic_text(&outcome, "massprop.object");
    assert!(object.contains("area=12.566371"), "{object}");
    assert!(object.contains("perimeter=12.566371"), "{object}");
    assert!(
        object.contains("bbox min=(-2.000000, -2.000000, 0.000000)"),
        "{object}"
    );
    assert!(
        object.contains("max=(2.000000, 2.000000, 0.000000)"),
        "{object}"
    );
    assert!(
        object.contains("centroid=(0.000000, 0.000000, 0.000000)"),
        "{object}"
    );
    // The disc's second moments are exact: Ix = Iy = pi r^4 / 4 = 4pi, J = 8pi
    // and kx = ky = r/2 = 1.
    let inertia = diagnostic_text(&outcome, "massprop.inertia");
    assert!(
        inertia.contains("Ix=12.566371 Iy=12.566371 Ixy=0.000000 J=25.132741"),
        "{inertia}"
    );
    assert!(inertia.contains("kx=1.000000 ky=1.000000"), "{inertia}");
    assert!(inertia.contains("exact closed form"), "{inertia}");
    // A region run still names the 3D properties it does not model; an exact
    // body is measured by its own selection path (see
    // `tests::drawing::massprop_solid`), never by this 2D summary.
    let solid = diagnostic_text(&outcome, "massprop.solid_unsupported");
    for named in ["volume", "mass", "density", "3D moments of inertia"] {
        assert!(solid.contains(named), "{named} in {solid}");
    }
    let not_implemented = diagnostic_text(&outcome, "massprop.not_implemented");
    assert!(
        not_implemented.contains("Add/Subtract region composition"),
        "{not_implemented}"
    );
    assert!(
        not_implemented.contains("NOT IMPLEMENTED"),
        "{not_implemented}"
    );
    assert!(
        !not_implemented.contains("moments/products of inertia"),
        "the 2D moments are implemented now: {not_implemented}"
    );
    let summary = diagnostic_text(&outcome, "massprop.summary");
    assert!(summary.contains("1 region(s)"), "{summary}");
    let total = diagnostic_text(&outcome, "massprop.summary_inertia");
    assert!(
        total.contains("Ix=12.566371 Iy=12.566371 Ixy=0.000000 J=25.132741"),
        "{total}"
    );
    assert!(total.contains("principal I1=12.566371"), "{total}");
    assert!(total.contains("I2=12.566371"), "{total}");
    // The reported frame is the selection plane's OCS basis, printed with it.
    assert!(
        total.contains("u=(1.000000, 0.000000, 0.000000)"),
        "{total}"
    );
    assert!(
        total.contains("v=(0.000000, 1.000000, 0.000000)"),
        "{total}"
    );
    assert!(
        outcome.measurement.is_none(),
        "no scalar measurement record"
    );
    assert!(outcome.point_report.is_none());
    assert!(outcome.changes.is_none());
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn massprop_ellipse_perimeter_is_labelled_approximate() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);
    select(&mut app, &mut session, &[ELLIPSE_3X1]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("a full ellipse is supported");

    let object = diagnostic_text(&outcome, "massprop.object");
    assert!(object.contains("area=9.424778"), "{object}");
    assert!(
        object.contains("perimeter=~"),
        "the ellipse perimeter is approximate: {object}"
    );
    let approx = diagnostic_text(&outcome, "massprop.approx_ellipse_perimeter");
    assert!(approx.contains("Ramanujan"), "{approx}");
    // The second moments are exact even though the perimeter is not:
    // Ix = pi*a*b^3/4 = 3pi/4 (about the minor-axis-parallel one, i.e. ∫y²) and
    // Iy = pi*a^3*b/4 = 27pi/4, with Ixy = 0 in the ellipse's own frame.
    let inertia = diagnostic_text(&outcome, "massprop.inertia");
    let (ix, iy) = (
        std::f64::consts::PI * 3.0 / 4.0,
        std::f64::consts::PI * 27.0 / 4.0,
    );
    assert!(
        inertia.contains(&format!("Ix={ix:.6} Iy={iy:.6} Ixy=0.000000")),
        "{inertia}"
    );
    assert!(inertia.contains("exact closed form"), "{inertia}");
    assert!(
        object.contains("bbox min=(7.000000, -1.000000, 0.000000)"),
        "{object}"
    );
    assert!(
        object.contains("max=(13.000000, 1.000000, 0.000000)"),
        "{object}"
    );
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn massprop_closed_polyline_area_perimeter_and_centroid_are_exact() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);
    select(&mut app, &mut session, &[RECT_3X4]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("a closed straight polyline is supported");
    let object = diagnostic_text(&outcome, "massprop.object");
    assert!(object.contains("area=12.000000"), "{object}");
    assert!(object.contains("perimeter=14.000000"), "{object}");
    assert!(
        object.contains("centroid=(1.500000, 2.000000, 0.000000)"),
        "{object}"
    );
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn massprop_bulged_polyline_uses_the_exact_arc_area_length_and_centroid() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);
    select(&mut app, &mut session, &[BULGED_RECT]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("a bulged closed polyline is supported");
    let object = diagnostic_text(&outcome, "massprop.object");
    // 3x4 chord ring + a semicircular cap (r = 1.5): 12 + pi*1.5^2/2.
    let area = 12.0 + std::f64::consts::PI * 1.5 * 1.5 / 2.0;
    assert!(object.contains(&format!("area={area:.6}")), "{object}");
    // Straight edges 4 + 3 + 4 = 11 plus the semicircle's pi*1.5.
    let perimeter = 11.0 + std::f64::consts::PI * 1.5;
    assert!(
        object.contains(&format!("perimeter={perimeter:.6}")),
        "{object}"
    );
    // The cap bows outside the bottom edge, so the bounding box reaches y = -1.5
    // (a vertex-only box would stop at y = 0).
    assert!(
        object.contains("bbox min=(0.000000, -1.500000, 0.000000)"),
        "{object}"
    );
    assert!(
        object.contains("max=(3.000000, 4.000000, 0.000000)"),
        "{object}"
    );
    // Area-weighted centroid: (12*(1.5,2) + 1.5^2*pi/2*(1.5,-4r/3pi)) / area.
    let cap_area = std::f64::consts::PI * 1.5 * 1.5 / 2.0;
    let y = (12.0 * 2.0 + cap_area * (-4.0 * 1.5 / (3.0 * std::f64::consts::PI))) / area;
    assert!(
        object.contains(&format!("centroid=(1.500000, {y:.6}, 0.000000)")),
        "{object}"
    );
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn massprop_summary_combines_coplanar_regions_and_refuses_non_coplanar_ones() {
    let (mut app, mut session) = app_with_objects();
    select(&mut app, &mut session, &[CIRCLE_R2, RECT_3X4]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("both regions are on z = 0");
    let summary = diagnostic_text(&outcome, "massprop.summary");
    let total = std::f64::consts::PI * 4.0 + 12.0;
    assert!(summary.contains("2 region(s)"), "{summary}");
    assert!(summary.contains(&format!("area={total:.6}")), "{summary}");

    let (mut app, mut session) = app_with_objects();
    select(&mut app, &mut session, &[CIRCLE_R2, CIRCLE_HIGH]).unwrap();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect_err("z = 0 and z = 5 are not coplanar");
    let text = format!("{error:?}");
    assert!(text.contains("massprop.not_coplanar"), "{text}");
}
#[test]
pub(crate) fn massprop_names_every_unsupported_input() {
    let (mut app, mut session) = app_with_objects();
    let empty = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect_err("an empty selection is refused");
    assert!(
        format!("{empty:?}").contains("massprop.selection"),
        "{empty:?}"
    );

    select(&mut app, &mut session, &[OPEN_POLYLINE]).unwrap();
    let open = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect_err("an open polyline encloses no area");
    assert!(
        format!("{open:?}").contains("massprop.open_polyline"),
        "{open:?}"
    );

    select(&mut app, &mut session, &[ARC]).unwrap();
    let arc = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect_err("an arc is an open curve");
    assert!(format!("{arc:?}").contains("massprop.arc"), "{arc:?}");

    select(&mut app, &mut session, &[CIRCLE_R2]).unwrap();
    let payload = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("MASSPROP takes no payload");
    assert!(
        format!("{payload:?}").contains("massprop.invalid_payload"),
        "{payload:?}"
    );

    // A block-instance member has no addressable entity identity.
    let refs = vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(CIRCLE_R2),
        instance: InstancePath(vec![EntityId(99)]),
        sub_element: None,
    }];
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(refs),
    )
    .unwrap();
    let not_addressable = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect_err("a block member is not addressable");
    assert!(
        format!("{not_addressable:?}").contains("massprop.not_addressable"),
        "{not_addressable:?}"
    );
}

// --- MASSPROP region extension (2026-11-12) ------------------------------
#[test]
pub(crate) fn massprop_closed_spline_is_a_labelled_sample_ring() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);
    select(&mut app, &mut session, &[SPLINE_SQUARE]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MassProp,
        CommandPayload::None,
    )
    .expect("a closed spline is measured through its sample ring");

    let object = diagnostic_text(&outcome, "massprop.object");
    assert!(object.contains("(closed spline (sampled))"), "{object}");
    // The degree-1 control net closes on itself, so the sample ring is exactly the
    // 3x4 rectangle: 12 area, 14 perimeter, centroid in its centre.
    assert!(object.contains("area=12.000000"), "{object}");
    assert!(
        object.contains("perimeter=~14.000000"),
        "the sampled perimeter is labelled approximate: {object}"
    );
    assert!(
        object.contains("centroid=(1.500000, 2.000000, 0.000000)"),
        "{object}"
    );
    assert!(
        object.contains("bbox min=(0.000000, 0.000000, 0.000000)"),
        "{object}"
    );
    let note = diagnostic_text(&outcome, "massprop.approx_spline_region");
    assert!(note.contains("sample ring"), "{note}");
    assert!(note.contains("not closed-form"), "{note}");
    assert!(
        note.contains("second moments"),
        "the note covers the second moments too: {note}"
    );
    // The degree-1 sample ring is exactly the 3x4 rectangle, so its second
    // moments are the rectangle's — but they are labelled as the sample ring's,
    // because the curve itself has no closed form here.
    let inertia = diagnostic_text(&outcome, "massprop.inertia");
    assert!(
        inertia.contains("Ix=16.000000 Iy=9.000000 Ixy=0.000000"),
        "{inertia}"
    );
    assert!(
        inertia.contains("the sample polygon's values, not closed-form"),
        "{inertia}"
    );
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "massprop.approx_ellipse_perimeter"),
        "a spline must not borrow the ellipse's approximation note"
    );
    // The summary counts it as approximate because its perimeter is sampled.
    let summary = diagnostic_text(&outcome, "massprop.summary");
    assert!(summary.contains("perimeter=~"), "{summary}");
    assert_no_write(&app, &session, before);
}
