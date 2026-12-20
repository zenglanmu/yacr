//! HATCH **Pick points**: one hatch from the internal point(s) captured inside
//! the running HATCH command (P0 of the multi-step creation work).
//!
//! The boundary source is the **internal point** the user picked, exactly like
//! [`crate::CommandId::HatchPoint`], but the command is the same
//! [`crate::CommandId::Hatch`] the selection form uses: the payload
//! [`CommandPayload::HatchPoints`] replaces `Hatch { refs }`, so the fill
//! parameters are the **same** session typed channel and the commit is the same
//! one-transaction funnel.
//!
//! # One pipeline
//!
//! `create_hatch_from_points` (this module) and `create_hatch_point`
//! ([`super::hatch_internal_point`]) share [`resolve_picked_boundaries`]: for each
//! seed it runs the existing discovery (`discover_candidates` → `choose_boundary`
//! → the smallest containing loop plus every nested island), projects into the
//! first seed's `+Z` plane frame, collapses loops already contributed by an
//! earlier seed, and returns exactly the values the unique creation-path
//! constructor [`HatchGeometry::new`] consumes. A one-seed `HatchPoints` payload
//! is therefore **field-for-field** the same hatch as `HATCHPOINT`.
//!
//! # Declared P0 limits (do not read more into this form)
//!
//! * the interactive [`crate::draw_tool::DrawToolKind::HatchPick`] capture is
//!   open-ended with a one-point minimum (`AtLeast(1)`); every additional
//!   internal point accumulates, then **Enter** applies (Esc cancels through the
//!   generic capture cancel);
//! * model space only, exactly like `HATCHPOINT` (`hatch.points_not_model`);
//! * every seed must share the first seed's elevation (`hatch.points_mixed_plane`);
//! * boundary candidates and the island rule are the HATCHPOINT v1 set (whole
//!   visible `Circle`/full `Ellipse`/closed `Polyline` plus stitched `LINE`/`ARC`
//!   faces in the seed's `+Z` plane); the current selection is read only by the
//!   creation-time option selectors, never as the boundary itself;
//! * the creation-time [`HatchPickOptions`] (`boundary_set`, `excluded`,
//!   `additions`) are applied inside this one pipeline: a boundary set narrows
//!   the discovery sources, `excluded` removes sources **before** discovery
//!   (re-discovery, never a forced loop deletion) and `additions` merges whole
//!   closed loops into the result; the source entities are retained;
//! * no gap tolerance (`HPGAPTOL`), no live preview, no in-canvas object-pick
//!   mode for Remove/Add (the option selectors consume the current selection)
//!   and no current-viewport boundary-set default — all declared out of scope.
//!   A boundary association IS recorded for the final source entities (a
//!   record only: boundary edits do not update the hatch automatically);
//! * the boundary entities are **retained**; one transaction / one undo step.
//!
//! # Refusals (stable codes, nothing written)
//!
//! * `hatch.points` — an empty seed list (a payload-only caller can send one);
//! * `hatch.points_not_model` — the active space is not model space;
//! * `hatch.points_mixed_plane` — a later seed is on another elevation;
//! * `hatch.boundary_invalid` — a non-finite seed;
//! * `hatch.boundary_on_edge` / `hatch.boundary_not_found` /
//!   `hatch.boundary_ambiguous` — the shared pick rules (the official "a closed
//!   boundary could not be determined" case is `hatch.boundary_not_found`);
//! * `hatch.boundary_face_degenerate` and every `HatchGeometry::new`
//!   creation-path rejection, mapped through [`hatch_creation_refusal`];
//! * `hatch.set_empty` / `hatch.set_not_candidate` — the boundary set is
//!   `Some` but empty, or names a ref that is not a visible, directly
//!   addressable, model-space closed shape or `LINE`/`ARC` edge in the seed
//!   plane (never widened back to the whole drawing);
//! * `hatch.remove_not_candidate` — an `excluded` ref is not such a source;
//! * `hatch.add_not_candidate` — an `additions` ref is not a whole closed
//!   circle/full ellipse/closed polyline in the seed plane;
//! * `hatch.add_conflict` — an added entity is also excluded, or the added loop
//!   duplicates a loop already in the boundary definition.
//!
//! # Creation-time boundary options (`HatchPickOptions`)
//!
//! The options apply only to this **Pick points** payload; the `HatchPick`
//! capture carries them from its session option entry points
//! (`HATCHBOUNDARYSET` / `HATCHREMOVEBOUNDARIES` / `HATCHADDBOUNDARIES`, each
//! consuming the real current selection), and the Select Objects payloads
//! (`Hatch`/`HatchPattern`) never read these options.
//!
//! * **Boundary set** — `Some(refs)` restricts every seed's discovery sources to
//!   exactly those entities; an empty set is refused and a seed outside the named
//!   set is the shared `hatch.boundary_not_found` (no whole-drawing fallback).
//! * **Remove boundaries (`excluded`)** — the named entities are removed from
//!   the discovery source set *before* the closed-entity scan and the `LINE`/
//!   `ARC` face walk, so the boundary is re-discovered from what remains. An
//!   excluded island therefore disappears and the filled area grows; excluding
//!   every containing boundary refuses with `hatch.boundary_not_found`; source
//!   entities are never deleted.
//! * **Add boundaries (`additions`)** — whole closed shapes are converted to
//!   bulged loops and appended to the loop set merged across seeds. They are
//!   merged **after** the `boundary_set`-filtered discovery and do not have to
//!   be named in `boundary_set` (fixed combined rule). A new loop inside the
//!   existing boundary is a new island, an enclosing loop is a new outer loop;
//!   a duplicate loop or an entity also listed in `excluded` is
//!   `hatch.add_conflict`, and touching/crossing additions are refused by
//!   `HatchGeometry::new`.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::BTreeSet;

