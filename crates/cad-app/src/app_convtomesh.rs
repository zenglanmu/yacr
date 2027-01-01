//! `CONVTOMESH`: convert selected 3D bodies into triangle-mesh objects.
//!
//! AutoCAD's `CONVTOMESH` turns 3D objects — polygon meshes, surfaces and
//! solids — into mesh objects. This build already models all three inputs:
//!
//! * an exact [`Body3d`] carries its exact neutral B-rep and a derived display
//!   cache ([`Body3d::display`]), whose `mesh` is the triangle set the
//!   representation draws;
//! * a body whose display mesh is empty can be tessellated from its exact
//!   B-rep through the **shared** [`cad_kernel_adapter::tessellate_exchange_with`]
//!   seam (the same call `BOX`/`REVOLVE`/`SWEEP` use for their display cache);
//! * a `SemanticGeometry::Mesh` row is already a mesh object.
//!
//! # What is written (and what is not)
//!
//! For every selected **whole model-space** `Body3d`, one new `AcDbSubDMesh`
//! row is created and the source body row is deleted, in **one transaction /
//! one undo step** per command. The new row keeps the source's layer, space,
//! object display state (colour, linetype, lineweight, transparency, …) and
//! `draw_order`; the id is fresh (the replacement convention `THICKEN`/`SLICE`
//! use), so the source is consumed, never kept beside the mesh. The mesh
//! geometry is the source's triangle data **verbatim**: vertices, triangle
//! indices and per-vertex normals, plus the colour/UV/texture/PBR fields when
//! the source mesh carries them. No face is retriangulated, welded, smoothed or
//! otherwise invented.
//!
//! `face_sources` is deliberately **not** carried: a body's display
//! tessellation stamps `brep:face:<shell>/<face>` keys that name faces of the
//! very B-rep this command deletes. Keeping those keys on a standalone mesh
//! would advertise a face-edit identity whose body no longer exists, so the new
//! mesh has no face sources.
//!
//! The result is a **mesh object, never an exact B-Rep**: no `Body3d` row, no
//! `BrepData` and no exact-geometry claim is written. The mesh is display
//! geometry; it is not a downgrade of the source that a later command may
//! mistake for an exact solid.
//!
//! # Refusals (all before any write)
//!
//! * `convtomesh.selection_empty` — nothing selected;
//! * `convtomesh.foreign_document` — a selected ref names another document;
//! * `convtomesh.not_addressable` — a block member or a sub-element (face/edge)
//!   reference; only whole top-level rows are converted;
//! * `convtomesh.missing` — the selected entity no longer exists;
//! * `convtomesh.not_model_space` — paper-space / block-space rows (the
//!   conversion is a model-space edit, like the other 3D body commands);
//! * `convtomesh.not_body` — a row that is neither a `Body3d` nor a `Mesh`;
//! * `convtomesh.wire_body` — a `BodyKind::Wire` has no surface triangles;
//! * `convtomesh.invalid_mesh` — the stored display mesh has triangles but is
//!   structurally unusable (non-finite vertex/normal, out-of-range or repeated
//!   triangle index) and the body has no exact B-rep to re-tessellate from;
//! * `convtomesh.no_tessellation` — no exact B-rep and no display triangles, or
//!   the exact B-rep produced no complete facet set (unsupported surface,
//!   partial tessellation, kernel failure); an incomplete mesh is never written;
//! * `convtomesh.budget` — the produced mesh set exceeds [`MAX_CONVTOMESH_TRIANGLES`]
//!   triangles or [`MAX_CONVTOMESH_VERTICES`] vertices; nothing is written and
//!   nothing is truncated.
//!
//! Every selected convertible body is validated and tessellated before the
//! transaction opens, so a failure on any one of them refuses the whole command
//! with **zero writes** (no revision bump, no undo entry, no id consumed).
//!
//! # Already-a-mesh selections
//!
//! A `Mesh` row is already the target type: it is skipped with a
//! `convtomesh.already_mesh` diagnostic and left untouched. A selection made up
//! only of mesh rows is an honest **no-op success** (no transaction, no
//! revision bump, no undo entry). In a mixed selection the bodies are converted
//! and the mesh rows are reported as already-mesh — still one transaction for
//! the conversions.
//!
//! # Bounded scope
//!
//! `CONVTOMESH` is a **bare command** driven by the current selection; it
//! takes no arguments, so it adds no `ARGUMENT_SELECTORS` row. The conversion
//! is synchronous and bounded by the explicit triangle/vertex budget (the same
//! 200 000 face / 600 000 vertex shape the shared tessellation budget uses), not
//! by a progress channel. It is Work-only (it replaces entity rows; Viewer
//! refuses it before the handler runs).
//!
//! `CONVTONURBS` and `CONVTOSOLID` are untouched: they remain named refusals.
//! A mesh is never converted back into an exact B-Rep here.

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::require_none_payload;
use cad_db::{DbEntity, DbObject, EntityDisplayState};
use cad_domain::{Body3d, BodyKind, EntityId, Mesh, ObjectId, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch_deleted, DrawingPatch, DrawingUndoRecord};
use cad_kernel_adapter::{
    tessellate_exchange_with, SolidExchange, SolidTessellator, TessellationBudget,
    TessellationOutcome,
};

