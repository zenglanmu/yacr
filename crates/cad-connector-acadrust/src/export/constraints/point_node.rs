#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn point_node(
    id: i32,
    doc: &mut CadDocument,
    owner: Handle,
    handle: Handle,
    entity: &cad_db::DbEntity,
) -> AssocConstraintNode {
    let dependency = geom_dependency(doc, owner, handle);
    let point = match &entity.geometry {
        SemanticGeometry::Line { start, .. } => *start,
        SemanticGeometry::Point(position) => *position,
        _ => cad_domain::Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };
    AssocConstraintNode {
        node_id: id,
        status: 0,
        connections: Vec::new(),
        class_name: "ACCONSTRAINEDPOINT".into(),
        registry_flag: false,
        data: AssocConstraintNodeData::Point {
            geometry_dependency: dependency,
            geometry_node_id: 0,
            point: Some(vector(point)),
        },
    }
}
pub(crate) fn normalize(end: cad_domain::Point3, start: cad_domain::Point3) -> Vector3 {
    let x = end.x - start.x;
    let y = end.y - start.y;
    let length = x.hypot(y);
    if length <= 1e-12 {
        Vector3::UNIT_X
    } else {
        Vector3::new(x / length, y / length, 0.0)
    }
}
pub(crate) fn geom_dependency(doc: &mut CadDocument, owner: Handle, entity: Handle) -> Handle {
    let handle = doc.allocate_handle();
    let mut dependency = AssocGeomDependency::default();
    dependency.dependency.dependent_on = entity;
    add_object(
        doc,
        handle,
        AssociativeData::GeomDependency(Box::new(dependency)),
        owner,
        "ACDBASSOCGEOMDEPENDENCY",
        "AcDbAssocGeomDependency",
    );
    handle
}
pub(crate) fn value_dependency(doc: &mut CadDocument, owner: Handle, value: f64) -> Handle {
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
    add_object(
        doc,
        handle,
        AssociativeData::ValueDependency(Box::new(dependency)),
        owner,
        "ACDBASSOCVALUEDEPENDENCY",
        "AcDbAssocValueDependency",
    );
    handle
}
pub(crate) fn add_object(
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
pub(crate) fn vector(point: cad_domain::Point3) -> Vector3 {
    Vector3::new(point.x, point.y, point.z)
}