use super::hatch_boundary::{plane_projection, plane_tolerance};
use super::hatch_internal_point::{
    choose_boundary, discover_candidates, discovery_source, hatch_pick_refusal, seed_plane,
    whole_closed_candidate, SourceFilter,
};
use super::hatch_parameters::{
    hatch_creation_refusal, hatch_diagnostic, hatch_parameters, hatch_style,
};
use crate::command_id::hatch::HatchPickOptions;

/// Relative tolerance for deciding two discovered rings are the same boundary
/// (`1e-9` world units, the same scale HATCHEDIT's remove-boundaries match uses).
const SAME_RING_TOLERANCE: f64 = 1e-9;

/// One seed's contribution, kept only for the summary diagnostic.
pub(crate) struct SeedBoundary {
    /// The seed's outer loop area (world units squared).
    pub(crate) outer_area: f64,
    /// How many islands the seed's outer loop contains.
    pub(crate) island_count: usize,
    /// How many `LINE`/`ARC` edges the **newly added** loops consume.
    pub(crate) edge_count: usize,
}

/// The boundary set resolved from one or more internal points.
pub(crate) struct PickedBoundaries {
    /// The unique loops (outer + islands), in seed order.
    pub(crate) loops: Vec<HatchLoop>,
    /// Source entity ids for each loop (parallel to `loops`): the discovered /
    /// added candidate's own sources; boundary-set/excluded filtering has
    /// already been applied by discovery, so an excluded source never appears.
    pub(crate) sources: Vec<Vec<EntityId>>,
    /// The first seed's `+Z` plane frame (every loop lives in it).
    pub(crate) plane: HatchPlane,
    /// Every seed projected into that plane, in pick order (the stored seeds).
    pub(crate) seeds_2d: Vec<[f64; 2]>,
    /// One row per seed, for the diagnostic.
    pub(crate) per_seed: Vec<SeedBoundary>,
    /// Distinct boundary-set entities when `options.boundary_set` was `Some`.
    pub(crate) boundary_set_count: Option<usize>,
    /// Distinct excluded entities validated for the Remove option.
    pub(crate) removed_count: usize,
    /// Loops merged from the Add option.
    pub(crate) added_count: usize,
}

