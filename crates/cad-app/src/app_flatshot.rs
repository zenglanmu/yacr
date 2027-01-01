//! `FLATSHOT`: bounded 2D flattening of the selected 3D objects.
//!
//! `FLATSHOT` (payload-free, Work-only) projects the **current selection** of
//! top-level model-space 3D bodies (`SemanticGeometry::Body3d`, any
//! `BodyKind`: solid/sheet/wire) and meshes (`SemanticGeometry::Mesh`) into one
//! new static 2D block and inserts exactly one reference to it in model space:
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
//!   the source, so this is **not** an analytic B-rep HLR: curves are sampled
//!   by the display mesh/edge cache and the output is `LINE` segments only
//!   (no exact `ARC`/`CIRCLE` members). The pass runs synchronously with the
//!   existing fixed budgets (`MAX_HIDDEN_EDGES`/`MAX_HIDDEN_TRIANGLES`/
//!   `MAX_HIDDEN_PAIRS`/`MAX_HIDDEN_SEGMENTS`); an over-budget or empty
//!   projection is refused by name (`drawing.view_hlr_budget` /
//!   `drawing.view_empty`) before anything is written, never truncated.
//! * the block holds the hidden `LINE` members first (draw order `0..h`), then
//!   the visible ones. Hidden members live on a fresh `FLATSHOT_HIDDEN` layer
//!   whose linetype references the drawing's `DASHED` row (the existing row is
//!   reused ASCII case-insensitively with its own spelling/pattern; otherwise a
//!   deterministic `DASHED` row — dash `0.5`, gap `0.25`, cycle `0.75` — is
//!   created in the same transaction/undo step, exactly like `DRAWVIEW HIDDEN`).
//!   Visible members live on a fresh `FLATSHOT_VISIBLE` layer with the default
//!   attributes. Both names fall back to `_2`, `_3`, … when already present.
//! * every member is a model-space-flattened `LINE` (`z = 0`) whose XY are the
//!   view-plane coordinates of the projection. The block base point and the
//!   model-space `INSERT` placement are both the projected XY bounds centre of
//!   the visible + hidden lines, and the reference transform is the identity,
//!   so the block lands exactly on the projected source footprint in world XY
//!   (a later `INSERT` of the block puts that centre on the new insertion
//!   point). The block name is `FLATSHOT`, then `FLATSHOT_2`, … when taken
//!   (`flatshot.name_exhausted` after the 10 000-suffix bound).
//!
//! Refusals (all before any write, never a partial flatten), with their stable
//! codes: `flatshot.selection` (empty selection), `flatshot.foreign_document`,
//! `flatshot.not_addressable` (instance path or sub-element), `flatshot.missing`,
//! `flatshot.not_model_space`, `flatshot.unsupported_source` (any selected
//! entity that is not a `Body3d`/`Mesh` — a mixed selection refuses as a whole,
//! the unsupported entity is never skipped silently), `flatshot.view_unavailable`
//! and `flatshot.name_exhausted`. Budget/empty refusals come from the shared HLR
//! pass (`drawing.view_hlr_budget` / `drawing.view_empty`). A locked active layer
//! for the `INSERT` is refused by the database's own `layer.locked` chokepoint.
//! Viewer mode is refused by the command's Work-only authorization.
//!
//! The command writes the block row, its member rows, the `INSERT`, the two
//! layer rows and any created linetype row in **one** database batch, records
//! one undo step (with block, layer, entity and linetype patches) and leaves the
//! source objects untouched. The output is always **model space**: the block and
//! its reference land in `SpaceId::Model` regardless of the active space (a
//! sheet tab may stay active). Source *visibility* is not consulted: anything
//! explicitly selected is projected (layer-off/frozen or session-hidden state is
//! display state, not a geometry filter here). The command is static and
//! non-associative: a later model edit does not update the flattened block.
//! `REPLACE` (delete the sources and insert the copy) and `EXPORT` (write to a
//! file) are **not** implemented; the bare selector is the whole grammar, so
//! `FLATSHOT <anything>` never reaches the command layer (no
//! `ARGUMENT_SELECTORS` entry).

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_view_hlr::{
    hidden_dashed_linetype, hidden_layer_attributes, hidden_lines_with_axes, layer_row,
};
use crate::app_make2d::geom::ViewAxes;
use crate::app_utility::require_none_payload;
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

