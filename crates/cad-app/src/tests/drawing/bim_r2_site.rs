//! Round-2 site commands: `TOPOSURFACE` and `BUILDINGPAD`.
//!
//! `TOPOSURFACE` needs no solid modeler: the selected closed straight boundary
//! becomes one `AcDbSubDMesh` row with its real fan-triangulated area and its
//! declared BIM identity in one revision and one undo step. `BUILDINGPAD` is
//! pinned against the shared fake extrude modeler: it checks validation, the
//! normalised rectangle profile, the downward extrusion arguments, the psets
//! and the transaction. Every refusal happens before the transaction: zero
//! revision, zero new entities and zero undo steps.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_refusal, assert_text, drawing, entity_count,
    execute, p, undo_depth, value_in,
};
use super::extrude_profile::{app_with, line, with_modeler};
use super::*;
use cad_db::{BimElement, BimValue};
use cad_domain::BrepCurve;

fn select(session: &mut SessionState, first: u128, count: u128) {
    session.selection = SelectionSet::from_refs((0..count).map(|index| ref_of(first + index)));
}

/// Closed straight edges `corners[i] -> corners[i + 1]` starting at `first`.
fn ring_lines(first: u128, corners: &[Point3]) -> Vec<DbEntity> {
    (0..corners.len())
        .map(|index| {
            line(
                first + index as u128,
                corners[index],
                corners[(index + 1) % corners.len()],
            )
        })
        .collect()
}

fn toposurface_payload(name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Toposurface(ToposurfaceInput {
        name: name.map(str::to_string),
    }))
}

fn pad_payload(
    first: Point3,
    second: Point3,
    thickness: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::BuildingPad(BuildingPadInput {
        first,
        second,
        thickness,
        name: name.map(str::to_string),
    }))
}

fn assert_int(element: &BimElement, set: &str, name: &str, expected: i64) {
    match value_in(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

#[test]
fn toposurface_builds_a_mesh_with_real_area_and_undoes() {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
    ];
    let (mut app, mut session) = app_with(ring_lines(2001, &corners));
    select(&mut session, 2001, 4);
    // No modeler is injected: a mesh is not an exact B-rep body.
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(Some("Site A")),
    )
    .expect("TOPOSURFACE");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("toposurface row");
    assert_eq!(entity.object.type_key, "AcDbSubDMesh");
    let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
        panic!("TOPOSURFACE must write a mesh");
    };
    assert_eq!(mesh.vertices, corners.to_vec());
    assert_eq!(mesh.triangles, vec![[0u32, 1, 2], [0, 2, 3]]);
    assert!(mesh.normals.is_empty());
    assert!(mesh.face_sources.is_empty());
    assert!(mesh.colors.is_empty());
    assert!(mesh.uvs.is_empty());
    assert!(mesh.texture.is_none() && mesh.pbr.is_none());
    let element = drawing(&app).bim_element(id).expect("toposurface identity");
    assert_native_element(element, "toposurface", "Site A");
    assert_real(element, "Dimensions", "Area", 12.0);
    assert_int(element, "Dimensions", "VertexCount", 4);
    assert_int(element, "Dimensions", "TriangleCount", 2);
    assert_int(element, "Dimensions", "BoundaryCount", 4);
    assert_text(element, "Identity Data", "Category", "toposurface");
    assert_text(element, "Identity Data", "Name", "Site A");
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "toposurface.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    assert!(
        diagnostic.message.contains("Site A"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("4 vertices"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("2 triangles"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("area 12"),
        "{}",
        diagnostic.message
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(entity_count(&app), entities_before);
}

#[test]
fn toposurface_accepts_a_tilted_plane_and_auto_names() {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 4.0),
        p(4.0, 3.0, 4.0),
        p(0.0, 3.0, 0.0),
    ];
    let (mut app, mut session) = app_with(ring_lines(2101, &corners));
    select(&mut session, 2101, 4);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
    )
    .expect("tilted TOPOSURFACE");
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("tilted identity");
    assert_native_element(element, "toposurface", "Toposurface 1");
    assert_real(element, "Dimensions", "Area", 12.0 * 2.0f64.sqrt());
    assert_int(element, "Dimensions", "VertexCount", 4);
    assert_int(element, "Dimensions", "TriangleCount", 2);
    assert_int(element, "Dimensions", "BoundaryCount", 4);
}

#[test]
fn toposurface_refuses_invalid_boundaries_without_writing() {
    // One corner leaves the plane of the other three.
    let (mut app, mut session) = app_with(ring_lines(
        2201,
        &[
            p(0.0, 0.0, 0.0),
            p(4.0, 0.0, 0.0),
            p(4.0, 3.0, 0.0),
            p(0.0, 3.0, 1.0),
        ],
    ));
    select(&mut session, 2201, 4);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.plane",
    );

    // A concave L-shaped ring.
    let (mut app, mut session) = app_with(ring_lines(
        2301,
        &[
            p(0.0, 0.0, 0.0),
            p(3.0, 0.0, 0.0),
            p(3.0, 1.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(1.0, 3.0, 0.0),
            p(0.0, 3.0, 0.0),
        ],
    ));
    select(&mut session, 2301, 6);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.convex",
    );

    // An open chain of two lines.
    let (mut app, mut session) = app_with(vec![
        line(2401, p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0)),
        line(2402, p(4.0, 0.0, 0.0), p(4.0, 3.0, 0.0)),
    ]);
    select(&mut session, 2401, 2);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.closed",
    );

    // Three collinear corners enclose no area.
    let (mut app, mut session) = app_with(ring_lines(
        2501,
        &[p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(4.0, 0.0, 0.0)],
    ));
    select(&mut session, 2501, 3);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.degenerate",
    );

    // No selection at all.
    let corners = [
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
    ];
    let (mut app, mut session) = app_with(ring_lines(2601, &corners));
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.selection",
    );

    // A circle is not a straight boundary.
    let circle = DbEntity {
        object: DbObject {
            id: ObjectId(2701),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(2701),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        draw_order: 2701,
    };
    let (mut app, mut session) = app_with(vec![circle]);
    select(&mut session, 2701, 1);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(None),
        "toposurface.profile",
    );

    // Wrong payload and a blank explicit name.
    let (mut app, mut session) = app_with(ring_lines(2801, &corners));
    select(&mut session, 2801, 4);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        CommandPayload::None,
        "toposurface.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        toposurface_payload(Some("   ")),
        "toposurface.name",
    );
}

