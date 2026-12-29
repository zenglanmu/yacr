
#[test]
fn typed_tool_points_map_through_the_active_ucs() {
    let session = fresh_session();
    let error = session
        .capture_tool_point(f64::NAN, 0.0, 0.0, false)
        .expect_err("non-finite input is refused");
    assert_eq!(
        error,
        "tool.point_not_finite: a typed coordinate must be finite"
    );
    let error = session
        .capture_tool_point(1.0, 2.0, 0.0, true)
        .expect_err("relative without a base is refused");
    assert_eq!(
        error,
        "tool.point_relative_without_base: a relative coordinate needs a previous point"
    );

    session.command("UCS Z 90").expect("UCS Z 90 is admitted");
    session.command("LINE").expect("LINE is admitted");
    session
        .capture_tool_point(10.0, 0.0, 0.0, false)
        .expect("an absolute UCS point is captured");
    let last = session
        .core
        .controller
        .borrow()
        .last_draw_point()
        .expect("a captured point");
    assert_point_close(
        last,
        Point3 {
            x: 0.0,
            y: 10.0,
            z: 0.0,
        },
    );
    session
        .capture_tool_point(2.0, 0.0, 0.0, true)
        .expect("a relative UCS offset is captured");
    let last = session
        .core
        .controller
        .borrow()
        .last_draw_point()
        .expect("a captured point");
    assert_point_close(
        last,
        Point3 {
            x: 0.0,
            y: 12.0,
            z: 0.0,
        },
    );
}

#[test]
fn ucs_named_projects_saved_rows_with_their_plane_basis() {
    let session = fresh_session();
    session
        .command("UCS Z 30")
        .expect("UCS Z rotates the work plane");
    session
        .command("UCS SAVE Wall Plane")
        .expect("UCS SAVE stores the named row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.ucs_named.len(), 1);
    let row = &status.ucs_named[0];
    assert_eq!(row.name, "Wall Plane");
    assert_eq!(row.origin, [0.0, 0.0, 0.0]);
    assert_point_close(
        Point3 {
            x: row.x_axis[0],
            y: row.x_axis[1],
            z: row.x_axis[2],
        },
        Point3 {
            x: 30_f64.to_radians().cos(),
            y: 30_f64.to_radians().sin(),
            z: 0.0,
        },
    );
    assert_eq!(row.z_axis, [0.0, 0.0, 1.0]);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["ucsNamed"][0]["name"], "Wall Plane");
    assert_eq!(
        value["ucsNamed"][0]["zAxis"],
        serde_json::json!([0.0, 0.0, 1.0])
    );

    session
        .command("UCSMAN DELETE Wall Plane")
        .expect("UCSMAN DELETE removes it");
    let after = session.snapshot(None, None, 0);
    assert!(after.ucs_named.is_empty());
}
