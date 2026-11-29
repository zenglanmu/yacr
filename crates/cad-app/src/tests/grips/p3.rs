#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// A `DbEntity` carrying `geometry` (the grip model reads only `id` and
/// `geometry`; the rest is the ordinary scaffolding every stored entity has).
pub(crate) fn ent(id: u128, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}
pub(crate) fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(x1, y1, 0.0),
        end: p3(x2, y2, 0.0),
    }
}
/// A grip-less geometry, used wherever a test needs "an entity that exposes no
/// handle at all".
///
/// `SPLINE` used to play this role (it now has control-point grips, pinned in
/// `crates/cad-app/src/tests/grips_spline.rs`), then `INSERT` did — it now exposes
/// the block reference's insertion-point grip, pinned in
/// `crates/cad-app/src/tests/grips_insert.rs`. The fixture is therefore a
/// `MULTILEADER`: its annotation text is deliberately **not** exposed through a
/// text insertion-point handle in this build, so the whole kind stays on the
/// refusal list. The leader runs through the origin (`0,0` → `5,0` → `8,0` with a
/// landing at `10,5`), so a query placed exactly on one of its vertices still
/// misses — there is no handle to hit.
pub(crate) fn multi_leader() -> SemanticGeometry {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 2.0,
            landing_gap: 0.1,
            arrowhead_size: 0.5,
            text_height: 0.2,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::None,
        text: MLeaderText {
            string: String::new(),
            location: p3(0.0, 0.0, 0.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: p3(10.0, 5.0, 0.0),
            dogleg_vector: p3(1.0, 0.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0), p3(8.0, 0.0, 0.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    SemanticGeometry::MultiLeader(Box::new(geometry))
}
pub(crate) fn grip_id(entity: u128, kind: GripKind, index: u8) -> GripId {
    GripId {
        entity: EntityId(entity),
        kind,
        index,
    }
}
/// The message of a refusal, insisting on one of the two variants the model
/// documents (a `NotImplemented`/`StaleResult` would mean a silent placeholder
/// slipped in).
pub(crate) fn reason(error: CadError) -> String {
    match error {
        CadError::Unsupported(message) | CadError::InvalidInput(message) => message,
        other => panic!("unexpected refusal variant: {other:?}"),
    }
}
pub(crate) fn assert_reason(error: CadError, code: &str) {
    let message = reason(error);
    assert!(
        message.starts_with(code),
        "expected reason {code:?}, got {message:?}"
    );
}
pub(crate) fn assert_bits_eq(actual: Point3, expected: Point3, what: &str) {
    assert_eq!(
        (actual.x.to_bits(), actual.y.to_bits(), actual.z.to_bits()),
        (
            expected.x.to_bits(),
            expected.y.to_bits(),
            expected.z.to_bits()
        ),
        "{what} must stay bit-identical: {actual:?} vs {expected:?}"
    );
}
/// The documented exact midpoint of two stored points, computed independently of
/// the model (`(start + end) * 0.5`).
pub(crate) fn midpoint_of(start: Point3, end: Point3) -> Point3 {
    Point3 {
        x: (start.x + end.x) * 0.5,
        y: (start.y + end.y) * 0.5,
        z: (start.z + end.z) * 0.5,
    }
}
pub(crate) fn sub3(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn len3(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

// ---------------------------------------------------------------------------
// 1. Which handles exist, and in which order
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn line_exposes_two_endpoint_grips_then_the_midpoint() {
    let entity = ent(7, line(1.0, 2.0, 30.5, -4.25));
    let grips = grips_for_entity(&entity);
    assert_eq!(
        grips.len(),
        3,
        "a LINE has two endpoint grips and one midpoint grip"
    );
    assert_eq!(
        grips[0],
        Grip {
            id: grip_id(7, GripKind::Endpoint, 0),
            position: p3(1.0, 2.0, 0.0),
        },
        "index 0 is `start`"
    );
    assert_eq!(
        grips[1],
        Grip {
            id: grip_id(7, GripKind::Endpoint, 1),
            position: p3(30.5, -4.25, 0.0),
        },
        "index 1 is `end`"
    );
    assert_eq!(
        grips[2],
        Grip {
            id: grip_id(7, GripKind::Midpoint, 2),
            position: p3(15.75, -1.125, 0.0),
        },
        "index 2 is the exact f64 midpoint (start + end) * 0.5"
    );
}
#[test]
pub(crate) fn point_exposes_one_point_grip() {
    let entity = ent(9, SemanticGeometry::Point(p3(-3.0, 0.5, 8.0)));
    let grips = grips_for_entity(&entity);
    assert_eq!(grips.len(), 1, "a POINT has exactly one grip");
    assert_eq!(
        grips[0],
        Grip {
            id: grip_id(9, GripKind::Point, 0),
            position: p3(-3.0, 0.5, 8.0),
        }
    );
}

// ---------------------------------------------------------------------------
// 2. The refusal list: one assertion per kind, so a partial implementation of
//    any of them has to come back and update *that* test on purpose. `CIRCLE`
//    and `ARC` are no longer on this list (they have their own handles, pinned
//    in `crates/cad-app/src/tests/grips_curves.rs`), neither is `POLYLINE`
//    (vertex grips, pinned in `crates/cad-app/src/tests/grips_polyline.rs`),
//    neither is `ELLIPSE` (centre + axis grips, pinned in
//    `crates/cad-app/src/tests/grips_ellipse.rs`), and neither is `SPLINE`
//    (control-point grips, pinned in `crates/cad-app/src/tests/grips_spline.rs`).
//    `TEXT`/`MTEXT` is no longer on it either (one insertion-point grip, pinned in
//    `crates/cad-app/src/tests/grips_text.rs`), and neither is `INSERT`'s own
//    block-reference placement (one insertion-point grip, pinned in
//    `crates/cad-app/src/tests/grips_insert.rs`); `MULTILEADER` is the fixture
//    that genuinely has none.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn ellipse_exposes_a_centre_and_axis_grips() {
    // A full ellipse is no longer on the refusal list: it has its own handles
    // (pinned in `tests::grips_ellipse`). This assertion keeps the shape of the
    // list honest — the kind has a grip model at all.
    let entity = ent(
        1,
        SemanticGeometry::Ellipse {
            center: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
    );
    assert_eq!(grips_for_entity(&entity).len(), 5);
}
// `TEXT` used to be the fixture of `text_exposes_no_grips` here; it now exposes
// one insertion-point grip (`GripKind::Insertion` 0), pinned in
// `crates/cad-app/src/tests/grips_text.rs`, and `INSERT` used to be the remaining
// fixture — it now exposes the block reference's insertion point (pinned in
// `crates/cad-app/src/tests/grips_insert.rs`). `MULTILEADER` is the fixture for
// "an entity that genuinely exposes no handle at all".
#[test]
pub(crate) fn multi_leader_exposes_no_grips() {
    let entity = ent(5, multi_leader());
    assert!(grips_for_entity(&entity).is_empty());
}

// ---------------------------------------------------------------------------
// 3. Hit-testing: nearest within tolerance, nothing outside, skip empty
//    entities, deterministic tie-break.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn grip_hit_picks_the_nearest_handle_within_tolerance() {
    let entity = ent(7, line(0.0, 0.0, 10.0, 0.0));
    // Nearer to `end` (10, 0) than to `start` (0, 0).
    let hit = grip_hit([entity.clone()].iter(), p3(10.2, 0.3, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(7, GripKind::Endpoint, 1));

    // Nearer to `start`.
    let hit = grip_hit([entity].iter(), p3(0.4, -0.4, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(7, GripKind::Endpoint, 0));
}
#[test]
pub(crate) fn grip_hit_returns_none_outside_tolerance_and_for_degenerate_inputs() {
    let entity = ent(7, line(0.0, 0.0, 10.0, 0.0));
    assert!(
        grip_hit([entity.clone()].iter(), p3(5.0, 5.0, 0.0), 1.0).is_none(),
        "no handle within the tolerance"
    );
    // Exactly at the tolerance is a hit; just beyond it is not.
    assert!(grip_hit([entity.clone()].iter(), p3(0.0, 1.0, 0.0), 1.0).is_some());
    assert!(grip_hit([entity.clone()].iter(), p3(0.0, 1.0 + 1e-9, 0.0), 1.0).is_none());
    // Zero tolerance only hits an exactly coincident handle.
    assert!(grip_hit([entity.clone()].iter(), p3(0.0, 0.0, 0.0), 0.0).is_some());
    // Negative / non-finite tolerance and non-finite query points never hit.
    for tolerance in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(
            grip_hit([entity.clone()].iter(), p3(0.0, 0.0, 0.0), tolerance).is_none(),
            "tolerance {tolerance:?} must not hit"
        );
    }
    for world in [p3(f64::NAN, 0.0, 0.0), p3(0.0, f64::INFINITY, 0.0)] {
        assert!(grip_hit([entity.clone()].iter(), world, 1.0).is_none());
    }
}
#[test]
pub(crate) fn grip_hit_skips_entities_that_expose_no_grips() {
    let leader = ent(1, multi_leader());
    // A query sitting exactly on one of the MULTILEADER's stored leader vertices
    // still misses: the kind exposes no handle at all. (`TEXT` and `INSERT` were
    // the fixtures here until they got their insertion-point grips; those paths are
    // now covered — in the opposite direction — by `tests::grips_text` and
    // `tests::grips_insert`.)
    assert!(grip_hit([leader.clone()].iter(), p3(5.0, 0.0, 0.0), 1.0).is_none());

    // A real grip elsewhere still wins while the grip-less entities are skipped.
    let line = ent(3, line(20.0, 0.0, 30.0, 0.0));
    let hit = grip_hit([leader, line].iter(), p3(20.1, 0.0, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(3, GripKind::Endpoint, 0));
}
#[test]
pub(crate) fn grip_hit_tie_goes_to_the_first_candidate_in_input_order() {
    // Two POINT entities at the same distance from the query point: the earlier
    // entity of the input wins (documented tie-break).
    let left = ent(11, SemanticGeometry::Point(p3(-2.0, 0.0, 0.0)));
    let right = ent(12, SemanticGeometry::Point(p3(2.0, 0.0, 0.0)));
    let hit =
        grip_hit([left.clone(), right.clone()].iter(), p3(0.0, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(hit.id, grip_id(11, GripKind::Point, 0), "first entity wins");
    let hit = grip_hit([right, left].iter(), p3(0.0, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(12, GripKind::Point, 0),
        "input order decides, not entity id"
    );

    // Within one LINE the candidates are `start` (0), `end` (1) and the midpoint
    // (2). At a quarter of the line the query is exactly equidistant from
    // `start` and the midpoint: the earlier grip of the list (index 0) wins.
    let line = ent(13, line(0.0, 0.0, 2.0, 0.0));
    let hit = grip_hit([line.clone()].iter(), p3(0.5, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(13, GripKind::Endpoint, 0),
        "start wins the exact tie with the midpoint (lower index)"
    );
    // At the exact midpoint the midpoint grip is strictly closer than both
    // endpoints, so it is a midpoint hit, not a tie.
    let hit = grip_hit([line].iter(), p3(1.0, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(hit.id, grip_id(13, GripKind::Midpoint, 2));
}

// ---------------------------------------------------------------------------
// 3b. Plan-view hit-testing (`grip_hit_planar`): same rules, x/y distance only.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn grip_hit_planar_picks_the_nearest_handle_within_tolerance() {
    let entity = ent(7, line(0.0, 0.0, 10.0, 0.0));
    let hit = grip_hit_planar([entity.clone()].iter(), p3(10.2, 0.3, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(7, GripKind::Endpoint, 1));
    assert_bits_eq(hit.position, p3(10.0, 0.0, 0.0), "the stored handle");

    let hit = grip_hit_planar([entity].iter(), p3(0.4, -0.4, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(7, GripKind::Endpoint, 0));
}
#[test]
pub(crate) fn grip_hit_planar_ignores_z_where_the_3d_rule_misses() {
    // A LINE drawn at z = 5, aimed at from the plan view: the pointer resolves
    // onto the work plane (z = 0), so the 3D rule misses the handle it is sitting
    // on while the plan-view rule hits it.
    let elevated = ent(
        21,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 5.0),
            end: p3(10.0, 0.0, 5.0),
        },
    );
    let plan = p3(10.1, 0.0, 0.0);
    assert!(
        grip_hit([elevated.clone()].iter(), plan, 1.0).is_none(),
        "the 3D rule measures the elevation difference"
    );
    let hit = grip_hit_planar([elevated].iter(), plan, 1.0).expect("the plan-view rule hits");
    assert_eq!(hit.id, grip_id(21, GripKind::Endpoint, 1));
    assert_bits_eq(
        hit.position,
        p3(10.0, 0.0, 5.0),
        "the position stays the stored 3D handle, never a projected one",
    );
}
#[test]
pub(crate) fn grip_hit_planar_returns_none_outside_tolerance_and_for_degenerate_inputs() {
    let entity = ent(7, line(0.0, 0.0, 10.0, 0.0));
    assert!(grip_hit_planar([entity.clone()].iter(), p3(5.0, 5.0, 0.0), 1.0).is_none());
    // Exactly at the tolerance is a hit; just beyond it is not.
    assert!(grip_hit_planar([entity.clone()].iter(), p3(0.0, 1.0, 0.0), 1.0).is_some());
    assert!(grip_hit_planar([entity.clone()].iter(), p3(0.0, 1.0 + 1e-9, 0.0), 1.0).is_none());
    // Zero tolerance only hits an exactly coincident handle in x/y (z is ignored).
    assert!(grip_hit_planar([entity.clone()].iter(), p3(0.0, 0.0, 42.0), 0.0).is_some());
    // Negative / non-finite tolerance and non-finite query points never hit.
    for tolerance in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(
            grip_hit_planar([entity.clone()].iter(), p3(0.0, 0.0, 0.0), tolerance).is_none(),
            "tolerance {tolerance:?} must not hit"
        );
    }
    for world in [p3(f64::NAN, 0.0, 0.0), p3(0.0, f64::INFINITY, 0.0)] {
        assert!(grip_hit_planar([entity.clone()].iter(), world, 1.0).is_none());
    }
    // A stored handle with a non-finite coordinate never hits, on any axis: the
    // ignored z must not turn a corrupt position into a hit.
    let corrupt = ent(
        22,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, f64::NAN),
            end: p3(10.0, 0.0, 0.0),
        },
    );
    assert!(
        grip_hit_planar([corrupt].iter(), p3(0.0, 0.0, 0.0), 1.0).is_none(),
        "a NaN stored z is still a corrupt handle, never a hit"
    );
}
#[test]
pub(crate) fn grip_hit_planar_skips_entities_that_expose_no_grips() {
    let leader = ent(1, multi_leader());
    assert!(grip_hit_planar([leader.clone()].iter(), p3(0.0, 0.0, 0.0), 1.0).is_none());
    let line = ent(3, line(20.0, 0.0, 30.0, 0.0));
    let hit = grip_hit_planar([leader, line].iter(), p3(20.1, 0.0, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(3, GripKind::Endpoint, 0));
}
