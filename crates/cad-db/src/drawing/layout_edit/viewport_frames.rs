#![allow(unused_imports, unused_macros)]
use super::*;

/// Validate every non-empty viewport frame link against the effective entity
/// set.
///
/// The frame link is a 1:1 lifecycle link:
///
/// * the named entity must exist;
/// * its type key must be `AcDbViewport`;
/// * it must live in the same `SpaceId::Paper(layout)` as the viewport row;
/// * no two viewport rows anywhere in the drawing may name the same entity.
///
/// `entity` is the post-write lookup: a staged batch supplies its inserted /
/// deleted rows, while a plain database write reads the current table. Every
/// rule is checked before the caller mutates anything, so a dangling or shared
/// frame never lands in the database.
pub(crate) fn validate_viewport_frames<'a, I>(
    layouts: I,
    entity: &dyn Fn(EntityId) -> Option<(String, SpaceId)>,
) -> CadResult<()>
where
    I: IntoIterator<Item = (LayoutId, &'a [PaperViewport])>,
{
    let mut seen: BTreeMap<EntityId, LayoutId> = BTreeMap::new();
    for (layout_id, viewports) in layouts {
        for viewport in viewports {
            let Some(frame) = viewport.frame else {
                continue;
            };
            if let Some(first) = seen.insert(frame, layout_id) {
                return Err(CadError::InvalidInput(format!(
                    "viewport.frame_duplicate: frame entity {} is referenced by more than one \
                     viewport (layouts {} and {})",
                    frame.0, first.0, layout_id.0
                )));
            }
            let Some((type_key, space)) = entity(frame) else {
                return Err(CadError::InvalidInput(format!(
                    "viewport.frame_missing: viewport frame entity {} does not exist",
                    frame.0
                )));
            };
            if type_key != "AcDbViewport" {
                return Err(CadError::InvalidInput(format!(
                    "viewport.frame_wrong_type: viewport frame entity {} is {} (expected \
                     AcDbViewport)",
                    frame.0, type_key
                )));
            }
            if space != SpaceId::Paper(layout_id) {
                return Err(CadError::InvalidInput(format!(
                    "viewport.frame_wrong_space: viewport frame entity {} is not in layout {} \
                     paper space",
                    frame.0, layout_id.0
                )));
            }
        }
    }
    Ok(())
}

/// Validate the effective layout table after applying `changes` (an upsert
/// replaces the row, a delete removes it) against `entity`.
pub(crate) fn validate_viewport_frames_after_batch(
    db: &DrawingDatabase,
    changes: &[(LayoutId, Option<LayoutRow>)],
    entity: &dyn Fn(EntityId) -> Option<(String, SpaceId)>,
) -> CadResult<()> {
    let changed: BTreeSet<LayoutId> = changes.iter().map(|(id, _)| *id).collect();
    let mut layouts: Vec<(LayoutId, &[PaperViewport])> = db
        .layouts
        .iter()
        .filter(|(id, _)| !changed.contains(id))
        .map(|(id, layout)| (*id, layout.viewports.as_slice()))
        .collect();
    for (id, change) in changes {
        if let Some(row) = change {
            layouts.push((*id, row.layout.viewports.as_slice()));
        }
    }
    validate_viewport_frames(layouts, entity)
}
