//! `FLATSHOT`: bounded 2D flattening of the selected 3D objects.
//!
//! # Grammar
//!
//! ```text
//! FLATSHOT                    insert a new block reference, keep the sources
//! FLATSHOT REPLACE            insert the reference and delete the selected sources
//! FLATSHOT EXPORT <path.dxf>  write the flattened result to a DXF file (read-only)
//! ```
//!
//! The bare form is the Round 62 command, byte-for-byte: it projects the
//! **current selection** of top-level model-space 3D bodies
//! (`SemanticGeometry::Body3d`, any `BodyKind`: solid/sheet/wire) and meshes
//! (`SemanticGeometry::Mesh`) into one new static 2D block and inserts exactly
//! one reference to it in model space. `REPLACE` does the same projection and
//! insertion in the same single transaction, and additionally deletes the
//! selected 3D source entities (the reference lands on the projected footprint
//! of the removed sources; undo restores both the sources and removes the
//! block/reference/layers). `EXPORT` never modifies the drawing: it computes the
//! same flattened result and hands a bounded ASCII DXF byte stream to the
//! session, which writes it through the host named-file channel. `REPLACE` and
//! `EXPORT` are mutually exclusive; any other or repeated token is
//! `flatshot.argument`, and a missing or non-`.dxf` destination is
//! `flatshot.path` — all before any write. Viewer mode refuses the bare and
//! `REPLACE` forms (`PermissionDenied`) but allows `EXPORT`, matching
//! `EXPORTPDF`/`ATTOUT`: it writes only a file and no drawing state.
//!
//! # Projection, visibility and exact curves
//!
//! * the projection direction is the **live viewport camera** of the command
//!   (`command.viewport`): the camera's `right`/`up` basis becomes the paper
//!   axes and `-forward` becomes the model→viewer sight/depth direction (the
//!   same orthonormal frame `DRAWVIEW` uses for its axonometric views). With
//!   the default top camera this is the plan view `u=+X, v=+Y, depth=+Z`. A
//!   missing viewport or a degenerate camera basis is refused by name
//!   (`flatshot.view_unavailable`); the world top view is **never** substituted.
//! * visible and hidden lines come from the shared `MAKE2D` / `DRAWVIEW HIDDEN`
//!   hidden-line pass (`app_make2d::geom::collect_filtered` + `hlr::classify`)
//!   restricted to the selected entities. The stored display tessellation is
//!   the occlusion source, so this is **not** an analytic B-rep HLR.
//! * exact B-rep edges of `BodyExact::Exact` bodies (`Circle`/`Arc` only; the
//!   B-rep edge expansion is `app_drawing_view_body::expand_source_with_stats`)
//!   are projected by the exact `DRAWVIEW`/`VIEWBASE` conic projection
//!   (`app_drawing_view_curves::project_geometry`): a circle/arc whose plane is
//!   parallel to the paper becomes an exact `CIRCLE`/`ARC`, a tilted one an
//!   exact `ELLIPSE`/elliptical arc, and an edge-on one its diameter `LINE`
//!   (which stays on the sampled path below). A projected conic is emitted as
//!   exact geometry only when the HLR state of the display segments that lie on
//!   that exact 3D edge is uniform: every display segment whose two endpoints
//!   lie on the exact source curve is sampled like the HLR pass samples its
//!   segments (`hlr::classify`: paper step `extent/1024`, interval midpoints,
//!   the same display-triangle occlusion grid and depth epsilon, at most 1024
//!   samples per segment) and the aggregate must be all visible or all hidden.
//!   When no display segment lies on the exact edge, the exact edge itself is
//!   sampled against the same grid (up to 1024 points). When the aggregate is
//!   mixed, the sample set is empty, or the projection collapsed to a line, the
//!   exact curve is not used: the HLR sampled `LINE` segments are kept and the
//!   skip is counted in the `flatshot.exact_edges_skipped` diagnostic. Edges of
//!   `BodyExact::Unavailable` bodies have no exact curve and stay on the
//!   display-tessellation `LINE` path (the Round 62 behaviour).
//! * when an exact curve is emitted, the HLR sampled `LINE` segments whose
//!   **both endpoints lie on that projected curve** (within
//!   `extent * 1e-5`) are dropped from both the visible and hidden lists; this
//!   is the display-tessellation chord ownership rule. All other sampled
//!   segments stay. Any exact curve that was classified visible/hidden but
//!   whose sampled segments were not found is still emitted (the exact edge is
//!   the authority).
//! * the pass runs synchronously with the existing fixed budgets
//!   (`MAX_HIDDEN_EDGES`/`MAX_HIDDEN_TRIANGLES`/`MAX_HIDDEN_PAIRS`/
//!   `MAX_HIDDEN_SEGMENTS`); an over-budget or empty projection is refused by
//!   name (`drawing.view_hlr_budget` / `drawing.view_empty`) before anything is
//!   written, never truncated.
//! * every member lies in the paper plane (`z = 0`) with the view-plane
//!   coordinates of the projection. The block base point and the model-space
//!   `INSERT` placement are both the projected XY bounds centre of the
//!   visible + hidden members (exact conic bounds included), and the reference
//!   transform is the identity.
//! * the block holds the hidden members first (draw order `0..h`), then the
//!   visible ones. Hidden members live on a fresh `FLATSHOT_HIDDEN` layer whose
//!   linetype references the drawing's `DASHED` row (existing row reused ASCII
//!   case-insensitively with its own spelling/pattern; otherwise a deterministic
//!   `DASHED` row — dash `0.5`, gap `0.25`, cycle `0.75` — is created in the
//!   same transaction/undo step, exactly like `DRAWVIEW HIDDEN`). Visible
//!   members live on a fresh `FLATSHOT_VISIBLE` layer with default attributes.
//!   Both names fall back to `_2`, `_3`, … when already present; the block name
//!   is `FLATSHOT`, then `FLATSHOT_2`, … (`flatshot.name_exhausted` after the
//!   10 000-suffix bound).
//! * `EXPORT` renders the same visible/hidden member lists, in the same order
//!   (hidden first), as the bounded ASCII DXF of `app_flatshot_dxf` on the
//!   canonical export layers `FLATSHOT_VISIBLE`/`FLATSHOT_HIDDEN` (the hidden
//!   records carry the effective dashed linetype). It allocates no block, layer,
//!   linetype, entity or undo record and leaves the selection alone.
//!
//! # Refusals (all before any write, never a partial flatten)
//!
//! `flatshot.selection`, `flatshot.foreign_document`, `flatshot.not_addressable`,
//! `flatshot.missing`, `flatshot.not_model_space`, `flatshot.unsupported_source`
//! (any selected entity that is not a `Body3d`/`Mesh` — a mixed selection
//! refuses as a whole), `flatshot.view_unavailable`, `flatshot.name_exhausted`,
//! `flatshot.argument` (unknown/repeated/mixed option line), `flatshot.path`
//! (missing, control-character, directory or non-`.dxf` destination),
//! `flatshot.empty` (no finite projected geometry). Budget/empty refusals come
//! from the shared HLR pass (`drawing.view_hlr_budget` / `drawing.view_empty`).
//! A locked active layer for the `INSERT` is refused by the database's own
//! `layer.locked` chokepoint. The session maps a host without a writable
//! filesystem to `unsupported-runtime: flatshot` and a failed write to
//! `flatshot.write_failed`.
//!
//! The insert/replace command writes the block row, its member rows, the
//! `INSERT`, the two layer rows, any created linetype row and (for `REPLACE`)
//! the deleted source rows in **one** database batch, records one undo step
//! and leaves the bare form's source objects untouched. The output is always
//! **model space**: the block and its reference land in `SpaceId::Model`
//! regardless of the active space. Source *visibility* is not consulted:
//! anything explicitly selected is projected. The command is static and
//! non-associative: a later model edit does not update the flattened block.

