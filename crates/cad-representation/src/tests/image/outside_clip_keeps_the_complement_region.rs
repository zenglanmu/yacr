#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn outside_clip_keeps_the_complement_region() {
    let registry = ProviderRegistry::with_default_provider();
    // A 2x3 image placed at (1,2). Pixel ring x in [0.5,1.5], y in [0.5,2.0]
    // (world x 1.5..2.5, y 2.5..4.0) is hidden; the rest of the frame shows.
    let clip = ImageClip {
        vertices: vec![[0.5, 0.5], [1.5, 0.5], [1.5, 2.0], [0.5, 2.0]],
        inside: false,
    };
    let e = image_entity_with_clip(12, Some("clip.png"), Some(clip));
    let ctx = image_context(&[("clip.png", white_pixel())]);
    let r = registry.build(&e, &ctx).unwrap();
    assert_eq!(
        r.completeness,
        Completeness::Complete,
        "an outside clip that leaves visible area is drawn, not refused: {:?}",
        r.diagnostics
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let pieces = image_pieces(&r);
    assert!(!pieces.is_empty(), "the visible complement must be drawn");

    // 2x3 frame minus the 1x1.5 ring = 6 - 1.5 = 4.5 world units.
    let emitted: f64 = pieces.iter().map(|piece| piece_area(piece)).sum();
    assert!((emitted - 4.5).abs() < 1e-9, "emitted {emitted}");
    for visible in [[1.2, 2.2], [2.8, 2.2], [1.2, 4.8], [2.8, 4.8]] {
        assert!(
            pieces.iter().any(|piece| piece_holds(piece, visible)),
            "{visible:?} is outside the ring and must be drawn"
        );
    }
    for hidden in [[2.0, 3.0], [1.6, 2.6], [2.4, 3.9]] {
        assert!(
            !pieces.iter().any(|piece| piece_holds(piece, hidden)),
            "{hidden:?} is inside the ring and must stay hidden"
        );
    }
    for piece in &pieces {
        assert!(piece.iter().all(
            |vertex| (0.0..=1.0).contains(&vertex.uv[0]) && (0.0..=1.0).contains(&vertex.uv[1])
        ));
    }
}

#[test]
pub(crate) fn outside_clip_covering_the_whole_image_draws_the_frame_and_reports_it() {
    let registry = ProviderRegistry::with_default_provider();
    // Two opposite corners spanning the whole 2x3 image: nothing is outside it.
    let clip = ImageClip {
        vertices: vec![[0.0, 0.0], [2.0, 3.0]],
        inside: false,
    };
    let e = image_entity_with_clip(18, Some("clip.png"), Some(clip));
    let ctx = image_context(&[("clip.png", white_pixel())]);
    let r = registry.build(&e, &ctx).unwrap();
    assert!(
        r.fragments
            .iter()
            .all(|f| !matches!(&f.primitive, DisplayPrimitive::Image { .. })),
        "a boundary covering the whole image leaves no visible texture"
    );
    assert_eq!(r.fragments.len(), 1);
    assert!(matches!(
        &r.fragments[0].primitive,
        DisplayPrimitive::Lines(_)
    ));
    assert!(r
        .diagnostics
        .iter()
        .any(|d| d.code == "image.clip_unsupported"));
    assert!(matches!(r.completeness, Completeness::Partial(_)));
}

