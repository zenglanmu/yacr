//! `SITESPLIT`: split one selected topographical surface mesh by a cutting line.
//!
//! The main fixture is a real `TOPOSURFACE` over a 4 x 4 closed square, so the
//! mesh, its BIM identity and the source transaction are the ones the shipped
//! command writes. The remaining fixtures build a topo `Mesh` row directly to
//! exercise non-mesh / non-topo / malformed-mesh refusals. Every refusal is
//! checked for zero revision, zero entity/BIM change and zero undo step.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
    value_in,
};
use super::extrude_profile::line;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DbEntity, DbObject, Layout,
};
use cad_domain::{
    EntityId, LayerId, LayoutId, Mesh, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

const FIRST_LINE: u128 = 2001;

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
}

fn site_split_payload(first: Point3, second: Point3, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::SiteSplit(SiteSplitInput {
        first,
        second,
        name: name.map(str::to_string),
    }))
}

fn bim_element(category: &str, name: Option<&str>) -> BimElement {
    BimElement {
        category: Some(category.to_string()),
        name: name.map(str::to_string),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn real_property(name: &str, value: f64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Real {
            value,
            ifc_type: None,
            unit: None,
        },
    }
}

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

fn text_property(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.to_string()),
    }
}

fn mesh_entity_with(id: u128, mesh: Mesh) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(mesh),
        draw_order: id as i64,
    }
}

fn mesh_entity(id: u128, vertices: Vec<Point3>, triangles: Vec<[u32; 3]>) -> DbEntity {
    mesh_entity_with(
        id,
        Mesh {
            vertices,
            triangles,
            ..Mesh::default()
        },
    )
}

