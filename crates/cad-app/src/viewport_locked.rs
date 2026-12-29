
/// The viewport-row properties the properties palette may write through
/// `SETENTITYPROPERTY` on a selected `AcDbViewport` frame.
pub(crate) const VIEWPORT_LOCKED_PROPERTY: &str = "viewport_locked";
pub(crate) const VIEWPORT_HIDE_PLOT_PROPERTY: &str = "viewport_hide_plot";
pub(crate) const VIEWPORT_OFF_PROPERTY: &str = "viewport_off";

/// Whether `key` is one of the writable viewport-row property rows.
pub(crate) fn is_viewport_property_key(key: &str) -> bool {
    matches!(
        key,
        VIEWPORT_LOCKED_PROPERTY | VIEWPORT_HIDE_PLOT_PROPERTY | VIEWPORT_OFF_PROPERTY
    )
}

/// Parse the canonical `true`/`false` grammar of a viewport boolean row.
///
/// Only the two strings the row itself prints are accepted (trimmed, ASCII
/// case-insensitive); anything else is `property.invalid_value`, never a
/// truthy fallback.
fn parse_viewport_property_flag(key: &str, value: &str) -> CadResult<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(CadError::InvalidInput(format!(
            "property.invalid_value: {key} expects `true` or `false`, got {value:?}"
        ))),
    }
}

/// The layer a newly created viewport frame is placed on: the session's current
/// layer when it exists in the drawing, otherwise the drawing's default layer 0.
pub(crate) fn frame_layer(drawing: &DrawingDatabase, session: &SessionState) -> Option<LayerId> {
    if drawing.layer(session.active_layer).is_some() {
        Some(session.active_layer)
    } else {
        drawing.layers().next().map(|layer| layer.id)
    }
}

/// The next paper-space draw order for a layout.
pub(crate) fn next_paper_draw_order(drawing: &DrawingDatabase, layout_id: LayoutId) -> i64 {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .map(|entity| entity.draw_order)
        .max()
        .map(|order| order.saturating_add(1))
        .unwrap_or(0)
}

/// Allocate a fresh `AcDbViewport` frame entity for one content viewport.
///
/// The entity is returned, not inserted: the caller stages it in the same
/// combined batch as the viewport row it frames. Its geometry is the clip ring
/// as a closed polyline, matching the imported frame shape.
pub(crate) fn new_viewport_frame_entity(
    drawing: &mut DrawingDatabase,
    layout_id: LayoutId,
    layer: LayerId,
    draw_order: i64,
    clip: &[Point3],
) -> DbEntity {
    let entity_id = drawing.allocate_entity_id();
    DbEntity {
        object: DbObject {
            id: ObjectId(entity_id.0),
            type_key: "AcDbViewport".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: entity_id,
        layer,
        space: SpaceId::Paper(layout_id),
        geometry: SemanticGeometry::Polyline {
            points: clip.to_vec(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        draw_order,
    }
}

/// Whether `id` is a selection-target geometry edit whose viewport-frame target
/// must be refused instead of being treated as a plain polyline.
pub(crate) fn is_viewport_frame_edit_command(id: crate::CommandId) -> bool {
    use crate::CommandId::*;
    matches!(
        id,
        MoveEntities
            | MoveArray
            | TrimEntity
            | ExtendEntity
            | Break
            | BreakAtPoint
            | Divide
            | MeasurePoints
            | Lengthen
            | Join
            | ExplodeEntities
            | CopyEntities
            | RotateEntities
            | ScaleEntities
            | ScaleAxes
            | MirrorEntities
            | StretchEntities
            | AlignEntities
            | OffsetEntity
            | MatchProp
            | GripStretch
            | Reverse
            | Pedit
            | Overkill
            | ChamferLines
            | FilletLines
            | ChamferPolyline
            | FilletPolyline
            | ArrayRectangular
            | ArrayPolar
            | ArrayPath
            | CopyToClipboard
            | CopyToClipboardBase
            | CutToClipboard
            | CutToClipboardBase
    )
}

/// The selected entity id that is an `AcDbViewport` frame, if any.
pub(crate) fn selected_viewport_frame(
    database: &DrawingDatabase,
    references: &[SelectionRef],
) -> Option<EntityId> {
    references.iter().find_map(|reference| {
        database
            .entity(reference.entity)
            .filter(|entity| entity.object.type_key == "AcDbViewport")
            .map(|entity| entity.id)
    })
}