/// Largest triangle count one `CONVTOMESH` command will write (all converted
/// bodies together). Matches the shared tessellation budget's face limit.
pub(crate) const MAX_CONVTOMESH_TRIANGLES: usize = 200_000;
/// Largest vertex count one `CONVTOMESH` command will write (all converted
/// bodies together). Matches the shared tessellation budget's vertex limit.
pub(crate) const MAX_CONVTOMESH_VERTICES: usize = 600_000;
/// Stable diagnostic code: the selection already consists of mesh rows only.
pub(crate) const CONVTOMESH_ALREADY_MESH: &str = "convtomesh.already_mesh";
/// Stable diagnostic code: one body was converted into a mesh row.
pub(crate) const CONVTOMESH_APPLIED: &str = "convtomesh.applied";

/// The stable `InvalidInput` refusal text with the command's code prefix.
fn refused(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Where the triangles of one converted body came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MeshOrigin {
    /// The body's stored display cache (`BodyDisplay::mesh`).
    Display,
    /// The shared tessellator evaluated the exact neutral B-rep.
    ExactTessellation,
}

impl MeshOrigin {
    fn label(self) -> &'static str {
        match self {
            MeshOrigin::Display => "stored display mesh",
            MeshOrigin::ExactTessellation => "exact B-rep tessellation",
        }
    }
}

/// One body selected for conversion, fully validated and ready to commit.
struct Conversion {
    source: DbEntity,
    /// The triangle mesh to store, already cleaned of `face_sources`.
    mesh: Mesh,
    origin: MeshOrigin,
}

/// Whether `mesh` is a usable, structurally sound triangle set.
///
/// This mirrors the structural half of `cad_db::validate_mesh` for the fields a
/// conversion copies (it does not re-check the database texture references,
/// which the write path enforces again on commit). A mesh that fails here is
/// never silently converted: the caller either re-tessellates from the exact
/// B-rep or refuses by name.
fn mesh_problem(mesh: &Mesh) -> Option<String> {
    if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
        return Some("the mesh carries no triangles".into());
    }
    if mesh
        .vertices
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Some("the mesh has a non-finite vertex".into());
    }
    if mesh
        .normals
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Some("the mesh has a non-finite normal".into());
    }
    let count = mesh.vertices.len() as u32;
    for triangle in &mesh.triangles {
        if triangle.iter().any(|index| *index >= count) {
            return Some("a triangle references an unknown vertex".into());
        }
        if triangle[0] == triangle[1] || triangle[1] == triangle[2] || triangle[0] == triangle[2] {
            return Some("a triangle is degenerate".into());
        }
    }
    if !mesh.colors.is_empty() && mesh.colors.len() != mesh.vertices.len() {
        return Some("the per-vertex colours do not match the vertex count".into());
    }
    if !mesh.uvs.is_empty() && mesh.uvs.len() != mesh.vertices.len() {
        return Some("the UV list does not match the vertex count".into());
    }
    None
}

