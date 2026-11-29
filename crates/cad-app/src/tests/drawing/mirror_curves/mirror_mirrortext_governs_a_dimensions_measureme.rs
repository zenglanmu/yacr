#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mirror_mirrortext_governs_a_dimensions_measurement_text() {
    // MIRRTEXT=0 keeps the synthesized measurement text readable (flag clear);
    // MIRRTEXT=1 marks that same child with the glyph-mirror bit. The definition
    // points are reflected either way.
    for (mirrortext, expected) in [(false, false), (true, true)] {
        let mut app = line_and_boundary_app(ent(2, linear_dimension_geometry(), 1), None);
        let options = MirrorOptions {
            refs: vec![ref_of(2)],
            axis_start: point(0.0, 0.0),
            axis_end: point(0.0, 1.0),
            mirrortext,
            erase_source: false,
        };
        let outcome = mirror_with_options(&mut app, &options).expect("dimension mirrors");
        let copy = EntityId(outcome.objects[0].0);
        let SemanticGeometry::Dimension(dimension) = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(copy)
            .unwrap()
            .geometry
            .clone()
        else {
            panic!("expected a mirrored DIMENSION");
        };
        assert_eq!(
            text_child_mirrored(dimension.display()),
            Some(expected),
            "MIRRTEXT={expected}"
        );
    }
}
#[test]
pub(crate) fn mirror_mtext_uses_the_same_mirrortext_rule_as_text() {
    // MTEXT imports into the same `Text` variant (`type_key == AcDbMText`), so
    // the option is identical. `MIRRTEXT=0` clears the bit and keeps a readable
    // baseline; `MIRRTEXT=1` toggles it.
    let mtext = |mirrored: bool| {
        let mut geometry = text_geometry(point(2.0, 0.0), 0.0);
        if let SemanticGeometry::Text { mirrored: flag, .. } = &mut geometry {
            *flag = mirrored;
        }
        geometry
    };
    let mut app = line_and_boundary_app(ent(2, mtext(false), 1), None);
    let options = MirrorOptions {
        refs: vec![ref_of(2)],
        axis_start: point(0.0, 0.0),
        axis_end: point(0.0, 1.0),
        mirrortext: true,
        erase_source: false,
    };
    let outcome = mirror_with_options(&mut app, &options).unwrap();
    let first_copy = EntityId(outcome.objects[0].0);
    let SemanticGeometry::Text { mirrored, .. } = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(first_copy)
        .unwrap()
        .geometry
        .clone()
    else {
        panic!("expected a mirrored MTEXT");
    };
    assert!(mirrored, "MIRRTEXT=1 mirrors MTEXT glyphs");

    // Re-mirroring the mirrored run with MIRRTEXT=0 returns a readable run: the
    // bit clears even though the source was already mirrored.
    let options = MirrorOptions {
        refs: vec![ref_of(first_copy.0)],
        axis_start: point(0.0, 0.0),
        axis_end: point(0.0, 1.0),
        mirrortext: false,
        erase_source: false,
    };
    let outcome = mirror_with_options(&mut app, &options).unwrap();
    let copy = EntityId(outcome.objects[0].0);
    let SemanticGeometry::Text {
        mirrored,
        text,
        rotation,
        ..
    } = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(copy)
        .unwrap()
        .geometry
        .clone()
    else {
        panic!("expected a mirrored MTEXT");
    };
    assert_eq!(text, "ABC");
    assert!(!mirrored, "MIRRTEXT=0 keeps the run readable");
    assert!(rotation.is_finite());
}
