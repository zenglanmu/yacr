//! The drawing title block's editable text fields.
//!
//! `MAKEDRAWING` writes three ordinary paper-space TEXT rows at fixed anchors in
//! the title block: the document title, the sheet number and the view scale. They
//! are **document geometry** (not a side table), so they persist, plot and undo
//! like any other text row. `DRAWTITLE <FIELD> <text>` rewrites one of them by
//! locating its anchor; the read projection used by the status wire returns the
//! three current values.
//!
//! The field identity is the anchor, deliberately: a user who moves the text away
//! from the title block loses the field binding (and the command refuses with
//! `drawing.title_missing`) instead of silently rebinding to unrelated text.

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};

/// One editable title-block field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingTitleField {
    Title,
    Sheet,
    Scale,
}

impl DrawingTitleField {
    pub const ALL: [Self; 3] = [Self::Title, Self::Sheet, Self::Scale];

    /// The persisted/UI token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Sheet => "sheet",
            Self::Scale => "scale",
        }
    }

    /// Parse the command/UI token (case-insensitive).
    pub fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "title" => Some(Self::Title),
            "sheet" => Some(Self::Sheet),
            "scale" => Some(Self::Scale),
            _ => None,
        }
    }

    /// The paper-space anchor for a sheet frame whose paper width is
    /// `sheet_width` millimetres. The title block is anchored to the lower-right
    /// corner: its left edge is `sheet_width - 130` and its right edge
    /// `sheet_width - 10`, so the A4 anchors are `(170, 33)`, `(233, 33)` and
    /// `(170, 15)`.
    pub fn anchor_on(self, sheet_width: f64) -> Point3 {
        let left = sheet_width - 130.0;
        match self {
            Self::Title => Point3 {
                x: left + 3.0,
                y: 33.0,
                z: 0.0,
            },
            Self::Sheet => Point3 {
                x: left + 66.0,
                y: 33.0,
                z: 0.0,
            },
            Self::Scale => Point3 {
                x: left + 3.0,
                y: 15.0,
                z: 0.0,
            },
        }
    }

    /// The A4 paper-space anchor `MAKEDRAWING` wrote before sheet formats were
    /// selectable; layouts without a recognisable frame fall back to it.
    #[allow(dead_code)] // retained A4 convenience; `anchor_on` is the real path
    pub fn anchor(self) -> Point3 {
        self.anchor_on(crate::SheetFormat::A4.width())
    }

    /// The default text `MAKEDRAWING` writes.
    pub fn default_text(self, scale: f64) -> String {
        match self {
            Self::Title => "YACR DRAWING".to_string(),
            Self::Sheet => "SHEET 1/1".to_string(),
            Self::Scale => format!("SCALE 1:{scale:.2}"),
        }
    }
}

/// The payload of one `DRAWTITLE` write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingTitleInput {
    pub field: String,
    pub value: String,
}

/// One current title-block value on the read wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingTitleValue {
    pub field: String,
    pub value: String,
}

/// Build one title-block TEXT row at a field anchor.
pub(crate) fn text_entity(
    id: EntityId,
    layout: LayoutId,
    field: DrawingTitleField,
    sheet_width: f64,
    text: String,
    order: i64,
) -> DbEntity {
    paper_text(id, layout, field.anchor_on(sheet_width), text, 4.0, order)
}

/// One paper-space TEXT row at an explicit anchor.
pub(crate) fn paper_text(
    id: EntityId,
    layout: LayoutId,
    position: Point3,
    text: String,
    height: f64,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: cad_domain::LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Text {
            text,
            position,
            style: StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Bottom,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}

/// The paper width of one layout's frame, derived from its lower border LINE
/// `(10, 10) -> (width - 10, 10)` on layer 0 (the longest such line wins). A
/// layout without a drawn frame falls back to the A4 width, so hand-made
/// layouts keep the historical anchors.
pub(crate) fn sheet_width(drawing: &DrawingDatabase, layout: LayoutId) -> f64 {
    let mut best: Option<f64> = None;
    for entity in drawing.entities() {
        if entity.space != SpaceId::Paper(layout) || entity.layer != LayerId(0) {
            continue;
        }
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            continue;
        };
        if (start.x - 10.0).abs() <= 1e-6
            && (start.y - 10.0).abs() <= 1e-6
            && (end.y - 10.0).abs() <= 1e-6
            && end.x > 20.0
        {
            let width = end.x + 10.0;
            if best.is_none_or(|current| width > current) {
                best = Some(width);
            }
        }
    }
    best.unwrap_or(crate::SheetFormat::A4.width())
}

fn anchor_matches(position: &Point3, field: DrawingTitleField, sheet_width: f64) -> bool {
    let anchor = field.anchor_on(sheet_width);
    (position.x - anchor.x).abs() <= 1e-6
        && (position.y - anchor.y).abs() <= 1e-6
        && position.z.abs() <= 1e-6
}

/// Every title field present in one layout, in `ALL` order.
pub fn title_fields(drawing: &DrawingDatabase, layout: LayoutId) -> Vec<DrawingTitleValue> {
    let width = sheet_width(drawing, layout);
    DrawingTitleField::ALL
        .into_iter()
        .filter_map(|field| {
            drawing
                .entities()
                .filter(|entity| entity.space == SpaceId::Paper(layout))
                .find_map(|entity| match &entity.geometry {
                    SemanticGeometry::Text { text, position, .. }
                        if anchor_matches(position, field, width) =>
                    {
                        Some(DrawingTitleValue {
                            field: field.token().to_string(),
                            value: text.clone(),
                        })
                    }
                    _ => None,
                })
        })
        .collect()
}

/// The entity carrying one field, if the title block still has it.
pub(crate) fn field_entity(
    drawing: &DrawingDatabase,
    layout: LayoutId,
    field: DrawingTitleField,
) -> Option<EntityId> {
    let width = sheet_width(drawing, layout);
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, .. } if anchor_matches(position, field, width) => {
                Some(entity.id)
            }
            _ => None,
        })
}