#[test]
fn buildingpad_extrudes_a_normalised_rectangle_downward_and_undoes() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Ground".into()),
        })),
    )
    .expect("LEVEL");
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::BuildingPad,
        pad_payload(p(0.0, 0.0, 0.0), p(4.0, 3.0, 0.0), 0.5, Some("Pad A")),
    )
    .expect("BUILDINGPAD");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("pad row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
    let corners = [
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
    ];
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, -1.0));
        assert_eq!(calls[0].distance, 0.5);
        assert_eq!(calls[0].curves, 4);
        for (index, expected) in corners.iter().enumerate() {
            let BrepCurve::Line { start, end } = &calls[0].profile[index] else {
                panic!("the pad profile must be four straight lines");
            };
            assert_eq!(start, expected, "pad corner {index}");
            assert_eq!(end, &corners[(index + 1) % 4], "edge {index} closes");
        }
    }
    let element = drawing(&app).bim_element(id).expect("pad identity");
    assert_native_element(element, "building_pad", "Pad A");
    assert_real(element, "Dimensions", "Width", 4.0);
    assert_real(element, "Dimensions", "Depth", 3.0);
    assert_real(element, "Dimensions", "Thickness", 0.5);
    assert_real(element, "Dimensions", "Area", 12.0);
    assert_real(element, "Dimensions", "Volume", 6.0);
    assert_text(element, "Identity Data", "Category", "building_pad");
    assert_text(element, "Identity Data", "Name", "Pad A");
    assert_real(element, "Identity Data", "MinX", 0.0);
    assert_real(element, "Identity Data", "MinY", 0.0);
    assert_real(element, "Identity Data", "MaxX", 4.0);
    assert_real(element, "Identity Data", "MaxY", 3.0);
    assert_text(element, "Level", "Name", "Ground");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "buildingpad.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    assert!(
        outcome.diagnostics[0].message.contains("Pad A"),
        "{}",
        outcome.diagnostics[0].message
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(entity_count(&app), entities_before);

    // Reversed corners normalise to the same CCW rectangle and auto-name.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::BuildingPad,
        pad_payload(p(4.0, 3.0, 0.0), p(0.0, 0.0, 0.0), 0.25, None),
    )
    .expect("reversed BUILDINGPAD");
    let second = EntityId(outcome.objects[0].0);
    let element = drawing(&app)
        .bim_element(second)
        .expect("second pad identity");
    assert_native_element(element, "building_pad", "BuildingPad 1");
    assert_real(element, "Dimensions", "Thickness", 0.25);
    assert_real(element, "Dimensions", "Volume", 3.0);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1].distance, 0.25);
        assert_eq!(calls[1].curves, 4);
        let BrepCurve::Line { start, end } = &calls[1].profile[0] else {
            panic!("the pad profile must start with a straight line");
        };
        assert_eq!(start, &p(0.0, 0.0, 0.0));
        assert_eq!(end, &p(4.0, 0.0, 0.0));
    }
}

#[test]
fn buildingpad_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with(Vec::new());
    let calls = with_modeler(&mut app);
    let origin = p(0.0, 0.0, 0.0);
    let far = p(4.0, 3.0, 0.0);
    for (payload, marker) in [
        (pad_payload(origin, far, 0.0, None), "buildingpad.thickness"),
        (
            pad_payload(origin, far, -1.0, None),
            "buildingpad.thickness",
        ),
        (
            pad_payload(origin, far, f64::NAN, None),
            "buildingpad.thickness",
        ),
        (
            pad_payload(origin, far, f64::INFINITY, None),
            "buildingpad.thickness",
        ),
        (
            pad_payload(origin, p(0.0, 3.0, 0.0), 0.5, None),
            "buildingpad.rect",
        ),
        (
            pad_payload(origin, p(4.0, 0.0, 0.0), 0.5, None),
            "buildingpad.rect",
        ),
        (
            pad_payload(p(f64::NAN, 0.0, 0.0), far, 0.5, None),
            "buildingpad.point",
        ),
        (
            pad_payload(origin, p(4.0, f64::INFINITY, 0.0), 0.5, None),
            "buildingpad.point",
        ),
        (
            pad_payload(origin, far, 0.5, Some("   ")),
            "buildingpad.name",
        ),
        (CommandPayload::None, "buildingpad.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::BuildingPad,
            payload,
            marker,
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "a refusal must not call the solid modeler"
    );
}

#[test]
fn buildingpad_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(Vec::new());
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::BuildingPad,
        pad_payload(p(0.0, 0.0, 0.0), p(4.0, 3.0, 0.0), 0.5, None),
        "unsupported-runtime: solid-modeler",
    );
}
