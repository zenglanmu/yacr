//! `DATUMPLANE`: one named reference plane parallel to a world plane.
//!
//! The plane is drawn as a 100×100 rectangular outline of ordinary model-space
//! LINE rows on a `DATUM_<name>` layer, so it persists in `.ymodel` through the
//! existing element/layer tables and needs no new format tier. It is **reference
//! geometry only** (not a sketch plane): the rectangle is visible, selectable and
//! deletable like any other LINE, and deleting it does not delete a feature.

use crate::app_drawing::next_transaction_id;
use crate::*;
use cad_db::{DbEntity, DbObject, DrawingDatabase, Layer, LayerAttributes, LayerRow};
use cad_domain::{LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, layer_patch, DrawingPatch, DrawingUndoRecord};

/// Half the outline's edge length in world units (a 100×100 square).
const DATUM_HALF: f64 = 50.0;
/// Largest absolute offset this bounded command accepts.
const MAX_DATUM_OFFSET: f64 = 1_000_000.0;
/// Longest accepted datum name, in bytes.
const MAX_DATUM_NAME: usize = 32;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn parse_axis(text: &str) -> CadResult<u8> {
    match text.trim().to_ascii_uppercase().as_str() {
        "X" | "0" => Ok(0),
        "Y" | "1" => Ok(1),
        "Z" | "2" => Ok(2),
        other => Err(invalid(
            "datum.axis",
            format!("the axis must be X, Y or Z, got {other:?}"),
        )),
    }
}

fn validate_name(name: &str) -> CadResult<String> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > MAX_DATUM_NAME
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ' '))
    {
        return Err(invalid(
            "datum.name",
            format!(
                "{name:?} must be 1..={MAX_DATUM_NAME} letters/digits/_-. (spaces allowed inside)"
            ),
        ));
    }
    Ok(name.to_string())
}

fn layer_name(name: &str) -> String {
    format!("DATUM_{name}")
}

fn next_datum_name(drawing: &DrawingDatabase, prefix: &str) -> String {
    let mut index = 1u32;
    loop {
        let candidate = format!("{prefix} {index}");
        let taken = drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(&layer_name(&candidate)));
        if !taken {
            return candidate;
        }
        index += 1;
    }
}

/// The four corners of the plane outline, in order around the rectangle.
fn corners(axis: u8, offset: f64) -> [Point3; 4] {
    let h = DATUM_HALF;
    match axis {
        // Normal X: the rectangle lies in the YZ plane.
        0 => [
            Point3 {
                x: offset,
                y: -h,
                z: -h,
            },
            Point3 {
                x: offset,
                y: h,
                z: -h,
            },
            Point3 {
                x: offset,
                y: h,
                z: h,
            },
            Point3 {
                x: offset,
                y: -h,
                z: h,
            },
        ],
        // Normal Y: the rectangle lies in the XZ plane.
        1 => [
            Point3 {
                x: -h,
                y: offset,
                z: -h,
            },
            Point3 {
                x: h,
                y: offset,
                z: -h,
            },
            Point3 {
                x: h,
                y: offset,
                z: h,
            },
            Point3 {
                x: -h,
                y: offset,
                z: h,
            },
        ],
        // Normal Z: the rectangle lies in the XY plane.
        _ => [
            Point3 {
                x: -h,
                y: -h,
                z: offset,
            },
            Point3 {
                x: h,
                y: -h,
                z: offset,
            },
            Point3 {
                x: h,
                y: h,
                z: offset,
            },
            Point3 {
                x: -h,
                y: h,
                z: offset,
            },
        ],
    }
}

