//! `SECTIONPROPS`: read-only section properties of closed planar profiles.
//!
//! The HATCH- and spline-bounded cases live in `section_props_hatch_spline`;
//! they import the fixture helpers marked `pub(super)` here.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_domain::{
    HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane, HatchStyle,
};
use cad_geometry::clamped_uniform_knots;

pub(super) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

pub(super) fn rectangle(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                p3(10.0, 4.0, 0.0),
                p3(0.0, 4.0, 0.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

pub(super) fn select(session: &mut SessionState, id: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

pub(super) fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionProps,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn section_props_reports_a_rectangle_section_and_writes_nothing() {
    let (mut app, mut session) = app_with(vec![rectangle(10)]);
    select(&mut session, 10);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    assert!(outcome.changes.is_none(), "a report writes nothing");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in [
        "area=40.000000",
        "centroid=(5.000000, 2.000000)",
        "Ix=53.333333",
        "Iy=333.333333",
        "Ixy=0.000000",
        "major 333.333333",
        "minor 53.333333",
        "Sx=26.666667",
        "Sy=66.666667",
        "S1=66.666667",
        "S2=26.666667",
        "Zx=40.000000",
        "Zy=100.000000",
        "Z1=100.000000",
        "Z2=40.000000",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("S is approximate"),
        "a straight polygon has an exact extreme fibre: {}",
        summary.message
    );
}

#[test]
fn section_props_refuses_empty_selection_non_profiles_and_a_payload() {
    let (mut app, mut session) = app_with(vec![
        rectangle(10),
        ent(
            20,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            20,
        ),
    ]);
    let error = run(&mut app, &mut session, CommandPayload::None).expect_err("no selection");
    assert!(
        format!("{error}").contains("sectionprops.selection"),
        "{error}"
    );
    select(&mut session, 20);
    let error =
        run(&mut app, &mut session, CommandPayload::None).expect_err("a LINE is not a profile");
    assert!(
        format!("{error}").contains("sectionprops.not_profile"),
        "{error}"
    );
    select(&mut session, 10);
    let error = run(&mut app, &mut session, CommandPayload::Points(vec![]))
        .expect_err("SECTIONPROPS takes no payload");
    assert!(
        format!("{error}").contains("sectionprops.invalid_payload"),
        "{error}"
    );
}

#[test]
fn section_props_plastic_modulus_subtracts_a_hole() {
    let square = |min: f64, max: f64, external: bool| {
        let mut flags = HatchLoopFlags::POLYLINE;
        if external {
            flags |= HatchLoopFlags::EXTERNAL;
        }
        HatchLoop::new(
            vec![[min, min], [max, min], [max, max], [min, max]],
            vec![0.0; 4],
            HatchLoopFlags(flags),
        )
    };
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![square(0.0, 10.0, true), square(3.0, 7.0, false)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary");
    for expected in ["area=84.000000", "Zx=234.000000", "Zy=234.000000"] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("Z is NOT IMPLEMENTED"),
        "a parity-signed hole must subtract: {}",
        summary.message
    );
}

pub(super) fn circle(id: u128, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        id as i64,
    )
}

pub(super) fn ellipse(id: u128, major_axis: Point3, ratio: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Ellipse {
            center: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis,
            ratio,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        id as i64,
    )
}

pub(super) fn summary(outcome: &CommandOutcome) -> &Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.summary")
        .expect("sectionprops.summary")
}

#[test]
fn section_props_uses_exact_circle_extreme_fibres_and_plastic_moduli() {
    let (mut app, mut session) = app_with(vec![circle(10, 5.0)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Ix=490.873852",
        "Iy=490.873852",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a circle has exact S and Z: {}",
        summary.message
    );
}

#[test]
fn section_props_uses_exact_ellipse_extreme_fibres_and_plastic_moduli() {
    let (mut app, mut session) = app_with(vec![ellipse(10, p3(5.0, 0.0, 0.0), 0.4)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=31.415927",
        "Ix=31.415927",
        "Iy=196.349541",
        "Sx=15.707963",
        "Sy=39.269908",
        "S1=39.269908",
        "S2=15.707963",
        "Zx=26.666667",
        "Zy=66.666667",
        "Z1=66.666667",
        "Z2=26.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a full ellipse has exact S and Z: {}",
        summary.message
    );
}

#[test]
fn section_props_projects_a_rotated_ellipse_into_the_selection_frame() {
    let half = 5.0 / 2.0f64.sqrt();
    let (mut app, mut session) = app_with(vec![ellipse(10, p3(half, half, 0.0), 0.4)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "Ix=113.882734",
        "Iy=113.882734",
        "Ixy=82.466807",
        "Sx=29.907071",
        "Sy=29.907071",
        "Zx=50.771821",
        "Zy=50.771821",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a rotated full ellipse is still exact: {}",
        summary.message
    );
}

#[test]
fn section_props_uses_exact_union_properties_for_disjoint_circles() {
    let (mut app, mut session) = app_with(vec![circle(10, 5.0), {
        let mut second = circle(20, 5.0);
        if let SemanticGeometry::Circle { center, .. } = &mut second.geometry {
            center.x = 20.0;
        }
        second
    }]);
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
        "centroid=(10.000000, 0.000000)",
        "Ix=981.747704",
        "Iy=16689.710972",
        "Sx=196.349541",
        "Sy=1112.647398",
        "S1=1112.647398",
        "S2=196.349541",
        "Zx=333.333333",
        "Zy=1570.796327",
        "Z1=1570.796327",
        "Z2=333.333333",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a disjoint union of circles is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_keeps_the_sampled_note_for_a_spline_selection() {
    let (mut app, mut session) = app_with(vec![circle(10, 5.0), closed_spline(20)]);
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
    assert!(
        summary.message.contains("S and Z are approximate"),
        "a circle plus a spline still uses the outline path: {}",
        summary.message
    );
}

pub(super) fn closed_spline(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 3,
            knots: clamped_uniform_knots(5, 3),
            control_points: vec![
                p3(-5.0, -5.0, 0.0),
                p3(5.0, -5.0, 0.0),
                p3(5.0, 5.0, 0.0),
                p3(-5.0, 5.0, 0.0),
                p3(-5.0, -5.0, 0.0),
            ],
            weights: vec![1.0, 0.8, 1.0, 0.8, 1.0],
            closed: true,
        },
        id as i64,
    )
}

pub(super) fn bulged_polyline_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    let k = radius / 2.0f64.sqrt();
    ent(
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p3(cx - k, cy - k, 0.0),
                p3(cx + k, cy - k, 0.0),
                p3(cx + k, cy + k, 0.0),
                p3(cx - k, cy + k, 0.0),
            ],
            bulges: vec![std::f64::consts::FRAC_PI_8.tan(); 4],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

#[test]
fn section_props_integrates_a_bulged_polyline_circle_exactly() {
    let (mut app, mut session) = app_with(vec![bulged_polyline_circle(10, 0.0, 0.0, 5.0)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a bulged polyline circle is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("line/arc boundary regions"),
        "{}",
        exact.message
    );
}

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
