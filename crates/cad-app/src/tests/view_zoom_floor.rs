//! Perspective zoom floors: a wheel burst must not collapse the camera into the
//! document.
//!
//! Split from `view_camera.rs` when that file reached the 1000-line code gate;
//! the fixture (`application_with_document`/`command`) and the extent helper are
//! the same ones the view contracts use.

use super::view_camera::set_document_extent;
use super::*;

/// A wheel burst must not collapse the perspective camera into the document.
///
/// The absolute `MIN_3D_DISTANCE` used to let a metre-scale model's eye reach
/// the target after a few dozen notches; the near plane then clips the model
/// and the viewport reads as frozen (switching back to 2D restored the saved
/// camera). The application now floors the dolly at 1 % of the document's
/// bounding-sphere radius, and an orbit preserves that distance.
#[test]
fn perspective_zoom_stops_at_the_model_relative_floor_and_orbit_keeps_it() {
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
    let size = app.workspace.viewports[&ViewportId(1)].logical_size;
    let centre = [size[0] * 0.5, size[1] * 0.5];
    for _ in 0..80 {
        app.execute(
            &mut session,
            command(
                CommandId::Zoom,
                CommandPayload::ZoomAt {
                    factor: 2.0,
                    cursor: centre,
                },
            ),
        )
        .unwrap();
    }
    let distance = app.workspace.viewports[&ViewportId(1)].camera.distance();
    // The half-diagonal of the 2×2×2 extent; the same measure `enter_3d` frames.
    let floor = camera::min_3d_distance_for_radius(3.0_f64.sqrt());
    assert!(
        distance >= floor - 1e-12,
        "zoom collapsed to {distance}, below the model floor {floor}"
    );
    assert!(
        distance <= floor * 1.000_001,
        "eighty 2× notches did not reach the floor ({distance} vs {floor})"
    );

    app.execute(
        &mut session,
        command(
            CommandId::Orbit,
            CommandPayload::Orbit {
                yaw: 0.2,
                pitch: 0.1,
                pole: crate::OrbitPoleMode::Clamp,
            },
        ),
    )
    .unwrap();
    let after = app.workspace.viewports[&ViewportId(1)].camera.distance();
    assert!(
        (after - distance).abs() < 1e-9,
        "an orbit keeps the floored distance ({after} vs {distance})"
    );
}
