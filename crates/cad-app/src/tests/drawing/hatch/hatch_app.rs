#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing with layer 0 and the given model-space entities.
pub(crate) fn hatch_app(entities: Vec<(u128, SemanticGeometry)>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (index, (id, geometry)) in entities.into_iter().enumerate() {
        b.insert_entity(ent(id, geometry, index as i64)).unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([4u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn circle(id: u128, x: f64, y: f64, z: f64, radius: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Circle {
            center: p3(x, y, z),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
    )
}
pub(crate) fn square(id: u128, min: f64, max: f64, z: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p3(min, min, z),
                p3(max, min, z),
                p3(max, max, z),
                p3(min, max, z),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
    )
}
pub(crate) fn hatch_payload(ids: &[u128]) -> CommandPayload {
    CommandPayload::Hatch {
        refs: ids.iter().copied().map(ref_of).collect(),
    }
}
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::Hatch, hatch_payload(ids))
}
pub(crate) fn set_number(session: &mut SessionState, parameter: ToolParameter, value: f64) {
    session
        .set_tool_parameter(parameter, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("{parameter:?} = {value} refused: {error}"));
}
pub(crate) fn set_flag(session: &mut SessionState, parameter: ToolParameter, value: bool) {
    session
        .set_tool_parameter(parameter, ToolValue::Flag(value))
        .unwrap_or_else(|error| panic!("{parameter:?} = {value} refused: {error}"));
}
/// Configure a user-defined pattern (the default is a solid fill).
pub(crate) fn user_defined(
    session: &mut SessionState,
    spacing: f64,
    angle_degrees: f64,
    double: bool,
) {
    set_number(
        session,
        ToolParameter::HatchPatternType,
        HATCH_PATTERN_TYPE_USER_DEFINED,
    );
    set_number(session, ToolParameter::HatchSpacing, spacing);
    set_number(session, ToolParameter::HatchAngle, angle_degrees);
    set_flag(session, ToolParameter::HatchDouble, double);
}
pub(crate) fn set_style(session: &mut SessionState, style: f64) {
    set_number(session, ToolParameter::HatchStyle, style);
}
pub(crate) fn the_hatch(app: &Application) -> &HatchGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Hatch(hatch) => Some(hatch.as_ref()),
            _ => None,
        })
        .expect("the drawing holds a hatch")
}
/// The filled area of the derived display: the summed triangle area of the fill
/// mesh, or `0` when the display has no mesh (a pattern fill).
pub(crate) fn filled_area(hatch: &HatchGeometry) -> f64 {
    let mut area = 0.0;
    for geometry in hatch.display() {
        if let SemanticGeometry::Mesh(mesh) = geometry {
            for triangle in &mesh.triangles {
                let a = mesh.vertices[triangle[0] as usize];
                let b = mesh.vertices[triangle[1] as usize];
                let c = mesh.vertices[triangle[2] as usize];
                let ab = Point3 {
                    x: b.x - a.x,
                    y: b.y - a.y,
                    z: b.z - a.z,
                };
                let ac = Point3 {
                    x: c.x - a.x,
                    y: c.y - a.y,
                    z: c.z - a.z,
                };
                let cross = Point3 {
                    x: ab.y * ac.z - ab.z * ac.y,
                    y: ab.z * ac.x - ab.x * ac.z,
                    z: ab.x * ac.y - ab.y * ac.x,
                };
                area += 0.5 * cross.x.hypot(cross.y).hypot(cross.z);
            }
        }
    }
    area
}
/// The pattern polylines of the derived display (open polylines; the boundary
/// loops are closed) and their total length.
pub(crate) fn pattern_lines(hatch: &HatchGeometry) -> (usize, f64) {
    let mut count = 0;
    let mut total = 0.0;
    for geometry in hatch.display() {
        if let SemanticGeometry::Polyline {
            points,
            closed: false,
            ..
        } = geometry
        {
            count += 1;
            for pair in points.windows(2) {
                total += (pair[1].x - pair[0].x)
                    .hypot(pair[1].y - pair[0].y)
                    .hypot(pair[1].z - pair[0].z);
            }
        }
    }
    (count, total)
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .len()
}
/// Run HATCH and assert an explicit refusal that names `needle`, changed nothing
/// and opened no transaction.
pub(crate) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    needle: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let error = run(app, session, ids).expect_err("the command must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(needle), "expected {needle:?} in {text}");
    assert_eq!(revision(app), before, "a refusal must not write");
    assert_eq!(
        undo_depth(app),
        depth,
        "a refusal must not open a transaction"
    );
}

