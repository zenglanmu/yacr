//! HATCH boundary associativity.
//!
//! A hatch may carry a [`HatchAssociativity`] record naming, for each stored
//! boundary loop that came from drawing entities, the source entity ids it was
//! built from. The domain type is data only; the shared drawing write path
//! (`cad-db`'s `drawing::hatch_rebind`) rebuilds an associated hatch from its
//! post-edit boundary entities when the boundary stays closed, and clears the
//! record (keeping the stored hatch geometry) when it no longer does. The
//! stored association survives `.ymodel` save/load and DXF groups `71`/`97`/`330`,
//! and `cad_status.hatchEdit.associative` projects it.
//!
//! Paths are keyed by the **loop index** into [`super::HatchGeometry::loops`]
//! (not by a DXF path number: the domain loops are the compiled boundary set)
//! and must be ordered by strictly ascending loop index. Each path lists at
//! least one distinct source [`EntityId`]. A loop with no path is simply
//! unassociated; a hatch with no paths is `None` on the geometry and is not
//! written as an association at all.

use crate::{CadError, CadResult, EntityId};

/// One associated boundary loop: the loop index and its source entities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HatchAssocPath {
    /// Index into the hatch's stored `loops` vector.
    pub loop_index: usize,
    /// Source entity ids this loop was built from, in source order.
    pub boundaries: Vec<EntityId>,
}

impl HatchAssocPath {
    /// A path record for `loop_index` built from `boundaries`.
    pub fn new(loop_index: usize, boundaries: Vec<EntityId>) -> Self {
        HatchAssocPath {
            loop_index,
            boundaries,
        }
    }

    pub fn loop_index(&self) -> usize {
        self.loop_index
    }

    pub fn boundaries(&self) -> &[EntityId] {
        &self.boundaries
    }
}

/// The boundary association recorded on a hatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HatchAssociativity {
    /// Associated loops, ordered by strictly ascending loop index.
    pub paths: Vec<HatchAssocPath>,
}

impl HatchAssociativity {
    /// Wrap a path list. The set is validated by [`Self::validate`] (called by
    /// [`super::HatchGeometry::with_associativity`] and the payload decoder).
    pub fn new(paths: Vec<HatchAssocPath>) -> Self {
        HatchAssociativity { paths }
    }

    pub fn paths(&self) -> &[HatchAssocPath] {
        &self.paths
    }

    /// Strict validation against a hatch with `loop_count` stored loops.
    ///
    /// Rules: at least one path; loop indices in bounds, unique and strictly
    /// ascending; every path lists at least one distinct boundary entity. A
    /// duplicate loop index or boundary id is refused rather than silently
    /// normalised so a malformed record cannot round-trip into a different one.
    pub fn validate(&self, loop_count: usize) -> CadResult<()> {
        if self.paths.is_empty() {
            return Err(CadError::InvalidInput(
                "hatch association has no boundary paths".to_string(),
            ));
        }
        let mut previous: Option<usize> = None;
        for path in &self.paths {
            if path.loop_index >= loop_count {
                return Err(CadError::InvalidInput(format!(
                    "hatch association path loop index {} is out of range for a hatch with \
                     {} loop(s)",
                    path.loop_index, loop_count
                )));
            }
            if let Some(previous) = previous {
                if path.loop_index == previous {
                    return Err(CadError::InvalidInput(format!(
                        "hatch association lists loop {} more than once",
                        path.loop_index
                    )));
                }
                if path.loop_index < previous {
                    return Err(CadError::InvalidInput(
                        "hatch association paths must be ordered by ascending loop index"
                            .to_string(),
                    ));
                }
            }
            previous = Some(path.loop_index);
            if path.boundaries.is_empty() {
                return Err(CadError::InvalidInput(format!(
                    "hatch association path for loop {} has no boundary entities",
                    path.loop_index
                )));
            }
            for (index, boundary) in path.boundaries.iter().enumerate() {
                if path.boundaries[..index].contains(boundary) {
                    return Err(CadError::InvalidInput(format!(
                        "hatch association path for loop {} lists boundary entity {} more than \
                         once",
                        path.loop_index, boundary.0
                    )));
                }
            }
        }
        Ok(())
    }
}
