#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_bulged_profile_or_path_is_refused_by_name() {
    let mut bulged = square(PROFILE);
    if let SemanticGeometry::Polyline { bulges, .. } = &mut bulged.geometry {
        bulges[0] = 0.5;
    }
    let (mut app, mut session) = app_with(vec![
        bulged,
        polyline(PATH, vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)], false),
    ]);
    let text = refusal_text(follow_me(&mut app, &mut session, &[PROFILE, PATH]).unwrap_err());
    assert!(text.starts_with("followme.profile_unsupported:"), "{text}");
}
#[test]
pub(crate) fn a_non_planar_profile_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![
        polyline(
            PROFILE,
            vec![
                p3(0.0, 0.0, 0.0),
                p3(1.0, 0.0, 0.0),
                p3(1.0, 1.0, 0.5),
                p3(0.0, 1.0, 0.0),
            ],
            true,
        ),
        polyline(PATH, vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)], false),
    ]);
    let text = refusal_text(follow_me(&mut app, &mut session, &[PROFILE, PATH]).unwrap_err());
    assert!(text.starts_with("followme.profile_not_planar:"), "{text}");
}
#[test]
pub(crate) fn a_self_intersecting_profile_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![
        polyline(
            PROFILE,
            vec![
                p3(0.0, 0.0, 0.0),
                p3(1.0, 1.0, 0.0),
                p3(1.0, 0.0, 0.0),
                p3(0.0, 1.0, 0.0),
            ],
            true,
        ),
        polyline(PATH, vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)], false),
    ]);
    let text = refusal_text(follow_me(&mut app, &mut session, &[PROFILE, PATH]).unwrap_err());
    assert!(
        text.starts_with("followme.profile_self_intersecting:"),
        "{text}"
    );
}
#[test]
pub(crate) fn a_closed_profile_with_a_line_path_is_not_ambiguous() {
    // A closed polyline can only be the profile, so the LINE row is the path.
    let (mut app, mut session) = app_with(vec![
        square(PROFILE),
        line(PATH, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 2.0)),
    ]);
    let outcome = follow_me(&mut app, &mut session, &[PROFILE, PATH]).expect("the sweep runs");
    let mesh = created_mesh(&app, &outcome);
    assert!(
        (volume(&mesh) - 2.0).abs() < 1e-9,
        "volume {}",
        volume(&mesh)
    );
}
#[test]
pub(crate) fn an_open_polyline_plus_line_rows_is_ambiguous() {
    // Both an open polyline and a LINE row could be the path; the command names
    // the ambiguity instead of picking one.
    let (mut app, mut session) = app_with(vec![
        square(PROFILE),
        polyline(PATH, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 2.0)], false),
        line(RING_A, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
    ]);
    let text =
        refusal_text(follow_me(&mut app, &mut session, &[PROFILE, PATH, RING_A]).unwrap_err());
    assert!(text.starts_with("followme.ambiguous:"), "{text}");
}
