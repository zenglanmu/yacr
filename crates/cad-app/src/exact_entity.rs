
/// One copied CIRCLE/ARC/ELLIPSE/SPLINE entity that lies wholly inside the
/// boundary: the original geometry is kept exactly and only the identity,
/// layer, space and draw order change. Returns `None` for any other geometry.
pub(crate) fn exact_entity(
    id: EntityId,
    layer: LayerId,
    geometry: &SemanticGeometry,
) -> Option<DbEntity> {
    let type_key = match geometry {
        SemanticGeometry::Circle { .. } => "AcDbCircle",
        SemanticGeometry::Arc { .. } => "AcDbArc",
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse",
        SemanticGeometry::Spline { .. } => "AcDbSpline",
        _ => return None,
    };
    Some(DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: geometry.clone(),
        draw_order: 0,
    })
}
