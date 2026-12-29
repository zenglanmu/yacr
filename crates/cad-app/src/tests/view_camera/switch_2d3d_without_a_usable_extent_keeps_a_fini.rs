#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn switch_2d3d_without_a_usable_extent_keeps_a_finite_positive_distance() {
    // An empty document: the plan camera's unit offset must not survive as a
    // degenerate 3D distance.
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    let empty = app.workspace.viewports[&ViewportId(1)].camera;
    let empty_distance = empty.distance();
    assert!(empty_distance.is_finite());
    assert!(empty_distance > 0.0);
    assert!(empty.camera3d_params().is_ok());

    // A dimensionless document (one point, zero extent) hits the same fallback.
    let (mut app, mut session) = application_with_document();
    let point = Point3 {
        x: 5.0,
        y: 5.0,
        z: 5.0,
    };
    set_document_extent(&mut app, point, point);
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    let degenerate = app.workspace.viewports[&ViewportId(1)].camera;
    let distance = degenerate.distance();
    assert!(distance.is_finite());
    assert!(distance >= camera::MIN_3D_DISTANCE);
    assert!(degenerate.camera3d_params().is_ok());
    // The target still lands on the only point the drawing has.
    assert!((degenerate.target.x - point.x).abs() < 1e-12);
    assert!((degenerate.target.y - point.y).abs() < 1e-12);
    assert!((degenerate.target.z - point.z).abs() < 1e-12);
}

