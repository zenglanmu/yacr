#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve the selection to model-space SHAPE rows, with stable refusal codes.
///
/// Every refusal keeps its `shp2blk.*` prefix; an empty selection, a foreign or
/// non-addressable ref, a missing row, a non-SHAPE type and a paper-space/block
/// member are all named. Duplicate refs collapse to one row.
pub(crate) fn resolve_shape_selection(
    drawing: &DrawingDatabase,
    document_id: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<Vec<DbEntity>> {
    if refs.is_empty() {
        return Err(refusal(
            "shp2blk.no_selection",
            "SHP2BLK needs at least one selected SHAPE entity",
        ));
    }
    let mut seen: Vec<EntityId> = Vec::new();
    let mut sources = Vec::with_capacity(refs.len());
    for reference in refs {
        if reference.document != document_id
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(unsupported(
                "shp2blk.not_addressable",
                format!(
                    "entity {} is not a directly addressable model entity in this document",
                    reference.entity.0
                ),
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            refusal(
                "shp2blk.not_addressable",
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        if !matches!(entity.geometry, SemanticGeometry::Shape { .. }) {
            return Err(unsupported(
                "shp2blk.not_shape",
                format!(
                    "SHP2BLK converts SHAPE entities only; entity {} is a {}",
                    entity.id.0,
                    class_name(&entity.geometry)
                ),
            ));
        }
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "shp2blk.not_model_space",
                format!(
                    "entity {} is not in model space; paper-space and block-member shapes cannot \
                     be converted",
                    entity.id.0
                ),
            ));
        }
        sources.push(entity);
    }
    Ok(sources)
}
/// Normalise one engine contour: a repeated closing point is dropped and marked
/// closed; a run shorter than two points is not a polyline and is dropped.
pub(crate) fn outline_contour(points: Vec<Point3>) -> Option<(Vec<Point3>, bool)> {
    if points.len() < 2 {
        return None;
    }
    let closed = polyline_closed(&points);
    let points = if closed {
        points[..points.len() - 1].to_vec()
    } else {
        points
    };
    (points.len() >= 2).then_some((points, closed))
}
/// Whether one point run repeats its first point at the end (the closed rule).
pub(crate) fn polyline_closed(points: &[Point3]) -> bool {
    if points.len() < 3 {
        return false;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    (first.x - last.x).abs() <= 1e-9
        && (first.y - last.y).abs() <= 1e-9
        && (first.z - last.z).abs() <= 1e-9
}
/// A free generated block name for one glyph, never overwriting an existing one.
pub(crate) fn fresh_block_name(drawing: &DrawingDatabase, glyph: &GlyphKey) -> CadResult<String> {
    let (font, code) = glyph;
    let stem = block_name_stem(font, *code);
    for attempt in 0..MAX_GENERATED_NAME_ATTEMPTS {
        let candidate = if attempt == 0 {
            stem.clone()
        } else {
            format!("{stem}_{attempt}")
        };
        if drawing.block_by_name(&candidate).is_none() {
            return Ok(candidate);
        }
    }
    Err(unsupported(
        "shp2blk.block_name",
        format!(
            "could not generate a free block name from '{stem}': every candidate through \
             {MAX_GENERATED_NAME_ATTEMPTS} attempts collides with an existing definition"
        ),
    ))
}
/// The name stem for a glyph: the font stem plus `_SHAPE<code>`, sanitised.
pub(crate) fn block_name_stem(font: &str, code: u32) -> String {
    let font_stem = font
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(font)
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(font);
    let mut stem: String = format!("{font_stem}_SHAPE{code}")
        .chars()
        .map(|character| {
            if ILLEGAL_BLOCK_NAME_CHARS.contains(&character) || character.is_whitespace() {
                '_'
            } else {
                character
            }
        })
        .collect();
    if stem.is_empty() {
        stem = format!("SHAPE{code}");
    }
    // The block-name cap is the shared text cap; truncate on a char boundary.
    if stem.chars().count() > MAX_TOOL_TEXT_CHARS {
        stem = stem.chars().take(MAX_TOOL_TEXT_CHARS).collect();
    }
    stem
}
/// The next free draw order above every model-space row (the EXPLODE rule).
pub(crate) fn next_model_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}
