//! `AcDbAssoc2dConstraintGroup` import: dimensional nodes become shared
//! `tables/constraints.json` rows; unsupported/implied/unresolved nodes are
//! named, never guessed into a different relation.
//!
//! Every fixture is written by the real acadrust DXF writer and read back by the
//! real reader before this importer sees it.

use std::sync::Arc;

use acadrust::classes::DxfClass;
use acadrust::objects::{
    Assoc2dConstraintGroup, AssocConstraintNode, AssocConstraintNodeData, AssocDependency,
    AssocEvalValue, AssocEvalVariant, AssocGeomDependency, AssocValueDependency, AssociativeData,
    AssociativeObject, ObjectType,
};
use acadrust::types::{Handle, Vector3};
use acadrust::{CadDocument, DxfWriter, EntityType};

use super::*;

fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

fn add_class(doc: &mut CadDocument, dxf: &str, cpp: &str) {
    doc.classes.add_or_update(DxfClass::new(dxf, cpp));
}

fn add_assoc(
    doc: &mut CadDocument,
    handle: Handle,
    data: AssociativeData,
    owner: Handle,
    dxf: &str,
    cpp: &str,
) {
    let mut object = AssociativeObject::new(dxf, cpp);
    object.handle = handle;
    object.owner = owner;
    object.data = data;
    doc.objects.insert(handle, ObjectType::Associative(object));
}

fn geom_dependency(doc: &mut CadDocument, owner: Handle, entity: Handle) -> Handle {
    let handle = doc.allocate_handle();
    let mut dependency = AssocGeomDependency::default();
    dependency.dependency.dependent_on = entity;
    add_assoc(
        doc,
        handle,
        AssociativeData::GeomDependency(Box::new(dependency)),
        owner,
        "ACDBASSOCGEOMDEPENDENCY",
        "AcDbAssocGeomDependency",
    );
    handle
}

fn value_dependency(doc: &mut CadDocument, owner: Handle, value: f64) -> Handle {
    let handle = doc.allocate_handle();
    let dependency = AssocValueDependency {
        dependency: AssocDependency {
            dependent_on: owner,
            ..AssocDependency::default()
        },
        value: AssocEvalVariant {
            code: 40,
            value: AssocEvalValue::Real(value),
        },
        ..AssocValueDependency::default()
    };
    add_assoc(
        doc,
        handle,
        AssociativeData::ValueDependency(Box::new(dependency)),
        owner,
        "ACDBASSOCVALUEDEPENDENCY",
        "AcDbAssocValueDependency",
    );
    handle
}

fn node(
    id: i32,
    class_name: &str,
    connections: Vec<i32>,
    data: AssocConstraintNodeData,
) -> AssocConstraintNode {
    AssocConstraintNode {
        node_id: id,
        status: 0,
        connections,
        class_name: class_name.into(),
        registry_flag: false,
        data,
    }
}

