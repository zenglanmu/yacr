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
//!   `Exact(1)` — one internal point, then **Enter** applies (Esc cancels through
//!   the generic capture cancel); the payload is already multi-seed and P1 only
//!   widens the arity to `AtLeast(1)`;
//! * model space only, exactly like `HATCHPOINT` (`hatch.points_not_model`);
//! * every seed must share the first seed's elevation (`hatch.points_mixed_plane`);
//! * boundary candidates and the island rule are the HATCHPOINT v1 set (whole
//!   visible `Circle`/full `Ellipse`/closed `Polyline` plus stitched `LINE`/`ARC`
//!   faces in the seed's `+Z` plane); the current selection is **not** read;
//! * no gap tolerance (`HPGAPTOL`), no associativity (`HPASSOC`), no live
//!   preview, no boundary set, no remove/undo per seed — all declared out of P0;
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
//!   creation-path rejection, mapped through [`hatch_creation_refusal`].

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch_boundary::{plane_projection, plane_tolerance};
use super::hatch_internal_point::{
    choose_boundary, discover_candidates, hatch_pick_refusal, seed_plane,
};
use super::hatch_parameters::{
    hatch_creation_refusal, hatch_diagnostic, hatch_parameters, hatch_style,
};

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
    /// The first seed's `+Z` plane frame (every loop lives in it).
    pub(crate) plane: HatchPlane,
    /// Every seed projected into that plane, in pick order (the stored seeds).
    pub(crate) seeds_2d: Vec<[f64; 2]>,
    /// One row per seed, for the diagnostic.
    pub(crate) per_seed: Vec<SeedBoundary>,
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
) -> CadResult<PickedBoundaries> {
    let plane = seed_plane_for(seeds)?;
    let to_2d = plane_projection(&plane);
    let mut loops: Vec<HatchLoop> = Vec::new();
    let mut seeds_2d = Vec::with_capacity(seeds.len());
    let mut per_seed = Vec::with_capacity(seeds.len());
    for seed in seeds.iter().copied() {
        let candidates = discover_candidates(database, session, document_id, scope, seed)?;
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
            edge_count += candidate.edge_count;
        }
        per_seed.push(SeedBoundary {
            outer_area: outer.area,
            island_count: islands.len(),
            edge_count,
        });
        seeds_2d.push(to_2d(seed));
    }
    Ok(PickedBoundaries {
        loops,
        plane,
        seeds_2d,
        per_seed,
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
        self.create_hatch_from_picked_seeds(session, command, &[seed], false)
    }

    /// HATCH *Pick points*: fill the boundaries discovered from `seeds`.
    ///
    /// One transaction / one undo step through the shared create funnel, on the
    /// active layer, with `type_key`/`class_name` = `AcDbHatch`. The captured
    /// seeds are stored in the hatch's own plane frame; the boundary entities are
    /// retained (no associativity). See the module docs for the stable refusal
    /// codes and the declared P0 limits.
    pub(crate) fn create_hatch_from_points(
        &mut self,
        session: &SessionState,
        command: &Command,
        seeds: &[Point3],
    ) -> CadResult<CommandOutcome> {
        self.create_hatch_from_picked_seeds(session, command, seeds, true)
    }

    fn create_hatch_from_picked_seeds(
        &mut self,
        session: &SessionState,
        command: &Command,
        seeds: &[Point3],
        pick_points: bool,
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
            resolve_picked_boundaries(database, session, document_id, scope, seeds)?
        };
        let loop_count = picked.loops.len();

        // The unique creation-path constructor: every boundary defect (A.3) is a
        // whole-command refusal here, before a transaction exists.
        let hatch = HatchGeometry::new(
            picked.loops,
            picked.plane,
            style,
            fill,
            picked.seeds_2d,
            None,
            pattern_type,
        )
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
            ));
            let first = &picked.per_seed[0];
            let message = if pick_points {
                format!(
                    "HATCH pick points: {} internal point(s) selected {loop_count} unique \
                     boundary loop(s) (first seed outer area {}, {} island(s), {edge_count} \
                     LINE/ARC edge(s) total); whole visible closed entities plus stitched \
                     LINE/ARC edge faces in the first seed's +Z plane, model space only",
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
                     model space only",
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
        }
        Ok(outcome)
    }
}
