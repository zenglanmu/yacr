//! `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT`: five
//! paper annotations on layer 0 (paper mm) at `draw_order = 810` (notes 800,
//! BOM >= 1000). Optional leaders add a paper LINE and two V arrowhead legs:
//! BALLOON 811..=813, DATUMFEATURE 821..=823, GEOMTOL 831..=833,
//! SURFACEFINISH 841..=843, HOLECALLOUT 851..=853 (SURFACEFINISH starts at the
//! underline left anchor `(x, y - 1.2)`; GEOMTOL at the frame edge, far edge
//! for an interior target; HOLECALLOUT starts at the text origin and has no
//! fixed 12 x 8 tail when a leader target is given). Shared leader geometry
//! lives in `app_drawing_symbols_leader`. They are ordinary `SemanticGeometry`
//! rows (persist/render/select/undo); no second model, associative link,
//! compound frame or symbol library.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{
    EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV, TextLineSpacing, TransactionId, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

use crate::app_drawing_symbols_balloon::{
    balloon_leader_rim, balloon_message, push_balloon_polygon, push_square_split_line,
    BALLOON_RADIUS,
};
use crate::app_drawing_symbols_leader::{paper_line_at, push_leader, SYMBOL_LEADER_MIN_DISTANCE};

/// The symbol run sits above notes (`800`) and below the BOM table (`1000`).
const SYMBOL_ORDER: i64 = 810;
/// The balloon/datum/feature-control text height on paper.
const SYMBOL_TEXT_HEIGHT: f64 = 3.0;
/// Paper `draw_order` of the optional balloon leader line: directly above the
/// circle/text band (`810`) and below the weld-symbol leader band (`890`).
const BALLOON_LEADER_ORDER: i64 = 811;
/// First paper `draw_order` of the two V arrowhead legs (812 then 813).
const BALLOON_ARROW_ORDER: i64 = 812;
/// The datum-feature square side (paper millimetres).
const DATUM_FRAME: f64 = 6.0;
/// Paper `draw_order` of the optional datum-feature leader line: directly
/// above the balloon leader band (`811..=813`) and below the weld-symbol
/// leader band (`890`).
const DATUM_LEADER_ORDER: i64 = 821;
/// First paper `draw_order` of the datum feature's two V arrowhead legs (822
/// then 823).
const DATUM_ARROW_ORDER: i64 = 822;
/// Paper `draw_order` of the optional geom-tol leader line: directly above the
/// datum leader band (`821..=823`) and below the weld-symbol leader band (`890`).
const GEOMTOL_LEADER_ORDER: i64 = 831;
/// First paper `draw_order` of the geom-tol frame's two V arrowhead legs (832
/// then 833).
const GEOMTOL_ARROW_ORDER: i64 = 832;
/// Paper `draw_order` of the optional surface-finish leader line (above 831..=833, below 890).
const SURFACE_LEADER_ORDER: i64 = 841;
/// First paper `draw_order` of the surface-finish's two V arrowhead legs (842/843).
const SURFACE_ARROW_ORDER: i64 = 842;
/// Paper `draw_order` of the optional hole-callout leader line (above 841..=843, below 890).
const HOLECALLOUT_LEADER_ORDER: i64 = 851;
/// First paper `draw_order` of the hole-callout's two V arrowhead legs (852/853).
const HOLECALLOUT_ARROW_ORDER: i64 = 852;
/// The feature-control frame height (paper millimetres).
const GEOMTOL_HEIGHT: f64 = 5.0;
/// The minimum feature-control frame width (paper millimetres).
const GEOMTOL_MIN_WIDTH: f64 = 4.0;
/// The width one feature-control text character contributes.
const GEOMTOL_CHAR_WIDTH: f64 = 2.4;
/// The feature-control text cap.
const GEOMTOL_MAX_BYTES: usize = 128;
/// The surface-finish text cap.
const SURFACEFINISH_MAX_BYTES: usize = 64;
/// The hole-callout text cap.
const HOLECALLOUT_MAX_BYTES: usize = 128;
/// The shared height of the two new paper annotations (millimetres).
const CALLOUT_TEXT_HEIGHT: f64 = 3.5;
/// The surface-finish underline length and its offset below the text origin.
const SURFACEFINISH_UNDERLINE: f64 = 8.0;
const SURFACEFINISH_UNDERLINE_DROP: f64 = 1.2;
/// The hole-callout leader endpoint offset from the text origin.
const HOLECALLOUT_LEADER_END: (f64, f64) = (12.0, 8.0);

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn circle(id: EntityId, layout: LayoutId, x: f64, y: f64, radius: f64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Circle {
            center: Point3 { x, y, z: 0.0 },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: SYMBOL_ORDER,
    }
}