fn fixture_document() -> CadDocument {
    let mut doc = CadDocument::new();
    let line_a = doc
        .add_entity(EntityType::Line(acadrust::entities::Line::from_points(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(10.0, 0.0, 0.0),
        )))
        .expect("line a");
    let line_b = doc
        .add_entity(EntityType::Line(acadrust::entities::Line::from_points(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(0.0, 10.0, 0.0),
        )))
        .expect("line b");
    let line_c = doc
        .add_entity(EntityType::Line(acadrust::entities::Line::from_points(
            Vector3::new(0.0, 5.0, 0.0),
            Vector3::new(10.0, 5.0, 0.0),
        )))
        .expect("line c");
    let circle = {
        let mut circle = acadrust::entities::Circle::new();
        circle.center = Vector3::new(20.0, 0.0, 0.0);
        circle.radius = 3.0;
        doc.add_entity(EntityType::Circle(circle)).expect("circle")
    };
    for (dxf, cpp) in [
        ("ACDBASSOC2DCONSTRAINTGROUP", "AcDbAssoc2dConstraintGroup"),
        ("ACDBASSOCGEOMDEPENDENCY", "AcDbAssocGeomDependency"),
        ("ACDBASSOCVALUEDEPENDENCY", "AcDbAssocValueDependency"),
        ("ACDBASSOCACTION", "AcDbAssocAction"),
    ] {
        add_class(&mut doc, dxf, cpp);
    }
    let group_handle = doc.allocate_handle();
    let line_a_dependency = geom_dependency(&mut doc, group_handle, line_a);
    let line_b_dependency = geom_dependency(&mut doc, group_handle, line_b);
    let line_c_dependency = geom_dependency(&mut doc, group_handle, line_c);
    let circle_dependency = geom_dependency(&mut doc, group_handle, circle);
    let point_a_dependency = geom_dependency(&mut doc, group_handle, line_a);
    let point_b_dependency = geom_dependency(&mut doc, group_handle, line_b);
    let length_value = value_dependency(&mut doc, group_handle, 12.0);
    let angle_value = value_dependency(&mut doc, group_handle, std::f64::consts::FRAC_PI_2);
    let radius_value = value_dependency(&mut doc, group_handle, 4.0);
    let nodes = vec![
        node(
            0,
            "",
            vec![5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
            AssocConstraintNodeData::None,
        ),
        node(
            1,
            "ACCONSTRAINEDLINE",
            Vec::new(),
            AssocConstraintNodeData::Line {
                geometry_dependency: line_a_dependency,
                geometry_node_id: 0,
                point: Vector3::ZERO,
                direction: Vector3::UNIT_X,
            },
        ),
        node(
            2,
            "ACCONSTRAINEDLINE",
            Vec::new(),
            AssocConstraintNodeData::Line {
                geometry_dependency: line_b_dependency,
                geometry_node_id: 0,
                point: Vector3::ZERO,
                direction: Vector3::UNIT_Y,
            },
        ),
        node(
            3,
            "ACCONSTRAINEDLINE",
            Vec::new(),
            AssocConstraintNodeData::Line {
                geometry_dependency: line_c_dependency,
                geometry_node_id: 0,
                point: Vector3::new(0.0, 5.0, 0.0),
                direction: Vector3::UNIT_X,
            },
        ),
        node(
            4,
            "ACCONSTRAINEDCIRCLE",
            Vec::new(),
            AssocConstraintNodeData::Circle {
                geometry_dependency: circle_dependency,
                geometry_node_id: 0,
                center: Vector3::new(20.0, 0.0, 0.0),
                normal: Vector3::UNIT_Z,
                direction: Vector3::UNIT_X,
                radius: 3.0,
                start_parameter: 0.0,
                end_parameter: std::f64::consts::TAU,
                reserved: 0.0,
            },
        ),
        node(
            5,
            "ACDISTANCECONSTRAINT",
            vec![1],
            AssocConstraintNodeData::Distance {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                value_dependency: length_value,
                dimension_dependency: Handle::NULL,
                direction_type: 0,
                distance: None,
            },
        ),
        node(
            6,
            "ACANGLECONSTRAINT",
            vec![1, 2],
            AssocConstraintNodeData::Angle {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                value_dependency: angle_value,
                dimension_dependency: Handle::NULL,
                sector_type: 0,
            },
        ),
        node(
            7,
            "ACRADIUSDIAMETERCONSTRAINT",
            vec![4],
            AssocConstraintNodeData::RadiusDiameter {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                value_dependency: radius_value,
                dimension_dependency: Handle::NULL,
                mode: 0,
            },
        ),
        node(
            8,
            "ACHORIZONTALCONSTRAINT",
            vec![1],
            AssocConstraintNodeData::Parallel {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                datum_line_index: Some(0),
            },
        ),
        node(
            9,
            "ACVERTICALCONSTRAINT",
            vec![2],
            AssocConstraintNodeData::Parallel {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                datum_line_index: Some(0),
            },
        ),
        node(
            10,
            "ACPARALLELCONSTRAINT",
            vec![1, 3],
            AssocConstraintNodeData::Parallel {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                datum_line_index: None,
            },
        ),
        node(
            11,
            "ACPERPENDICULARCONSTRAINT",
            vec![1, 2],
            AssocConstraintNodeData::Geometrical {
                owner_id: 0,
                is_implied: false,
                is_active: true,
            },
        ),
        node(
            12,
            "ACEQUALLENGTHCONSTRAINT",
            vec![1, 3],
            AssocConstraintNodeData::Geometrical {
                owner_id: 0,
                is_implied: false,
                is_active: true,
            },
        ),
        node(
            13,
            "ACPOINTCOINCIDENCECONSTRAINT",
            vec![15, 16],
            AssocConstraintNodeData::Geometrical {
                owner_id: 0,
                is_implied: false,
                is_active: true,
            },
        ),
        node(
            14,
            "ACFIXEDCONSTRAINT",
            vec![1],
            AssocConstraintNodeData::Geometrical {
                owner_id: 0,
                is_implied: false,
                is_active: true,
            },
        ),
        node(
            15,
            "ACCONSTRAINEDPOINT",
            Vec::new(),
            AssocConstraintNodeData::Point {
                geometry_dependency: point_a_dependency,
                geometry_node_id: 0,
                point: Some(Vector3::new(10.0, 0.0, 0.0)),
            },
        ),
        node(
            16,
            "ACCONSTRAINEDPOINT",
            Vec::new(),
            AssocConstraintNodeData::Point {
                geometry_dependency: point_b_dependency,
                geometry_node_id: 0,
                point: Some(Vector3::ZERO),
            },
        ),
    ];
    let group = Assoc2dConstraintGroup {
        version: 0,
        flag: false,
        work_plane: [Vector3::ZERO; 3],
        dependency: Handle::NULL,
        actions: Vec::new(),
        next_node_id: 17,
        nodes,
        ..Assoc2dConstraintGroup::default()
    };
    add_assoc(
        &mut doc,
        group_handle,
        AssociativeData::ConstraintGroup(Box::new(group)),
        Handle::NULL,
        "ACDBASSOC2DCONSTRAINTGROUP",
        "AcDbAssoc2dConstraintGroup",
    );
    doc
}

fn fixture() -> Vec<u8> {
    DxfWriter::new(&fixture_document())
        .write_to_vec()
        .expect("write DXF fixture")
}

fn fixture_dwg() -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(&fixture_document()).expect("write DWG fixture")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the fixture imports")
}

