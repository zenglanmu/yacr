//! `DRAWNOTE`: one free-text annotation on the active paper sheet.
//!
//! The note is an ordinary paper-space TEXT entity on layer 0 (paper
//! millimetres, 3.5 mm text unless a `HEIGHT` is given), so it persists in the
//! `.ymodel`, undoes like any drawing entity and renders without a second model. An optional `ANGLE`
//! rotates the TEXT entity and, when present, the border rectangle about the
//! note insertion point (paper degrees, stored as radians); the border is still
//! sized from the unrotated text box. The leader line/arrowhead stay
//! axis-aligned in paper coordinates. An optional `JUSTIFY` aligns the TEXT
//! horizontally (`LEFT` is the legacy default): `CENTER` centers the border
//! estimate on `x`, `RIGHT` ends the border estimate at `x`; the leader still
//! starts at the note origin. An optional leader adds
//! a paper LINE from the note insertion point to a target point plus a two-leg
//! V arrowhead whose tip sits on that target (all in the same transaction).
//! An optional rectangular border adds four paper LINEs around the text box
//! (also in the same transaction); its padding from the estimated text box is
//! 1.0 mm unless `PADDING <mm>` overrides it (`PADDING 0` puts the border
//! tight on the text box). There is no background mask, symbol or associative
//! attachment: those stay explicit pending rows.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{
    EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV, TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

/// The default note text height on paper (millimetres).
const NOTE_HEIGHT: f64 = 3.5;
/// Largest accepted note text height on paper (millimetres).
const NOTE_MAX_HEIGHT: f64 = 1000.0;
/// Paper `draw_order` of the optional leader line: below the note TEXT (800)
/// and the symbol band (810), above the sheet frame rows.
const NOTE_LEADER_ORDER: i64 = 790;
/// First paper `draw_order` of the two V arrowhead legs (791 then 792).
const NOTE_ARROW_ORDER: i64 = 791;
/// Length of each arrowhead leg on paper (millimetres).
const NOTE_ARROW_LENGTH: f64 = 3.0;
/// Half of the V arrowhead opening (15°, so the two legs span 30°).
const NOTE_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;
/// Smallest note-to-target distance (paper millimetres) that counts as distinct.
const NOTE_LEADER_MIN_DISTANCE: f64 = 1e-6;
/// The BOM table owns `draw_order >= 1000`; notes stay below it.
const NOTE_ORDER: i64 = 800;
/// Paper `draw_order` shared by the four optional border LINEs: above the
/// leader band (`790..=792`), below the note TEXT (`800`) and the symbol band
/// (`810`).
const NOTE_BORDER_ORDER: i64 = 795;
/// Default padding between the estimated text box and the border (paper
/// millimetres); an explicit `PADDING` overrides it.
const NOTE_BORDER_PADDING: f64 = 1.0;
/// Largest accepted explicit border padding on paper (millimetres).
const NOTE_MAX_PADDING: f64 = 1000.0;
/// Declared advance of one character in the border width estimate: every
/// character counts `0.7 × NOTE_HEIGHT`. There are no font metrics, so this is
/// a deterministic estimate, never a measured advance.
const NOTE_BORDER_WIDTH_FACTOR: f64 = 0.7;
const NOTE_MAX_BYTES: usize = 256;

/// The payload of one `DRAWNOTE` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawNoteInput {
    pub x: f64,
    pub y: f64,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the note.
    pub leader: Option<[f64; 2]>,
    pub text: String,
    /// `true` writes four paper LINEs around the estimated text box.
    pub border: bool,
    /// Optional text height on paper (millimetres); `None` keeps the default
    /// 3.5 mm. It must be finite and `0 < height <= 1000`.
    pub height: Option<f64>,
    /// Optional text rotation on paper (degrees); `None` keeps the default
    /// 0.0. It must be finite; stored as `angle.to_radians()` on the TEXT and
    /// on the border (four corners rotated about `(x, y)`), never on the
    /// leader geometry.
    pub angle: Option<f64>,
    /// Optional horizontal text alignment (`JUSTIFY LEFT|CENTER|RIGHT`);
    /// `None` and `Some(TextAlignH::Left)` both keep the legacy left-aligned
    /// geometry. It is stored as the TEXT `h_align` and anchors the border
    /// estimate: `CENTER` centers it on `x`, `RIGHT` ends it at `x`.
    pub justify: Option<TextAlignH>,
    /// Optional border padding on paper (millimetres); `None` keeps the
    /// default 1.0 mm. It must be finite and `0 <= padding <= 1000`; it only
    /// changes the four border LINEs (no border means it has no effect).
    pub padding: Option<f64>,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// One paper-space LINE on layer 0 (z = 0) with its own draw order.
