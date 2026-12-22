//! The read-only `cad_status.hatchEdit` projection (the Hatch Edit dialog's seed
//! values).
//!
//! Every field is copied from the authoritative database: the domain hatch
//! (fill variant, pattern name/angle/scale, pattern type, island style,
//! gradient), the entity row (own layer) and its display attributes (colour,
//! transparency). These tests pin (a) the projected values, (b) the units the
//! `HATCHEDIT` grammar takes (degrees, percent transparent, ACI index) and
//! (c) the strict "exactly one directly addressable hatch" rule — every other
//! selection projects `None` instead of guessing.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::hatch_edit_status::{
    selected_hatch_edit, HatchEditColorRow, HatchEditFillKind, HatchEditTransparencyRow,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes};
use cad_domain::hatch::GradientStop;
use cad_domain::{
    HatchAssocPath, HatchAssociativity, HatchFill, HatchGeometry, HatchGradient, HatchLoop,
    HatchLoopFlags, HatchPattern, HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle,
    SubElementId,
};

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn square_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}

fn pattern_fill() -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: "ANSI31".into(),
        // 45 degrees, stored in radians.
        angle: std::f64::consts::FRAC_PI_4,
        scale: 2.5,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 0.0,
            offset_x: 0.0,
            offset_y: 0.25,
            dashes: Vec::new(),
        }],
    })
}

fn gradient_fill() -> HatchFill {
    HatchFill::Gradient(HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 0,
        angle_raw: 0.5,
        shift: 0.0,
        stops: vec![
            GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            },
            GradientStop {
                value: 1.0,
                rgb: [0, 0, 255],
            },
        ],
    })
}

fn hatch(id: u128, layer: LayerId, space: SpaceId, fill: HatchFill) -> DbEntity {
    let geometry = HatchGeometry::new(
        vec![square_loop()],
        HatchPlane::new(p3(0.0, 0.0, 1.0), 0.0),
        HatchStyle::Outer,
        fill,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .map(|hatch| SemanticGeometry::Hatch(Box::new(hatch)))
    .expect("fixture hatch");
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbHatch".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: 0,
    }
}

fn line(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        draw_order: 1,
    }
}

fn associative_hatch(id: u128) -> DbEntity {
    let mut entity = hatch(id, LayerId(0), SpaceId::Model, HatchFill::Solid);
    if let SemanticGeometry::Hatch(hatch) = &entity.geometry {
        let updated = hatch
            .as_ref()
            .clone()
            .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
                0,
                vec![EntityId(3)],
            )])))
            .expect("valid association");
        entity.geometry = SemanticGeometry::Hatch(Box::new(updated));
    }
    entity
}

fn hatch_with_origin(id: u128, origin: [f64; 2]) -> DbEntity {
    let mut entity = hatch(id, LayerId(0), SpaceId::Model, pattern_fill());
    if let SemanticGeometry::Hatch(hatch) = &entity.geometry {
        let updated = hatch.as_ref().clone().with_pattern_origin(origin);
        entity.geometry = SemanticGeometry::Hatch(Box::new(updated));
    }
    entity
}

/// One drawing with the "WALLS" layer, a pattern hatch on it with an explicit
/// colour/opacity, a second (paper) hatch and a non-hatch line.
fn fixture() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(7),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_entity(hatch(1, LayerId(7), SpaceId::Model, pattern_fill()))
        .unwrap();
    builder
        .insert_entity(hatch(
            2,
            LayerId(0),
            SpaceId::Paper(LayoutId(1)),
            gradient_fill(),
        ))
        .unwrap();
    builder.insert_entity(line(3)).unwrap();
    builder.insert_entity(associative_hatch(4)).unwrap();
    builder
        .insert_entity(hatch_with_origin(5, [1.5, -2.0]))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                // ACI 1 is the canonical red `(255, 0, 0)`.
                color: EntityColor::Explicit([255, 0, 0]),
                transparency: EntityTransparency::Explicit(0.25),
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    builder.finish().expect("fixture builds")
}

