#![allow(unused_imports, unused_macros)]
use super::*;

/// A four-corner 1:100 viewport whose (0,0)-(100,50) paper rectangle starts at
/// `min_x`, still looking at model centre (10, 20). Two of these see the same
/// model geometry through different paper windows.
pub(crate) fn four_corner_viewport_at(min_x: f64) -> PaperViewport {
    let paper_center_x = min_x + 50.0;
    let translation = Point3 {
        x: 10.0 - 100.0 * paper_center_x,
        y: 20.0 - 100.0 * 25.0,
        z: 0.0,
    };
    PaperViewport {
        clip: vec![
            p(min_x, 0.0),
            p(min_x + 100.0, 0.0),
            p(min_x + 100.0, 50.0),
            p(min_x, 50.0),
        ],
        model_to_paper: stored_view(100.0, translation),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}


// ---- per-viewport layer overrides --------------------------------------
#[test]
pub(crate) fn viewport_layer_override_hides_a_frozen_layer_only_in_that_viewport() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "L")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    // Control line on layer 0 (paper y 25.0) and the frozen line on layer L
    // (paper y 25.05). Both are inside both viewport windows.
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Line {
            start: p(5.0, 20.0),
            end: p(15.0, 20.0),
        },
        0,
    ))
    .unwrap();
    let mut frozen_line = model_entity(
        2,
        SemanticGeometry::Line {
            start: p(5.0, 25.0),
            end: p(15.0, 25.0),
        },
        1,
    );
    frozen_line.layer = LayerId(1);
    b.insert_entity(frozen_line).unwrap();

    let mut frozen_viewport = four_corner_viewport_at(0.0);
    frozen_viewport.layer_overrides.insert(LayerId(1), true);
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: vec![frozen_viewport, four_corner_viewport_at(200.0)],
    })
    .unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    let lines: Vec<_> = rep
        .fragments
        .iter()
        .filter_map(|f| match &f.primitive {
            DisplayPrimitive::Lines(points) => Some(points.clone()),
            _ => None,
        })
        .collect();

    // Viewport 0 (frozen L) saw only the control line; viewport 1 saw both.
    assert_eq!(
        lines.len(),
        3,
        "1 line in the frozen viewport + 2 in the other"
    );
    let in_first: Vec<_> = lines
        .iter()
        .filter(|points| (points[0].x - 49.95).abs() < 1e-9)
        .collect();
    let in_second: Vec<_> = lines
        .iter()
        .filter(|points| (points[0].x - 249.95).abs() < 1e-9)
        .collect();
    assert_eq!(in_first.len(), 1, "the frozen layer is absent here");
    assert!((in_first[0][0].y - 25.0).abs() < 1e-9);
    assert_eq!(
        in_second.len(),
        2,
        "the unfrozen viewport keeps both layers"
    );
    assert!(in_second
        .iter()
        .any(|points| (points[0].y - 25.05).abs() < 1e-9));
    assert_eq!(rep.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn viewport_override_hiding_every_model_layer_keeps_the_sheet_drawable() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // One model line on layer 0 plus one paper-space line on the sheet.
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Line {
            start: p(5.0, 20.0),
            end: p(15.0, 20.0),
        },
        0,
    ))
    .unwrap();
    let mut sheet_line = model_entity(
        2,
        SemanticGeometry::Line {
            start: p(10.0, 10.0),
            end: p(20.0, 10.0),
        },
        1,
    );
    sheet_line.space = SpaceId::Paper(LayoutId(1));
    b.insert_entity(sheet_line).unwrap();
    let mut viewport = four_corner_viewport_at(0.0);
    viewport.layer_overrides.insert(LayerId(0), true);
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: vec![viewport],
    })
    .unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();
    assert_eq!(
        rep.fragments.len(),
        1,
        "only the sheet's own paper line survives"
    );
    match &rep.fragments[0].primitive {
        DisplayPrimitive::Lines(points) => {
            assert_eq!(points[0], p(10.0, 10.0));
            assert_eq!(points[1], p(20.0, 10.0));
        }
        _ => panic!("expected the paper line"),
    }
    assert_eq!(rep.completeness, Completeness::Complete);
}
pub(crate) fn model_entity(id: u128, geometry: SemanticGeometry, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match &geometry {
                SemanticGeometry::Circle { .. } => "AcDbCircle",
                SemanticGeometry::Text { .. } => "AcDbText",
                _ => "AcDbLine",
            }
            .into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order,
    }
}
#[test]
pub(crate) fn paper_build_reuses_one_model_representation_across_viewports() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // The analytic circle is the observable build: every `build_expanded` call
    // records one produced conic.
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Circle {
            center: p(10.0, 20.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 5.0,
        },
        0,
    ))
    .unwrap();
    // A line the viewport clip actually cuts, so each viewport's own paper
    // window is observable as a separate fragment.
    b.insert_entity(model_entity(
        2,
        SemanticGeometry::Line {
            start: p(5.0, 20.0),
            end: p(15.0, 20.0),
        },
        1,
    ))
    .unwrap();
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: vec![four_corner_viewport_at(0.0), four_corner_viewport_at(200.0)],
    })
    .unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let stats = Arc::new(ConicStats::new());
    let ctx = context().with_conic_stats(stats.clone());
    let rep = build_paper_space(&registry, &db, LayoutId(1), &ctx, &|_| true).unwrap();

    // The model entity is built once even though two viewports see it; the old
    // per-viewport loop recorded two produced conics.
    assert_eq!(stats.produced(), 1, "one model build feeds both viewports");

    // Both viewports still emit their own clipped copy of the same model line:
    // paper centre x = 50 and 250 respectively, scale 1:100.
    let lines: Vec<_> = rep
        .fragments
        .iter()
        .filter_map(|f| match &f.primitive {
            DisplayPrimitive::Lines(points) => Some(points.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 2, "one clipped line per viewport");
    for (points, expected_start) in lines.iter().zip([49.95_f64, 249.95]) {
        assert_eq!(points.len(), 2);
        assert!(
            (points[0].x - expected_start).abs() < 1e-9,
            "got {:?}",
            points[0]
        );
        assert!(
            (points[1].x - (expected_start + 0.1)).abs() < 1e-9,
            "got {:?}",
            points[1]
        );
    }

    // The single built circle is transformed independently into both windows.
    let conics = rep
        .fragments
        .iter()
        .filter(|f| matches!(f.primitive, DisplayPrimitive::Conic(_)))
        .count();
    assert_eq!(
        conics, 2,
        "the same built circle is placed in both viewports"
    );
}
#[test]
pub(crate) fn paper_build_dedups_repeated_clip_diagnostics() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // An unshaped model text placeholder cannot be clipped exactly, so every
    // viewport that draws it would report the same limitation.
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Text {
            text: "A".into(),
            position: p(10.0, 20.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        0,
    ))
    .unwrap();
    b.insert_layout(cad_db::Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: vec![four_corner_viewport_at(0.0), four_corner_viewport_at(200.0)],
    })
    .unwrap();
    let db = b.finish().unwrap();

    let registry = ProviderRegistry::with_default_provider();
    let rep = build_paper_space(&registry, &db, LayoutId(1), &context(), &|_| true).unwrap();

    assert!(matches!(rep.completeness, Completeness::Partial(_)));
    let clip_diagnostics: Vec<_> = rep
        .diagnostics
        .iter()
        .filter(|d| d.code == "representation.viewport_clip_partial")
        .collect();
    // Same (reason, message) for both viewports: reported once, naming the
    // first viewport that hit it.
    assert_eq!(
        clip_diagnostics.len(),
        1,
        "a shared clip limitation is reported once per layout build"
    );
    assert!(clip_diagnostics[0]
        .message
        .contains(clip_reason::TEXT_FONT_DEPENDENT));
    assert!(
        clip_diagnostics[0].message.contains("viewport 0"),
        "got {}",
        clip_diagnostics[0].message
    );

    // Deduplicating the report never drops geometry: both viewports still draw
    // their own unclipped placeholder.
    let texts = rep
        .fragments
        .iter()
        .filter(|f| matches!(f.primitive, DisplayPrimitive::Text { .. }))
        .count();
    assert_eq!(texts, 2, "both viewports keep their unclipped text");
}

