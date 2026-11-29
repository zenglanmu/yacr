#![allow(unused_imports, unused_macros)]
use super::*;

/// A seed this close (2D world units) to a candidate ring lies "on the edge":
/// the pick is refused instead of resolving an arbitrary side.
pub(crate) const SEED_EDGE_TOLERANCE: f64 = 1e-6;
/// Relative area tie tolerance for the equal-area ambiguity refusal.
pub(crate) const AREA_TIE_TOLERANCE: f64 = 1e-9;
/// The upward `+Z` tolerance for a candidate plane normal.
pub(crate) const UPWARD_NORMAL_TOLERANCE: f64 = 1e-9;
/// One discovered boundary, in the seed plane's OCS 2D frame.
///
/// Shared with [`super::super::boundary::Application::create_boundary`] (BOUNDARY,
/// 2026-11-07): both commands consume the same discovery pipeline, the same
/// `boundary_on_edge` / `boundary_not_found` / `boundary_ambiguous` rules and the
/// same loop frame. HATCHPOINT uses both whole-entity loops and stitched
/// `LINE`/`ARC` faces; BOUNDARY only the whole-entity half.
pub(crate) struct CandidateBoundary {
    /// The boundary loop itself (bulges kept exact).
    pub(crate) loop_: HatchLoop,
    /// The loop's bulge-sampled ring, used for containment and area only.
    pub(crate) ring: Vec<[f64; 2]>,
    /// The absolute shoelace area of the sampled ring (world units squared).
    pub(crate) area: f64,
    /// Boundary edges the loop consumes (`0` for a whole closed entity).
    pub(crate) edge_count: usize,
}
/// Why the shared boundary pick could not resolve a loop set.
///
/// The two callers map this onto their own stable reason-code prefixes:
/// `hatch.boundary_*` for HATCHPOINT and `boundary.boundary_*` for BOUNDARY.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoundaryPickError {
    /// The seed lies on a candidate loop.
    OnEdge,
    /// No visible closed candidate contains the seed.
    NotFound,
    /// Two containing candidates have the same area.
    Ambiguous,
}
impl BoundaryPickError {
    /// The stable suffix shared by both commands (`on_edge`, `not_found`,
    /// `ambiguous`).
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::OnEdge => "on_edge",
            Self::NotFound => "not_found",
            Self::Ambiguous => "ambiguous",
        }
    }

    /// The human-readable detail, identical for both callers.
    pub(crate) fn detail(self) -> &'static str {
        match self {
            Self::OnEdge => {
                "the internal point lies on a candidate boundary; pick clearly inside or outside"
            }
            Self::NotFound => "no visible closed boundary contains the picked point",
            Self::Ambiguous => "two boundaries contain the point with the same area",
        }
    }
}
impl Application {
    /// HATCHPOINT: fill the smallest visible closed boundary around `seed`.
    ///
    /// See the module docs for the declared v1 limits. One transaction / one
    /// undo step through the shared create funnel, on the active layer, with
    /// `type_key`/`class_name` = `AcDbHatch`; the discovered boundary entities
    /// are **retained** (no associativity).
    ///
    /// Refusals (nothing written, no transaction):
    ///
    /// * a non-finite seed (`hatch.boundary_invalid`);
    /// * a non-model active space;
    /// * a seed on a candidate boundary (`hatch.boundary_on_edge`);
    /// * no visible closed boundary contains the seed (`hatch.boundary_not_found`);
    /// * two containing boundaries of equal area (`hatch.boundary_ambiguous`);
    /// * an inconsistent `LINE`/`ARC` half-edge fan
    ///   (`hatch.boundary_face_degenerate`);
    /// * every `HatchGeometry::new` creation-path rejection, mapped through
    ///   [`hatch_creation_refusal`].
    pub(crate) fn create_hatch_point(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::HatchPoint { seed } = &command.payload else {
            return Err(CadError::InvalidInput(
                "HATCHPOINT needs a HatchPoint { seed } payload".into(),
            ));
        };
        let seed = *seed;
        if !is_finite_point(seed) {
            return Err(CadError::InvalidInput(
                "hatch.boundary_invalid: the internal point must be finite".into(),
            ));
        }
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(
                "HATCHPOINT currently supports model space only".into(),
            ));
        }

        let parameters = hatch_parameters(session)?;
        let style = hatch_style(parameters.style)?;
        let (fill, pattern_type) = parameters.fill()?;

        let document_id = command.document;
        let plane = seed_plane(seed);
        let seed_2d = plane_projection(&plane)(seed);
        let (loops, outer_area, island_count, edge_count) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let database = document.drawing.as_ref();
            let scope = database.root_layer_scope();
            let candidates = discover_candidates(database, session, document_id, scope, seed)?;
            let (outer, islands) =
                choose_boundary(&candidates, seed_2d).map_err(hatch_pick_refusal)?;
            let outer_area = outer.area;
            let island_count = islands.len();
            let edge_count = std::iter::once(outer)
                .chain(islands.iter().copied())
                .map(|candidate| candidate.edge_count)
                .sum();
            let mut loops = Vec::with_capacity(island_count + 1);
            loops.push(outer.loop_.clone());
            loops.extend(islands.into_iter().map(|island| island.loop_.clone()));
            (loops, outer_area, island_count, edge_count)
        };

        let loop_count = loops.len();

        // The unique creation-path constructor: every boundary defect (A.3) is a
        // whole-command refusal here, before a transaction exists.
        let hatch =
            HatchGeometry::new(loops, plane, style, fill, vec![seed_2d], None, pattern_type)
                .map_err(hatch_creation_refusal)?;
        let geometry = SemanticGeometry::Hatch(Box::new(hatch));

        let mut outcome =
            self.commit_new_entity(session, command, geometry, "create hatch from point")?;
        if let Some(object) = outcome.objects.first().copied() {
            outcome.diagnostics.push(hatch_diagnostic(
                object,
                loop_count,
                edge_count,
                style,
                &parameters,
                None,
            ));
            outcome.diagnostics.push(Diagnostic {
                object: Some(object),
                code: "hatch.point_boundary".into(),
                message: format!(
                    "HATCHPOINT: seed ({}, {}, {}) selected the smallest visible closed boundary \
                     (outer area {outer_area}, {island_count} island(s), {edge_count} LINE/ARC \
                     edge(s)); whole visible closed entities plus stitched LINE/ARC edge faces in \
                     the seed's +Z plane, model space only",
                    seed.x, seed.y, seed.z
                ),
            });
        }
        Ok(outcome)
    }
}
/// Classify every visible boundary candidate: whole closed entities, then the
/// `LINE`/`ARC` faces.
///
/// Hidden/unresolved refs and every non-candidate kind are **skipped** (never
/// refused): auto-discovery must not fail the command because the drawing holds
/// other geometry. The whole boundary pipeline runs per entity; a candidate whose
/// pipeline refuses is likewise skipped, because an invalid ring can never be a
/// boundary (and nothing is invented for it).
pub(crate) fn discover_candidates(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seed: Point3,
) -> CadResult<Vec<CandidateBoundary>> {
    let mut candidates = discover_closed_candidates(database, session, document_id, scope, seed);
    candidates.extend(discover_edge_faces(
        database,
        session,
        document_id,
        scope,
        seed,
    )?);
    Ok(candidates)
}
/// The **whole visible closed entity** candidates only.
///
/// This is the half BOUNDARY (2026-11-07) shares: it deliberately excludes the
/// `LINE`/`ARC` edge faces `discover_candidates` adds for HATCHPOINT, because
/// BOUNDARY v1 documents the same whole-entity source set as HATCHPOINT's
/// declared limits (`Circle`, full `Ellipse`, closed `Polyline`).
pub(crate) fn discover_closed_candidates(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seed: Point3,
) -> Vec<CandidateBoundary> {
    let plane = seed_plane(seed);
    let mut candidates = Vec::new();
    for entity in database.model_space() {
        let reference = selection_ref(document_id, entity.id);
        if ref_visibility(
            database,
            &session.layer_overrides,
            &session.hidden_entities,
            scope,
            &reference,
        ) != Some(true)
        {
            continue;
        }
        let Some(loop_) = closed_entity_loop(entity, &plane, seed) else {
            continue;
        };
        if let Some(candidate) = boundary_candidate(loop_, 0) {
            candidates.push(candidate);
        }
    }
    candidates
}
pub(crate) fn selection_ref(document_id: DocumentId, entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: document_id,
        entity,
        instance: InstancePath(Vec::new()),
        sub_element: None,
    }
}
/// The single loop of a whole visible closed entity, or `None` when the entity is
/// not a candidate.
///
/// The declared v1 kinds are checked first, then the entity runs the same
/// classify/stitch/plane/loop pipeline HATCH uses. The loop is projected into the
/// **seed plane** (all candidates are already filtered to the seed's `+Z` plane
/// and elevation within [`plane_tolerance`]), so entity loops and edge faces share
/// one frame.
pub(crate) fn closed_entity_loop(
    entity: &DbEntity,
    plane: &HatchPlane,
    seed: Point3,
) -> Option<HatchLoop> {
    if !is_closed_candidate_geometry(&entity.geometry) {
        return None;
    }
    let shapes = boundary_shapes(std::slice::from_ref(entity)).ok()?;
    let stitched = stitch_boundary(&shapes).ok()?;
    let resolved = resolve_plane(&shapes, &stitched).ok()?;
    if resolved.normal.z < 1.0 - UPWARD_NORMAL_TOLERANCE {
        return None;
    }
    let elevation_tolerance = plane_tolerance(seed.z.abs().max(resolved.elevation.abs()));
    if (resolved.elevation - seed.z).abs() > elevation_tolerance {
        return None;
    }
    let loops = boundary_loops(&shapes, &stitched, plane).ok()?;
    let [loop_] = loops.as_slice() else {
        return None;
    };
    Some(loop_.clone())
}
/// The declared v1 whole-entity candidate kinds: a `Circle`, a full `Ellipse` or a
/// closed `Polyline` with finite fields.
pub(crate) fn is_closed_candidate_geometry(geometry: &SemanticGeometry) -> bool {
    match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            is_finite_point(*center)
                && is_finite_point(*normal)
                && radius.is_finite()
                && *radius > 0.0
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            is_finite_point(*center)
                && is_finite_point(*normal)
                && is_finite_point(*major_axis)
                && ratio.is_finite()
                && start.is_finite()
                && sweep.is_finite()
                && sweep.abs() >= std::f64::consts::TAU - UPWARD_NORMAL_TOLERANCE
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            *closed
                && points.len() >= 3
                && points.iter().all(|point| is_finite_point(*point))
                && bulges.iter().all(|bulge| bulge.is_finite())
                && (bulges.is_empty() || bulges.len() == points.len())
        }
        _ => false,
    }
}
/// Every `LINE`/`ARC` face that may bound the seed's region.
///
/// The visible model-space `Line`/`Arc` entities in the seed's `+Z` plane are
/// handed to the planar face walk. Only the face the walk located around the seed
/// and the faces nested inside it are returned; a graph that holds the seed in no
/// bounded region contributes nothing (the pick then reports
/// `hatch.boundary_not_found`, exactly like a seed outside every closed entity).
pub(crate) fn discover_edge_faces(
    database: &DrawingDatabase,
    session: &SessionState,
    document_id: DocumentId,
    scope: cad_db::LayerScope,
    seed: Point3,
) -> CadResult<Vec<CandidateBoundary>> {
    let mut edges = Vec::new();
    for entity in database.model_space() {
        let reference = selection_ref(document_id, entity.id);
        if ref_visibility(
            database,
            &session.layer_overrides,
            &session.hidden_entities,
            scope,
            &reference,
        ) != Some(true)
        {
            continue;
        }
        if let Some(edge) = edge_from_geometry(&entity.geometry, seed) {
            edges.push(edge);
        }
    }
    if edges.len() < 2 {
        return Ok(Vec::new());
    }
    let plane = seed_plane(seed);
    let faces = walk_faces(&edges, &plane, seed)?;
    let Some(containing) = faces.containing else {
        return Ok(Vec::new());
    };
    let Some(outer) = face_boundary(&faces.faces[containing]) else {
        return Ok(Vec::new());
    };
    let outer_ring = outer.ring.clone();
    let mut candidates = vec![outer];
    for (index, face) in faces.faces.iter().enumerate() {
        if index == containing || face.signed_area <= 0.0 {
            continue;
        }
        let Some(candidate) = face_boundary(face) else {
            continue;
        };
        if cad_domain::hatch::ring_is_inside(&candidate.ring, &outer_ring) {
            candidates.push(candidate);
        }
    }
    Ok(candidates)
}
/// One face as a hatch candidate, in the seed plane's 2D frame.
pub(crate) fn face_boundary(face: &FaceLoop) -> Option<CandidateBoundary> {
    let loop_ = HatchLoop::new(
        face.points.clone(),
        face.bulges.clone(),
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    boundary_candidate(loop_, face.edge_count)
}
/// Wrap a loop as a candidate, rejecting rings that cannot be boundaries.
pub(crate) fn boundary_candidate(loop_: HatchLoop, edge_count: usize) -> Option<CandidateBoundary> {
    let ring = loop_.sampled_ring();
    if ring.len() < 3 {
        return None;
    }
    let area = ring_area(&ring).abs();
    if !area.is_finite() || area <= 0.0 {
        return None;
    }
    Some(CandidateBoundary {
        loop_,
        ring,
        area,
        edge_count,
    })
}
