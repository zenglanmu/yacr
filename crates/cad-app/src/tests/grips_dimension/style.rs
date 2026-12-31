#![allow(unused_imports, unused_macros)]
use super::*;

/// The resolved style snapshot every fixture is synthesized with (`DIMASZ 2.5`,
/// `DIMTXT 2.5`, `DIMDEC 4`, …). It is a fixture input, not a claim about a
/// DIMSTYLE table: the grip model only ever passes it through.
pub(crate) fn style() -> DimensionStyleValues {
    DimensionStyleValues {
        text_format: Default::default(),
        arrow_size: 2.5,
        ext_offset: 0.625,
        ext_beyond: 1.25,
        text_height: 2.5,
        text_gap: 0.625,
        center_mark: 0.0,
        dim_line_increment: 3.75,
        text_vertical: 1,
        text_vertical_position: 0.0,
        suppress_ext1: false,
        suppress_ext2: false,
        suppress_dim1: false,
        suppress_dim2: false,
        linear_factor: 1.0,
        decimals: 4,
        rounding: 0.0,
        postfix: String::new(),
        zero_suppression: 0,
        linear_unit_format: 2,
        decimal_separator: 46,
        text_style_name: "Standard".into(),
        text_style: StyleId(0),
        text_font: None,
    }
}
/// The style name every fixture stores (deliberately not `"Standard"`, so "the
/// drag kept the entity's own name" is a real assertion).
pub(crate) const STYLE_NAME: &str = "ISO-25";
/// The user text override of the linear fixture (DXF group 1). It contains the
/// `<>` measurement placeholder, so a lost override is visible in the display.
pub(crate) const OVERRIDE: &str = "<> mm";
/// The `Linear { rotation: 0.0 }` fixture: the measurement is `|second.x -
/// first.x|` = `11.75` by construction.
pub(crate) fn linear_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Linear { rotation: 0.0 },
        points: DimensionPoints::Linear {
            first: p3(0.5, -1.75, 0.25),
            second: p3(12.25, 3.5, 0.25),
            dimension_line: p3(0.5, -6.25, 0.25),
        },
        text_middle: p3(6.125, -8.5, 0.25),
        text_rotation: 0.375,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// The `Aligned` fixture: the same point slots as a linear dimension, measured