/// Validate the seed list and return the plane frame they share.
///
/// Every seed must be finite and on the first seed's `+Z` elevation; the errors
/// are the stable `hatch.points*` / `hatch.boundary_invalid` codes and never open
/// a transaction. The plane itself is [`seed_plane`], so the multi-seed frame is
/// identical to `HATCHPOINT`'s for the same first point.
pub(crate) fn seed_plane_for(seeds: &[Point3]) -> CadResult<HatchPlane> {
    let Some(first) = seeds.first().copied() else {
        return Err(CadError::InvalidInput(
            "hatch.points: HATCH pick points needs at least one internal point; nothing was \
             written"
                .into(),
        ));
    };
    if !is_finite_point(first) {
        return Err(CadError::InvalidInput(
            "hatch.boundary_invalid: the internal point must be finite".into(),
        ));
    }
    for (index, seed) in seeds.iter().copied().enumerate() {
        if !is_finite_point(seed) {
            return Err(CadError::InvalidInput(format!(
                "hatch.boundary_invalid: the internal point must be finite (seed {} of {})",
                index + 1,
                seeds.len()
            )));
        }
        // Same elevation tolerance rule the discovery itself uses per candidate.
        let tolerance = plane_tolerance(first.z.abs().max(seed.z.abs()));
        if (seed.z - first.z).abs() > tolerance {
            return Err(CadError::InvalidInput(format!(
                "hatch.points_mixed_plane: every HATCH pick point must lie in one +Z plane; \
                 seed {} of {} is off the first point's elevation ({} vs {})",
                index + 1,
                seeds.len(),
                seed.z,
                first.z
            )));
        }
    }
    Ok(seed_plane(first))
}

/// Resolve the boundary loops for `seeds` through the shared HATCHPOINT pipeline.
///
/// The caller has already validated the list through [`seed_plane_for`]; this
/// function validates it again (cheap) so it is safe on its own. Each seed's
/// discovery runs in its own elevation frame, the loops are projected into the
/// shared plane, and a loop already contributed by an earlier seed is skipped:
/// picking the same region twice is one boundary, not a duplicate-ring refusal.
pub(crate) fn resolve_picked_boundaries(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seeds: &[Point3],
    options: &HatchPickOptions,
) -> CadResult<PickedBoundaries> {
    let plane = seed_plane_for(seeds)?;
    let to_2d = plane_projection(&plane);
    // `seed_plane_for` already refused an empty list; the options are validated
    // against the shared first-seed plane, like every other candidate.
    let first_seed = seeds[0];
    let mut filter = SourceFilter::default();
    let mut boundary_set_count = None;
    if let Some(refs) = &options.boundary_set {
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "hatch.set_empty: the pick-points boundary set is empty; name at least one entity \
                 or leave the boundary set unset (whole-drawing discovery)"
                    .into(),
            ));
        }
        let mut allowed = BTreeSet::new();
        for reference in refs {
            discovery_source(database, session, document_id, scope, first_seed, reference)
                .map_err(|detail| {
                    CadError::InvalidInput(format!("hatch.set_not_candidate: {detail}"))
                })?;
            allowed.insert(reference.entity);
        }
        boundary_set_count = Some(allowed.len());
        filter.allowed = Some(allowed);
    }
    let mut removed_ids = BTreeSet::new();
    for reference in &options.excluded {
        discovery_source(database, session, document_id, scope, first_seed, reference).map_err(
            |detail| CadError::InvalidInput(format!("hatch.remove_not_candidate: {detail}")),
        )?;
        filter.excluded.insert(reference.entity);
        removed_ids.insert(reference.entity);
    }
    let mut additions = Vec::new();
    let mut addition_ids = BTreeSet::new();
    for reference in &options.additions {
        if !addition_ids.insert(reference.entity) {
            continue;
        }
        if filter.excluded.contains(&reference.entity) {
            return Err(CadError::InvalidInput(format!(
                "hatch.add_conflict: entity {} is listed as both removed (excluded) and added \
                 (additions); one entity cannot be removed and added at the same time",
                reference.entity.0
            )));
        }
        let candidate =
            whole_closed_candidate(database, session, document_id, scope, first_seed, reference)
                .map_err(|detail| {
                    CadError::InvalidInput(format!("hatch.add_not_candidate: {detail}"))
                })?;
        additions.push(candidate);
    }
    let mut loops: Vec<HatchLoop> = Vec::new();
    let mut sources: Vec<Vec<EntityId>> = Vec::new();
    let mut seeds_2d = Vec::with_capacity(seeds.len());
    let mut per_seed = Vec::with_capacity(seeds.len());
    for seed in seeds.iter().copied() {
        let candidates = discover_candidates(database, session, document_id, scope, seed, &filter)?;
        let (outer, islands) =
            choose_boundary(&candidates, to_2d(seed)).map_err(hatch_pick_refusal)?;
        let mut edge_count = 0;
        for candidate in std::iter::once(outer).chain(islands.iter().copied()) {
            if loops
                .iter()
                .any(|existing| same_ring(existing, &candidate.loop_))
            {
                continue;
            }
            loops.push(candidate.loop_.clone());
            sources.push(candidate.sources.clone());
            edge_count += candidate.edge_count;
        }
        per_seed.push(SeedBoundary {
            outer_area: outer.area,
            island_count: islands.len(),
            edge_count,
        });
        seeds_2d.push(to_2d(seed));
    }
    let mut added_count = 0usize;
    for candidate in &additions {
        if loops
            .iter()
            .any(|existing| same_ring(existing, &candidate.loop_))
        {
            let source = candidate.sources.first().map_or(0, |id| id.0);
            return Err(CadError::InvalidInput(format!(
                "hatch.add_conflict: added boundary entity {source} duplicates a boundary loop \
                 already in the hatch boundary definition"
            )));
        }
        loops.push(candidate.loop_.clone());
        sources.push(candidate.sources.clone());
        added_count += 1;
    }
    Ok(PickedBoundaries {
        loops,
        sources,
        plane,
        seeds_2d,
        per_seed,
        boundary_set_count,
        removed_count: removed_ids.len(),
        added_count,
    })
}