// ---------------------------------------------------------------------------
// Numeric geometry
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_selected_circle_becomes_one_exact_arc_loop_and_a_solid_fill() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let out = run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    assert_eq!(out.objects.len(), 1, "one hatch entity");
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(out.objects[0].0))
        .unwrap();
    assert_eq!(entity.object.type_key, "AcDbHatch");
    assert_eq!(entity.layer, LayerId(0));

    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "one loop per selected entity");
    assert_eq!(hatch.style(), HatchStyle::Normal);
    assert_eq!(hatch.pattern_type(), HatchPatternType::Predefined);
    assert!(matches!(hatch.fill(), HatchFill::Solid));

    // The circle loop is exact: four vertices on the circle, each segment a
    // quarter arc (`bulge = tan(pi/8)`).
    let loop_ = &hatch.loops()[0];
    assert_eq!(loop_.points.len(), 4);
    let bulge = std::f64::consts::FRAC_PI_8.tan();
    assert_eq!(loop_.bulges, vec![bulge; 4]);
    for point in &loop_.points {
        assert!(
            (point[0].hypot(point[1]) - 5.0).abs() < 1e-12,
            "every arc vertex lies on the circle: {point:?}"
        );
    }

    // The derived fill area is pi*r^2 within the arc sampling tolerance.
    let area = filled_area(hatch);
    let expected = std::f64::consts::PI * 25.0;
    assert!(
        (area - expected).abs() < 0.5,
        "solid circle area {area} vs {expected}"
    );

    // The **displayed** boundary is the same circle. The arc construction used to
    // place each quarter arc's centre on the apex side, mirroring the arc across
    // its chord: the loop still sampled to its vertices, but the drawn polyline
    // overshot to 2.195*r with straight jumps at every vertex.
    let mut boundary_samples = 0;
    for geometry in hatch.display() {
        let SemanticGeometry::Polyline { closed, .. } = geometry else {
            continue;
        };
        assert!(*closed);
        for point in
            cad_geometry::tessellate_geometry(geometry, cad_geometry::TessellationParams::default())
        {
            let radial = point.x.hypot(point.y) - 5.0;
            assert!(
                radial.abs() < 1e-9,
                "the displayed boundary leaves the circle by {radial}: {point:?}"
            );
            boundary_samples += 1;
        }
    }
    assert!(boundary_samples > 8, "the boundary was not tessellated");

    // The selected boundary entity is retained (no associativity, no deletion).
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn nested_boundaries_dispatch_the_style_by_filled_area() {
    // Two selected entities, one nested: outer r=10, inner r=6. With two loops
    // `Outer` and `Normal` are equivalent (the ADR's Outer defect only shows at
    // three levels); `Ignore` fills through the hole, so its area is the disk.
    let annulus = std::f64::consts::PI * (100.0 - 36.0);
    let disk = std::f64::consts::PI * 100.0;

    for (style, expected) in [
        (HATCH_STYLE_NORMAL, annulus),
        (HATCH_STYLE_OUTER, annulus),
        (HATCH_STYLE_IGNORE, disk),
    ] {
        let (mut app, mut session) = hatch_app(vec![
            circle(1, 0.0, 0.0, 0.0, 10.0),
            circle(2, 0.0, 0.0, 0.0, 6.0),
        ]);
        set_style(&mut session, style);
        run(&mut app, &mut session, &[1, 2]).expect("HATCH succeeds");
        let hatch = the_hatch(&app);
        assert_eq!(hatch.loops().len(), 2, "each entity is one loop");
        let area = filled_area(hatch);
        assert!(
            (area - expected).abs() < 0.75,
            "style {style} area {area} vs {expected}"
        );
    }
}
#[test]
pub(crate) fn a_three_level_nesting_separates_outer_from_normal() {
    // The ADR's `Outer` defect only appears at three levels: Normal keeps depths 1
    // and 3 (100pi - 36pi + 9pi), Outer keeps depth 1 only (64pi), Ignore keeps
    // the outer loop only (100pi).
    let normal = std::f64::consts::PI * (100.0 - 36.0 + 9.0);
    let outer = std::f64::consts::PI * (100.0 - 36.0);
    let ignore = std::f64::consts::PI * 100.0;
    for (style, expected) in [
        (HATCH_STYLE_NORMAL, normal),
        (HATCH_STYLE_OUTER, outer),
        (HATCH_STYLE_IGNORE, ignore),
    ] {
        let (mut app, mut session) = hatch_app(vec![
            circle(1, 0.0, 0.0, 0.0, 10.0),
            circle(2, 0.0, 0.0, 0.0, 6.0),
            circle(3, 0.0, 0.0, 0.0, 3.0),
        ]);
        set_style(&mut session, style);
        run(&mut app, &mut session, &[1, 2, 3]).expect("HATCH succeeds");
        let hatch = the_hatch(&app);
        assert_eq!(hatch.loops().len(), 3);
        let area = filled_area(hatch);
        assert!(
            (area - expected).abs() < 0.75,
            "style {style} area {area} vs {expected}"
        );
    }
}
#[test]
pub(crate) fn a_user_defined_pattern_synthesizes_the_expected_line_count_and_length() {
    // Square boundary [0.5, 10.5]^2, spacing 2 and angle 0: the pattern lines sit
    // at y = 2, 4, 6, 8, 10, each exactly 10 long.
    let (mut app, mut session) = hatch_app(vec![square(1, 0.5, 10.5, 0.0)]);
    user_defined(&mut session, 2.0, 0.0, false);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.pattern_type(), HatchPatternType::UserDefined);
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        panic!("expected a pattern fill, got {:?}", hatch.fill());
    };
    assert_eq!(pattern.name, "USER");
    assert!((pattern.scale - 2.0).abs() < 1e-12);
    assert!((pattern.angle - 0.0).abs() < 1e-12);
    assert!(!pattern.double);
    // Exactly the import path's user-defined synthesis: one row at offset (0, 1).
    assert_eq!(pattern.lines.len(), 1);
    assert_eq!(pattern.lines[0].offset_x, 0.0);
    assert_eq!(pattern.lines[0].offset_y, 1.0);
    assert!(pattern.lines[0].dashes.is_empty());

    let (count, total) = pattern_lines(hatch);
    assert_eq!(count, 5, "five horizontal lines");
    assert!((total - 50.0).abs() < 1e-9, "total length {total}");
    // A pattern fill draws no solid mesh.
    assert_eq!(filled_area(hatch), 0.0);

    // The double flag adds the perpendicular family (five more lines).
    let (mut app, mut session) = hatch_app(vec![square(1, 0.5, 10.5, 0.0)]);
    user_defined(&mut session, 2.0, 0.0, true);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let (count, total) = pattern_lines(the_hatch(&app));
    assert_eq!(count, 10, "two perpendicular families");
    assert!((total - 100.0).abs() < 1e-9, "total length {total}");
}
#[test]
pub(crate) fn a_rotated_user_defined_pattern_stays_perpendicular_to_its_angle() {
    // Angle 90 degrees rotates the family to vertical lines at x = 2, 4, 6, 8, 10.
    let (mut app, mut session) = hatch_app(vec![square(1, 0.5, 10.5, 0.0)]);
    user_defined(&mut session, 2.0, 90.0, false);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let (count, total) = pattern_lines(the_hatch(&app));
    assert_eq!(count, 5);
    assert!((total - 50.0).abs() < 1e-9, "total length {total}");
}
#[test]
pub(crate) fn a_full_ellipse_is_one_sampled_loop_and_fills_its_area() {
    // A full ellipse is a legal boundary, sampled as chords (declared: a true
    // ellipse is not a circular arc, so no bulge loop is fabricated).
    let ellipse = SemanticGeometry::Ellipse {
        center: point(0.0, 0.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        major_axis: p3(5.0, 0.0, 0.0),
        ratio: 0.5,
        start: 0.0,
        sweep: std::f64::consts::TAU,
    };
    let (mut app, mut session) = hatch_app(vec![(1, ellipse)]);
    run(&mut app, &mut session, &[1]).expect("HATCH succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    assert_eq!(hatch.loops()[0].points.len(), 64, "chord-sampled boundary");
    assert!(hatch.loops()[0].bulges.iter().all(|bulge| *bulge == 0.0));
    let area = filled_area(hatch);
    let expected = std::f64::consts::PI * 5.0 * 2.5;
    assert!(
        (area - expected).abs() < 0.3,
        "ellipse area {area} vs {expected}"
    );
}