/// One-line description of a tessellation outcome that produced no complete
/// mesh (`tessellate_exchange_with`'s own summary shape).
fn tessellation_failure(outcome: &TessellationOutcome) -> String {
    match outcome {
        TessellationOutcome::Unsupported { reason } => {
            format!("{}: {}", reason.code, reason.detail)
        }
        TessellationOutcome::Success { .. } | TessellationOutcome::Partial { .. } => outcome
            .diagnostics()
            .first()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .unwrap_or_else(|| "no facet set".to_string()),
        TessellationOutcome::Failed { diagnostics } => diagnostics
            .first()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .unwrap_or_else(|| "no diagnostic".to_string()),
    }
}

/// The tessellation budget used when a body has no stored display triangles.
///
/// The shared defaults (200 000 faces, 600 000 vertices, 200 000 edge
/// segments) are the same limits [`MAX_CONVTOMESH_TRIANGLES`] /
/// [`MAX_CONVTOMESH_VERTICES`] enforce on the produced mesh, so an over-budget
/// body is refused by the kernel before a huge facet set is allocated.
fn tessellation_budget() -> TessellationBudget {
    TessellationBudget::default()
}

/// Tessellate one exact B-rep through the shared seam and return the complete
/// facet mesh, or a named refusal.
///
/// Only a **complete** facet set (`TessellationOutcome::Success`) is accepted: a
/// `Partial` outcome (missing faces / open edges / dropped shells) is reported
/// by name instead of being stored as if it were the whole body. A
/// `kernel.budget_exceeded` failure maps to `convtomesh.budget`.
fn tessellate_exact(body: &Body3d, tessellator: Option<&dyn SolidTessellator>) -> CadResult<Mesh> {
    let brep = body.exact_brep().ok_or_else(|| {
        refused(
            "convtomesh.no_tessellation",
            "the body has no exact B-rep and no stored display triangles to convert",
        )
    })?;
    let (tolerance, _diagonal) = cad_kernel_adapter::shape_relative_tolerance(brep);
    let outcome = tessellate_exchange_with(
        &SolidExchange::Brep(brep.clone()),
        tolerance,
        tessellation_budget(),
        tessellator,
        &|| false,
    );
    match &outcome {
        TessellationOutcome::Success { geometry, .. } => {
            if let Some(problem) = mesh_problem(&geometry.mesh) {
                return Err(refused(
                    "convtomesh.no_tessellation",
                    format!(
                        "the exact B-rep tessellator returned an unusable facet set ({problem})"
                    ),
                ));
            }
            Ok(geometry.mesh.clone())
        }
        TessellationOutcome::Partial { degradation, .. } => Err(refused(
            "convtomesh.no_tessellation",
            format!(
                "the exact B-rep tessellated only partially ({} missing face(s), {} open \
                 edge(s), {} dropped shell(s)); CONVTOMESH does not write an incomplete mesh",
                degradation.missing_faces.len(),
                degradation.open_edges.len(),
                degradation.dropped_shells.len(),
            ),
        )),
        TessellationOutcome::Unsupported { .. } => Err(refused(
            "convtomesh.no_tessellation",
            format!(
                "the exact B-rep cannot be tessellated: {}",
                tessellation_failure(&outcome)
            ),
        )),
        TessellationOutcome::Failed { diagnostics } => {
            let over_budget = diagnostics.iter().any(|diagnostic| {
                diagnostic.code == cad_kernel_adapter::codes::KERNEL_BUDGET_EXCEEDED
            });
            if over_budget {
                Err(refused(
                    "convtomesh.budget",
                    format!(
                        "the exact B-rep exceeds the conversion budget ({} triangles / {} \
                         vertices): {}; nothing was written (the mesh is never truncated)",
                        MAX_CONVTOMESH_TRIANGLES,
                        MAX_CONVTOMESH_VERTICES,
                        tessellation_failure(&outcome),
                    ),
                ))
            } else {
                Err(refused(
                    "convtomesh.no_tessellation",
                    format!(
                        "the exact B-rep tessellation failed: {}",
                        tessellation_failure(&outcome)
                    ),
                ))
            }
        }
    }
}