fn app_with_definitions(
    entities: Vec<DbEntity>,
    bims: Vec<(u128, BimElement)>,
    definitions: Vec<BimDefinition>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut table = BimDefinitions::new();
    for definition in definitions {
        table.insert(definition).unwrap();
    }
    builder.set_bim_definitions(table).unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    for (id, element) in bims {
        builder.set_entity_bim(EntityId(id), element).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn app_with(entities: Vec<DbEntity>, bims: Vec<(u128, BimElement)>) -> (Application, SessionState) {
    app_with_definitions(entities, bims, Vec::new())
}

fn square_vertices() -> Vec<Point3> {
    vec![
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 4.0, 0.0),
        p(0.0, 4.0, 0.0),
    ]
}

fn square_triangles() -> Vec<[u32; 3]> {
    vec![[0, 1, 2], [0, 2, 3]]
}

/// A drawing with a real `TOPOSURFACE` over a 4 x 4 square, selected.
fn with_square_toposurface(name: &str) -> (Application, SessionState, EntityId) {
    let corners = square_vertices();
    let entities: Vec<DbEntity> = (0..4)
        .map(|index| {
            line(
                FIRST_LINE + index as u128,
                corners[index],
                corners[(index + 1) % corners.len()],
            )
        })
        .collect();
    let (mut app, mut session) = app_with(entities, Vec::new());
    select(
        &mut session,
        &[FIRST_LINE, FIRST_LINE + 1, FIRST_LINE + 2, FIRST_LINE + 3],
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Toposurface,
        CommandPayload::Architecture(ArchCommand::Toposurface(ToposurfaceInput {
            name: Some(name.to_string()),
        })),
    )
    .expect("TOPOSURFACE");
    let id = EntityId(outcome.objects[0].0);
    select(&mut session, &[id.0]);
    (app, session, id)
}

fn triangle_area(a: Point3, b: Point3, c: Point3) -> f64 {
    let ux = b.x - a.x;
    let uy = b.y - a.y;
    let uz = b.z - a.z;
    let vx = c.x - a.x;
    let vy = c.y - a.y;
    let vz = c.z - a.z;
    let cx = uy * vz - uz * vy;
    let cy = uz * vx - ux * vz;
    let cz = ux * vy - uy * vx;
    0.5 * (cx * cx + cy * cy + cz * cz).sqrt()
}

fn mesh_area(mesh: &Mesh) -> f64 {
    mesh.triangles
        .iter()
        .map(|triangle| {
            triangle_area(
                mesh.vertices[triangle[0] as usize],
                mesh.vertices[triangle[1] as usize],
                mesh.vertices[triangle[2] as usize],
            )
        })
        .sum()
}

fn assert_int(element: &BimElement, set: &str, name: &str, expected: i64) {
    match value_in(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    marker: &str,
) {
    let revision = drawing(app).revision();
    let entities = entity_count(app);
    let bims = drawing(app).bim_elements().len();
    let undo = undo_depth(app);
    let error = execute(app, session, CommandId::SiteSplit, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(
        drawing(app).bim_elements().len(),
        bims,
        "refusal writes no BIM row"
    );
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
}

#[test]
fn sitesplit_splits_a_square_toposurface_and_undoes() {
    let (mut app, mut session, source_id) = with_square_toposurface("Site A");
    let source_geometry = drawing(&app)
        .entity(source_id)
        .expect("source row")
        .geometry
        .clone();
    let source_element = drawing(&app)
        .bim_element(source_id)
        .expect("source identity")
        .clone();
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
    )
    .expect("SITESPLIT");

    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), before_entities + 1);
    assert!(drawing(&app).entity(source_id).is_none());
    assert!(drawing(&app).bim_element(source_id).is_none());
    assert_eq!(outcome.objects.len(), 2);
    let first_id = EntityId(outcome.objects[0].0);
    let second_id = EntityId(outcome.objects[1].0);
    assert_ne!(first_id, second_id);
    assert!(drawing(&app).entity(first_id).is_some());
    assert!(drawing(&app).entity(second_id).is_some());

    let mut total_area = 0.0;
    for (id, expected_name, first_side) in
        [(first_id, "Site A 1", true), (second_id, "Site A 2", false)]
    {
        let entity = drawing(&app).entity(id).expect("split row");
        assert_eq!(entity.object.type_key, "AcDbSubDMesh");
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            panic!("SITESPLIT must write a mesh");
        };
        assert_eq!(mesh.triangles.len(), 3, "three clipped triangles per side");
        assert_eq!(mesh.vertices.len(), 7, "clipped polygon vertices per side");
        for vertex in &mesh.vertices {
            if first_side {
                assert!(vertex.x <= 2.0 + 1e-9, "left side vertex x={}", vertex.x);
            } else {
                assert!(vertex.x >= 2.0 - 1e-9, "right side vertex x={}", vertex.x);
            }
        }
        let area = mesh_area(mesh);
        assert!((area - 8.0).abs() < 1e-9, "side area {area}");
        total_area += area;
        let element = drawing(&app).bim_element(id).expect("split identity");
        assert_native_element(element, "toposurface", expected_name);
        assert_real(element, "Dimensions", "Area", 8.0);
        assert_int(
            element,
            "Dimensions",
            "VertexCount",
            mesh.vertices.len() as i64,
        );
        assert_int(
            element,
            "Dimensions",
            "TriangleCount",
            mesh.triangles.len() as i64,
        );
        assert_text(element, "Identity Data", "Category", "toposurface");
        assert_text(element, "Identity Data", "Name", expected_name);
    }
    assert!((total_area - 16.0).abs() < 1e-9, "total area {total_area}");

    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "sitesplit.created");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    for needle in [
        "Site A",
        "Site A 1",
        "Site A 2",
        "(2, -1) -> (2, 5)",
        "3 triangles",
    ] {
        assert!(
            diagnostic.message.contains(needle),
            "missing `{needle}` in {}",
            diagnostic.message
        );
    }

    // One undo restores the source row and identity and removes both splits.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(entity_count(&app), before_entities);
    assert!(drawing(&app).entity(first_id).is_none());
    assert!(drawing(&app).entity(second_id).is_none());
    assert!(drawing(&app).bim_element(first_id).is_none());
    assert!(drawing(&app).bim_element(second_id).is_none());
    let restored = drawing(&app).entity(source_id).expect("source restored");
    assert_eq!(restored.geometry, source_geometry);
    assert_eq!(drawing(&app).bim_element(source_id), Some(&source_element));

    // Redo returns both split rows and their BIM identities.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert!(drawing(&app).entity(source_id).is_none());
    assert!(drawing(&app).entity(first_id).is_some());
    assert!(drawing(&app).entity(second_id).is_some());
    assert!(drawing(&app).bim_element(first_id).is_some());
    assert!(drawing(&app).bim_element(second_id).is_some());
}