use std::path::Path;

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_view_body::expand_source_with_stats;
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::app_drawing_view_hlr::{
    hidden_dashed_linetype, hidden_layer_attributes, hidden_lines_with_axes_and_classifier,
    layer_row,
};
use crate::app_flatshot_curves::{
    effective_dashed, exact_sample_points, matched_display_visibility, point_on_projected_curve,
    projected_centre, projected_curve_length, view_rotation, EXACT_MATCH_RELATIVE_TOLERANCE,
    MAX_EXACT_SAMPLES,
};
use crate::app_make2d::geom::ViewAxes;
use crate::app_make2d::hlr::EdgeCurveVisibility;
use crate::*;
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DbObject, LayerAttributes,
};
use cad_history::{drawing_patch, layer_patch, linetype_patch, DrawingPatch, DrawingUndoRecord};

/// The base block name and the bounded suffix scan for a free block/layer name.
const FLATSHOT_BLOCK_NAME: &str = "FLATSHOT";
const FLATSHOT_VISIBLE_LAYER: &str = "FLATSHOT_VISIBLE";
const FLATSHOT_HIDDEN_LAYER: &str = "FLATSHOT_HIDDEN";
const FLATSHOT_NAME_CAP: usize = 10_000;

/// The `FLATSHOT` option selected by the typed line.
#[derive(Debug, Clone, PartialEq)]
pub enum FlatShotMode {
    /// Bare `FLATSHOT`: insert a block reference and keep the sources.
    Insert,
    /// `FLATSHOT REPLACE`: insert the reference and delete the selected sources.
    Replace,
    /// `FLATSHOT EXPORT <path.dxf>`: write the flattened result to a DXF file.
    Export {
        /// The destination path exactly as the typed line carried it.
        path: String,
    },
}