/// Take the triangle mesh of one body: the stored display mesh when it is
/// usable, otherwise the exact B-rep's tessellation.
///
/// `face_sources` is always cleared: the keys stamped by the display
/// tessellator name faces of the B-rep that this command deletes.
fn body_mesh(
    body: &Body3d,
    tessellator: Option<&dyn SolidTessellator>,
) -> CadResult<(Mesh, MeshOrigin)> {
    if body.kind == BodyKind::Wire {
        return Err(refused(
            "convtomesh.wire_body",
            "a wire body carries curves only and has no surface triangles to convert",
        ));
    }
    // The stored display cache is the first authority: it is the exact facet set
    // the representation draws, and re-tessellating would silently produce a
    // different mesh than the one on screen.
    let display_problem = mesh_problem(&body.display.mesh);
    if display_problem.is_none() {
        let mut mesh = body.display.mesh.clone();
        mesh.face_sources.clear();
        return Ok((mesh, MeshOrigin::Display));
    }
    // No usable display cache: evaluate the exact B-rep through the shared
    // tessellator when one exists.
    if body.exact_brep().is_some() {
        let mut mesh = tessellate_exact(body, tessellator)?;
        mesh.face_sources.clear();
        return Ok((mesh, MeshOrigin::ExactTessellation));
    }
    match display_problem {
        // A stored mesh carried triangles but is structurally unusable: report
        // that instead of pretending the body simply had no mesh.
        Some(problem)
            if !body.display.mesh.triangles.is_empty()
                || !body.display.mesh.vertices.is_empty() =>
        {
            Err(refused(
                "convtomesh.invalid_mesh",
                format!("the stored display mesh is unusable ({problem}) and the body has no exact B-rep to re-tessellate from"),
            ))
        }
        _ => Err(refused(
            "convtomesh.no_tessellation",
            "the body has no exact B-rep and no stored display triangles to convert",
        )),
    }
}

/// The whole-command budget check.
fn check_total_budget(triangles: usize, vertices: usize) -> CadResult<()> {
    if triangles > MAX_CONVTOMESH_TRIANGLES || vertices > MAX_CONVTOMESH_VERTICES {
        return Err(refused(
            "convtomesh.budget",
            format!(
                "the selection would produce {triangles} triangles / {vertices} vertices, \
                 exceeding the CONVTOMESH budget of {MAX_CONVTOMESH_TRIANGLES} triangles / \
                 {MAX_CONVTOMESH_VERTICES} vertices; nothing was written (meshes are never \
                 truncated)"
            ),
        ));
    }
    Ok(())
}