fn assert_rows(bytes: Vec<u8>) {
    let imported = import(bytes);
    let mut rows = imported.constraint_rows.clone();
    rows.sort_by(|a, b| a.kind.token().cmp(b.kind.token()));
    assert_eq!(rows.len(), 10, "{rows:?}");
    for kind in [
        cad_domain::constraint::ConstraintKind::Angular,
        cad_domain::constraint::ConstraintKind::Coincident,
        cad_domain::constraint::ConstraintKind::Equal,
        cad_domain::constraint::ConstraintKind::Fix,
        cad_domain::constraint::ConstraintKind::Horizontal,
        cad_domain::constraint::ConstraintKind::Length,
        cad_domain::constraint::ConstraintKind::Parallel,
        cad_domain::constraint::ConstraintKind::Perpendicular,
        cad_domain::constraint::ConstraintKind::Radius,
        cad_domain::constraint::ConstraintKind::Vertical,
    ] {
        assert!(
            rows.iter().any(|row| row.kind == kind),
            "missing {kind:?}: {rows:?}"
        );
    }
    let angular = rows
        .iter()
        .find(|row| row.kind == cad_domain::constraint::ConstraintKind::Angular)
        .expect("angular row");
    assert_eq!(angular.entities.len(), 2);
    assert!((angular.value.expect("value") - 90.0).abs() < 1e-9);
    let radius = rows
        .iter()
        .find(|row| row.kind == cad_domain::constraint::ConstraintKind::Radius)
        .expect("radius row");
    assert_eq!(radius.entities.len(), 1);
    assert_eq!(radius.value, Some(4.0));
    let length = rows
        .iter()
        .find(|row| row.kind == cad_domain::constraint::ConstraintKind::Length)
        .expect("length row");
    assert_eq!(length.entities.len(), 1);
    assert_eq!(length.value, Some(12.0));
    let fix = rows
        .iter()
        .find(|row| row.kind == cad_domain::constraint::ConstraintKind::Fix)
        .expect("fix row");
    assert_eq!(fix.entities.len(), 1);
    assert_eq!(fix.value, None);
    assert_eq!(fix.fixed, vec![0.0, 0.0, 10.0, 0.0]);
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.constraint.node_unsupported"),
        "every node in the fixture is mapped now: {:?}",
        imported.report.diagnostics
    );
    assert!(
        imported
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "constraint.imported"),
        "{:?}",
        imported.report.diagnostics
    );
}

#[test]
fn dimensional_constraint_nodes_become_shared_rows() {
    assert_rows(fixture());
}

#[test]
fn dimensional_constraint_nodes_round_trip_through_dwg_too() {
    assert_rows(fixture_dwg());
}