/// Whether two bulge loops describe the same closed boundary.
///
/// Both the vertex cycle and the **bulge-sampled ring** must agree (the same
/// cyclic sequence, either traversal direction, within
/// [`SAME_RING_TOLERANCE`]): the vertex check catches a stitched face that starts
/// at another vertex or walks the other way, and the sampled-ring check keeps two
/// different arc paths between the same vertices from being collapsed.
fn same_ring(a: &HatchLoop, b: &HatchLoop) -> bool {
    same_cycle(&a.points, &b.points) && same_cycle(&a.sampled_ring(), &b.sampled_ring())
}

/// Whether two closed point rings are the same cyclic sequence within tolerance.
fn same_cycle(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    let count = a.len();
    if count != b.len() || count < 3 {
        return false;
    }
    let close = |p: [f64; 2], q: [f64; 2]| {
        (p[0] - q[0]).abs() <= SAME_RING_TOLERANCE && (p[1] - q[1]).abs() <= SAME_RING_TOLERANCE
    };
    for start in 0..count {
        if !close(a[0], b[start]) {
            continue;
        }
        let forward = (1..count).all(|i| close(a[i], b[(start + i) % count]));
        if forward {
            return true;
        }
        let backward = (1..count).all(|i| close(a[i], b[(start + count - i) % count]));
        if backward {
            return true;
        }
    }
    false
}

impl Application {
    /// HATCHPOINT: fill the smallest visible closed boundary around `seed`.
    ///
    /// The HATCHPOINT entry point delegates here so the point form and the
    /// pick-points form share one pipeline; see
    /// [`super::hatch_internal_point`] for the unchanged contract.
    pub(crate) fn create_hatch_point_from_seed(
        &mut self,
        session: &SessionState,
        command: &Command,
        seed: Point3,
    ) -> CadResult<CommandOutcome> {
        self.create_hatch_from_picked_seeds(
            session,
            command,
            &[seed],
            false,
            &HatchPickOptions::default(),
        )
    }

    /// HATCH *Pick points*: fill the boundaries discovered from `seeds`.
    ///
    /// One transaction / one undo step through the shared create funnel, on the
    /// active layer, with `type_key`/`class_name` = `AcDbHatch`. The captured
    /// seeds are stored in the hatch's own plane frame; the boundary entities are
    /// retained and the final source entities are recorded as the boundary
    /// association (record only: boundary edits do not update the hatch
    /// automatically). See the module docs for the stable refusal codes and the
    /// declared P0 limits.
    pub(crate) fn create_hatch_from_points(
        &mut self,
        session: &SessionState,
        command: &Command,
        seeds: &[Point3],
        options: &HatchPickOptions,
    ) -> CadResult<CommandOutcome> {
        self.create_hatch_from_picked_seeds(session, command, seeds, true, options)
    }