impl Application {
    /// `CONVTOMESH`: convert the selected whole model-space bodies into
    /// triangle-mesh rows, replacing the sources in one transaction.
    ///
    /// Every validation and every tessellation runs before the transaction
    /// opens, so a refused command writes nothing. See the module documentation
    /// for the full rule set.
    pub(crate) fn convert_to_mesh(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "CONVTOMESH")?;
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refused(
                "convtomesh.selection_empty",
                "CONVTOMESH needs at least one selected 3D body",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let mut seen: Vec<EntityId> = Vec::with_capacity(references.len());
        let mut conversions: Vec<Conversion> = Vec::new();
        let mut already_mesh: Vec<EntityId> = Vec::new();
        let mut total_triangles = 0usize;
        let mut total_vertices = 0usize;
        for reference in &references {
            if reference.document != command.document {
                return Err(refused(
                    "convtomesh.foreign_document",
                    format!(
                        "the selected entity {} belongs to another document",
                        reference.entity.0
                    ),
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(refused(
                    "convtomesh.not_addressable",
                    format!(
                        "entity {} is referenced as a block member or a face/edge sub-element; \
                         CONVTOMESH converts whole top-level model-space body rows only",
                        reference.entity.0
                    ),
                ));
            }
            // Repeating an entity (for example after a selection merge) is one
            // object, not two conversions with two colliding ids.
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                refused(
                    "convtomesh.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if source.space != SpaceId::Model {
                return Err(refused(
                    "convtomesh.not_model_space",
                    format!(
                        "entity {} is not a top-level model-space row; CONVTOMESH converts \
                         model-space bodies only",
                        source.id.0
                    ),
                ));
            }
            let SemanticGeometry::Body3d(body) = &source.geometry else {
                if matches!(&source.geometry, SemanticGeometry::Mesh(_)) {
                    already_mesh.push(source.id);
                    continue;
                }
                return Err(refused(
                    "convtomesh.not_body",
                    format!(
                        "entity {} is a row of type {} that is neither a 3D body nor a mesh; \
                         CONVTOMESH converts 3D solids and surfaces to meshes",
                        source.id.0, source.object.type_key
                    ),
                ));
            };
            let (mesh, origin) = body_mesh(body, self.solid_tessellator.as_deref())?;
            total_triangles = total_triangles.saturating_add(mesh.triangles.len());
            total_vertices = total_vertices.saturating_add(mesh.vertices.len());
            check_total_budget(total_triangles, total_vertices)?;
            conversions.push(Conversion {
                source,
                mesh,
                origin,
            });
        }
        // A selection made only of mesh rows is already the target state: an
        // honest no-op with a diagnostic, no transaction and no revision bump.
        if conversions.is_empty() {
            let mut outcome = CommandOutcome::none();
            outcome.diagnostics = already_mesh
                .iter()
                .map(|id| Diagnostic {
                    object: Some(ObjectId(id.0)),
                    code: CONVTOMESH_ALREADY_MESH.into(),
                    message: format!(
                        "CONVTOMESH: entity {} is already a mesh object; nothing to convert \
                         (no write, revision unchanged)",
                        id.0
                    ),
                })
                .collect();
            return Ok(outcome);
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        // Fresh ids and rows are built before the transaction borrows the
        // candidate, following the slice/thicken replacement convention: the new
        // mesh keeps the source's layer, space, draw_order and display state.
        let mut rows: Vec<(DbEntity, EntityId, EntityDisplayState)> =
            Vec::with_capacity(conversions.len());
        for conversion in &conversions {
            let new_id = candidate.allocate_entity_id();
            let source = &conversion.source;
            let entity = DbEntity {
                object: DbObject {
                    id: ObjectId(new_id.0),
                    type_key: crate::app_drawing::MESH_TYPE_KEY.into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: source.layer,
                space: source.space.clone(),
                geometry: SemanticGeometry::Mesh(conversion.mesh.clone()),
                draw_order: source.draw_order,
            };
            let state = candidate.entity_display_state(source.id);
            rows.push((entity, new_id, state));
        }
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("convert to mesh", transaction)?;
            for (conversion, (entity, new_id, state)) in conversions.iter().zip(rows.iter()) {
                staged.insert_entity(entity.clone())?;
                staged.update_entity_display_state(*new_id, state)?;
                staged.delete_entity(conversion.source.id)?;
            }
            staged.commit()?
        };

        let mut patches: Vec<DrawingPatch> = Vec::with_capacity(conversions.len() * 2);
        let mut diagnostics: Vec<Diagnostic> = Vec::with_capacity(conversions.len());
        let mut objects: Vec<ObjectId> = Vec::with_capacity(conversions.len());
        for (conversion, (_, new_id, state)) in conversions.iter().zip(rows.iter()) {
            patches.push(drawing_patch_deleted(
                conversion.source.id,
                conversion.source.clone(),
                state.clone(),
            ));
            let stored = candidate.entity(*new_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "CONVTOMESH: entity {} vanished after commit",
                    new_id.0
                ))
            })?;
            let after_state = candidate.entity_display_state(*new_id);
            patches.push(DrawingPatch {
                id: *new_id,
                before: None,
                after: Some(stored),
                before_state: None,
                after_state: Some(after_state),
            });
            objects.push(ObjectId(new_id.0));
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(new_id.0)),
                code: CONVTOMESH_APPLIED.into(),
                message: format!(
                    "CONVTOMESH: converted entity {} ({}) into a {}-vertex / {}-triangle \
                     AcDbSubDMesh (entity {}); the source row was replaced; the result is a \
                     mesh object, not an exact B-Rep",
                    conversion.source.id.0,
                    conversion.origin.label(),
                    conversion.mesh.vertices.len(),
                    conversion.mesh.triangles.len(),
                    new_id.0,
                ),
            });
        }
        // The mesh rows in a mixed selection are skipped with their own
        // already-mesh diagnostics; they stay untouched in the drawing.
        for id in &already_mesh {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: CONVTOMESH_ALREADY_MESH.into(),
                message: format!(
                    "CONVTOMESH: entity {} is already a mesh object and was left untouched",
                    id.0
                ),
            });
        }

        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "convert to mesh".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        // The replaced sources are gone: drop their selection refs instead of
        // leaving a dangling selection. The new ids are never retargeted onto.
        self.reconcile_selection(session);

        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::Point3;

    fn triangle_mesh() -> Mesh {
        Mesh {
            vertices: vec![
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
            ],
            triangles: vec![[0, 1, 2]],
            ..Mesh::default()
        }
    }

    #[test]
    fn mesh_problem_accepts_a_clean_triangle_mesh() {
        assert_eq!(mesh_problem(&triangle_mesh()), None);
    }

    #[test]
    fn mesh_problem_reports_structural_problems() {
        assert!(mesh_problem(&Mesh::default())
            .unwrap()
            .contains("no triangles"));
        let mut vertices_only = Mesh::default();
        vertices_only.vertices = triangle_mesh().vertices;
        assert!(mesh_problem(&vertices_only)
            .unwrap()
            .contains("no triangles"));
        let mut non_finite = triangle_mesh();
        non_finite.vertices[0].x = f64::NAN;
        assert!(mesh_problem(&non_finite)
            .unwrap()
            .contains("non-finite vertex"));
        let mut bad_normal = triangle_mesh();
        bad_normal.normals = vec![Point3 {
            x: f64::INFINITY,
            y: 0.0,
            z: 0.0,
        }];
        assert!(mesh_problem(&bad_normal)
            .unwrap()
            .contains("non-finite normal"));
        let mut out_of_range = triangle_mesh();
        out_of_range.triangles = vec![[0, 1, 3]];
        assert!(mesh_problem(&out_of_range)
            .unwrap()
            .contains("unknown vertex"));
        let mut degenerate = triangle_mesh();
        degenerate.triangles = vec![[0, 1, 1]];
        assert!(mesh_problem(&degenerate).unwrap().contains("degenerate"));
        let mut bad_colors = triangle_mesh();
        bad_colors.colors = vec![[0, 0, 0]];
        assert!(mesh_problem(&bad_colors).unwrap().contains("colours"));
        let mut bad_uvs = triangle_mesh();
        bad_uvs.uvs = vec![[0.0, 0.0]];
        assert!(mesh_problem(&bad_uvs).unwrap().contains("UV"));
    }
}
