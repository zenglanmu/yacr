//! Write the session's driving constraints as an `AcDbAssoc2dConstraintGroup`.
//!
//! The importer maps `Distance`/`Angle`/`RadiusDiameter` and the six explicit
//! geometric nodes this build models; this writer emits the same shape, so a
//! DXF/DWG export followed by an import reproduces the rows it started with.
//! Rows whose entity was not written, or whose geometry no longer matches the
//! relation kind, are reported as dropped and never guessed.

use std::collections::BTreeMap;

use acadrust::classes::DxfClass;
use acadrust::objects::{
    Assoc2dConstraintGroup, AssocConstraintNode, AssocConstraintNodeData, AssocDependency,
    AssocEvalValue, AssocEvalVariant, AssocGeomDependency, AssocValueDependency, AssociativeData,
    AssociativeObject, ObjectType,
};
use acadrust::types::{Handle, Vector3};
use acadrust::CadDocument;

use cad_db::DrawingDatabase;
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{EntityId, SemanticGeometry};

use super::report::{ExportDiagnostic, ExportOutcome, ExportReport};

/// Append one constraint group for `rows`. Returns the number of rows written.
pub(crate) fn write_constraints(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    handles: &BTreeMap<EntityId, Handle>,
    rows: &[ConstraintRow],
    report: &mut ExportReport,
) -> usize {
    if rows.is_empty() {
        return 0;
    }
    let group_handle = doc.allocate_handle();
    let mut nodes: Vec<AssocConstraintNode> = Vec::new();
    let mut geometry_nodes: BTreeMap<EntityId, i32> = BTreeMap::new();
    let mut constraint_ids: Vec<i32> = Vec::new();
    let mut next_node_id = 1i32;
    let mut written = 0usize;

    for row in rows {
        let entities: Vec<&cad_db::DbEntity> = row
            .entities
            .iter()
            .filter_map(|id| database.entity(EntityId(*id)))
            .collect();
        if entities.len() != row.entities.len() {
            drop_constraint(report, "export.constraint.entity_missing", row);
            continue;
        }

        let class = match row.kind {
            ConstraintKind::Length => "ACDISTANCECONSTRAINT",
            ConstraintKind::Angular => "ACANGLECONSTRAINT",
            ConstraintKind::Radius | ConstraintKind::Diameter => "ACRADIUSDIAMETERCONSTRAINT",
            ConstraintKind::Horizontal => "ACHORIZONTALCONSTRAINT",
            ConstraintKind::Vertical => "ACVERTICALCONSTRAINT",
            ConstraintKind::Parallel => "ACPARALLELCONSTRAINT",
            ConstraintKind::Perpendicular => "ACPERPENDICULARCONSTRAINT",
            ConstraintKind::Equal => "ACEQUALLENGTHCONSTRAINT",
            ConstraintKind::Coincident => "ACPOINTCOINCIDENCECONSTRAINT",
            ConstraintKind::HorizontalDistance
            | ConstraintKind::VerticalDistance
            | ConstraintKind::CoordinateX
            | ConstraintKind::CoordinateY
            | ConstraintKind::CoordinateXEnd
            | ConstraintKind::CoordinateYEnd
            | ConstraintKind::CoordinateXPoint
            | ConstraintKind::CoordinateYPoint => "ACDISTANCECONSTRAINT",
        };
        let needs_line =
            |entity: &cad_db::DbEntity| matches!(entity.geometry, SemanticGeometry::Line { .. });
        let lines = entities.iter().all(|entity| needs_line(entity));
        let one_line = entities.len() == 1 && needs_line(entities[0]);
        let one_radial = entities.len() == 1
            && matches!(
                entities[0].geometry,
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
            );
        let one_point =
            entities.len() == 1 && matches!(entities[0].geometry, SemanticGeometry::Point(..));
        let two_lines = entities.len() == 2 && lines;
        let geometry_ok = match row.kind {
            ConstraintKind::Length
            | ConstraintKind::Horizontal
            | ConstraintKind::Vertical
            | ConstraintKind::HorizontalDistance
            | ConstraintKind::VerticalDistance
            | ConstraintKind::CoordinateX
            | ConstraintKind::CoordinateY
            | ConstraintKind::CoordinateXEnd
            | ConstraintKind::CoordinateYEnd => one_line,
            ConstraintKind::Angular
            | ConstraintKind::Parallel
            | ConstraintKind::Perpendicular
            | ConstraintKind::Equal
            | ConstraintKind::Coincident => two_lines,
            ConstraintKind::Radius | ConstraintKind::Diameter => one_radial,
            ConstraintKind::CoordinateXPoint | ConstraintKind::CoordinateYPoint => one_point,
        };
        if !geometry_ok {
            drop_constraint(report, "export.constraint.geometry_mismatch", row);
            continue;
        }
        if matches!(
            row.kind,
            ConstraintKind::Length
                | ConstraintKind::Angular
                | ConstraintKind::Radius
                | ConstraintKind::Diameter
                | ConstraintKind::HorizontalDistance
                | ConstraintKind::VerticalDistance
                | ConstraintKind::CoordinateX
                | ConstraintKind::CoordinateY
                | ConstraintKind::CoordinateXEnd
                | ConstraintKind::CoordinateYEnd
                | ConstraintKind::CoordinateXPoint
                | ConstraintKind::CoordinateYPoint
        ) && row.value.is_none()
        {
            drop_constraint(report, "export.constraint.value_missing", row);
            continue;
        }

        // One geometry node per entity (point nodes are created per coincident
        // row because a shared line can be referenced from several points).
        let mut row_connections: Vec<i32> = Vec::new();
        let mut row_point_nodes: Vec<i32> = Vec::new();
        for (index, entity) in entities.iter().enumerate() {
            let Some(handle) = handles.get(&entity.id).copied() else {
                break;
            };
            if matches!(
                row.kind,
                ConstraintKind::Coincident
                    | ConstraintKind::CoordinateX
                    | ConstraintKind::CoordinateY
                    | ConstraintKind::CoordinateXEnd
                    | ConstraintKind::CoordinateYEnd
                    | ConstraintKind::CoordinateXPoint
                    | ConstraintKind::CoordinateYPoint
            ) {
                let point_id = next_node_id;
                next_node_id += 1;
                nodes.push(point_node(point_id, doc, group_handle, handle, entity));
                row_point_nodes.push(point_id);
                let _ = index;
            } else {
                let node_id = match geometry_nodes.get(&entity.id) {
                    Some(id) => *id,
                    None => {
                        let id = next_node_id;
                        next_node_id += 1;
                        nodes.push(geometry_node(id, doc, group_handle, handle, entity));
                        geometry_nodes.insert(entity.id, id);
                        id
                    }
                };
                row_connections.push(node_id);
            }
        }
        if matches!(
            row.kind,
            ConstraintKind::Coincident
                | ConstraintKind::CoordinateX
                | ConstraintKind::CoordinateY
                | ConstraintKind::CoordinateXEnd
                | ConstraintKind::CoordinateYEnd
                | ConstraintKind::CoordinateXPoint
                | ConstraintKind::CoordinateYPoint
        ) {
            row_connections = row_point_nodes;
        }
        if row_connections.len() != row.entities.len() {
            drop_constraint(report, "export.constraint.entity_missing", row);
            continue;
        }

        let constraint_id = next_node_id;
        next_node_id += 1;
        let data = match row.kind {
            ConstraintKind::Length => AssocConstraintNodeData::Distance {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                value_dependency: value_dependency(doc, group_handle, row.value.unwrap_or(0.0)),
                dimension_dependency: Handle::NULL,
                direction_type: 0,
                distance: None,
            },
            ConstraintKind::Angular => AssocConstraintNodeData::Angle {
                owner_id: 0,
                is_implied: false,
                is_active: true,
                value_dependency: value_dependency(
                    doc,
                    group_handle,
                    row.value.unwrap_or(0.0).to_radians(),
                ),
                dimension_dependency: Handle::NULL,
                sector_type: 0,
            },
            ConstraintKind::Radius | ConstraintKind::Diameter => {
                AssocConstraintNodeData::RadiusDiameter {
                    owner_id: 0,
                    is_implied: false,
                    is_active: true,
                    value_dependency: value_dependency(doc, group_handle, row.value.unwrap_or(0.0)),
                    dimension_dependency: Handle::NULL,
                    mode: u8::from(row.kind == ConstraintKind::Diameter),
                }
            }
            ConstraintKind::HorizontalDistance
            | ConstraintKind::VerticalDistance
            | ConstraintKind::CoordinateX
            | ConstraintKind::CoordinateY
            | ConstraintKind::CoordinateXEnd
            | ConstraintKind::CoordinateYEnd
            | ConstraintKind::CoordinateXPoint
            | ConstraintKind::CoordinateYPoint => {
                let axis = usize::from(matches!(
                    row.kind,
                    ConstraintKind::VerticalDistance
                        | ConstraintKind::CoordinateY
                        | ConstraintKind::CoordinateYEnd
                        | ConstraintKind::CoordinateYPoint
                ));
                let endpoint = matches!(
                    row.kind,
                    ConstraintKind::CoordinateXEnd | ConstraintKind::CoordinateYEnd
                );
                let point_entity = matches!(
                    row.kind,
                    ConstraintKind::CoordinateXPoint | ConstraintKind::CoordinateYPoint
                );
                let value = row.value.unwrap_or(0.0);
                let distance = if axis == 0 {
                    Vector3::new(value, 0.0, 0.0)
                } else {
                    Vector3::new(0.0, value, 0.0)
                };
                AssocConstraintNodeData::Distance {
                    owner_id: 0,
                    is_implied: false,
                    is_active: true,
                    value_dependency: value_dependency(doc, group_handle, value),
                    dimension_dependency: Handle::NULL,
                    direction_type: if point_entity {
                        (axis + 5) as u8
                    } else if endpoint {
                        (axis + 3) as u8
                    } else {
                        (axis + 1) as u8
                    },
                    distance: Some(distance),
                }
            }
            ConstraintKind::Horizontal | ConstraintKind::Vertical | ConstraintKind::Parallel => {
                AssocConstraintNodeData::Parallel {
                    owner_id: 0,
                    is_implied: false,
                    is_active: true,
                    datum_line_index: (row.kind != ConstraintKind::Parallel).then_some(0),
                }
            }
            ConstraintKind::Perpendicular | ConstraintKind::Equal | ConstraintKind::Coincident => {
                AssocConstraintNodeData::Geometrical {
                    owner_id: 0,
                    is_implied: false,
                    is_active: true,
                }
            }
        };
        nodes.push(AssocConstraintNode {
            node_id: constraint_id,
            status: 0,
            connections: row_connections,
            class_name: class.into(),
            registry_flag: false,
            data,
        });
        constraint_ids.push(constraint_id);
        written += 1;
    }

    if written == 0 {
        return 0;
    }
    let mut ordered = Vec::with_capacity(nodes.len() + 1);
    ordered.push(AssocConstraintNode {
        node_id: 0,
        status: 0,
        connections: constraint_ids,
        class_name: String::new(),
        registry_flag: false,
        data: AssocConstraintNodeData::None,
    });
    ordered.extend(nodes);
    let group = Assoc2dConstraintGroup {
        version: 0,
        flag: false,
        work_plane: [Vector3::ZERO; 3],
        dependency: Handle::NULL,
        actions: Vec::new(),
        next_node_id,
        nodes: ordered,
        ..Assoc2dConstraintGroup::default()
    };
    for (dxf, cpp) in [
        ("ACDBASSOC2DCONSTRAINTGROUP", "AcDbAssoc2dConstraintGroup"),
        ("ACDBASSOCGEOMDEPENDENCY", "AcDbAssocGeomDependency"),
        ("ACDBASSOCVALUEDEPENDENCY", "AcDbAssocValueDependency"),
        ("ACDBASSOCACTION", "AcDbAssocAction"),
    ] {
        doc.classes.add_or_update(DxfClass::new(dxf, cpp));
    }
    add_object(
        doc,
        group_handle,
        AssociativeData::ConstraintGroup(group),
        Handle::NULL,
        "ACDBASSOC2DCONSTRAINTGROUP",
        "AcDbAssoc2dConstraintGroup",
    );
    report.notes.push(ExportDiagnostic {
        object: None,
        code: "export.constraint.exported".into(),
        outcome: ExportOutcome::Note,
        message: format!("{written} constraint row(s) written as AcDbAssoc2dConstraintGroup"),
    });
    written
}