/// `FLATSHOT` typed payload (`REPLACE` / `EXPORT`). The bare form keeps
/// [`CommandPayload::None`] for the Round 62 contract.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatShotInput {
    pub mode: FlatShotMode,
}

/// The bytes of one successful `FLATSHOT EXPORT`, awaiting the session's host
/// named-file write. Transient handoff, never persisted.
#[derive(Debug, Clone)]
pub struct FlatShotOutput {
    pub path: String,
    pub bytes: Vec<u8>,
    pub visible: usize,
    pub hidden: usize,
    pub exact: usize,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The stable refusal for any `FLATSHOT <argument>` line outside the option
/// grammar (unknown token, repeated/mixed option, bare `REPLACE` with a tail).
pub fn flatshot_argument_reason(text: &str) -> String {
    format!(
        "flatshot.argument: `{}` is not a FLATSHOT option line; the form is `FLATSHOT`, \
         `FLATSHOT REPLACE` or `FLATSHOT EXPORT <path.dxf>` (REPLACE and EXPORT are mutually \
         exclusive; unknown or repeated tokens are refused); nothing was written",
        text.trim()
    )
}

/// Why `path` is not a usable `FLATSHOT EXPORT` destination, or `None`.
///
/// The path must be non-empty, free of control characters, name a file (not a
/// directory) and end in `.dxf` (ASCII case-insensitive). The path grammar lives
/// here so the session parser and the command authority cannot drift.
pub fn flatshot_path_reason(path: &str) -> Option<String> {
    let path = path.trim();
    if path.is_empty() {
        return Some(
            "flatshot.path: FLATSHOT EXPORT needs a destination path ending in .dxf; nothing \
             was written"
                .to_string(),
        );
    }
    if path.chars().any(char::is_control) {
        return Some(format!(
            "flatshot.path: destination `{}` contains a control character; nothing was written",
            path.escape_default()
        ));
    }
    if path.ends_with('/') || path.ends_with('\\') {
        return Some(format!(
            "flatshot.path: `{path}` names a directory; FLATSHOT EXPORT needs a file path \
             ending in .dxf; nothing was written"
        ));
    }
    let Some(extension) = Path::new(path).extension().and_then(|value| value.to_str()) else {
        return Some(format!(
            "flatshot.path: `{path}` has no file extension; FLATSHOT EXPORT writes ASCII .dxf; \
             nothing was written"
        ));
    };
    if !extension.eq_ignore_ascii_case("dxf") {
        return Some(format!(
            "flatshot.path: `.{extension}` is not a FLATSHOT export format in this build; \
             FLATSHOT EXPORT writes ASCII .dxf; nothing was written"
        ));
    }
    None
}

/// Parse the typed argument text that follows `FLATSHOT`.
///
/// Accepted forms: `REPLACE` (one token, ASCII case-insensitive) and
/// `EXPORT <path.dxf>` (the whole trimmed remainder after `EXPORT` is the path,
/// which may contain spaces). Everything else is refused by name before any
/// command runs.
pub fn parse_flatshot_argument(argument: &str, text: &str) -> Result<FlatShotMode, String> {
    let trimmed = argument.trim();
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    match parts.as_slice() {
        [word] if word.eq_ignore_ascii_case("REPLACE") => Ok(FlatShotMode::Replace),
        [word, ..] if word.eq_ignore_ascii_case("EXPORT") => {
            let rest = trimmed[word.len()..].trim();
            if let Some(reason) = flatshot_path_reason(rest) {
                return Err(reason);
            }
            Ok(FlatShotMode::Export {
                path: rest.to_string(),
            })
        }
        _ => Err(flatshot_argument_reason(text)),
    }
}

/// The first free block name: `FLATSHOT`, then `FLATSHOT_2`…`FLATSHOT_10000`
/// (`block_by_name` resolves exact then ASCII case-insensitive, the same
/// duplicate rule `BLOCK` uses).
fn unique_block_name(drawing: &DrawingDatabase) -> CadResult<String> {
    if drawing.block_by_name(FLATSHOT_BLOCK_NAME).is_none() {
        return Ok(FLATSHOT_BLOCK_NAME.to_string());
    }
    for suffix in 2..=FLATSHOT_NAME_CAP {
        let candidate = format!("{FLATSHOT_BLOCK_NAME}_{suffix}");
        if drawing.block_by_name(&candidate).is_none() {
            return Ok(candidate);
        }
    }
    Err(invalid(
        "flatshot.name_exhausted",
        format!(
            "FLATSHOT could not find a free block name among {FLATSHOT_BLOCK_NAME} and \
             {FLATSHOT_BLOCK_NAME}_2..{FLATSHOT_BLOCK_NAME}_{FLATSHOT_NAME_CAP}"
        ),
    ))
}

fn layer_taken(drawing: &DrawingDatabase, name: &str) -> bool {
    drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case(name))
}