fn selected(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

#[test]
fn the_selected_pattern_hatch_projects_its_real_stored_fields() {
    let drawing = fixture();
    let row = selected_hatch_edit(&drawing, DocumentId(1), &[selected(1)])
        .expect("one selected hatch projects");
    assert_eq!(row.entity_id, "1");
    assert_eq!(row.layer, "WALLS", "the entity row's own layer");
    assert_eq!(row.fill, HatchEditFillKind::Pattern);
    assert_eq!(row.pattern.as_deref(), Some("ANSI31"));
    assert_eq!(row.scale, Some(2.5));
    // The stored angle is radians; the wire carries the `HATCHEDIT ANGLE` unit
    // (degrees) and must read back as exactly 45, not 45.00000000000001.
    assert_eq!(row.angle, Some(45.0));
    assert_eq!(row.style, HatchStyle::Outer);
    assert_eq!(
        row.color,
        HatchEditColorRow::Explicit {
            rgb: [255, 0, 0],
            // ACI 1 is exactly this sRGB triple in the canonical palette.
            aci: Some(1)
        }
    );
    assert_eq!(
        row.transparency,
        HatchEditTransparencyRow::Explicit { percent: 75 },
        "opacity 0.25 is 75 percent transparent, the TRANSPARENCY unit"
    );
    assert!(row.gradient.is_none(), "a pattern fill stores no gradient");
    assert_eq!(
        row.pattern_origin,
        Some([0.0, 0.0]),
        "a fresh pattern hatch starts at the rows' own origin"
    );
    assert_eq!(row.loop_count, 1);
    assert!(!row.associative, "no association record is stored");
}

#[test]
fn an_associative_hatch_projects_associative_true() {
    let drawing = fixture();
    let row = selected_hatch_edit(&drawing, DocumentId(1), &[selected(4)])
        .expect("one selected hatch projects");
    assert!(
        row.associative,
        "the recorded boundary association is projected"
    );
}

#[test]
fn a_gradient_hatch_projects_the_gradient_and_no_pattern_fields() {
    let drawing = fixture();
    let row = selected_hatch_edit(&drawing, DocumentId(1), &[selected(2)])
        .expect("one selected hatch projects");
    assert_eq!(row.fill, HatchEditFillKind::Gradient);
    assert!(row.pattern.is_none(), "a gradient fill has no pattern name");
    assert!(row.scale.is_none());
    assert!(row.angle.is_none());
    assert!(
        row.pattern_origin.is_none(),
        "a gradient fill has no pattern rows to displace"
    );
    let gradient = row.gradient.expect("the stored gradient block");
    assert_eq!(gradient.name, "LINEAR");
    assert!(gradient.two_color);
    // The default entity display attributes: nothing explicit to report.
    assert_eq!(row.color, HatchEditColorRow::ByLayer);
    assert_eq!(row.transparency, HatchEditTransparencyRow::ByLayer);
}

#[test]
fn a_pattern_hatch_projects_its_stored_phase_displacement() {
    let drawing = fixture();
    let row = selected_hatch_edit(&drawing, DocumentId(1), &[selected(5)])
        .expect("one selected hatch projects");
    assert_eq!(row.fill, HatchEditFillKind::Pattern);
    assert_eq!(
        row.pattern_origin,
        Some([1.5, -2.0]),
        "the wire carries the value HATCHEDIT ORIGIN writes back"
    );
}

#[test]
fn anything_but_one_direct_hatch_projects_none() {
    let drawing = fixture();
    // No selection, two references, a non-hatch entity, another document.
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[]).is_none());
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[selected(1), selected(2)]).is_none());
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[selected(3)]).is_none());
    assert!(selected_hatch_edit(&drawing, DocumentId(2), &[selected(1)]).is_none());
    // A block-instance member and a sub-element are not directly addressable.
    let mut member = selected(1);
    member.instance = InstancePath(vec![EntityId(5)]);
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[member]).is_none());
    let mut sub = selected(1);
    sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[sub]).is_none());
    // A missing entity id is absent, not an invented row.
    assert!(selected_hatch_edit(&drawing, DocumentId(1), &[selected(99)]).is_none());
}