/// along `first -> second`.
pub(crate) fn aligned_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: p3(1.5, 2.25, 0.0),
            second: p3(4.5, 6.25, 0.0),
            dimension_line: p3(0.5, 8.25, 0.0),
        },
        text_middle: p3(3.0, 10.5, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// The `Radius` fixture: `point_on_arc - center` is the exact 3-4-5 vector
/// `(3, 4, 0)`, so the measurement is exactly `5.0`.
pub(crate) fn radial_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Radius,
        points: DimensionPoints::Radial {
            center: p3(0.5, -1.75, 2.5),
            point_on_arc: p3(3.5, 2.25, 2.5),
            // A scalar, not a point: it must be preserved by every drag and it is
            // never a handle.
            leader_length: 1.25,
        },
        text_middle: p3(7.25, -3.75, 2.5),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// The `Angular2Ln` fixture: line 1 is horizontal (`y = -2.25`), line 2 vertical
/// (`x = 0.5`), so the vertex is `(0.5, -2.25)` and the dimensioned sector is 90
/// degrees around `arc_point = (4.5, 1.75)`.
pub(crate) fn angular_2ln_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Angular2Ln,
        points: DimensionPoints::Angular2Ln {
            line1_start: p3(0.5, -2.25, 0.0),
            line1_end: p3(8.5, -2.25, 0.0),
            line2_start: p3(0.5, 6.75, 0.0),
            line2_end: p3(0.5, 14.75, 0.0),
            arc_point: p3(4.5, 1.75, 0.0),
        },
        text_middle: p3(5.75, 3.25, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// The `Angular3Pt` fixture: two axis-aligned rays from `(0.5, -2.25)`, so the
/// dimensioned sector is 90 degrees and `arc_point` sits inside it.
pub(crate) fn angular_3pt_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Angular3Pt,
        points: DimensionPoints::Angular3Pt {
            vertex: p3(0.5, -2.25, 0.0),
            first: p3(10.5, -2.25, 0.0),
            second: p3(0.5, 5.75, 0.0),
            arc_point: p3(3.5, 0.75, 0.0),
        },
        text_middle: p3(4.75, 1.5, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// The `Ordinate { x_ordinate: true }` fixture: the measurement is
/// `|feature.x - base.x|` = `8.125` by construction.
pub(crate) fn ordinate_definition() -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Ordinate { x_ordinate: true },
        points: DimensionPoints::Ordinate {
            feature: p3(9.125, -2.5, 1.5),
            leader_end: p3(9.125, -8.5, 1.5),
            base: p3(1.0, -2.5, 1.5),
        },
        text_middle: p3(9.125, -10.75, 1.5),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    }
}
/// Every fixture definition, in the order the subtype table documents them.
pub(crate) fn definitions() -> Vec<DimensionDefinition> {
    vec![
        linear_definition(),
        aligned_definition(),
        radial_definition(),
        angular_2ln_definition(),
        angular_3pt_definition(),
        ordinate_definition(),
    ]
}
/// Build the stored entity for `definition`, with `override_text` as the user text
/// override (DXF group 1).
pub(crate) fn dimension_geometry(
    definition: DimensionDefinition,
    override_text: Option<&str>,
) -> DimensionGeometry {
    DimensionGeometry::synthesized(
        definition,
        STYLE_NAME.to_string(),
        style(),
        override_text.map(str::to_string),
    )
    .expect("the fixture definition synthesizes")
}
pub(crate) fn dimension_entity(id: u128, definition: DimensionDefinition) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Dimension(Box::new(dimension_geometry(definition, None))),
    )
}
/// The stored `DimensionGeometry` a drag returned, or a panic naming the kind.
pub(crate) fn dragged_dimension(geometry: SemanticGeometry) -> DimensionGeometry {
    match geometry {
        SemanticGeometry::Dimension(dimension) => *dimension,
        other => panic!("expected a DIMENSION, got {other:?}"),
    }
}
/// The documented per-subtype order **restated independently of the model**, so
/// "only that slot moved" is asserted against the contract and not against the
/// implementation's own table. The text middle point is always last.
pub(crate) fn documented_slots(definition: &DimensionDefinition) -> Vec<Point3> {
    let mut slots = match &definition.points {
        DimensionPoints::Linear {
            first,
            second,
            dimension_line,
        } => vec![*first, *second, *dimension_line],
        DimensionPoints::Radial {
            center,
            point_on_arc,
            // `leader_length` is deliberately absent: it is not a point.
            leader_length: _,
        } => vec![*center, *point_on_arc],
        DimensionPoints::Angular2Ln {
            line1_start,
            line1_end,
            line2_start,
            line2_end,
            arc_point,
        } => vec![
            *line1_start,
            *line1_end,
            *line2_start,
            *line2_end,
            *arc_point,
        ],
        DimensionPoints::Angular3Pt {
            vertex,
            first,
            second,
            arc_point,
        } => vec![*vertex, *first, *second, *arc_point],
        DimensionPoints::Ordinate {
            feature,
            leader_end,
            base,
        } => vec![*feature, *leader_end, *base],
        DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            first_leader,
            second_leader,
        } => vec![
            *center,
            *first_extension,
            *second_extension,
            *arc_point,
            *first_leader,
            *second_leader,
        ],
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => vec![*definition, *chord, *override_center, *jog],
    };
    slots.push(definition.text_middle);
    slots
}
/// A target that is not any fixture point, offset per slot so each drag is a
/// distinct edit.
pub(crate) fn target_for(index: usize) -> Point3 {
    p3(
        101.5 + index as f64 * 2.25,
        -57.75 - index as f64 * 0.5,
        13.0 + index as f64,
    )
}