#[test]
fn sitesplit_splits_a_diagonal_through_vertices_and_uses_the_explicit_name() {
    let (mut app, mut session, source_id) = with_square_toposurface("Site A");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(0.0, 0.0, 0.0), p(4.0, 4.0, 0.0), Some("  Ridge  ")),
    )
    .expect("diagonal SITESPLIT");

    assert!(drawing(&app).entity(source_id).is_none());
    assert_eq!(outcome.objects.len(), 2);
    let mut total = 0.0;
    for (object, expected_name) in [
        (outcome.objects[0], "Ridge 1"),
        (outcome.objects[1], "Ridge 2"),
    ] {
        let id = EntityId(object.0);
        let entity = drawing(&app).entity(id).expect("diagonal side");
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            panic!("SITESPLIT must write a mesh");
        };
        assert!(!mesh.triangles.is_empty(), "each side owns triangles");
        assert!(
            mesh.triangles.iter().all(|triangle| {
                triangle_area(
                    mesh.vertices[triangle[0] as usize],
                    mesh.vertices[triangle[1] as usize],
                    mesh.vertices[triangle[2] as usize],
                ) > 1e-12
            }),
            "no degenerate triangle on either side"
        );
        let area = mesh_area(mesh);
        assert!((area - 8.0).abs() < 1e-9, "diagonal side area {area}");
        total += area;
        let element = drawing(&app).bim_element(id).expect("diagonal identity");
        assert_native_element(element, "toposurface", expected_name);
        assert_real(element, "Dimensions", "Area", 8.0);
        assert_int(
            element,
            "Dimensions",
            "VertexCount",
            mesh.vertices.len() as i64,
        );
        assert_int(
            element,
            "Dimensions",
            "TriangleCount",
            mesh.triangles.len() as i64,
        );
        assert_text(element, "Identity Data", "Category", "toposurface");
        assert_text(element, "Identity Data", "Name", expected_name);
    }
    assert!((total - 16.0).abs() < 1e-9, "total diagonal area {total}");
}

#[test]
fn sitesplit_interpolates_z_on_the_cut_and_conserves_the_tilted_area() {
    // A tilted planar square z = y: the cut x = 2 crosses the diagonal edge at
    // (2, 2, 2), so z must be interpolated linearly from the source triangles.
    let slope = vec![
        p(0.0, 0.0, 0.0),
        p(4.0, 0.0, 0.0),
        p(4.0, 4.0, 4.0),
        p(0.0, 4.0, 4.0),
    ];
    let source_area = mesh_area(&Mesh {
        vertices: slope.clone(),
        triangles: square_triangles(),
        ..Mesh::default()
    });
    let (mut app, mut session) = app_with(
        vec![mesh_entity(1, slope, square_triangles())],
        vec![(1, bim_element("toposurface", Some("Slope")))],
    );
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
    )
    .expect("tilted SITESPLIT");

    let mut total = 0.0;
    for object in &outcome.objects {
        let id = EntityId(object.0);
        let entity = drawing(&app).entity(id).expect("tilted side");
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            panic!("SITESPLIT must write a mesh");
        };
        for vertex in &mesh.vertices {
            if (vertex.x - 2.0).abs() < 1e-9 && (vertex.y - 2.0).abs() < 1e-9 {
                assert!(
                    (vertex.z - 2.0).abs() < 1e-9,
                    "z along the diagonal edge must interpolate to 2, got {}",
                    vertex.z
                );
            }
        }
        total += mesh_area(mesh);
    }
    assert!(
        (total - source_area).abs() < 1e-9,
        "split area {total} must equal the source area {source_area}"
    );
}

#[test]
fn sitesplit_refuses_a_line_that_leaves_one_side_empty() {
    let (mut app, mut session, _source_id) = with_square_toposurface("Site A");
    // The whole square is on the negative side of x = 10.
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(10.0, -1.0, 0.0), p(10.0, 5.0, 0.0), None),
        "sitesplit.empty",
    );
    // A line that only touches the corner (0, 0) leaves no positive triangle.
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(0.0, 0.0, 0.0), p(-1.0, 1.0, 0.0), None),
        "sitesplit.empty",
    );
}

