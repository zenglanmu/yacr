//! Shared boundary-set validation and source-filtered candidate discovery.
//!
//! One implementation serves the whole-entity `BOUNDARY` boundary set and the
//! `HATCH` pick-points options (`boundary_set`, Remove/`excluded`,
//! Add/`additions`): a ref is resolved against the same directly-addressable,
//! visible, model-space rules, a whole closed shape is converted by the same
//! `closed_entity_loop` + `boundary_candidate` path, and discovery can be
//! restricted to / exclude named source entities without ever widening back to
//! the whole drawing.

use super::*;

use std::collections::BTreeSet;

use crate::picking::ref_visibility;

/// Restrict which source entities the internal-point discovery may read.
#[derive(Debug, Clone, Default)]
pub(crate) struct SourceFilter {
    /// `Some(set)`: only these entities participate; `None`: every visible
    /// source entity.
    pub(crate) allowed: Option<BTreeSet<EntityId>>,
    /// Entities removed from the boundary definition before discovery runs.
    pub(crate) excluded: BTreeSet<EntityId>,
}

impl SourceFilter {
    /// Whether `id` may contribute a candidate under this filter.
    pub(crate) fn allows(&self, id: EntityId) -> bool {
        !self.excluded.contains(&id)
            && self
                .allowed
                .as_ref()
                .is_none_or(|allowed| allowed.contains(&id))
    }
}

/// Resolve one boundary-option ref to a directly addressable, visible,
/// model-space entity in `document_id`.
///
/// The failure detail is the shared "why not" text every caller maps onto its
/// own stable refusal code (`boundary.set_not_candidate`,
/// `hatch.set_not_candidate`, `hatch.remove_not_candidate`,
/// `hatch.add_not_candidate`).
pub(crate) fn boundary_option_entity<'a>(
    database: &'a DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    reference: &SelectionRef,
) -> Result<&'a DbEntity, String> {
    if reference.document != document_id {
        return Err(format!(
            "boundary entity {} belongs to another document",
            reference.entity.0
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(format!(
            "boundary entity {} is a block-instance member or sub-element; the boundary options \
             take directly addressable entities",
            reference.entity.0
        ));
    }
    let entity = database.entity(reference.entity).ok_or_else(|| {
        format!(
            "boundary entity {} is not present in the drawing",
            reference.entity.0
        )
    })?;
    if entity.space != SpaceId::Model {
        return Err(format!(
            "boundary entity {} is not a model-space entity",
            reference.entity.0
        ));
    }
    if ref_visibility(
        database,
        &session.layer_overrides,
        &session.hidden_entities,
        scope,
        reference,
    ) != Some(true)
    {
        return Err(format!("boundary entity {} is hidden", reference.entity.0));
    }
    Ok(entity)
}

/// One whole closed candidate loop from a referenced entity, or the shared
/// not-a-candidate detail.
///
/// Used by `BOUNDARY`'s boundary set and by HATCH's `Add boundaries`; both take
/// the same whole-entity kinds (`Circle`, full `Ellipse`, closed `Polyline` in
/// the seed's `+Z` plane) through the discovery's own
/// [`closed_entity_loop`].
pub(crate) fn whole_closed_candidate(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seed: Point3,
    reference: &SelectionRef,
) -> Result<CandidateBoundary, String> {
    let entity = boundary_option_entity(database, session, document_id, scope, reference)?;
    let plane = seed_plane(seed);
    let loop_ = closed_entity_loop(entity, &plane, seed).ok_or_else(|| {
        format!(
            "boundary entity {} is not a visible closed circle, full ellipse or closed polyline \
             in the seed's +Z plane",
            entity.id.0
        )
    })?;
    boundary_candidate(loop_, 0, vec![entity.id], 0).ok_or_else(|| {
        format!(
            "boundary entity {} has no non-degenerate boundary loop",
            entity.id.0
        )
    })
}

/// Validate a ref as a pick-point discovery source and return its entity id.
///
/// A discovery source is either a whole closed candidate or a usable
/// `LINE`/`ARC` edge in the seed's `+Z` plane; `BOUNDARY` does not call this
/// (its boundary set takes whole closed entities only, through
/// [`whole_closed_candidate`]).
pub(crate) fn discovery_source(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seed: Point3,
    reference: &SelectionRef,
) -> Result<EntityId, String> {
    let entity = boundary_option_entity(database, session, document_id, scope, reference)?;
    let plane = seed_plane(seed);
    if closed_entity_loop(entity, &plane, seed).is_some() {
        return Ok(entity.id);
    }
    if edge_from_geometry(entity.id, &entity.geometry, seed).is_some() {
        return Ok(entity.id);
    }
    Err(format!(
        "boundary entity {} is not a visible closed circle, full ellipse, closed polyline or \
         usable LINE/ARC edge in the seed's +Z plane",
        entity.id.0
    ))
}
