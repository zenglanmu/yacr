//! The drawing title block's editable text fields.
//!
//! `MAKEDRAWING` writes eight ordinary paper-space TEXT rows at fixed anchors in
//! the title block: the document title, the sheet number, the view scale, the
//! project name, the author, the project number, the client name and the issue
//! date. They are **document geometry** (not a side table), so they persist,
//! plot and undo like any other text row. `DRAWTITLE <FIELD> <text>` rewrites
//! one of them by locating its anchor; the read projection used by the status
//! wire returns the current values.
//!
//! The field identity is the anchor, deliberately: a user who moves the text away
//! from the title block loses the field binding (and the command refuses with
//! `drawing.title_missing`) instead of silently rebinding to unrelated text.

use cad_db::{DbEntity, DrawingDatabase, ProjectInfoField};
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
    Project,
    Author,
    ProjectNumber,
    Client,
    IssueDate,
}

impl DrawingTitleField {
    pub const ALL: [Self; 8] = [
        Self::Title,
        Self::Sheet,
        Self::Scale,
        Self::Project,
        Self::Author,
        Self::ProjectNumber,
        Self::Client,
        Self::IssueDate,
    ];

    /// The persisted/UI token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Sheet => "sheet",
            Self::Scale => "scale",
            Self::Project => "project",
            Self::Author => "author",
            Self::ProjectNumber => "project_number",
            Self::Client => "client",
            Self::IssueDate => "issue_date",
        }
    }

    /// Parse the command/UI token (case-insensitive).
    pub fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "title" => Some(Self::Title),
            "sheet" => Some(Self::Sheet),
            "scale" => Some(Self::Scale),
            "project" => Some(Self::Project),
            "author" => Some(Self::Author),
            "project_number" => Some(Self::ProjectNumber),
            "client" => Some(Self::Client),
            "issue_date" => Some(Self::IssueDate),
            _ => None,
        }
    }

    /// The paper-space anchor for a sheet frame whose paper width is
    /// `sheet_width` millimetres. The title block is anchored to the lower-right
    /// corner: its left edge is `sheet_width - 130` and its right edge
    /// `sheet_width - 10`, so the A4 anchors are `(170, 33)`, `(233, 33)`,
    /// `(170, 15)`, `(233, 15)`, `(233, 24)`, `(170, 42)`, `(170, 24)` and
    /// `(233, 42)`. The title block is a 2 x 2 cell grid (horizontal divider
    /// `y = 29`, vertical divider `x = left + 63`): every cell carries two rows.
    /// The upper cells (`y = 29 .. 48`) hold Title/ProjectNumber at x = left + 3
    /// and Sheet/IssueDate at x = left + 66; the lower cells (`y = 10 .. 29`)
    /// hold Scale/Client at x = left + 3 and Project/Author at x = left + 66.
    /// All rows are 4 mm high, so the baselines 33 (top 37) and 42 (top 46) fit
    /// below the `y = 48` cell top, and 15 (top 19) and 24 (top 28) fit below
    /// the `y = 29` divider without overlapping.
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
            Self::Project => Point3 {
                x: left + 66.0,
                y: 15.0,
                z: 0.0,
            },
            Self::Author => Point3 {
                x: left + 66.0,
                y: 24.0,
                z: 0.0,
            },
            Self::ProjectNumber => Point3 {
                x: left + 3.0,
                y: 42.0,
                z: 0.0,
            },
            Self::Client => Point3 {
                x: left + 3.0,
                y: 24.0,
                z: 0.0,
            },
            Self::IssueDate => Point3 {
                x: left + 66.0,
                y: 42.0,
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
            Self::Sheet => sheet_number_text(1, 1),
            Self::Scale => format!("SCALE 1:{scale:.2}"),
            Self::Project => "PROJECT".to_string(),
            Self::Author => "AUTHOR".to_string(),
            Self::ProjectNumber => "PROJECT NO.".to_string(),
            Self::Client => "CLIENT".to_string(),
            Self::IssueDate => "ISSUE DATE".to_string(),
        }
    }
}