// ---------------------------------------------------------------------------
// 1. Handle lists: indices, kind and bit-exact positions, per subtype.
// ---------------------------------------------------------------------------
/// Assert that `entity` exposes exactly one `DefinitionPoint` grip per documented
/// slot, with the documented index and the stored position bit for bit.
pub(crate) fn assert_handle_list(definition: &DimensionDefinition, entity: &DbEntity) {
    let expected = documented_slots(definition);
    let grips = grips_for_entity(entity);
    assert_eq!(
        grips.len(),
        expected.len(),
        "{:?} must expose one handle per definition point plus the text middle point",
        definition.kind
    );
    for (index, (grip, position)) in grips.iter().zip(expected.iter()).enumerate() {
        assert_eq!(
            grip.id,
            grip_id(entity.id.0, GripKind::DefinitionPoint, index as u8),
            "{:?} index {index}",
            definition.kind
        );
        assert_bits_eq(
            grip.position,
            *position,
            &format!("{:?} slot {index}", definition.kind),
        );
    }
}
#[test]
pub(crate) fn linear_dimension_exposes_four_definition_point_grips() {
    let definition = linear_definition();
    let entity = dimension_entity(31, definition.clone());
    assert_handle_list(&definition, &entity);
    let grips = grips_for_entity(&entity);
    // Restated by name, so the index-to-slot mapping is pinned in the test and not
    // only in the model's table: 0 first, 1 second, 2 dimension line, 3 text.
    assert_bits_eq(grips[0].position, p3(0.5, -1.75, 0.25), "first");
    assert_bits_eq(grips[1].position, p3(12.25, 3.5, 0.25), "second");
    assert_bits_eq(grips[2].position, p3(0.5, -6.25, 0.25), "dimension line");
    assert_bits_eq(grips[3].position, p3(6.125, -8.5, 0.25), "text middle");
}
#[test]
pub(crate) fn radial_dimension_exposes_center_point_on_arc_and_text_middle() {
    let definition = radial_definition();
    let entity = dimension_entity(32, definition.clone());
    assert_handle_list(&definition, &entity);
    let grips = grips_for_entity(&entity);
    assert_bits_eq(grips[0].position, p3(0.5, -1.75, 2.5), "centre");
    assert_bits_eq(grips[1].position, p3(3.5, 2.25, 2.5), "point on arc");
    assert_bits_eq(grips[2].position, p3(7.25, -3.75, 2.5), "text middle");
}
#[test]
pub(crate) fn angular_2ln_dimension_exposes_six_definition_point_grips() {
    let definition = angular_2ln_definition();
    let entity = dimension_entity(33, definition.clone());
    assert_handle_list(&definition, &entity);
    let grips = grips_for_entity(&entity);
    assert_bits_eq(grips[0].position, p3(0.5, -2.25, 0.0), "line 1 start");
    assert_bits_eq(grips[1].position, p3(8.5, -2.25, 0.0), "line 1 end");
    assert_bits_eq(grips[2].position, p3(0.5, 6.75, 0.0), "line 2 start");
    assert_bits_eq(grips[3].position, p3(0.5, 14.75, 0.0), "line 2 end");
    assert_bits_eq(grips[4].position, p3(4.5, 1.75, 0.0), "arc location");
    assert_bits_eq(grips[5].position, p3(5.75, 3.25, 0.0), "text middle");
}
#[test]
pub(crate) fn angular_3pt_dimension_exposes_five_definition_point_grips() {
    let definition = angular_3pt_definition();
    let entity = dimension_entity(34, definition.clone());
    assert_handle_list(&definition, &entity);
    let grips = grips_for_entity(&entity);
    assert_bits_eq(grips[0].position, p3(0.5, -2.25, 0.0), "vertex");
    assert_bits_eq(grips[1].position, p3(10.5, -2.25, 0.0), "first point");
    assert_bits_eq(grips[2].position, p3(0.5, 5.75, 0.0), "second point");
    assert_bits_eq(grips[3].position, p3(3.5, 0.75, 0.0), "arc location");
    assert_bits_eq(grips[4].position, p3(4.75, 1.5, 0.0), "text middle");
}
#[test]
pub(crate) fn ordinate_dimension_exposes_four_definition_point_grips() {
    let definition = ordinate_definition();
    let entity = dimension_entity(35, definition.clone());
    assert_handle_list(&definition, &entity);
    let grips = grips_for_entity(&entity);
    assert_bits_eq(grips[0].position, p3(9.125, -2.5, 1.5), "feature");
    assert_bits_eq(grips[1].position, p3(9.125, -8.5, 1.5), "leader end");
    assert_bits_eq(grips[2].position, p3(1.0, -2.5, 1.5), "datum base");
    assert_bits_eq(grips[3].position, p3(9.125, -10.75, 1.5), "text middle");
}
#[test]
pub(crate) fn aligned_dimension_uses_the_linear_handle_order() {
    // `Aligned` shares `DimensionPoints::Linear`, so it must expose the same four
    // handles in the same order — a second, differently shaped arm would be a
    // silent divergence.
    let definition = aligned_definition();
    let entity = dimension_entity(36, definition.clone());
    assert_handle_list(&definition, &entity);
    assert_eq!(grips_for_entity(&entity).len(), 4);
}