fn drop_constraint(report: &mut ExportReport, code: &str, row: &ConstraintRow) {
    // A dropped constraint must make the export non-`Complete`; the note alone is
    // not part of the completeness verdict.
    report.counts.dropped += 1;
    report.notes.push(ExportDiagnostic {
        object: None,
        code: code.into(),
        outcome: ExportOutcome::Dropped,
        message: format!(
            "{} constraint on {:?} was not written",
            row.kind.token(),
            row.entities
        ),
    });
}

fn geometry_node(
    id: i32,
    doc: &mut CadDocument,
    owner: Handle,
    handle: Handle,
    entity: &cad_db::DbEntity,
) -> AssocConstraintNode {
    let dependency = geom_dependency(doc, owner, handle);
    let data = match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            let direction = normalize(*end, *start);
            AssocConstraintNodeData::Line {
                geometry_dependency: dependency,
                geometry_node_id: 0,
                point: vector(*start),
                direction,
            }
        }
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => AssocConstraintNodeData::Circle {
            geometry_dependency: dependency,
            geometry_node_id: 0,
            center: vector(*center),
            normal: vector(*normal),
            direction: Vector3::UNIT_X,
            radius: *radius,
            start_parameter: 0.0,
            end_parameter: std::f64::consts::TAU,
            reserved: 0.0,
        },
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let start_angle = *start;
            let end_angle = *start + *sweep;
            let point = |angle: f64| {
                Vector3::new(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                    center.z,
                )
            };
            AssocConstraintNodeData::Arc {
                geometry_dependency: dependency,
                geometry_node_id: 0,
                center: vector(*center),
                normal: vector(*normal),
                direction: Vector3::UNIT_X,
                radius: *radius,
                start_parameter: start_angle,
                end_parameter: end_angle,
                reserved: 0.0,
                start_point: point(start_angle),
                end_point: point(end_angle),
            }
        }
        _ => unreachable!("geometry_ok checked the kind"),
    };
    AssocConstraintNode {
        node_id: id,
        status: 0,
        connections: Vec::new(),
        class_name: match &entity.geometry {
            SemanticGeometry::Line { .. } => "ACCONSTRAINEDLINE",
            SemanticGeometry::Circle { .. } => "ACCONSTRAINEDCIRCLE",
            SemanticGeometry::Arc { .. } => "ACCONSTRAINEDARC",
            _ => "ACCONSTRAINEDLINE",
        }
        .into(),
        registry_flag: false,
        data,
    }
}

fn point_node(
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

fn normalize(end: cad_domain::Point3, start: cad_domain::Point3) -> Vector3 {
    let x = end.x - start.x;
    let y = end.y - start.y;
    let length = x.hypot(y);
    if length <= 1e-12 {
        Vector3::UNIT_X
    } else {
        Vector3::new(x / length, y / length, 0.0)
    }
}

fn geom_dependency(doc: &mut CadDocument, owner: Handle, entity: Handle) -> Handle {
    let handle = doc.allocate_handle();
    let mut dependency = AssocGeomDependency::default();
    dependency.dependency.dependent_on = entity;
    add_object(
        doc,
        handle,
        AssociativeData::GeomDependency(dependency),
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
    add_object(
        doc,
        handle,
        AssociativeData::ValueDependency(dependency),
        owner,
        "ACDBASSOCVALUEDEPENDENCY",
        "AcDbAssocValueDependency",
    );
    handle
}

fn add_object(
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

fn vector(point: cad_domain::Point3) -> Vector3 {
    Vector3::new(point.x, point.y, point.z)
}
