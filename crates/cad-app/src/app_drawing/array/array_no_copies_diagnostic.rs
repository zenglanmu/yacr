#![allow(unused_imports, unused_macros)]
use super::*;

/// The explicit "no copies produced" diagnostic for a single-cell array.
///
/// `rows × columns` / `items` count the source object itself, so a 1×1 / 1-item
/// array leaves the source in place and inserts nothing. That is a real result
/// (`0`), reported explicitly, never a silent empty success.
pub(crate) fn array_no_copies_diagnostic(command: &str) -> Diagnostic {
    Diagnostic {
        object: None,
        code: format!("drawing.{}", command.to_ascii_lowercase()),
        message: format!(
            "{command}: 0 copies produced (the single cell/item is the retained source \
             itself; associative arrays NOT IMPLEMENTED)"
        ),
    }
}
/// The per-item ARRAYPATH anchors, carried at the **path start's Z** so a 2D
/// path array stays on the path's plane.
///
/// * `INSERT` — the block's stored **base point** mapped to world by the
///   reference transform (`transform.apply_point(base)`), i.e. the same base point
///   the importer and `INSERT` use. A block with no stored base point is an
///   explicit refusal, never an invented zero.
/// * every other kind — the item's `BoundsAccumulator` XY minimum
///   ([`BoundsAccumulator::finish`] is the single source of truth; there is no
///   duplicated per-kind point match). Its circular/elliptical bound is
///   conservative (`center ± radius·‖transform‖`), so the anchor is a declared
///   bounding-box corner rather than a tight one. An item with no computable box
///   is an explicit refusal, never a silently dropped item.
pub(crate) fn array_path_anchor(
    drawing: &DrawingDatabase,
    items: &[DbEntity],
    path_start: Point3,
) -> CadResult<Vec<Point3>> {
    let mut anchors = Vec::with_capacity(items.len());
    for item in items {
        let anchor = match &item.geometry {
            SemanticGeometry::Insert {
                block, transform, ..
            } => {
                let base = drawing.block_base_point(*block).ok_or_else(|| {
                    CadError::Unsupported(format!(
                        "ARRAYPATH cannot determine the insertion base point of block {:?} \
                         referenced by entity {}",
                        block, item.id.0
                    ))
                })?;
                transform.apply_point(base)
            }
            other => {
                let mut bounds = BoundsAccumulator::new();
                bounds.add_geometry(other);
                match bounds.finish() {
                    Some((min, _max)) => min,
                    None => {
                        return Err(CadError::Unsupported(format!(
                            "ARRAYPATH cannot determine a placement anchor for {} (entity {})",
                            class_name(other),
                            item.id.0
                        )))
                    }
                }
            }
        };
        if !is_finite_point(anchor) {
            return Err(CadError::InvalidInput(format!(
                "arraypath.anchor: ARRAYPATH cannot determine a finite placement anchor for \
                 entity {}",
                item.id.0
            )));
        }
        anchors.push(Point3 {
            x: anchor.x,
            y: anchor.y,
            z: path_start.z,
        });
    }
    if anchors.is_empty() {
        return Err(CadError::InvalidInput(
            "arraypath.anchor: ARRAYPATH needs at least one item".into(),
        ));
    }
    Ok(anchors)
}
/// The ARRAYPATH `ALIGN` refusal: the path has no in-plane (XY) tangent at
/// `position`, so orienting a copy there would invent an angle.
pub(crate) fn array_path_no_plane_tangent(path_id: EntityId, position: usize) -> CadError {
    CadError::InvalidInput(format!(
        "arraypath.no_plane_tangent: ARRAYPATH ALIGN needs an in-plane (XY) tangent at every \
         position; position {position} on path entity {} has none (a purely vertical path \
         segment)",
        path_id.0
    ))
}
/// The ARRAYPATH summary diagnostic (`arraypath.created`), naming the copy count,
/// the retained source count, the path entity/kind and whether `ALIGN` was
/// requested.
pub(crate) fn array_path_diagnostic(
    count: usize,
    items: usize,
    path_id: EntityId,
    path_kind: &str,
    align: bool,
) -> Diagnostic {
    Diagnostic {
        object: None,
        code: "arraypath.created".into(),
        message: format!(
            "ARRAYPATH: {count} copies; {items} sources retained; path {} ({path_kind}); \
             align={align}",
            path_id.0
        ),
    }
}