/// A `FLATSHOT` refusal: `InvalidInput` carrying its stable code.
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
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

/// The projected XY bounds centre of the visible + hidden output lines.
fn projected_centre(visible: &[SemanticGeometry], hidden: &[SemanticGeometry]) -> Option<Point3> {
    let mut min = [f64::INFINITY, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut any = false;
    for geometry in visible.iter().chain(hidden.iter()) {
        let SemanticGeometry::Line { start, end } = geometry else {
            continue;
        };
        for point in [start, end] {
            if point.x.is_finite() && point.y.is_finite() {
                min[0] = min[0].min(point.x);
                min[1] = min[1].min(point.y);
                max[0] = max[0].max(point.x);
                max[1] = max[1].max(point.y);
                any = true;
            }
        }
    }
    any.then(|| Point3 {
        x: 0.5 * (min[0] + max[0]),
        y: 0.5 * (min[1] + max[1]),
        z: 0.0,
    })
}

/// One block-member `LINE` row in the new block's local space.
fn flat_block_member(
    id: EntityId,
    block: BlockId,
    layer: LayerId,
    geometry: SemanticGeometry,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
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

impl Application {
    /// `FLATSHOT`: flatten the selected 3D bodies/meshes into one 2D block.
    pub(crate) fn flat_shot(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "FLATSHOT")?;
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
        //    `ViewAxes.direction` points from the model towards the viewer, so
        //    it is `-forward`; `u`/`v` are the camera right/up paper axes.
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

        // 3. The shared bounded HLR pass over the selected entities only. Its
        //    budget/empty refusals (`drawing.view_hlr_budget`/`drawing.view_empty`)
        //    are raised before any candidate mutation, so a refusal writes nothing.
        let lines =
            hidden_lines_with_axes(&drawing, &axes, |entity| selected.contains(&entity.id))?;
        let visible_count = lines.visible.len();
        let hidden_count = lines.hidden.len();
        let Some(base_point) = projected_centre(&lines.visible, &lines.hidden) else {
            return Err(invalid(
                "flatshot.empty",
                "the selected objects have no finite 2D projection to flatten",
            ));
        };

        // 4. Build the candidate. Every allocation/name decision happens before
        //    the single combined batch; a refused name leaves the document intact.
        let mut candidate = drawing;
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

        // Hidden members first (draw order 0..h), then visible members (h..h+v):
        // the stored member list is exactly this batch's draw-order sequence.
        let mut members: Vec<DbEntity> = Vec::with_capacity(hidden_count + visible_count);
        let mut patches: Vec<DrawingPatch> = Vec::with_capacity(hidden_count + visible_count + 1);
        let mut order: i64 = 0;
        for geometry in &lines.hidden {
            let id = candidate.allocate_entity_id();
            let member = flat_block_member(id, block_id, hidden_layer, geometry.clone(), order);
            order += 1;
            patches.push(drawing_patch(id, None, Some(member.clone())));
            members.push(member);
        }
        for geometry in &lines.visible {
            let id = candidate.allocate_entity_id();
            let member = flat_block_member(id, block_id, visible_layer, geometry.clone(), order);
            order += 1;
            patches.push(drawing_patch(id, None, Some(member.clone())));
            members.push(member);
        }

        // 5. The one model-space reference: base point == insertion point == the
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

        // 6. One validated batch: block row, member rows, INSERT, layers (and the
        //    created DASHED row) commit together as one revision / one undo step.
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

        // 7. The new reference becomes the selection; the sources are untouched.
        session.selection = SelectionSet::from_refs([SelectionRef {
            document: document_id,
            entity: reference_id,
            instance: InstancePath(Vec::new()),
            sub_element: None,
        }]);
        let source_count = selected.len();
        Ok(CommandOutcome {
            objects: vec![ObjectId(reference_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(reference_id.0)),
                code: "flatshot.created".into(),
                message: format!(
                    "FLATSHOT: flattened {source_count} selected 3D source(s) into block \
                     '{block_name}' ({visible_count} visible + {hidden_count} hidden LINE \
                     member(s)) on layers {visible_layer_name}/{hidden_layer_name}; inserted \
                     reference {reference} at the projected bounds centre ({x}, {y}, 0) \
                     (static, non-associative 2D block)",
                    reference = reference_id.0,
                    x = base_point.x,
                    y = base_point.y,
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