fn line(id: EntityId, layout: LayoutId, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    paper_line_at(id, layout, start, end, SYMBOL_ORDER)
}

fn centered_text(id: EntityId, layout: LayoutId, x: f64, y: f64, text: String) -> DbEntity {
    text_at(id, layout, x, y, text, SYMBOL_TEXT_HEIGHT)
}

fn text_at(id: EntityId, layout: LayoutId, x: f64, y: f64, text: String, height: f64) -> DbEntity {
    DbEntity {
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
            text,
            position: Point3 { x, y, z: 0.0 },
            style: StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Middle,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: SYMBOL_ORDER,
    }
}

impl Application {
    /// `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE ...]`: one static
    /// paper outline plus the decimal item text and, with a leader target, a
    /// paper LINE from the outline rim to that target plus a two-leg V
    /// arrowhead. The default circle keeps its `AcDbCircle`; square, triangle,
    /// hexagon, diamond, flag, pentagon, flag triangle and box are closed paper LINE outlines.
    /// The circular split line writes an `AcDbCircle` plus one horizontal
    /// diameter paper LINE through the centre; the square split line writes
    /// the four axis-aligned square edges plus one horizontal split LINE.
    pub(crate) fn draw_balloon(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Balloon(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.balloon_payload",
                    "BALLOON takes a Balloon { item, x, y, leader, shape } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BALLOON writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "BALLOON needs finite paper coordinates",
            ));
        }
        let leader_rim = match input.leader {
            Some([tx, ty]) => Some(balloon_leader_rim(input.shape, input.x, input.y, tx, ty)?),
            None => None,
        };
        if input.item == 0 {
            return Err(invalid(
                "drawing.balloon_item",
                "the BOM item must be a positive integer",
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
                "BALLOON writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        match input.shape {
            BalloonShape::Circle => {
                let circle_id = candidate.allocate_entity_id();
                let text_id = candidate.allocate_entity_id();
                entities.push(circle(circle_id, layout, input.x, input.y, BALLOON_RADIUS));
                entities.push(centered_text(
                    text_id,
                    layout,
                    input.x,
                    input.y,
                    input.item.to_string(),
                ));
            }
            BalloonShape::CircularSplitLine => {
                let circle_id = candidate.allocate_entity_id();
                let line_id = candidate.allocate_entity_id();
                let text_id = candidate.allocate_entity_id();
                entities.push(circle(circle_id, layout, input.x, input.y, BALLOON_RADIUS));
                entities.push(line(
                    line_id,
                    layout,
                    (input.x - BALLOON_RADIUS, input.y),
                    (input.x + BALLOON_RADIUS, input.y),
                ));
                entities.push(centered_text(
                    text_id,
                    layout,
                    input.x,
                    input.y,
                    input.item.to_string(),
                ));
            }
            BalloonShape::SquareSplitLine => {
                push_square_split_line(
                    &mut candidate,
                    layout,
                    &mut entities,
                    input.x,
                    input.y,
                    SYMBOL_ORDER,
                );
                let text_id = candidate.allocate_entity_id();
                entities.push(centered_text(
                    text_id,
                    layout,
                    input.x,
                    input.y,
                    input.item.to_string(),
                ));
            }
            shape => {
                push_balloon_polygon(
                    &mut candidate,
                    layout,
                    &mut entities,
                    shape,
                    input.x,
                    input.y,
                    SYMBOL_ORDER,
                );
                let text_id = candidate.allocate_entity_id();
                entities.push(centered_text(
                    text_id,
                    layout,
                    input.x,
                    input.y,
                    input.item.to_string(),
                ));
            }
        }
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                BALLOON_LEADER_ORDER,
                BALLOON_ARROW_ORDER,
            );
        }
        let (change_set, objects) =
            self.commit_symbol_entities(document_id, candidate, transaction, "balloon", &entities)?;
        let diagnostic = Diagnostic {
            object: None,
            code: "drawing.balloon_created".into(),
            message: balloon_message(input.shape, input.item, input.x, input.y, input.leader),
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic],
            measurement: None,
            point_report: None,
        })
    }

    /// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: one square frame
    /// plus its letter and, with a leader target, a paper LINE from the frame
    /// edge to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_datum_feature(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DatumFeature(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.datumfeature_payload",
                    "DATUMFEATURE takes a DatumFeature { letter, x, y, leader } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DATUMFEATURE writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "DATUMFEATURE needs finite paper coordinates",
            ));
        }
        let leader_rim = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader coordinates must be finite",
                    ));
                }
                let half = DATUM_FRAME / 2.0;
                let distance = (tx - input.x).hypot(ty - input.y);
                if distance <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader target must differ from the datum feature centre",
                    ));
                }
                let ux = (tx - input.x) / distance;
                let uy = (ty - input.y) / distance;
                // The frame is a square centred on `(x, y)`, so the ray toward
                // the target meets its boundary at `half / max(|ux|, |uy|)`.
                let reach = half / ux.abs().max(uy.abs());
                let rim = (input.x + reach * ux, input.y + reach * uy);
                let arm = (rim.0 - tx).hypot(rim.1 - ty);
                if arm <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader target must differ from the datum frame edge",
                    ));
                }
                Some(rim)
            }
            None => None,
        };
        if !is_datum_letter(&input.letter) {
            return Err(invalid(
                "drawing.datum_letter",
                "a datum letter is 1..=2 ASCII uppercase letters/digits",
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
                "DATUMFEATURE writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let half = DATUM_FRAME / 2.0;
        let (left, right) = (input.x - half, input.x + half);
        let (bottom, top) = (input.y - half, input.y + half);
        let mut entities = vec![
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, bottom),
                (right, bottom),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, bottom),
                (right, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, top),
                (left, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, top),
                (left, bottom),
            ),
            centered_text(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                input.letter.clone(),
            ),
        ];
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                DATUM_LEADER_ORDER,
                DATUM_ARROW_ORDER,
            );
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "datumfeature",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.datumfeature_created".into(),
                    message: format!(
                        "DATUMFEATURE: wrote a {DATUM_FRAME} mm square frame for {:?} at ({} , {}) \
                         with a leader line and V arrow to ({tx} , {ty}); associative datum targets \
                         and a symbol library are NOT IMPLEMENTED",
                        input.letter, input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.datumfeature_created".into(),
                    message: format!(
                        "DATUMFEATURE: wrote a {DATUM_FRAME} mm square frame for {:?} at ({} , {}); \
                         associative datum targets and a symbol library are NOT IMPLEMENTED",
                        input.letter, input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: one feature-control frame
    /// plus its text and, with a leader target, a paper LINE from the frame
    /// edge to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_geom_tol(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::GeomTol(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.geomtol_payload",
                    "GEOMTOL takes a GeomTol { x, y, text, leader } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "GEOMTOL writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "GEOMTOL needs finite paper coordinates",
            ));
        }
        let text = input.text.trim();
        if text.is_empty() {
            return Err(invalid(
                "drawing.geomtol_text",
                "GEOMTOL needs non-empty feature-control text",
            ));
        }
        if text.len() > GEOMTOL_MAX_BYTES {
            return Err(invalid(
                "drawing.geomtol_text",
                format!("a feature-control text is limited to {GEOMTOL_MAX_BYTES} bytes"),
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(
                "drawing.geomtol_text",
                "a feature-control text cannot contain control characters or line breaks",
            ));
        }
        let width = (text.chars().count() as f64 * GEOMTOL_CHAR_WIDTH).max(GEOMTOL_MIN_WIDTH);
        let half_w = width / 2.0;
        let half_h = GEOMTOL_HEIGHT / 2.0;
        let leader_rim = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader coordinates must be finite",
                    ));
                }
                let distance = (tx - input.x).hypot(ty - input.y);
                if distance <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader target must differ from the geom-tol frame centre",
                    ));
                }
                let ux = (tx - input.x) / distance;
                let uy = (ty - input.y) / distance;
                // The frame is an axis-aligned rectangle centred on `(x, y)`;
                // the ray meets its boundary at `min(half_w/|ux|, half_h/|uy|)`.
                let reach_x = if ux == 0.0 {
                    f64::INFINITY
                } else {
                    half_w / ux.abs()
                };
                let reach_y = if uy == 0.0 {
                    f64::INFINITY
                } else {
                    half_h / uy.abs()
                };
                let reach = reach_x.min(reach_y);
                let rim = (input.x + reach * ux, input.y + reach * uy);
                let arm = (rim.0 - tx).hypot(rim.1 - ty);
                if arm <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader target must differ from the geom-tol frame edge",
                    ));
                }
                Some(rim)
            }
            None => None,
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
                "GEOMTOL writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let (left, right) = (input.x - half_w, input.x + half_w);
        let (bottom, top) = (input.y - half_h, input.y + half_h);
        let mut entities = vec![
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, bottom),
                (right, bottom),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, bottom),
                (right, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, top),
                (left, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, top),
                (left, bottom),
            ),
            centered_text(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                text.to_string(),
            ),
        ];
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                GEOMTOL_LEADER_ORDER,
                GEOMTOL_ARROW_ORDER,
            );
        }
        let (change_set, objects) =
            self.commit_symbol_entities(document_id, candidate, transaction, "geomtol", &entities)?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.geomtol_created".into(),
                    message: format!(
                        "GEOMTOL: wrote a {width} x {GEOMTOL_HEIGHT} mm feature-control frame at \
                         ({} , {}) with a leader line and V arrow to ({tx} , {ty}); datum \
                         references, compound frames and a symbol library are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.geomtol_created".into(),
                    message: format!(
                        "GEOMTOL: wrote a {width} x {GEOMTOL_HEIGHT} mm feature-control frame at \
                         ({} , {}); datum references, compound frames and a symbol library are \
                         NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: one paper text plus
    /// a short underline and, with a leader target, a paper LINE from the
    /// underline's left anchor to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_surface_finish(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::SurfaceFinish(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.surfacefinish_payload",
                    "SURFACEFINISH takes a SurfaceFinish { x, y, text, leader } payload",
                ))
            }
        };
        let text = annotation_text(
            &input.text,
            SURFACEFINISH_MAX_BYTES,
            "drawing.surfacefinish_text",
            "SURFACEFINISH",
            "surface-finish",
        )?
        .to_string();
        let (document_id, layout, mut candidate) =
            self.paper_symbol_target(session, command, "SURFACEFINISH", input.x, input.y)?;
        let baseline = input.y - SURFACEFINISH_UNDERLINE_DROP;
        let anchor = (input.x, baseline);
        let leader_target = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "SURFACEFINISH leader coordinates must be finite",
                    ));
                }
                if (tx - anchor.0).hypot(ty - anchor.1) <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "SURFACEFINISH leader target must differ from the surface-finish anchor",
                    ));
                }
                Some((tx, ty))
            }
            None => None,
        };
        let transaction = next_transaction_id();
        let mut entities = vec![
            text_at(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                text,
                CALLOUT_TEXT_HEIGHT,
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, baseline),
                (input.x + SURFACEFINISH_UNDERLINE, baseline),
            ),
        ];
        if let Some(target) = leader_target {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                anchor,
                target,
                SURFACE_LEADER_ORDER,
                SURFACE_ARROW_ORDER,
            );
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "surfacefinish",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.surfacefinish_created".into(),
                    message: format!(
                        "SURFACEFINISH: wrote a {CALLOUT_TEXT_HEIGHT} mm surface-finish text and \
                         its {SURFACEFINISH_UNDERLINE} mm underline at ({} , {}) with a leader \
                         line and V arrow to ({tx} , {ty}); associative surfaces, \
                         symbol-library variants and compound frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.surfacefinish_created".into(),
                    message: format!(
                        "SURFACEFINISH: wrote a {CALLOUT_TEXT_HEIGHT} mm surface-finish text and \
                         its {SURFACEFINISH_UNDERLINE} mm underline at ({} , {}); associative \
                         surfaces, symbol-library variants and compound frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: one paper text plus a
    /// short fixed leader line, or with a leader target an explicit paper LINE
    /// from the text origin to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_hole_callout(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::HoleCallout(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.holecallout_payload",
                    "HOLECALLOUT takes a HoleCallout { x, y, text, leader } payload",
                ))
            }
        };
        let text = annotation_text(
            &input.text,
            HOLECALLOUT_MAX_BYTES,
            "drawing.holecallout_text",
            "HOLECALLOUT",
            "hole-callout",
        )?
        .to_string();
        let (document_id, layout, mut candidate) =
            self.paper_symbol_target(session, command, "HOLECALLOUT", input.x, input.y)?;
        let leader_target = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "HOLECALLOUT leader coordinates must be finite",
                    ));
                }
                if (tx - input.x).hypot(ty - input.y) <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "HOLECALLOUT leader target must differ from the hole-callout text origin",
                    ));
                }
                Some((tx, ty))
            }
            None => None,
        };
        let transaction = next_transaction_id();
        let (dx, dy) = HOLECALLOUT_LEADER_END;
        let mut entities = vec![text_at(
            candidate.allocate_entity_id(),
            layout,
            input.x,
            input.y,
            text,
            CALLOUT_TEXT_HEIGHT,
        )];
        match leader_target {
            Some(target) => push_leader(
                &mut candidate,
                layout,
                &mut entities,
                (input.x, input.y),
                target,
                HOLECALLOUT_LEADER_ORDER,
                HOLECALLOUT_ARROW_ORDER,
            ),
            None => entities.push(line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, input.y),
                (input.x + dx, input.y + dy),
            )),
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "holecallout",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.holecallout_created".into(),
                    message: format!(
                        "HOLECALLOUT: wrote a {CALLOUT_TEXT_HEIGHT} mm hole-callout text and a \
                         leader line with V arrow to ({tx} , {ty}) at ({} , {}); associative \
                         hole links and symbol-library frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.holecallout_created".into(),
                    message: format!(
                        "HOLECALLOUT: wrote a {CALLOUT_TEXT_HEIGHT} mm hole-callout text and a \
                         {dx} x {dy} mm leader at ({} , {}); arrowheads, associative hole links \
                         and symbol-library frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The shared paper-sheet gate: active paper layout, finite coordinates and
    /// layer 0. Returns the layout and a cloned drawing to mutate.
    fn paper_symbol_target(
        &self,
        session: &SessionState,
        command: &Command,
        op: &str,
        x: f64,
        y: f64,
    ) -> CadResult<(DocumentId, LayoutId, cad_db::DrawingDatabase)> {
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                format!("{op} writes onto the active paper sheet; switch to a sheet first"),
            ));
        };
        if !(x.is_finite() && y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                format!("{op} needs finite paper coordinates"),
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
                format!("{op} writes on layer 0, which this document does not have"),
            ));
        }
        Ok((document_id, layout, drawing))
    }

    /// One transaction, one ChangeSet, one entity-only undo record with an add
    /// patch per entity.
    fn commit_symbol_entities(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        transaction: TransactionId,
        label: &'static str,
        entities: &[DbEntity],
    ) -> CadResult<(cad_db::ChangeSet, Vec<ObjectId>)> {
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
        let objects = entities
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        Ok((change_set, objects))
    }
}

/// Trim and validate one free-text paper annotation: non-empty, bounded and
/// free of control characters. The caller's `code` is the stable refusal key.
fn annotation_text<'a>(
    text: &'a str,
    max_bytes: usize,
    code: &str,
    op: &str,
    kind: &str,
) -> CadResult<&'a str> {
    let text = text.trim();
    if text.is_empty() {
        return Err(invalid(code, format!("{op} needs non-empty {kind} text")));
    }
    if text.len() > max_bytes {
        return Err(invalid(
            code,
            format!("a {kind} text is limited to {max_bytes} bytes"),
        ));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid(
            code,
            format!("a {kind} text cannot contain control characters or line breaks"),
        ));
    }
    Ok(text)
}

/// One or two ASCII uppercase letters/digits, exactly as `DATUMFEATURE` spells
/// it.
pub(crate) fn is_datum_letter(letter: &str) -> bool {
    (1..=2).contains(&letter.len())
        && letter
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
}
