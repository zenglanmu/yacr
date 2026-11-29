//! `DRAWNOTE`: one free-text annotation on the active paper sheet.
//!
//! The note is an ordinary paper-space TEXT entity on layer 0 (paper
//! millimetres, 3.5 mm text), so it persists in the `.ymodel`, undoes like any
//! drawing entity and renders without a second model. There is no leader,
//! background mask, symbol or associative attachment: those stay explicit
//! pending rows.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{
    ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH, TextAlignV, TextLineSpacing,
    DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

/// The fixed note text height on paper (millimetres).
const NOTE_HEIGHT: f64 = 3.5;
/// The BOM table owns `draw_order >= 1000`; notes stay below it.
const NOTE_ORDER: i64 = 800;
const NOTE_MAX_BYTES: usize = 256;

/// The payload of one `DRAWNOTE` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawNoteInput {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `DRAWNOTE x y <text>`: write one paper TEXT annotation.
    pub(crate) fn draw_note(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DrawNote(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.note_payload",
                    "DRAWNOTE takes a DrawNote { x, y, text } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWNOTE writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.note_position",
                "DRAWNOTE needs finite paper coordinates",
            ));
        }
        let text = input.text.trim();
        if text.is_empty() {
            return Err(invalid(
                "drawing.note_empty",
                "DRAWNOTE needs non-empty annotation text",
            ));
        }
        if text.len() > NOTE_MAX_BYTES {
            return Err(invalid(
                "drawing.note_too_long",
                format!("a note is limited to {NOTE_MAX_BYTES} bytes"),
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(
                "drawing.note_text",
                "a note cannot contain control characters or line breaks",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.layout(layout).is_none() {
            return Err(invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout.0),
            ));
        }
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                "DRAWNOTE writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let id = candidate.allocate_entity_id();
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(layout),
            geometry: SemanticGeometry::Text {
                text: text.to_string(),
                position: Point3 {
                    x: input.x,
                    y: input.y,
                    z: 0.0,
                },
                style: StyleId(0),
                height: NOTE_HEIGHT,
                rotation: 0.0,
                font: None,
                h_align: TextAlignH::Left,
                v_align: TextAlignV::Bottom,
                wrap_width: None,
                width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: NOTE_ORDER,
        };
        let label = "drawnote";
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            vec![(id, Some(entity.clone()))],
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                label,
                vec![drawing_patch(id, None, Some(entity.clone()))],
            ),
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.note_created".into(),
                message: format!(
                    "DRAWNOTE: wrote a {NOTE_HEIGHT} mm paper annotation at ({} , {}); leaders, \
                     background masks, symbols and associative attachment are NOT IMPLEMENTED",
                    input.x, input.y
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
