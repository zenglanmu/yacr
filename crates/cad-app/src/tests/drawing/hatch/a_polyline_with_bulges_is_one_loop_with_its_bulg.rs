#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_polyline_with_bulges_is_one_loop_with_its_bulges_preserved() {
    // A closed bulged polyline (a half-disc-ish shape) keeps its points/bulges;
    // only a created circle is rewritten into exact arc segments.
    let bulged = SemanticGeometry::Polyline {
        points: vec![p3(-5.0, 0.0, 0.0), p3(5.0, 0.0, 0.0), p3(0.0, 5.0, 0.0)],
        bulges: vec![1.0, 0.0, 0.0],
        closed: true,
        width: 0.0,
    };
    let (mut app, mut session) = hatch_app(vec![(1, bulged)]);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    assert_eq!(hatch.loops()[0].points.len(), 3);
    assert_eq!(hatch.loops()[0].bulges, vec![1.0, 0.0, 0.0]);
    assert!(filled_area(hatch) > 0.0, "the bulged loop is filled");
}

// ---------------------------------------------------------------------------
// Refusals (explicit, named, no transaction)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn an_empty_selection_is_refused_by_name() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    assert_refused(&mut app, &mut session, &[], "at least one selected");
}
#[test]
pub(crate) fn unsupported_boundary_kinds_are_refused_by_name() {
    // A lone LINE is now a stitched-chain candidate, and one edge can never close
    // a loop: the named refusal is the open chain (was "AcDbLine — no boundary
    // stitcher" before LINE/ARC stitching existed).
    let (mut app, mut session) = hatch_app(vec![(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
    )]);
    assert_refused(&mut app, &mut session, &[1], "hatch.boundary_open");

    // An open polyline is not a closed loop.
    let (mut app, mut session) = hatch_app(vec![(
        1,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(5.0, 0.0), point(5.0, 5.0)],
            bulges: vec![0.0; 3],
            closed: false,
            width: 0.0,
        },
    )]);
    assert_refused(&mut app, &mut session, &[1], "open polyline");

    // An ellipse arc is not a closed loop.
    let (mut app, mut session) = hatch_app(vec![(
        1,
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::PI,
        },
    )]);
    assert_refused(&mut app, &mut session, &[1], "arc, not a closed loop");

    // A spline boundary is NOT IMPLEMENTED.
    let (mut app, mut session) = hatch_app(vec![(
        1,
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![
                point(0.0, 0.0),
                point(1.0, 2.0),
                point(2.0, -2.0),
                point(3.0, 0.0),
            ],
            weights: vec![1.0; 4],
            closed: false,
        },
    )]);
    assert_refused(&mut app, &mut session, &[1], "AcDbSpline");
}
#[test]
pub(crate) fn a_selection_that_is_not_coplanar_with_one_normal_is_refused() {
    // A polyline at z=5 is parallel to the circle's plane but not on it.
    let (mut app, mut session) = hatch_app(vec![
        circle(1, 0.0, 0.0, 0.0, 5.0),
        square(2, -2.0, 2.0, 5.0),
    ]);
    assert_refused(&mut app, &mut session, &[1, 2], "coplanar");

    // Two circles with different declared normals contradict each other.
    let mut x_normal = circle(2, 0.0, 0.0, 0.0, 3.0);
    if let (_, SemanticGeometry::Circle { normal, .. }) = &mut x_normal {
        *normal = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
    }
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0), x_normal]);
    assert_refused(&mut app, &mut session, &[1, 2], "single consistent normal");
}
#[test]
pub(crate) fn the_creation_path_boundary_defects_refuse_the_whole_command() {
    // Self-intersecting boundary (a bowtie quad whose Newell vector is non-zero,
    // so it reaches the creation-path validator rather than the plane check).
    let bowtie = SemanticGeometry::Polyline {
        points: vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(2.0, 8.0),
            point(10.0, 8.0),
        ],
        bulges: vec![0.0; 4],
        closed: true,
        width: 0.0,
    };
    let (mut app, mut session) = hatch_app(vec![(1, bowtie)]);
    assert_refused(&mut app, &mut session, &[1], "self-intersecting");

    // Two circles touching at one point (tangent/shared vertex).
    let (mut app, mut session) = hatch_app(vec![
        circle(1, 0.0, 0.0, 0.0, 5.0),
        circle(2, 10.0, 0.0, 0.0, 5.0),
    ]);
    assert_refused(
        &mut app,
        &mut session,
        &[1, 2],
        "touch or partially overlap",
    );

    // Two identical circles are duplicates; the touch check fires first, so the
    // named refusal is the same (the ADR lists duplicate loops as a defect).
    let (mut app, mut session) = hatch_app(vec![
        circle(1, 0.0, 0.0, 0.0, 5.0),
        circle(2, 0.0, 0.0, 0.0, 5.0),
    ]);
    assert_refused(
        &mut app,
        &mut session,
        &[1, 2],
        "touch or partially overlap",
    );

    // A non-finite boundary coordinate is refused before anything is built.
    let (mut app, mut session) = hatch_app(vec![circle(1, f64::NAN, 0.0, 0.0, 5.0)]);
    assert_refused(&mut app, &mut session, &[1], "non-finite");

    // A collinear closed polyline has no plane and no area.
    let (mut app, mut session) = hatch_app(vec![(
        1,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(1.0, 0.0), point(2.0, 0.0)],
            bulges: vec![0.0; 3],
            closed: true,
            width: 0.0,
        },
    )]);
    assert_refused(&mut app, &mut session, &[1], "degenerate");
}
#[test]
pub(crate) fn a_block_instance_or_sub_element_boundary_is_refused() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let mut reference = ref_of(1);
    reference.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Hatch,
        CommandPayload::Hatch {
            refs: vec![reference],
        },
    )
    .expect_err("a sub-element boundary must be refused");
    assert!(
        format!("{error:?}").contains("directly addressable entity"),
        "{error:?}"
    );
}
#[test]
pub(crate) fn hatch_is_work_only_and_refused_in_viewer_mode() {
    assert!(CommandId::Hatch.requires_work_mode());
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let error = run(&mut app, &mut session, &[1]).expect_err("Viewer must refuse");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn a_missing_active_layer_is_refused_without_a_transaction() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.active_layer = LayerId(9);
    assert_refused(&mut app, &mut session, &[1], "layer 9 does not exist");
}
#[test]
pub(crate) fn an_out_of_range_parameter_is_refused_by_name_before_any_write() {
    let (app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    // The typed channel refuses the value at set time, naming the parameter.
    let error = session
        .set_tool_parameter(ToolParameter::HatchSpacing, ToolValue::Number(0.0))
        .expect_err("a zero spacing has no line family");
    let text = format!("{error:?}");
    assert!(text.contains("hatchSpacing"), "{text}");
    // Nothing was written and the stored value is still the valid default.
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        session.tool_parameter(ToolParameter::HatchSpacing),
        ToolValue::Number(1.0)
    );
}

