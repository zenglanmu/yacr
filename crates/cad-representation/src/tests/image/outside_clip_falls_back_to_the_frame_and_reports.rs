#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn outside_clip_falls_back_to_the_frame_and_reports_it() {
    let registry = ProviderRegistry::with_default_provider();
    // `inside == false` keeps the region outside the boundary; the
    // visible-region polygon cannot express that.
    let clip = ImageClip {
        vertices: vec![[0.0, 0.0], [2.0, 3.0]],
        inside: false,
    };
    let e = image_entity_with_clip(12, Some("clip.png"), Some(clip));
    // The texture is available, but the clip cannot be honoured.
    let ctx = image_context(&[("clip.png", white_pixel())]);
    let r = registry.build(&e, &ctx).unwrap();
    assert!(
        r.fragments
            .iter()
            .all(|f| !matches!(&f.primitive, DisplayPrimitive::Image { .. })),
        "an unrepresentable clip must not draw the texture"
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