#[test]
fn sitesplit_refuses_bad_selections_payloads_and_lines_without_writing() {
    let (mut app, mut session, source_id) = with_square_toposurface("Site A");

    // No selection at all.
    session.selection.clear();
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.selection",
    );

    // More than one selected row.
    select(&mut session, &[source_id.0, FIRST_LINE]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.selection",
    );

    // A sub-element reference is not a whole entity.
    let sub_ref = SelectionRef {
        document: DocumentId(1),
        entity: source_id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "mesh:face:0".into(),
            topology_revision: Revision(0),
        }),
    };
    session.selection = SelectionSet::from_refs([sub_ref]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.selection",
    );

    // A block-instance path is not a whole top-level entity.
    let instance_ref = SelectionRef {
        document: DocumentId(1),
        entity: source_id,
        instance: InstancePath(vec![EntityId(999)]),
        sub_element: None,
    };
    session.selection = SelectionSet::from_refs([instance_ref]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.selection",
    );

    // A reference from another document is refused as foreign.
    let foreign = SelectionRef {
        document: DocumentId(2),
        entity: source_id,
        instance: InstancePath::default(),
        sub_element: None,
    };
    session.selection = SelectionSet::from_refs([foreign]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.foreign",
    );

    // Wrong payload types.
    select(&mut session, &[source_id.0]);
    refuse(
        &mut app,
        &mut session,
        CommandPayload::None,
        "sitesplit.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::Toposurface(ToposurfaceInput { name: None })),
        "sitesplit.payload",
    );

    // Zero-length and non-finite cutting lines.
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0), None),
        "sitesplit.line",
    );
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(f64::NAN, 0.0, 0.0), p(2.0, 0.0, 0.0), None),
        "sitesplit.line",
    );
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(0.0, 0.0, 0.0), p(f64::INFINITY, 0.0, 0.0), None),
        "sitesplit.line",
    );
}