// ---------------------------------------------------------------------------
// Transaction shape
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatch_inserts_one_entity_in_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let before = revision(&app);
    let out = run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    assert_eq!(out.objects.len(), 1, "one inserted entity");
    let changes = out.changes.expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(changes.changes.len(), 1, "one inserted entity");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    // One undo removes the hatch and restores the boundary-only drawing.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(entity_count(&app), 1, "the boundary entity remains");
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// Export round trip (the first time a **created** hatch is written)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_created_user_defined_hatch_exports_and_reimports_as_a_hatch() {
    let (mut app, mut session) = hatch_app(vec![
        circle(1, 0.0, 0.0, 0.0, 10.0),
        circle(2, 0.0, 0.0, 0.0, 6.0),
    ]);
    user_defined(&mut session, 2.5, 30.0, true);
    set_style(&mut session, HATCH_STYLE_OUTER);
    run(&mut app, &mut session, &[1, 2]).expect("HATCH succeeds");
    let created = the_hatch(&app).clone();
    assert_eq!(created.loops().len(), 2);

    let (bytes, report) = export(&ExportRequest {
        database: &app.workspace.documents[&DocumentId(1)].drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF");
    assert!(
        text.lines().any(|line| line.trim() == "HATCH"),
        "a real HATCH record is written"
    );
    assert!(
        report.counts.converted >= 1,
        "a hatch is always Converted (declared conversions): {:?}",
        report.counts
    );

    // Re-import the exported bytes and find the hatch.
    let request = ImportRequest {
        document: DocumentId(2),
        database: DatabaseId(2),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the exported drawing re-imports");
    let model = imported.database.model_space();
    let (entity, hatch) = model
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Hatch(hatch) => Some((*entity, hatch.as_ref())),
            _ => None,
        })
        .expect("the export re-imports as a first-class hatch (not flattened)");

    assert_eq!(entity.object.type_key, "AcDbHatch");
    assert_eq!(hatch.style(), HatchStyle::Outer);
    assert_eq!(hatch.pattern_type(), HatchPatternType::UserDefined);
    assert_eq!(hatch.loops().len(), 2, "both boundary loops survive");
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        panic!("expected a pattern fill, got {:?}", hatch.fill());
    };
    assert_eq!(pattern.name, "USER");
    assert!((pattern.scale - 2.5).abs() < 1e-9);
    assert!((pattern.angle - 30.0f64.to_radians()).abs() < 1e-9);
    assert!(pattern.double);
    assert_eq!(pattern.lines.len(), 1, "the synthesized row round-trips");
}
/// A polyline boundary in a plane parallel to world XY is 2D data: its winding
/// must not flip the hatch plane. The plane used to be derived from the Newell
/// normal's sign, so a clockwise-wound loop produced a `-Z` normal and every
/// bulge was then read in a mirrored frame — the created loop (and its fill)
/// silently described the inward scallop instead of the outward arcs.
#[test]
pub(crate) fn a_clockwise_z_flat_polyline_keeps_the_plane_and_the_bulge_side() {
    let radius = 5.0;
    let bulge = std::f64::consts::FRAC_PI_8.tan();
    // Clockwise around +Z, so the outward quarter arcs carry `-tan(pi/8)`.
    let mut points: Vec<Point3> = (0..4)
        .map(|index| {
            let angle = index as f64 * std::f64::consts::FRAC_PI_2;
            let (sin, cos) = angle.sin_cos();
            p3(radius * cos, radius * sin, 5.0)
        })
        .collect();
    points.reverse();
    let boundary = SemanticGeometry::Polyline {
        points,
        bulges: vec![-bulge; 4],
        closed: true,
        width: 0.0,
    };
    let (mut app, mut session) = hatch_app(vec![(1, boundary)]);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(
        hatch.plane().normal.z,
        1.0,
        "the normal is +Z, not the winding"
    );
    assert_eq!(hatch.plane().elevation, 5.0);
    assert_eq!(hatch.loops()[0].bulges, vec![-bulge; 4]);

    // The displayed boundary is the radius-5 circle in the z = 5 plane.
    let mut samples = 0;
    for geometry in hatch.display() {
        if !matches!(geometry, SemanticGeometry::Polyline { .. }) {
            continue;
        }
        for point in
            cad_geometry::tessellate_geometry(geometry, cad_geometry::TessellationParams::default())
        {
            assert!(
                (point.z - 5.0).abs() < 1e-9,
                "boundary left the plane: {point:?}"
            );
            assert!(
                (point.x.hypot(point.y) - radius).abs() < 1e-9,
                "boundary left the circle: {point:?}"
            );
            samples += 1;
        }
    }
    assert!(samples > 8, "the boundary was not tessellated");
}