fn paper_line(
    id: EntityId,
    layout: LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

impl Application {
    /// `DRAWNOTE [BORDER] x y [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>]
    /// [JUSTIFY LEFT|CENTER|RIGHT] [PADDING <mm>] [TEXT] <text>`:
    /// write one paper TEXT annotation with an optional text height and an
    /// optional rotation (degrees, applied to the TEXT and the border), an
    /// optional horizontal alignment (stored on the TEXT `h_align` and used to
    /// place the border estimate), an optional border padding in millimetres
    /// (default 1.0), with a leader its LINE and V arrowhead, and with a
    /// border four paper LINEs around the estimated (unrotated) text box,
    /// rotated about the note origin when the angle is non-zero. The optional
    /// parse-time `TEXT` literal marker is already consumed: `input.text` is
    /// the literal text (which may start with `HEIGHT`, `ANGLE`, `JUSTIFY`,
    /// `PADDING` or `TEXT`).
    pub(crate) fn draw_note(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DrawNote(input) => input.clone(),
            _ => return Err(invalid(
                "drawing.note_payload",
                "DRAWNOTE takes a DrawNote { x, y, leader, text, border, height, angle, justify, \
                 padding } payload",
            )),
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
        if let Some([tx, ty]) = input.leader {
            if !(tx.is_finite() && ty.is_finite()) {
                return Err(invalid(
                    "drawing.note_leader",
                    "DRAWNOTE leader coordinates must be finite",
                ));
            }
            let distance = (input.x - tx).hypot(input.y - ty);
            if distance <= NOTE_LEADER_MIN_DISTANCE {
                return Err(invalid(
                    "drawing.note_leader",
                    "the leader target must differ from the note position",
                ));
            }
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
        let height = input.height.unwrap_or(NOTE_HEIGHT);
        if !(height.is_finite() && height > 0.0 && height <= NOTE_MAX_HEIGHT) {
            return Err(invalid(
                "drawing.note_height",
                format!(
                    "DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000; got {height}"
                ),
            ));
        }
        let angle = input.angle.unwrap_or(0.0);
        if !angle.is_finite() {
            return Err(invalid(
                "drawing.note_angle",
                format!("DRAWNOTE ANGLE must be a finite number of degrees; got {angle}"),
            ));
        }
        let justify = input.justify.unwrap_or(TextAlignH::Left);
        let padding = input.padding.unwrap_or(NOTE_BORDER_PADDING);
        if !(padding.is_finite() && padding >= 0.0 && padding <= NOTE_MAX_PADDING) {
            return Err(invalid(
                "drawing.note_padding",
                format!(
                    "DRAWNOTE PADDING must be finite, at least 0 and at most 1000; got {padding}"
                ),
            ));
        }
        let rotation = if angle == 0.0 {
            0.0
        } else {
            angle.to_radians()
        };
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
        let mut entities = Vec::new();
        let id = candidate.allocate_entity_id();
        entities.push(DbEntity {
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
                height,
                rotation,
                font: None,
                h_align: justify,
                v_align: TextAlignV::Bottom,
                wrap_width: None,
                width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: NOTE_ORDER,
        });
        if let Some([tx, ty]) = input.leader {
            entities.push(paper_line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, input.y),
                (tx, ty),
                NOTE_LEADER_ORDER,
            ));
            // `anchor` points from the target back toward the note. Both legs
            // leave the target at ±15° around that anchor, so their tips meet
            // on the target and the V opens toward the note.
            let distance = (input.x - tx).hypot(input.y - ty);
            let anchor = ((input.x - tx) / distance, (input.y - ty) / distance);
            let (sin, cos) = NOTE_ARROW_HALF_ANGLE.sin_cos();
            for (index, sign) in [1.0_f64, -1.0_f64].into_iter().enumerate() {
                let s = sign * sin;
                let vx = anchor.0 * cos - anchor.1 * s;
                let vy = anchor.0 * s + anchor.1 * cos;
                entities.push(paper_line(
                    candidate.allocate_entity_id(),
                    layout,
                    (tx, ty),
                    (tx + NOTE_ARROW_LENGTH * vx, ty + NOTE_ARROW_LENGTH * vy),
                    NOTE_ARROW_ORDER + index as i64,
                ));
            }
        }
        if input.border {
            // The border is sized from the unrotated text box and rotated
            // about the note origin together with the TEXT when ANGLE is
            // non-zero; ANGLE 0 keeps the legacy axis-aligned corners exactly.
            // The horizontal estimate follows JUSTIFY: LEFT starts at x,
            // CENTER is centered on x and RIGHT ends at x.
            let width = text.chars().count() as f64 * height * NOTE_BORDER_WIDTH_FACTOR;
            let (left, right) = match justify {
                TextAlignH::Left => (input.x - padding, input.x + width + padding),
                TextAlignH::Center => (
                    input.x - width / 2.0 - padding,
                    input.x + width / 2.0 + padding,
                ),
                TextAlignH::Right => (input.x - width - padding, input.x + padding),
            };
            let bottom = input.y - padding;
            let top = input.y + height + padding;
            let corners = [(left, bottom), (right, bottom), (right, top), (left, top)];
            let corners = if rotation == 0.0 {
                corners
            } else {
                let (sin, cos) = rotation.sin_cos();
                corners.map(|(px, py)| {
                    let dx = px - input.x;
                    let dy = py - input.y;
                    (input.x + dx * cos - dy * sin, input.y + dx * sin + dy * cos)
                })
            };
            for (start, end) in [
                (corners[0], corners[1]),
                (corners[1], corners[2]),
                (corners[2], corners[3]),
                (corners[3], corners[0]),
            ] {
                entities.push(paper_line(
                    candidate.allocate_entity_id(),
                    layout,
                    start,
                    end,
                    NOTE_BORDER_ORDER,
                ));
            }
        }
        let label = "drawnote";
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
        )?;
        let patches = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, patches),
        )?;
        let objects: Vec<ObjectId> = entities
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        let leader_detail = match input.leader {
            Some([tx, ty]) => format!(" with a leader line and arrow to ({tx} , {ty})"),
            None => String::new(),
        };
        let border_detail = if input.border {
            " with a rectangular border (4 paper lines)"
        } else {
            ""
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.note_created".into(),
                message: format!(
                    "DRAWNOTE: wrote a {height} mm paper annotation at ({} , {}){leader_detail}{border_detail}; \
                     background masks, symbols and associative attachment are NOT IMPLEMENTED",
                    input.x, input.y,
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