impl Application {
    /// `DATUMPLANE <X|Y|Z> <offset> [name]`: create a named reference plane.
    ///
    /// A bare `DATUMPLANE` is the interactive zero-point tool; its axis and offset
    /// come from the session typed channel and the name is auto-generated.
    pub(crate) fn datum_plane(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (axis, offset, name) = match &command.payload {
            CommandPayload::DatumPlane(input) => {
                (parse_axis(&input.axis)?, input.offset, input.name.clone())
            }
            CommandPayload::None => {
                let index = session
                    .tool_parameter(ToolParameter::DatumPlaneAxis)
                    .number()
                    .ok_or_else(|| invalid("datum.axis", "the datum-plane axis is not set"))?;
                if !(index.is_finite() && index.fract() == 0.0 && (0.0..=2.0).contains(&index)) {
                    return Err(invalid(
                        "datum.axis",
                        format!("the axis index must be 0, 1 or 2, got {index}"),
                    ));
                }
                let offset = session
                    .tool_parameter(ToolParameter::DatumPlaneOffset)
                    .number()
                    .ok_or_else(|| invalid("datum.offset", "the datum-plane offset is not set"))?;
                (index as u8, offset, None)
            }
            _ => {
                return Err(invalid(
                    "datum.payload",
                    "DATUMPLANE takes { axis, offset, name } or no payload",
                ))
            }
        };
        if !(offset.is_finite() && offset.abs() <= MAX_DATUM_OFFSET) {
            return Err(invalid(
                "datum.offset",
                format!("the offset must be finite and at most {MAX_DATUM_OFFSET} in magnitude, got {offset}"),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let name = match name {
            Some(name) => {
                let name = validate_name(&name)?;
                if drawing
                    .layers()
                    .any(|layer| layer.name.eq_ignore_ascii_case(&layer_name(&name)))
                {
                    return Err(invalid(
                        "datum.name_exists",
                        format!("a datum layer {} already exists", layer_name(&name)),
                    ));
                }
                name
            }
            None => next_datum_name(&drawing, "Datum Plane"),
        };

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let layer_id = candidate.next_layer_id();
        let row = LayerRow {
            layer: Layer {
                id: layer_id,
                name: layer_name(&name),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let outline = corners(axis, offset);
        let mut entities: Vec<DbEntity> = Vec::with_capacity(4);
        for index in 0..4 {
            let start = outline[index];
            let end = outline[(index + 1) % 4];
            let id = candidate.allocate_entity_id();
            entities.push(DbEntity {
                object: DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer: layer_id,
                space: SpaceId::Model,
                geometry: SemanticGeometry::Line { start, end },
                draw_order: 100 + index as i64,
            });
        }
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "datumplane",
                transaction,
                &[],
                entity_changes,
                &[],
                &[(layer_id, Some(row.clone()))],
                &[],
            )?;
        change_set.scope.header();
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "datumplane".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![layer_patch(layer_id, None, Some(row))],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "datum.plane_created".into(),
                message: format!(
                    "DATUMPLANE: created {} normal {} at offset {offset} (reference geometry only; \
                     sketch-on-datum is NOT IMPLEMENTED)",
                    layer_name(&name),
                    ["X", "Y", "Z"][axis as usize]
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// The two endpoints of the bounded reference axis. Each world-axis direction is
/// shifted along the next canonical axis (`X`→Y, `Y`→Z, `Z`→X), so one typed
/// offset places the line deterministically.
fn axis_endpoints(axis: u8, offset: f64) -> (Point3, Point3) {
    const HALF: f64 = 100.0;
    match axis {
        0 => (
            Point3 {
                x: -HALF,
                y: offset,
                z: 0.0,
            },
            Point3 {
                x: HALF,
                y: offset,
                z: 0.0,
            },
        ),
        1 => (
            Point3 {
                x: 0.0,
                y: -HALF,
                z: offset,
            },
            Point3 {
                x: 0.0,
                y: HALF,
                z: offset,
            },
        ),
        _ => (
            Point3 {
                x: offset,
                y: 0.0,
                z: -HALF,
            },
            Point3 {
                x: offset,
                y: 0.0,
                z: HALF,
            },
        ),
    }
}

impl Application {
    /// `DATUMAXIS <X|Y|Z> <offset> [name]`: create a named reference axis.
    ///
    /// The axis is parallel to the selected world axis and shifted along the next
    /// canonical axis. A bare `DATUMAXIS` is the interactive zero-point tool whose
    /// axis/offset come from the session typed channel.
    pub(crate) fn datum_axis(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (axis, offset, name) = match &command.payload {
            CommandPayload::DatumAxis(input) => {
                (parse_axis(&input.axis)?, input.offset, input.name.clone())
            }
            CommandPayload::None => {
                let index = session
                    .tool_parameter(ToolParameter::DatumAxisAxis)
                    .number()
                    .ok_or_else(|| invalid("datum.axis", "the datum-axis axis is not set"))?;
                if !(index.is_finite() && index.fract() == 0.0 && (0.0..=2.0).contains(&index)) {
                    return Err(invalid(
                        "datum.axis",
                        format!("the axis index must be 0, 1 or 2, got {index}"),
                    ));
                }
                let offset = session
                    .tool_parameter(ToolParameter::DatumAxisOffset)
                    .number()
                    .ok_or_else(|| invalid("datum.offset", "the datum-axis offset is not set"))?;
                (index as u8, offset, None)
            }
            _ => {
                return Err(invalid(
                    "datum.payload",
                    "DATUMAXIS takes { axis, offset, name } or no payload",
                ))
            }
        };
        if !(offset.is_finite() && offset.abs() <= MAX_DATUM_OFFSET) {
            return Err(invalid(
                "datum.offset",
                format!("the offset must be finite and at most {MAX_DATUM_OFFSET} in magnitude, got {offset}"),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let name = match name {
            Some(name) => {
                let name = validate_name(&name)?;
                if drawing
                    .layers()
                    .any(|layer| layer.name.eq_ignore_ascii_case(&layer_name(&name)))
                {
                    return Err(invalid(
                        "datum.name_exists",
                        format!("a datum layer {} already exists", layer_name(&name)),
                    ));
                }
                name
            }
            None => next_datum_name(&drawing, "Datum Axis"),
        };

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let layer_id = candidate.next_layer_id();
        let row = LayerRow {
            layer: Layer {
                id: layer_id,
                name: layer_name(&name),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let (start, end) = axis_endpoints(axis, offset);
        let id = candidate.allocate_entity_id();
        let entity = DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: layer_id,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line { start, end },
            draw_order: 100,
        };
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "datumaxis",
                transaction,
                &[],
                vec![(id, Some(entity.clone()))],
                &[],
                &[(layer_id, Some(row.clone()))],
                &[],
            )?;
        change_set.scope.header();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "datumaxis".into(),
                patches: vec![drawing_patch(id, None, Some(entity))],
                block_patches: Vec::new(),
                layer_patches: vec![layer_patch(layer_id, None, Some(row))],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "datum.axis_created".into(),
                message: format!(
                    "DATUMAXIS: created {} along {} at offset {offset} (reference geometry only)",
                    layer_name(&name),
                    ["X", "Y", "Z"][axis as usize]
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
