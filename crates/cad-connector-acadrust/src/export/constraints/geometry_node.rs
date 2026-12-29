pub(crate) fn geometry_node(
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
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => AssocConstraintNodeData::Ellipse {
            geometry_dependency: dependency,
            geometry_node_id: 0,
            center: vector(*center),
            major_axis: vector(*major_axis),
            axis_ratio: *ratio,
        },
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
            SemanticGeometry::Ellipse { .. } => "ACCONSTRAINEDELLIPSE",
            _ => "ACCONSTRAINEDLINE",
        }
        .into(),
        registry_flag: false,
        data,
    }
}