/// The first free `FLATSHOT_VISIBLE`/`FLATSHOT_HIDDEN` layer-name pair. Existing
/// layers are never reused or rewritten: a hidden layer is only created with the
/// `DASHED` attributes this command owns.
fn unique_layer_names(drawing: &DrawingDatabase) -> CadResult<(String, String)> {
    let pair = |suffix: &str| {
        (
            format!("{FLATSHOT_VISIBLE_LAYER}{suffix}"),
            format!("{FLATSHOT_HIDDEN_LAYER}{suffix}"),
        )
    };
    let (visible, hidden) = pair("");
    if !layer_taken(drawing, &visible) && !layer_taken(drawing, &hidden) {
        return Ok((visible, hidden));
    }
    for suffix in 2..=FLATSHOT_NAME_CAP {
        let (visible, hidden) = pair(&format!("_{suffix}"));
        if !layer_taken(drawing, &visible) && !layer_taken(drawing, &hidden) {
            return Ok((visible, hidden));
        }
    }
    Err(invalid(
        "flatshot.name_exhausted",
        "FLATSHOT could not find free FLATSHOT_VISIBLE/FLATSHOT_HIDDEN layer names",
    ))
}

/// A stable human label for one refused geometry kind.
fn geometry_kind(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "a 2D line",
        SemanticGeometry::Polyline { .. } => "a 2D polyline",
        SemanticGeometry::Circle { .. } => "a 2D circle",
        SemanticGeometry::Arc { .. } => "a 2D arc",
        SemanticGeometry::Ellipse { .. } => "an ellipse",
        SemanticGeometry::Spline { .. } => "a spline",
        SemanticGeometry::Point(_) => "a point",
        SemanticGeometry::Mesh(_) => "a mesh",
        SemanticGeometry::Body3d(_) => "a 3D body",
        SemanticGeometry::Insert { .. } => "a block reference",
        _ => "not a 3D body or mesh",
    }
}