    fn create_hatch_from_picked_seeds(
        &mut self,
        session: &SessionState,
        command: &Command,
        seeds: &[Point3],
        pick_points: bool,
        options: &HatchPickOptions,
    ) -> CadResult<CommandOutcome> {
        // Seed-list validation first, exactly like HATCHPOINT's finite-seed check:
        // a bad payload is refused before any space/parameter/document work.
        seed_plane_for(seeds)?;
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(if pick_points {
                "hatch.points_not_model: HATCH pick points currently supports model space only"
                    .into()
            } else {
                "HATCHPOINT currently supports model space only".into()
            }));
        }

        let parameters = hatch_parameters(session)?;
        let style = hatch_style(parameters.style)?;
        let (fill, pattern_type) = parameters.fill()?;

        let document_id = command.document;
        let picked = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let database = document.drawing.as_ref();
            let scope = database.root_layer_scope();
            resolve_picked_boundaries(database, session, document_id, scope, seeds, options)?
        };
        let loop_count = picked.loops.len();

        // The unique creation-path constructor: every boundary defect (A.3) is a
        // whole-command refusal here, before a transaction exists.
        // `HPASSOC` 0 creates a non-associative hatch (no source record).
        let record_assoc = session.hatch_assoc();
        let assoc = if record_assoc {
            super::hatch::associativity_from_loop_sources(&picked.sources)
        } else {
            None
        };
        let assoc_recorded = assoc.is_some();
        let hatch = HatchGeometry::new(
            picked.loops,
            picked.plane,
            style,
            fill,
            picked.seeds_2d,
            None,
            pattern_type,
        )
        .map_err(hatch_creation_refusal)?
        .with_associativity(assoc)
        .map_err(hatch_creation_refusal)?;
        let geometry = SemanticGeometry::Hatch(Box::new(hatch));

        let mut outcome = self.commit_new_entity(
            session,
            command,
            geometry,
            if pick_points {
                "create hatch from points"
            } else {
                "create hatch from point"
            },
        )?;
        if let Some(object) = outcome.objects.first().copied() {
            let edge_count: usize = picked.per_seed.iter().map(|row| row.edge_count).sum();
            outcome.diagnostics.push(hatch_diagnostic(
                object,
                loop_count,
                edge_count,
                style,
                &parameters,
                None,
                assoc_recorded,
            ));
            let first = &picked.per_seed[0];
            let assoc_note = if record_assoc {
                "boundary association recorded for the final source entities (record only, \
                 no automatic update)"
            } else {
                "HPASSOC is 0: no boundary association was recorded (the source entities are \
                 retained; no automatic update)"
            };
            let message = if pick_points {
                format!(
                    "HATCH pick points: {} internal point(s) selected {loop_count} unique \
                     boundary loop(s) (first seed outer area {}, {} island(s), {edge_count} \
                     LINE/ARC edge(s) total); whole visible closed entities plus stitched \
                     LINE/ARC edge faces in the first seed's +Z plane, model space only; \
                     {assoc_note}",
                    seeds.len(),
                    first.outer_area,
                    first.island_count,
                )
            } else {
                let seed = seeds[0];
                format!(
                    "HATCHPOINT: seed ({}, {}, {}) selected the smallest visible closed boundary \
                     (outer area {}, {} island(s), {edge_count} LINE/ARC edge(s)); whole visible \
                     closed entities plus stitched LINE/ARC edge faces in the seed's +Z plane, \
                     model space only; {assoc_note}",
                    seed.x, seed.y, seed.z, first.outer_area, first.island_count,
                )
            };
            outcome.diagnostics.push(Diagnostic {
                object: Some(object),
                code: if pick_points {
                    "hatch.points_boundary".into()
                } else {
                    "hatch.point_boundary".into()
                },
                message,
            });
            if let Some(count) = picked.boundary_set_count {
                outcome.diagnostics.push(Diagnostic {
                    object: Some(object),
                    code: "hatch.points_boundary_set".into(),
                    message: format!(
                        "HATCH pick points boundary set: discovery was limited to {count} named \
                         source entity(ies); the search never widened back to the whole drawing"
                    ),
                });
            }
            if picked.removed_count > 0 {
                outcome.diagnostics.push(Diagnostic {
                    object: Some(object),
                    code: "hatch.points_removed".into(),
                    message: format!(
                        "HATCH pick points Remove boundaries: {} source entity(ies) were excluded \
                         from the boundary definition before discovery and the boundary was \
                         re-discovered; the source entities are retained",
                        picked.removed_count
                    ),
                });
            }
            if picked.added_count > 0 {
                outcome.diagnostics.push(Diagnostic {
                    object: Some(object),
                    code: "hatch.points_added".into(),
                    message: format!(
                        "HATCH pick points Add boundaries: {} whole closed shape(s) were merged \
                         into the boundary definition after discovery; the source entities are \
                         retained",
                        picked.added_count
                    ),
                });
            }
        }
        Ok(outcome)
    }
}