// --- orbit from the plan view ------------------------------------------------
/// Place a 3D viewport at the exact top-down pole, keeping the current distance.
///
/// `SWITCH2D3D` now enters the isometric observation so a real 3D model (and
/// the vendor `spatial` snapshot) is visible on the switch; these tests pin the
/// orbit quaternion/pitch behaviour when the eye starts exactly at the pole
/// (a state a saved top-down 3D view can still hold).
fn top_down_at_current_distance(app: &mut Application) {
    let viewport = app
        .workspace
        .viewports
        .get_mut(&ViewportId(1))
        .expect("active viewport");
    let distance = viewport.camera.distance();
    let target = viewport.camera.target;
    viewport.camera = Camera {
        eye: Point3 {
            x: target.x,
            y: target.y,
            z: target.z + distance,
        },
        target,
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: viewport.camera.projection,
    };
}
/// Convex hull (monotone chain) of 2D points, in screen space.
pub(crate) fn hull_len(points: &[[f64; 2]]) -> usize {
    let mut p: Vec<[f64; 2]> = points.to_vec();
    p.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap()
            .then(a[1].partial_cmp(&b[1]).unwrap())
    });
    p.dedup();
    if p.len() < 3 {
        return p.len();
    }
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 1e-9 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 1e-9 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.len() + upper.len()
}
/// The live 3D defect, reproduced exactly at the app level: entering 3D from
/// the plan view and applying the measured primary drag `dx = +90, dy = +51`
/// (`orbit(yaw = -0.72, pitch = +0.41)`).
///
/// A top-down offset is parallel to the yaw axis, so yaw leaves it unchanged and
/// pitch tilts the eye off `+Z` by exactly the pitch angle: the eye's polar
/// angle must be 0.41 rad (23.5°), not 0. A camera that stays top-down would
/// project the cube to a square; a tilted one must give a 6-vertex silhouette.
#[test]
pub(crate) fn orbit_from_plan_tilts_the_eye_by_the_pitch_angle() {
    let (mut app, mut session) = application_with_document();
    set_document_extent(
        &mut app,
        Point3 {
            x: -1.0,
            y: -1.0,
            z: -1.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    );
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    top_down_at_current_distance(&mut app);
    let framed = app.workspace.viewports[&ViewportId(1)].camera;
    let distance_before = framed.distance();

    app.execute(
        &mut session,
        command(
            CommandId::Orbit,
            CommandPayload::Orbit {
                yaw: -0.72,
                pitch: 0.41,
                pole: crate::OrbitPoleMode::Clamp,
            },
        ),
    )
    .unwrap();
    let camera = app.workspace.viewports[&ViewportId(1)].camera;

    let offset = camera::sub(camera.eye, camera.target);
    let polar = (offset.z / camera::length3(offset)).clamp(-1.0, 1.0).acos();
    assert!(
        (polar - 0.41).abs() < 1e-9,
        "orbit pitch 0.41 must tilt the eye 0.41 rad off +Z, measured {polar}"
    );
    assert!(
        (camera.distance() - distance_before).abs() < 1e-9,
        "orbit must preserve the eye-target distance ({} -> {})",
        distance_before,
        camera.distance()
    );
    // The yaw is real too: the horizontal component of the offset is non-zero.
    let horizontal = (offset.x * offset.x + offset.y * offset.y).sqrt();
    assert!(
        horizontal > 1e-6,
        "the eye must leave the top-down axis, horizontal offset {horizontal}"
    );
    // The tilt magnitude is what the pitch asked for.
    let tilt = (horizontal / offset.z).atan();
    assert!(
        (tilt - 0.41).abs() < 1e-9,
        "tilt must be 0.41 rad, got {tilt}"
    );

    // And the camera's own projection of the cube's 8 corners is a hexagon.
    let size = [256.0, 256.0];
    let corners = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let projected: Vec<[f64; 2]> = corners
        .iter()
        .map(|c| {
            camera
                .world_to_screen(
                    Point3 {
                        x: c[0],
                        y: c[1],
                        z: c[2],
                    },
                    size,
                )
                .expect("every cube corner is in front of the camera")
        })
        .collect();
    assert_eq!(
        hull_len(&projected),
        6,
        "an oblique cube projects to a 6-vertex silhouette, projected {projected:?}"
    );
}
/// The host's **real** 3D drag path emits one `Orbit` command per pointer move
/// (`crates/cad-host/src/input/pointer.rs`: `orbit_delta(from, point)` on every
/// move), not one command for the whole gesture. Each increment is small, so the
/// camera must *accumulate* them: a downward drag has to keep tilting the eye in
/// one direction.
///
/// Regression (the measured live defect): the pitch axis was derived as
/// `horizontal × +Z`, which is the negative of screen right. The first increment
/// tilted the eye off `+Z`, and every following increment tilted it back, so the
/// gesture ended a few milliradians off top-down - the cube's `+Z` face rendered
/// as a rotated square with no internal edges. 36 increments of the measured
/// drag (`dx = +90, dy = +51` in the probe) must therefore land on the same
/// 0.18 rad polar angle a single combined orbit produces.
#[test]
pub(crate) fn incremental_orbit_accumulates_the_pitch() {
    let (mut app, mut session) = application_with_document();
    set_document_extent(
        &mut app,
        Point3 {
            x: -1.0,
            y: -1.0,
            z: -1.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    );
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    top_down_at_current_distance(&mut app);
    let camera_before = app.workspace.viewports[&ViewportId(1)].camera;
    let distance = camera_before.distance();

    // 90 px right / 51 px down at the host's 100 % rate (0.0035 rad/px) over 36
    // moves: the same drag the live primary gesture produces at the default
    // sensitivity (`interaction.orbitSensitivityPercent = 100`).
    const MOVES: usize = 36;
    let total_yaw = -90.0 * 0.0035;
    let total_pitch = 51.0 * 0.0035;
    for _ in 0..MOVES {
        app.execute(
            &mut session,
            command(
                CommandId::Orbit,
                CommandPayload::Orbit {
                    yaw: total_yaw / MOVES as f64,
                    pitch: total_pitch / MOVES as f64,
                    pole: crate::OrbitPoleMode::Clamp,
                },
            ),
        )
        .unwrap();
    }

    let camera = app.workspace.viewports[&ViewportId(1)].camera;
    let offset = camera::sub(camera.eye, camera.target);
    let polar = (offset.z / camera::length3(offset)).clamp(-1.0, 1.0).acos();
    assert!(
        (polar - total_pitch).abs() < 1e-6,
        "an incremental orbit must accumulate to the full pitch: expected {} rad, measured {polar}",
        total_pitch
    );
    assert!(
        (camera.distance() - distance).abs() < 1e-9,
        "the increments must preserve the eye-target distance"
    );

    // The tilted camera's own projection of the cube no longer matches the
    // top-down square face the cancelled pitch used to leave behind: the top face
    // is foreshortened and a side face shows, so the outline moves by whole
    // pixels. (The old six-vertex hexagon expectation belonged to the 0.008 rad/px
    // rate's ~0.41 rad tilt; at the current 0.0035 rad/px base rate the same
    // measured drag tilts by ~0.18 rad, which exposes one side face — a
    // quadrilateral outline — not two.)
    let size = [926.0, 341.0];
    let corners = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let project = |camera: &crate::Camera| -> Vec<[f64; 2]> {
        corners
            .iter()
            .map(|c| {
                camera
                    .world_to_screen(
                        Point3 {
                            x: c[0],
                            y: c[1],
                            z: c[2],
                        },
                        size,
                    )
                    .expect("every cube corner is in front of the camera")
            })
            .collect()
    };
    let projected = project(&camera);
    let top_down = project(&camera_before);
    assert_eq!(
        hull_len(&projected),
        4,
        "the foreshortened frame projects to a quadrilateral outline, projected {projected:?}"
    );
    assert!(
        projected
            .iter()
            .zip(top_down.iter())
            .any(|(tilted, square)| (tilted[0] - square[0]).abs() > 1.0
                || (tilted[1] - square[1]).abs() > 1.0),
        "the orbited outline must differ from the top-down square face: \
         {projected:?} vs {top_down:?}"
    );
    // Nothing degenerates into the camera's own up hint.
    assert!(camera.camera3d_params().is_ok());
    let basis = camera.view_basis().unwrap();
    assert!(basis.is_orthonormal(1e-9));
}

// --- FIT inside an observation ----------------------------------------------
/// Replace the open document's drawing with `entities` on layer `0`.
pub(crate) fn set_document_entities(app: &mut Application, entities: Vec<cad_db::DbEntity>) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}