/// One flattened output: visible and hidden members in deterministic order,
/// the exact-curve count and the skipped exact-edge count.
struct FlatOutput {
    visible: Vec<(String, SemanticGeometry)>,
    hidden: Vec<(String, SemanticGeometry)>,
    exact: usize,
    exact_skipped: usize,
}

/// One block-member row in the new block's local space.
fn flat_block_member(
    id: EntityId,
    block: BlockId,
    layer: LayerId,
    type_key: String,
    geometry: SemanticGeometry,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key,
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Block(block),
        geometry,
        draw_order,
    }
}

/// The shared flattening pass: bounded HLR over the selected sources, exact
/// conic projection of the selected exact B-rep `Circle`/`Arc` edges with the
/// whole-edge visibility rule, and the HLR-chord ownership replacement.
fn flatten_sources(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    selected: &[EntityId],
) -> CadResult<FlatOutput> {
    let (lines, classifier, display_edges) =
        hidden_lines_with_axes_and_classifier(drawing, axes, |entity| {
            selected.contains(&entity.id)
        })?;
    let rotation = view_rotation(axes);
    let tolerance = (classifier.extent() * EXACT_MATCH_RELATIVE_TOLERANCE).max(1e-9);
    let step = (classifier.extent() / 1024.0).max(1e-9);
    let mut exact_skipped = 0usize;
    // (type_key, projected geometry, visible?)
    let mut exact: Vec<(String, SemanticGeometry, bool)> = Vec::new();
    for id in selected {
        let Some(entity) = drawing.entity(*id) else {
            continue;
        };
        let (rows, _stats) = expand_source_with_stats(entity);
        for row in &rows {
            if !matches!(
                row.geometry,
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
            ) {
                continue;
            }
            let Some(projected) = project_geometry(&row.geometry, &rotation)? else {
                continue;
            };
            if !matches!(
                projected,
                SemanticGeometry::Circle { .. }
                    | SemanticGeometry::Arc { .. }
                    | SemanticGeometry::Ellipse { .. }
            ) {
                // Edge-on: the image is a line; the sampled HLR path keeps it.
                continue;
            }
            // The visibility of an exact edge is the HLR state of the display
            // segments that lie on it (same scene, same occlusion grid, same
            // sampling step). Without such a display segment, the edge itself
            // is sampled against the same grid.
            let visibility = match matched_display_visibility(
                &row.geometry,
                &display_edges,
                axes,
                &classifier,
                tolerance,
            ) {
                Some(visibility) => visibility,
                None => {
                    let samples = ((projected_curve_length(&projected) / step).ceil() as usize)
                        .clamp(2, MAX_EXACT_SAMPLES);
                    classifier.visibility(&exact_sample_points(&row.geometry, samples))
                }
            };
            match visibility {
                EdgeCurveVisibility::Visible | EdgeCurveVisibility::Hidden => {
                    let type_key = copy_type_key(&row.object.type_key, &row.geometry, &projected);
                    exact.push((
                        type_key,
                        projected,
                        visibility == EdgeCurveVisibility::Visible,
                    ));
                }
                EdgeCurveVisibility::Mixed => exact_skipped += 1,
            }
        }
    }
    let owned = |geometry: &SemanticGeometry| -> bool {
        let SemanticGeometry::Line { start, end } = geometry else {
            return false;
        };
        exact.iter().any(|(_, curve, _)| {
            point_on_projected_curve(start, curve, tolerance)
                && point_on_projected_curve(end, curve, tolerance)
        })
    };
    let mut visible: Vec<(String, SemanticGeometry)> = lines
        .visible
        .into_iter()
        .filter(|geometry| !owned(geometry))
        .map(|geometry| ("AcDbLine".to_string(), geometry))
        .collect();
    let mut hidden: Vec<(String, SemanticGeometry)> = lines
        .hidden
        .into_iter()
        .filter(|geometry| !owned(geometry))
        .map(|geometry| ("AcDbLine".to_string(), geometry))
        .collect();
    let exact_count = exact.len();
    for (type_key, geometry, is_visible) in exact {
        if is_visible {
            visible.push((type_key, geometry));
        } else {
            hidden.push((type_key, geometry));
        }
    }
    Ok(FlatOutput {
        visible,
        hidden,
        exact: exact_count,
        exact_skipped,
    })
}