// ---- analytic conic clipping -------------------------------------------
pub(crate) fn unit_circle(sweep: f64) -> ConicSegment {
    ConicSegment {
        center: p(0.0, 0.0),
        major: p(4.5, 0.0),
        minor: p(0.0, 4.5),
        start: 0.0,
        sweep,
        full: sweep.abs() >= std::f64::consts::TAU - 1e-9,
    }
}
pub(crate) fn conic_point(piece: &ConicSegment, t: f64) -> (f64, f64) {
    (
        piece.center.x + piece.major.x * t.cos() + piece.minor.x * t.sin(),
        piece.center.y + piece.major.y * t.cos() + piece.minor.y * t.sin(),
    )
}
#[test]
pub(crate) fn conic_clip_keeps_only_the_arc_inside_the_paper_window() {
    let conic = unit_circle(std::f64::consts::TAU);
    let pieces = clip_conic_to_rect(&conic, [0.0, 0.0], [4.0, 3.0]).expect("finite conic");
    assert!(!pieces.is_empty(), "a crossing circle yields arcs");
    assert!(
        pieces.len() <= 4,
        "a rectangle cuts a conic into at most 4 arcs"
    );

    let mut max_x: f64 = f64::NEG_INFINITY;
    let mut max_y: f64 = f64::NEG_INFINITY;
    for piece in &pieces {
        assert!(!piece.full);
        for step in 0..=64 {
            let t = piece.start + piece.sweep * (step as f64 / 64.0);
            let (x, y) = conic_point(piece, t);
            assert!(
                (-4.0 - 1e-9..=4.0 + 1e-9).contains(&x),
                "x {x} outside window"
            );
            assert!(
                (-3.0 - 1e-9..=3.0 + 1e-9).contains(&y),
                "y {y} outside window"
            );
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    assert!(
        (max_x - 4.0).abs() < 1e-9,
        "right window edge is visible: {max_x}"
    );
    assert!(
        (max_y - 3.0).abs() < 1e-9,
        "top window edge is visible: {max_y}"
    );

    // A clockwise conic keeps its direction in every clipped slice.
    let clockwise = unit_circle(-std::f64::consts::TAU);
    let pieces = clip_conic_to_rect(&clockwise, [0.0, 0.0], [4.0, 3.0]).expect("finite conic");
    assert!(!pieces.is_empty());
    assert!(
        pieces.iter().all(|piece| piece.sweep < 0.0),
        "negative sweep is preserved"
    );
}