/// The automatic page-number text of a title block at 1-based `index` of
/// `total` sheets: `SHEET 2/3`.
pub(crate) fn sheet_number_text(index: usize, total: usize) -> String {
    format!("SHEET {index}/{total}")
}

/// Parse the automatic page-number shape `SHEET <d>/<d>` exactly: the
/// upper-case `SHEET ` prefix, ASCII digits only, one `/`, no other characters
/// or whitespace. Returns `None` for every user-defined title (for example
/// `SHEET A/B` or `SHEET 1/2 EXTRA`), which the automatic renumbering keeps
/// verbatim.
pub(crate) fn parse_sheet_number(text: &str) -> Option<(usize, usize)> {
    let rest = text.strip_prefix("SHEET ")?;
    let (index, total) = rest.split_once('/')?;
    if index.is_empty()
        || total.is_empty()
        || !index.bytes().all(|byte| byte.is_ascii_digit())
        || !total.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some((index.parse().ok()?, total.parse().ok()?))
}

/// Whether `text` uses the default page-number shape (`SHEET <d>/<d>`) and is
/// therefore owned by the automatic renumbering.
pub(crate) fn is_default_sheet_number(text: &str) -> bool {
    parse_sheet_number(text).is_some()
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

/// The paper width of one layout's frame, the compatibility wrapper around
/// `crate::app_drawing_sheet::sheet_size`: the width and height are derived
/// from whichever drawn border edges are available on layer 0 (the bottom or
/// top border gives the width, the left or right border gives the height; the
/// longest candidate wins). A layout without one usable width and one usable
/// height candidate falls back to the A4 size, so hand-made layouts keep the
/// historical anchors.
pub(crate) fn sheet_width(drawing: &DrawingDatabase, layout: LayoutId) -> f64 {
    crate::app_drawing_sheet::sheet_size(drawing, layout).0
}

/// Whether `position` is the paper-space anchor of `field` on a frame of
/// `sheet_width` millimetres (the same `1e-6` tolerance `DRAWTITLE` uses).
pub(crate) fn anchor_matches(
    position: &Point3,
    field: DrawingTitleField,
    sheet_width: f64,
) -> bool {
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

/// The title-block field fed by one project-information field.
///
/// `address` and `status` have no title-block counterpart (`None`), so the
/// project-information sync skips them. The five mapped fields use the exact
/// token/anchor identity [`DrawingTitleField`] already owns.
pub(crate) fn title_field_for_project_info(field: ProjectInfoField) -> Option<DrawingTitleField> {
    match field {
        ProjectInfoField::Name => Some(DrawingTitleField::Project),
        ProjectInfoField::Number => Some(DrawingTitleField::ProjectNumber),
        ProjectInfoField::Client => Some(DrawingTitleField::Client),
        ProjectInfoField::IssueDate => Some(DrawingTitleField::IssueDate),
        ProjectInfoField::Author => Some(DrawingTitleField::Author),
        ProjectInfoField::Address | ProjectInfoField::Status => None,
    }
}

/// One title-block TEXT row rewritten by the project-information sync.
#[derive(Debug, Clone)]
pub(crate) struct ProjectInfoTitlePatch {
    pub before: DbEntity,
    pub after: DbEntity,
}

/// The drawing scale of one layout's sheet: the model-to-paper scale
/// `MAKEDRAWING` writes into its viewport (`matrix[0][0]`), or `1.0` when the
/// layout has no usable viewport. The five project-information title fields
/// currently ignore the scale in [`DrawingTitleField::default_text`], but the
/// sync still passes the sheet's own scale exactly like `MAKEDRAWING` does.
fn sheet_scale(drawing: &DrawingDatabase, layout: LayoutId) -> f64 {
    drawing
        .layout(layout)
        .and_then(|layout| {
            layout.viewports.iter().find_map(|viewport| {
                let scale = viewport.model_to_paper.matrix[0][0];
                (scale.is_finite() && scale > 0.0).then_some(scale)
            })
        })
        .unwrap_or(1.0)
}

/// Compute the title-block TEXT rewrites that keep every sheet's title block
/// consistent with one project-information field.
///
/// `value` is the validated (trimmed) new project value for a `SET`, or `None`
/// for a `CLEAR` (which restores each present field's
/// [`DrawingTitleField::default_text`]). Every layout is visited in ascending
/// layout id, and every TEXT row sitting at the field's anchor (the same
/// `1e-6` anchor rule [`field_entity`] and `DRAWTITLE` use) is rewritten.
/// Layouts without that anchor (older sheets missing newer title fields) are
/// skipped and never backfilled; text rows at other anchors or anywhere else
/// are left untouched. A row whose text already equals the target yields no
/// patch, so an already-consistent document produces no entity write.
pub(crate) fn project_info_title_patches(
    drawing: &DrawingDatabase,
    field: ProjectInfoField,
    value: Option<&str>,
) -> Vec<ProjectInfoTitlePatch> {
    let Some(title_field) = title_field_for_project_info(field) else {
        return Vec::new();
    };
    let mut layouts: Vec<LayoutId> = drawing.layouts().map(|layout| layout.id).collect();
    layouts.sort_by_key(|layout| layout.0);
    let mut patches = Vec::new();
    for layout in layouts {
        let width = sheet_width(drawing, layout);
        let default = || title_field.default_text(sheet_scale(drawing, layout));
        let target = value.map(str::to_string).unwrap_or_else(default);
        let mut ids: Vec<EntityId> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(layout))
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. }
                    if anchor_matches(position, title_field, width) =>
                {
                    Some(entity.id)
                }
                _ => None,
            })
            .collect();
        ids.sort_by_key(|id| id.0);
        for id in ids {
            let Some(before) = drawing.entity(id).cloned() else {
                continue;
            };
            let SemanticGeometry::Text { text, .. } = &before.geometry else {
                continue;
            };
            if *text == target {
                continue;
            }
            let mut after = before.clone();
            let SemanticGeometry::Text { text, .. } = &mut after.geometry else {
                continue;
            };
            *text = target.clone();
            patches.push(ProjectInfoTitlePatch { before, after });
        }
    }
    patches
}