/// Append the `flatshot.exact_edges_skipped` diagnostic when non-zero.
fn push_exact_skipped(diagnostics: &mut Vec<Diagnostic>, skipped: usize) {
    if skipped > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "flatshot.exact_edges_skipped".into(),
            message: format!(
                "FLATSHOT: {skipped} exact B-rep curve(s) stayed as sampled HLR LINE segments \
                 because their visibility was mixed (partially occluded) or not determinable; \
                 no exact CIRCLE/ARC/ELLIPSE was emitted for them"
            ),
        });
    }
}

impl Application {
    /// Take the bytes of the last successful `FLATSHOT EXPORT` for the
    /// session's host named-file write.
    pub fn take_flatshot_output(&mut self) -> Option<FlatShotOutput> {
        self.flatshot_output.take()
    }

    /// `FLATSHOT` / `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>`.
    pub(crate) fn flat_shot(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mode = match &command.payload {
            CommandPayload::None => FlatShotMode::Insert,
            CommandPayload::FlatShot(input) => input.mode.clone(),
            _ => {
                return Err(invalid(
                    "flatshot.argument",
                    "FLATSHOT takes no payload (bare) or a FlatShot { mode } payload for \
                     REPLACE/EXPORT",
                ))
            }
        };
        self.flatshot_output = None;
        // INSERT/REPLACE write drawing state (Work-only); EXPORT only hands
        // bytes to the session's host write and is Viewer-legal like EXPORTPDF.
        if !matches!(mode, FlatShotMode::Export { .. }) && session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        if let FlatShotMode::Export { path } = &mode {
            if let Some(reason) = flatshot_path_reason(path) {
                return Err(CadError::InvalidInput(reason));
            }
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();

        // 1. Validate the whole selection before any clone/transaction: a
        //    mixed selection is refused as a whole (no silent skip).
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "flatshot.selection",
                "FLATSHOT needs a non-empty selection of 3D solids, surfaces or meshes",
            ));
        }
        let mut selected: Vec<EntityId> = Vec::new();
        for reference in &references {
            if reference.document != document_id {
                return Err(invalid(
                    "flatshot.foreign_document",
                    "the selection contains an object from another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "flatshot.not_addressable",
                    "FLATSHOT flattens whole top-level bodies, never block members or sub-elements",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "flatshot.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "flatshot.not_model_space",
                    format!("entity {} is not a model-space object", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Body3d(_) | SemanticGeometry::Mesh(_) => {}
                other => {
                    return Err(invalid(
                        "flatshot.unsupported_source",
                        format!(
                            "entity {} ({}) is {} and cannot be flattened; FLATSHOT accepts 3D \
                             bodies (solid/sheet/wire) and meshes only",
                            entity.id.0,
                            entity.object.type_key,
                            geometry_kind(other),
                        ),
                    ));
                }
            }
            if !selected.contains(&entity.id) {
                selected.push(entity.id);
            }
        }

        // 2. The current view direction is the live viewport camera's basis.
        let Some(basis) = self
            .workspace
            .viewports
            .get(&command.viewport)
            .and_then(|viewport| viewport.camera.view_basis().ok())
        else {
            return Err(invalid(
                "flatshot.view_unavailable",
                "FLATSHOT needs the live viewport camera's forward/right/up directions; the \
                 viewport is missing or its camera basis is degenerate",
            ));
        };
        let axes = ViewAxes::from_rows(
            [basis.right.x, basis.right.y, basis.right.z],
            [basis.up.x, basis.up.y, basis.up.z],
            [-basis.forward.x, -basis.forward.y, -basis.forward.z],
        );

        // 3. The shared bounded HLR pass + exact-curve classification over the
        //    selected entities only. Its budget/empty refusals are raised before
        //    any candidate mutation, so a refusal writes nothing.
        let flatten = flatten_sources(&drawing, &axes, &selected)?;
        let visible_count = flatten.visible.len();
        let hidden_count = flatten.hidden.len();
        let exact_count = flatten.exact;
        let source_count = selected.len();

        // 4. `EXPORT`: the same flattened members as a bounded ASCII DXF; the
        //    drawing is never modified and the session owns the file write.
        if let FlatShotMode::Export { path } = &mode {
            let dashed = effective_dashed(&drawing);
            let text = crate::app_flatshot_dxf::write_flatshot_dxf(
                &flatten.visible,
                &flatten.hidden,
                (
                    dashed.name.as_str(),
                    dashed.elements.as_slice(),
                    dashed.cycle,
                ),
            )?;
            let bytes = text.into_bytes();
            let byte_count = bytes.len();
            self.flatshot_output = Some(FlatShotOutput {
                path: path.clone(),
                bytes,
                visible: visible_count,
                hidden: hidden_count,
                exact: exact_count,
            });
            let mut diagnostics = vec![Diagnostic {
                object: None,
                code: "flatshot.exported".into(),
                message: format!(
                    "FLATSHOT EXPORT: flattened {source_count} selected 3D source(s) to a \
                     bounded ASCII DXF at '{path}' ({visible_count} visible + {hidden_count} \
                     hidden member(s), {exact_count} exact curve(s), {byte_count} bytes); the \
                     drawing was not modified; the session writes the file through the host \
                     named-file channel"
                ),
            }];
            push_exact_skipped(&mut diagnostics, flatten.exact_skipped);
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        let Some(base_point) = projected_centre(&flatten.visible, &flatten.hidden) else {
            return Err(invalid(
                "flatshot.empty",
                "the selected objects have no finite 2D projection to flatten",
            ));
        };

        // 5. Build the candidate. Every allocation/name decision happens before
        //    the single combined batch; a refused name leaves the document intact.
        let replace = matches!(mode, FlatShotMode::Replace);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let (visible_layer_name, hidden_layer_name) = unique_layer_names(&candidate)?;
        let block_name = unique_block_name(&candidate)?;
        let dashed = hidden_dashed_linetype(&mut candidate);
        let (linetype_changes, linetype_patches) = match &dashed.row {
            Some(row) => (
                vec![(row.id, Some(row.clone()))],
                vec![linetype_patch(row.id, None, Some(row.clone()))],
            ),
            None => (Vec::new(), Vec::new()),
        };
        let visible_layer = candidate.next_layer_id();
        let hidden_layer = LayerId(visible_layer.0 + 1);
        let visible_row = layer_row(
            visible_layer,
            visible_layer_name.clone(),
            LayerAttributes::default(),
        );
        let hidden_row = layer_row(
            hidden_layer,
            hidden_layer_name.clone(),
            hidden_layer_attributes(&dashed.name),
        );
        let block_id = candidate.allocate_block_id();
        let insert_order = candidate
            .model_space()
            .iter()
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);

        // Hidden members first (draw order 0..h), then visible members (h..h+v).
        let mut members: Vec<DbEntity> = Vec::with_capacity(hidden_count + visible_count);
        let mut patches: Vec<DrawingPatch> = Vec::with_capacity(hidden_count + visible_count + 1);
        let mut order: i64 = 0;
        for (type_key, geometry) in &flatten.hidden {
            let id = candidate.allocate_entity_id();
            let member = flat_block_member(
                id,
                block_id,
                hidden_layer,
                type_key.clone(),
                geometry.clone(),
                order,
            );
            order += 1;
            patches.push(drawing_patch(id, None, Some(member.clone())));
            members.push(member);
        }
        for (type_key, geometry) in &flatten.visible {
            let id = candidate.allocate_entity_id();
            let member = flat_block_member(
                id,
                block_id,
                visible_layer,
                type_key.clone(),
                geometry.clone(),
                order,
            );
            order += 1;
            patches.push(drawing_patch(id, None, Some(member.clone())));
            members.push(member);
        }

        // 6. The one model-space reference: base point == insertion point == the
        //    projected bounds centre, so the identity transform lands the block on
        //    its own projected footprint in the XY plane (z = 0).
        let reference_id = candidate.allocate_entity_id();
        let reference = DbEntity {
            object: DbObject {
                id: ObjectId(reference_id.0),
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: reference_id,
            layer: session.active_layer,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: block_id,
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            draw_order: insert_order,
        };
        patches.push(drawing_patch(reference_id, None, Some(reference.clone())));

        let member_ids: Vec<EntityId> = members.iter().map(|member| member.id).collect();
        let block_row = BlockRow {
            definition: BlockDefinition {
                id: block_id,
                entities: member_ids,
                dynamic_visibility: None,
            },
            metadata: Some(BlockMetadata {
                name: block_name.clone(),
                base_point,
            }),
        };
        let block_changes = vec![(block_id, Some(block_row.clone()))];
        let block_patches = vec![BlockPatch {
            id: block_id,
            before: None,
            after: Some(block_row),
        }];
        let layer_changes = vec![
            (visible_layer, Some(visible_row.clone())),
            (hidden_layer, Some(hidden_row.clone())),
        ];
        let layer_patches = vec![
            layer_patch(visible_layer, None, Some(visible_row)),
            layer_patch(hidden_layer, None, Some(hidden_row)),
        ];
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = members
            .iter()
            .cloned()
            .map(|member| (member.id, Some(member)))
            .collect();
        entity_changes.push((reference_id, Some(reference)));

        // `REPLACE`: delete the selected 3D sources in the same batch. Undo
        // patches restore each source row through the ordinary delete patch.
        if replace {
            for id in &selected {
                let Some(source) = drawing.entity(*id) else {
                    continue;
                };
                patches.push(drawing_patch(*id, Some(source.clone()), None));
                entity_changes.push((*id, None));
            }
        }

        // 7. One validated batch: block row, member rows, INSERT, layers (and the
        //    created DASHED row) and any deleted sources commit together as one
        //    revision / one undo step.
        let change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                "flatshot",
                transaction,
                &block_changes,
                entity_changes,
                &[],
                &layer_changes,
                &[],
                cad_db::StyleTableChanges::default(),
                &linetype_changes,
            )?;

        let record = DrawingUndoRecord {
            transaction,
            label: "flatshot".to_string(),
            patches,
            block_patches,
            layer_patches,
            layout_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            merge_key: None,
        };
        self.publish_candidate_with_linetypes(document_id, candidate, record, linetype_patches)?;

        // 8. The new reference becomes the selection; the bare form leaves the
        //    sources untouched, REPLACE has deleted them in the same batch.
        session.selection = SelectionSet::from_refs([SelectionRef {
            document: document_id,
            entity: reference_id,
            instance: InstancePath(Vec::new()),
            sub_element: None,
        }]);
        let command_label = if replace {
            "FLATSHOT REPLACE"
        } else {
            "FLATSHOT"
        };
        let member_label = if exact_count > 0 {
            format!("member(s), {exact_count} exact curve(s)")
        } else {
            "LINE member(s)".to_string()
        };
        let mut message = format!(
            "{command_label}: flattened {source_count} selected 3D source(s) into block \
             '{block_name}' ({visible_count} visible + {hidden_count} hidden {member_label}) on \
             layers {visible_layer_name}/{hidden_layer_name}; inserted reference {reference} at \
             the projected bounds centre ({x}, {y}, 0) (static, non-associative 2D block)",
            reference = reference_id.0,
            x = base_point.x,
            y = base_point.y,
        );
        if replace {
            message.push_str(&format!(
                "; deleted {source_count} source 3D object(s) in the same transaction"
            ));
        }
        let mut diagnostics = vec![Diagnostic {
            object: Some(ObjectId(reference_id.0)),
            code: if replace {
                "flatshot.replaced".into()
            } else {
                "flatshot.created".into()
            },
            message,
        }];
        push_exact_skipped(&mut diagnostics, flatten.exact_skipped);
        Ok(CommandOutcome {
            objects: vec![ObjectId(reference_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