#[test]
fn sitesplit_refuses_non_toposurfaces_non_meshes_and_malformed_meshes() {
    // A whole entity whose BIM category is not `toposurface`.
    let (mut app, mut session) = app_with(
        vec![line(1, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0))],
        vec![(1, bim_element("wall", Some("Wall 1")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(0.5, -1.0, 0.0), p(0.5, 1.0, 0.0), None),
        "sitesplit.not_toposurface",
    );

    // A `toposurface` category on non-mesh geometry.
    let (mut app, mut session) = app_with(
        vec![line(1, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0))],
        vec![(1, bim_element("toposurface", Some("Topo")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(0.5, -1.0, 0.0), p(0.5, 1.0, 0.0), None),
        "sitesplit.not_mesh",
    );

    // A mesh with no BIM identity is not a toposurface.
    let (mut app, mut session) = app_with(
        vec![mesh_entity(1, square_vertices(), square_triangles())],
        Vec::new(),
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.not_toposurface",
    );

    // `Mesh` stores triangles only, so the unsupported path is an invalid
    // triangle index (a polygon-face mesh is not representable in this type).
    let (mut app, mut session) = app_with(
        vec![mesh_entity(
            1,
            vec![p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), p(4.0, 4.0, 0.0)],
            vec![[0, 1, 3]],
        )],
        vec![(1, bim_element("toposurface", Some("Broken")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.unsupported",
    );
}

#[test]
fn sitesplit_defaults_to_toposurface_when_no_name_is_available() {
    let (mut app, mut session) = app_with(
        vec![mesh_entity(1, square_vertices(), square_triangles())],
        vec![(1, bim_element("toposurface", None))],
    );
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), Some("   ")),
    )
    .expect("SITESPLIT");

    assert_eq!(outcome.objects.len(), 2);
    for (object, expected_name) in [
        (outcome.objects[0], "TopoSurface 1"),
        (outcome.objects[1], "TopoSurface 2"),
    ] {
        let id = EntityId(object.0);
        let element = drawing(&app).bim_element(id).expect("default identity");
        assert_native_element(element, "toposurface", expected_name);
        assert_text(element, "Identity Data", "Category", "toposurface");
        assert_text(element, "Identity Data", "Name", expected_name);
    }
}

#[test]
fn sitesplit_gives_coplanar_triangles_to_the_positive_side_only() {
    // Every vertex is on x = 2. The deterministic rule assigns a triangle with
    // all three snapped signed distances zero to the positive (left) half only,
    // so the negative half is empty and the command writes nothing.
    let plane = vec![
        p(2.0, 0.0, 0.0),
        p(2.0, 4.0, 0.0),
        p(2.0, 4.0, 4.0),
        p(2.0, 0.0, 4.0),
    ];
    let (mut app, mut session) = app_with(
        vec![mesh_entity(1, plane, square_triangles())],
        vec![(1, bim_element("toposurface", Some("Coplanar")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.empty",
    );
}

fn assert_all_vertices_referenced(mesh: &Mesh) {
    let mut used = vec![false; mesh.vertices.len()];
    for triangle in &mesh.triangles {
        for index in triangle {
            used[*index as usize] = true;
        }
    }
    assert!(
        used.iter().all(|referenced| *referenced),
        "every stored vertex must be referenced by a stored triangle"
    );
}

#[test]
fn sitesplit_preserves_source_bim_metadata_and_psets() {
    const LEVEL_ID: &str = "level:ifc:doc-1:L1";
    const TYPE_ID: &str = "type:ifc:doc-1:T1";
    const MATERIAL_ID: &str = "material:ifc:doc-1:M1";
    let definition_source = |id: &str| BimSource {
        connector: "ifc".into(),
        document_id: Some("doc-1".into()),
        id: Some(id.into()),
        native_id: None,
    };
    let definitions = vec![
        BimDefinition::Level {
            id: LEVEL_ID.into(),
            name: "Ground".into(),
            elevation: Some(0.0),
            source: definition_source("L1"),
            evidence: BimEvidence::Declared,
        },
        BimDefinition::Type {
            id: TYPE_ID.into(),
            name: "Topo Type".into(),
            class: Some("IfcSite".into()),
            category: Some("toposurface".into()),
            psets: Vec::new(),
            source: definition_source("T1"),
            evidence: BimEvidence::Declared,
        },
        BimDefinition::Material {
            id: MATERIAL_ID.into(),
            name: "Earth".into(),
            source: definition_source("M1"),
            evidence: BimEvidence::Declared,
        },
    ];
    let source = BimElement {
        category: Some("toposurface".into()),
        name: Some("Site A".into()),
        source: BimSource {
            connector: "ifc".into(),
            document_id: Some("doc-1".into()),
            id: Some("gid-1".into()),
            native_id: Some("tag-1".into()),
        },
        level: Some(LEVEL_ID.into()),
        element_type: Some(TYPE_ID.into()),
        material: Some(MATERIAL_ID.into()),
        psets: vec![
            BimPropertySet {
                name: "Dimensions".into(),
                properties: vec![
                    real_property("Area", 999.0),
                    integer_property("VertexCount", 99),
                    integer_property("TriangleCount", 88),
                    integer_property("BoundaryCount", 4),
                    text_property("SourceOnly", "keep"),
                ],
            },
            BimPropertySet {
                name: "Identity Data".into(),
                properties: vec![
                    text_property("Category", "toposurface"),
                    text_property("Name", "Site A"),
                    text_property("Extra", "keep"),
                ],
            },
            BimPropertySet {
                name: "Level".into(),
                properties: vec![
                    text_property("Id", LEVEL_ID),
                    text_property("Name", "Ground"),
                ],
            },
            BimPropertySet {
                name: "Site Data".into(),
                properties: vec![text_property("Owner", "keep")],
            },
        ],
        evidence: BimEvidence::Heuristic,
    };
    let (mut app, mut session) = app_with_definitions(
        vec![mesh_entity(1, square_vertices(), square_triangles())],
        vec![(1, source.clone())],
        definitions,
    );
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
    )
    .expect("metadata SITESPLIT");

    assert_eq!(outcome.objects.len(), 2);
    for (object, expected_name) in [
        (outcome.objects[0], "Site A 1"),
        (outcome.objects[1], "Site A 2"),
    ] {
        let id = EntityId(object.0);
        let entity = drawing(&app).entity(id).expect("metadata side");
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            panic!("SITESPLIT must write a mesh");
        };
        let element = drawing(&app).bim_element(id).expect("metadata identity");
        assert_eq!(element.source, source.source, "source provenance is kept");
        assert_eq!(element.evidence, source.evidence, "evidence is kept");
        assert_eq!(element.level, source.level);
        assert_eq!(element.element_type, source.element_type);
        assert_eq!(element.material, source.material);
        assert_eq!(element.category, source.category);
        assert_eq!(element.name.as_deref(), Some(expected_name));
        assert_eq!(
            element.psets.len(),
            source.psets.len(),
            "no pset is dropped"
        );
        assert_real(element, "Dimensions", "Area", 8.0);
        assert_int(
            element,
            "Dimensions",
            "VertexCount",
            mesh.vertices.len() as i64,
        );
        assert_int(
            element,
            "Dimensions",
            "TriangleCount",
            mesh.triangles.len() as i64,
        );
        match value_in(element, "Dimensions", "BoundaryCount") {
            BimValue::Integer(value) => assert_eq!(*value, 4, "unrelated property is kept"),
            other => panic!("expected integer BoundaryCount, got {other:?}"),
        }
        assert_text(element, "Dimensions", "SourceOnly", "keep");
        assert_text(element, "Identity Data", "Category", "toposurface");
        assert_text(element, "Identity Data", "Name", expected_name);
        assert_text(element, "Identity Data", "Extra", "keep");
        assert_text(element, "Level", "Name", "Ground");
        assert_text(element, "Site Data", "Owner", "keep");
    }
}

#[test]
fn sitesplit_refuses_meshes_with_auxiliary_attributes() {
    let mut colored = Mesh {
        vertices: square_vertices(),
        triangles: square_triangles(),
        ..Mesh::default()
    };
    colored.colors = vec![[255u8, 0, 0]; colored.vertices.len()];
    let (mut app, mut session) = app_with(
        vec![mesh_entity_with(1, colored)],
        vec![(1, bim_element("toposurface", Some("Colored")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.unsupported",
    );

    let mut mapped = Mesh {
        vertices: square_vertices(),
        triangles: square_triangles(),
        ..Mesh::default()
    };
    mapped.uvs = vec![[0.0, 0.0]; mapped.vertices.len()];
    let (mut app, mut session) = app_with(
        vec![mesh_entity_with(1, mapped)],
        vec![(1, bim_element("toposurface", Some("UV")))],
    );
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.unsupported",
    );
}

#[test]
fn sitesplit_narrow_cut_keeps_only_referenced_vertices() {
    // The first triangle ends at (1e6, 0); cutting at 1e6 - 1e-7 (outside the
    // 1e-9 on-line snap) leaves a clipped quad whose first fan triangle has
    // area ~0.05 while the source relative tolerance is 0.5. That degenerate
    // fan triangle is skipped, so its vertex must not be stored or counted.
    let cut_x = 1_000_000.0 - 1e-7;
    let vertices = vec![
        p(0.0, 0.0, 0.0),
        p(1_000_000.0, 0.0, 0.0),
        p(0.0, 1_000_000.0, 0.0),
        // A second triangle wholly on the negative side keeps that half alive.
        p(1_000_000.0, 0.0, 0.0),
        p(1_000_002.0, 0.0, 0.0),
        p(1_000_000.0, 2.0, 0.0),
    ];
    let source = Mesh {
        vertices,
        triangles: vec![[0, 1, 2], [3, 4, 5]],
        ..Mesh::default()
    };
    let source_area = mesh_area(&source);
    let (mut app, mut session) = app_with(
        vec![mesh_entity_with(1, source)],
        vec![(1, bim_element("toposurface", Some("Narrow")))],
    );
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SiteSplit,
        site_split_payload(p(cut_x, -1.0, 0.0), p(cut_x, 5.0, 0.0), None),
    )
    .expect("narrow SITESPLIT");

    assert_eq!(outcome.objects.len(), 2);
    let mut total = 0.0;
    for object in &outcome.objects {
        let id = EntityId(object.0);
        let entity = drawing(&app).entity(id).expect("narrow side");
        let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
            panic!("SITESPLIT must write a mesh");
        };
        assert_eq!(mesh.triangles.len(), 1);
        assert_eq!(mesh.vertices.len(), 3);
        assert_all_vertices_referenced(mesh);
        total += mesh_area(mesh);
        let element = drawing(&app).bim_element(id).expect("narrow identity");
        assert_int(element, "Dimensions", "VertexCount", 3);
        assert_int(element, "Dimensions", "TriangleCount", 1);
    }
    assert!(
        (total - source_area).abs() <= source_area * 1e-9,
        "narrow split area {total} should track the source area {source_area}"
    );
}

#[test]
fn sitesplit_refuses_paper_space_toposurfaces() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(7),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut entity = mesh_entity(1, square_vertices(), square_triangles());
    entity.space = SpaceId::Paper(LayoutId(7));
    builder.insert_entity(entity).unwrap();
    builder
        .set_entity_bim(EntityId(1), bim_element("toposurface", Some("Paper Topo")))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    select(&mut session, &[1]);
    refuse(
        &mut app,
        &mut session,
        site_split_payload(p(2.0, -1.0, 0.0), p(2.0, 5.0, 0.0), None),
        "sitesplit.space",
    );
}
