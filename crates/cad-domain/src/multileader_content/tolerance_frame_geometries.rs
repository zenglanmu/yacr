#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the feature-control frame of one tolerance: border + dividers + cells.
///
/// This is **the** frame rule — the `TOLERANCE` command and the MULTILEADER
/// tolerance display both call it, so the two can never draw different frames.
/// `origin` is the frame's lower-left corner; `cells` must each be non-empty.
///
/// Refusal (`tolerance.height`): the derived extent is not finite, which can only
/// happen for a non-finite height or origin.
pub fn tolerance_frame_geometries(
    origin: Point3,
    cells: &[String],
    height: f64,
    style: StyleId,
    font: Option<String>,
) -> CadResult<Vec<SemanticGeometry>> {
    if cells.is_empty() {
        return Ok(Vec::new());
    }
    let row_height = height * TOLERANCE_ROW_HEIGHT_FACTOR;
    let padding = height * TOLERANCE_CELL_PADDING_FACTOR;
    let widths: Vec<f64> = cells
        .iter()
        .map(|cell| {
            let chars = cell.chars().count().max(1) as f64;
            chars * height * TOLERANCE_CHAR_WIDTH_FACTOR + 2.0 * padding
        })
        .collect();
    let total_width: f64 = widths.iter().sum();
    if !total_width.is_finite() || total_width <= 0.0 || !row_height.is_finite() {
        return Err(CadError::InvalidInput(
            "tolerance.height: the frame extent is not finite; check the text height".into(),
        ));
    }
    let z = origin.z;
    let corner = |x: f64, y: f64| Point3 { x, y, z };
    let mut geometries = Vec::with_capacity(1 + cells.len().saturating_sub(1) + cells.len());
    // The border: one closed rectangle.
    geometries.push(SemanticGeometry::Polyline {
        points: vec![
            corner(origin.x, origin.y),
            corner(origin.x + total_width, origin.y),
            corner(origin.x + total_width, origin.y + row_height),
            corner(origin.x, origin.y + row_height),
        ],
        bulges: vec![0.0; 4],
        closed: true,
        width: 0.0,
    });
    // One internal divider per compartment boundary.
    let mut x = origin.x;
    for width in widths.iter().take(cells.len().saturating_sub(1)) {
        x += *width;
        geometries.push(SemanticGeometry::Line {
            start: corner(x, origin.y),
            end: corner(x, origin.y + row_height),
        });
    }
    // One TEXT per compartment: left aligned, vertically centred in the cell.
    let mut cell_left = origin.x;
    for (cell, width) in cells.iter().zip(&widths) {
        geometries.push(SemanticGeometry::Text {
            text: cell.clone(),
            position: corner(cell_left + padding, origin.y + row_height * 0.5),
            style,
            height,
            rotation: 0.0,
            font: font.clone(),
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Middle,
            // The cell is already sized from the declared width estimate; an
            // explicit wrap boundary would only risk wrapping a cell that fits.
            wrap_width: None,
            width_factor: crate::DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: crate::TextLineSpacing::default(),
            mirrored: false,
        });
        cell_left += *width;
    }
    Ok(geometries)
}

// ---------------------------------------------------------------------------
// The creation request.
// ---------------------------------------------------------------------------
/// The annotation content a **creation** request asks for.
///
/// [`Self::Text`] keeps the pre-existing rule: an empty string creates a
/// content-less leader, a non-empty one MText content. The other two variants are
/// only reachable from the typed `MLEADER CONTENT …` option, and each needs the
/// identity/value the command layer resolved (a block name cannot be resolved to
/// a [`BlockId`] inside `cad-domain`).
#[derive(Debug, Clone, PartialEq)]
pub enum MLeaderCreateContent {
    /// `CONTENT MTEXT` (the default): the annotation text.
    Text(String),
    /// `CONTENT BLOCK <name>`: the resolved block identity, its stored name and
    /// the definition's base point (the point the placement puts on the content
    /// point).
    Block {
        /// The drawing-local block the display expands.
        block: BlockId,
        /// The block name the DXF record carries.
        name: String,
        /// The definition's insertion base point (`BlockMetadata::base_point`), or
        /// `None` when the drawing has no metadata for it — which the creation
        /// refuses (`mleader.block_metadata_missing`) instead of guessing an
        /// origin.
        base_point: Option<Point3>,
    },
    /// `CONTENT TOLERANCE <text>`: the frame string; the height is the resolved
    /// style's text height.
    Tolerance {
        /// The `|`-separated frame text.
        text: String,
    },
}
impl MLeaderCreateContent {
    /// The content kind this request asks for (before the text-is-empty rule).
    pub fn kind(&self) -> MLeaderContentKind {
        match self {
            Self::Text(_) => MLeaderContentKind::Text,
            Self::Block { .. } => MLeaderContentKind::Block,
            Self::Tolerance { .. } => MLeaderContentKind::Tolerance,
        }
    }
}
