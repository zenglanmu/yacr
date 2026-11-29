#![allow(unused_imports, unused_macros)]
use super::*;

/// A light's optional plot glyph: a small cross at its position. Lights have no
/// solid geometry; without the glyph this would have no representation.
pub(crate) fn light_semantics(l: &acadrust::entities::Light) -> (SemanticGeometry, Completeness) {
    if !l.plot_glyph || !cad_geometry::is_finite(p3(l.position)) {
        return (
            SemanticGeometry::Opaque {
                type_key: "AcDbLight".into(),
                version: 1,
                payload: Vec::new(),
            },
            Completeness::Partial(vec!["light has no plotted geometry".into()]),
        );
    }
    let p = p3(l.position);
    let size = 0.5;
    let children = vec![
        SemanticGeometry::Line {
            start: Point3 {
                x: p.x - size,
                y: p.y,
                z: p.z,
            },
            end: Point3 {
                x: p.x + size,
                y: p.y,
                z: p.z,
            },
        },
        SemanticGeometry::Line {
            start: Point3 {
                x: p.x,
                y: p.y - size,
                z: p.z,
            },
            end: Point3 {
                x: p.x,
                y: p.y + size,
                z: p.z,
            },
        },
    ];
    (
        SemanticGeometry::Compound(children),
        Completeness::Partial(vec!["light plot glyph only; no light model".into()]),
    )
}