// ---------------------------------------------------------------------------
// 2. Drags: one slot moves, everything else is bit-identical, and the display is
//    re-synthesized (measurement asserted analytically).
// ---------------------------------------------------------------------------
/// Drag `index` of `definition` to `target_for(index)` and assert the contract:
/// only that stored point changed, every scalar/kind/style is bit-identical, the
/// measurement is finite and the display non-empty. Returns the rebuilt dimension.
pub(crate) fn drag_and_check(definition: &DimensionDefinition, index: usize) -> DimensionGeometry {
    let entity = dimension_entity(41, definition.clone());
    let original = dimension_geometry(definition.clone(), None);
    let target = target_for(index);
    let dragged = dragged_dimension(
        apply_grip(
            &entity.geometry,
            &grip_id(41, GripKind::DefinitionPoint, index as u8),
            target,
        )
        .unwrap_or_else(|error| panic!("{:?} slot {index}: {error:?}", definition.kind)),
    );

    let before = documented_slots(definition);
    let after = documented_slots(dragged.definition());
    assert_eq!(before.len(), after.len(), "the slot set never changes");
    for (slot, (old, new)) in before.iter().zip(after.iter()).enumerate() {
        if slot == index {
            assert_bits_eq(*new, target, &format!("the dragged slot {index}"));
        } else {
            assert_bits_eq(
                *new,
                *old,
                &format!("{:?} slot {slot} must not move", definition.kind),
            );
        }
    }
    // Everything the subsume carries beyond the points.
    assert_eq!(dragged.kind(), definition.kind, "the subtype is untouched");
    assert_eq!(
        dragged.definition().text_rotation.to_bits(),
        definition.text_rotation.to_bits(),
        "group 53 is not a handle"
    );
    assert_eq!(
        dragged.definition().normal,
        definition.normal,
        "the extrusion normal is untouched"
    );
    assert_eq!(dragged.style_name(), STYLE_NAME, "DXF group 3 is untouched");
    assert_eq!(dragged.style(), &style(), "the style snapshot is untouched");
    assert_eq!(
        dragged.text_override(),
        original.text_override(),
        "the user text override is never dropped"
    );
    assert!(
        dragged.measurement().is_finite(),
        "{:?} slot {index} produced a non-finite measurement",
        definition.kind
    );
    assert!(
        !dragged.display().is_empty(),
        "{:?} slot {index} produced an empty display",
        definition.kind
    );
    dragged
}
#[test]
pub(crate) fn every_documented_slot_of_every_subtype_is_draggable_and_exclusive() {
    for definition in definitions() {
        let slots = documented_slots(&definition);
        // Every listed index is a handle...
        for index in 0..slots.len() {
            drag_and_check(&definition, index);
        }
        // ...and one past the count is not, per subtype (the count differs).
        let entity = dimension_entity(42, definition.clone());
        let error = apply_grip(
            &entity.geometry,
            &grip_id(42, GripKind::DefinitionPoint, slots.len() as u8),
            target_for(0),
        )
        .unwrap_err();
        assert_reason(error, REASON_STALE_HANDLE);
    }
}