/// One title-block `SHEET a/b` TEXT row rewritten by the automatic page
/// numbering, with the row before and after the rewrite.
#[derive(Debug, Clone)]
pub(crate) struct SheetNumberPatch {
    pub before: DbEntity,
    pub after: DbEntity,
}

/// Rewrite every sheet's default page number (`SHEET a/b`) to its 1-based
/// position in `layouts` (`SHEET i/total`).
///
/// The sheet is located with the same anchor rule `DRAWTITLE` uses
/// ([`field_entity`]): the first TEXT row in the layout's own paper space at the
/// `Sheet` anchor for that layout's drawn frame width (`sheet_size`, A4
/// fallback). A layout whose title block is missing or whose page text is not
/// the default shape (the user wrote a custom title) is skipped without an
/// error. The helper only computes the replacements; the caller stages them in
/// the same validated batch and undo record as its own write.
pub(crate) fn renumber_sheet_titles(
    drawing: &DrawingDatabase,
    layouts: &[LayoutId],
) -> Vec<SheetNumberPatch> {
    let total = layouts.len();
    let mut patches = Vec::new();
    for (position, layout) in layouts.iter().enumerate() {
        let expected = sheet_number_text(position + 1, total);
        let Some(id) = field_entity(drawing, *layout, DrawingTitleField::Sheet) else {
            continue;
        };
        let Some(before) = drawing.entity(id).cloned() else {
            continue;
        };
        let SemanticGeometry::Text { text, .. } = &before.geometry else {
            continue;
        };
        if !is_default_sheet_number(text) || *text == expected {
            continue;
        }
        let mut after = before.clone();
        let SemanticGeometry::Text { text, .. } = &mut after.geometry else {
            continue;
        };
        *text = expected;
        patches.push(SheetNumberPatch { before, after });
    }
    patches
}