#[test]
pub(crate) fn an_outside_imageclip_builds_complement_fragments_through_a_database() {
    // The same expanded-display path a host takes: a concave `Outside`
    // boundary (an L inside the 2x3 frame) leaves the frame minus the L.
    let registry = ProviderRegistry::with_default_provider();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let clip = ImageClip {
        vertices: vec![
            [0.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 3.0],
            [0.0, 3.0],
        ],
        inside: false,
    };
    let e = image_entity_with_clip(22, Some("outside.png"), Some(clip));
    builder.insert_entity(e.clone()).unwrap();
    let db = builder.finish().unwrap();
    let ctx = image_context(&[("outside.png", white_pixel())]);
    let r = registry.build_expanded(&db, &e, &ctx).unwrap();
    assert_eq!(r.completeness, Completeness::Complete);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);

    let pieces = image_pieces(&r);
    // 2x3 frame minus the 4-unit L = 2 visible world units (the notch).
    let emitted: f64 = pieces.iter().map(|piece| piece_area(piece)).sum();
    assert!((emitted - 2.0).abs() < 1e-9, "emitted {emitted}");
    // The notch (world x in [2,3], y in [3,5]) is visible now; the L arms hide.
    for visible in [[2.5, 3.5], [2.9, 4.9], [2.1, 3.1]] {
        assert!(
            pieces.iter().any(|piece| piece_holds(piece, visible)),
            "{visible:?} is in the notch (outside the L) and must be drawn"
        );
    }
    for hidden in [[1.5, 2.5], [1.5, 4.5], [2.5, 2.5], [2.5, 2.9]] {
        assert!(
            !pieces.iter().any(|piece| piece_holds(piece, hidden)),
            "{hidden:?} is inside the L ring and must stay hidden"
        );
    }
    for piece in &pieces {
        for vertex in piece {
            assert!((0.0..=1.0).contains(&vertex.uv[0]));
            assert!((0.0..=1.0).contains(&vertex.uv[1]));
        }
    }
}

#[test]
pub(crate) fn hidden_image_emits_no_fragment() {
    let registry = ProviderRegistry::with_default_provider();
    let e = image_entity(4, Some("textures/logo.png"), false);
    let ctx = image_context(&[("textures/logo.png", white_pixel())]);
    let r = registry.build(&e, &ctx).unwrap();
    assert!(r.fragments.is_empty());
    assert!(r.diagnostics.is_empty());
    assert_eq!(r.completeness, Completeness::Complete);
}
/// The per-image display transfer is carried on the primitive and is
/// view-independent: a transform copies it unchanged.
#[test]
pub(crate) fn image_adjustment_reaches_the_primitive_and_survives_a_transform() {
    let registry = ProviderRegistry::with_default_provider();
    let mut e = image_entity(9, Some("textures/logo.png"), true);
    let adjust = ImageAdjust {
        brightness: 30,
        contrast: 70,
        fade: 20,
        monochrome: true,
    };
    match &mut e.geometry {
        SemanticGeometry::Image { adjust: slot, .. } => *slot = adjust,
        _ => panic!("expected an image"),
    }
    let ctx = image_context(&[("textures/logo.png", white_pixel())]);
    let r = registry.build(&e, &ctx).unwrap();
    assert_eq!(r.completeness, Completeness::Complete);
    let DisplayPrimitive::Image {
        adjust: carried, ..
    } = &r.fragments[0].primitive
    else {
        panic!("expected an image primitive");
    };
    assert_eq!(*carried, adjust, "the provider copies the entity transfer");

    let moved = r.fragments[0]
        .primitive
        .transformed(&Transform3::translation(p(10.0, 5.0)));
    let DisplayPrimitive::Image {
        adjust: after_move, ..
    } = moved
    else {
        panic!("expected an image primitive after the transform");
    };
    assert_eq!(
        after_move, adjust,
        "brightness/contrast/fade/monochrome are display-only, never transformed"
    );
}
#[test]
pub(crate) fn image_without_a_resource_key_is_reported_unresolved() {
    let registry = ProviderRegistry::with_default_provider();
    let e = image_entity(3, None, true);
    let r = registry.build(&e, &context()).unwrap();
    assert!(r.diagnostics.iter().any(|d| d.code == "image.unresolved"));
    assert_eq!(r.fragments.len(), 1);
    assert!(matches!(
        &r.fragments[0].primitive,
        DisplayPrimitive::Lines(_)
    ));
}
