//! `HATCHEDIT ASSOCIATE` (AutoCAD 2026).
//!
//! Split out of `hatch_edit.rs` to stay inside the code-size gate. The
//! pre-selection is the declared project form of the reference "select boundary
//! objects" prompt: exactly **one** target hatch plus one or more closed
//! boundary entities in the same space (the same resolution `ADDBOUNDARIES`
//! uses). Every source is converted with the shared `HATCHSETBOUNDARY`
//! projection and matched against the hatch's stored loops by points + bulges
//! (`1e-9` tolerance).
//!
//! `ASSOCIATE` records provenance only: it never rewrites the boundary loops
//! and never fabricates a source that does not match a stored loop. A source
//! loop that matches no stored loop is `hatchedit.associate_no_match` (use
//! `ADDBOUNDARIES` first to add the geometry). The internal-point form has no
//! selection grammar in this build and is not invented.
//!
//! `LINE`/`ARC` sources are converted through the same creation-path stitcher
//! as `ADDBOUNDARIES`, using the session `HPGAPTOL` gap tolerance: free
//! endpoints within it are bridged by straight segments (bulge `0`, never an
//! association source), so a hatch whose stored loop was created from a bridged
//! chain can be re-associated from those same edges. `HPGAPTOL 0` (default)
//! bridges nothing: an open chain is the creation path's `hatch.boundary_open`
//! refusal with zero writes.

use super::hatch_edit::{invalid, unchanged, Change};
use super::hatch_edit_boundaries::{boundary_edit_loops, loops_match, resolve_boundary_edit};
use super::*;
use crate::HatchEditOption;

impl Application {
    /// `HATCHEDIT ASSOCIATE`: rebuild the one target hatch's boundary
    /// association from the other selected boundary entities.
    ///
    /// The rebuild keeps every stored hatch field (plane, style, fill, seeds,
    /// pixel size, pattern type and pattern origin) and only replaces the
    /// association record, in one transaction / one undo step. A run whose
    /// rebuilt record already matches the stored one is the named
    /// `hatchedit.unchanged` outcome with no transaction.
    pub(super) fn hatch_edit_associate(
        &mut self,
        command: &Command,
        references: &[SelectionRef],
        before_drawing: &DrawingDatabase,
        candidate: DrawingDatabase,
        option: &HatchEditOption,
        gap_tolerance: f64,
    ) -> CadResult<CommandOutcome> {
        let (target, sources) =
            resolve_boundary_edit(before_drawing, command, references, "ASSOCIATE")?;
        let (source_loops, loop_sources, _bridged_gaps) =
            boundary_edit_loops(&target.hatch, &sources, gap_tolerance)?;
        // Match each selected source loop against the stored loops. A source
        // may contribute to more than one stored loop (a shared boundary) and a
        // stored loop may list several sources (a stitched loop), so the
        // collection is per stored-loop index in selection order. A stitched
        // loop contributes every real edge entity it consumed; a bridge segment
        // has no source entity and contributes nothing.
        let stored = target.hatch.loops();
        let mut matched: Vec<Vec<EntityId>> = vec![Vec::new(); stored.len()];
        for (incoming, boundaries) in source_loops.iter().zip(loop_sources.iter()) {
            let mut hit = false;
            for (loop_index, stored_loop) in stored.iter().enumerate() {
                if loops_match(stored_loop, incoming) {
                    for id in boundaries {
                        if !matched[loop_index].contains(id) {
                            matched[loop_index].push(*id);
                        }
                    }
                    hit = true;
                }
            }
            if !hit {
                let named = boundaries.first().copied().unwrap_or(EntityId(0));
                return Err(invalid(
                    "associate_no_match",
                    format!(
                        "ASSOCIATE: boundary entity {} does not match any stored loop of hatch {} \
                         (points + bulges, 1e-9 tolerance); ASSOCIATE records the association and \
                         does not rewrite the boundary geometry (use ADDBOUNDARIES first)",
                        named.0, target.entity.id.0
                    ),
                ));
            }
        }
        let paths: Vec<HatchAssocPath> = matched
            .into_iter()
            .enumerate()
            .filter(|(_, boundaries)| !boundaries.is_empty())
            .map(|(loop_index, boundaries)| HatchAssocPath::new(loop_index, boundaries))
            .collect();
        if paths.is_empty() {
            return Err(invalid(
                "associate_no_match",
                format!(
                    "ASSOCIATE: no selected boundary matches a stored loop of hatch {}",
                    target.entity.id.0
                ),
            ));
        }
        let assoc = HatchAssociativity::new(paths);
        if target.hatch.assoc() == Some(&assoc) {
            return Ok(unchanged(option));
        }
        let rebuilt = target
            .hatch
            .with_associativity(Some(assoc))
            .map_err(|error| {
                invalid(
                    "associate_invalid",
                    format!("the boundary association could not be recorded: {error}"),
                )
            })?;
        let mut after = target.entity.clone();
        after.geometry = SemanticGeometry::Hatch(Box::new(rebuilt));
        self.commit_hatch_edits(
            command,
            before_drawing,
            candidate,
            vec![Change {
                before: target.entity,
                after,
                display: None,
            }],
            Vec::new(),
            option,
        )
    }
}
