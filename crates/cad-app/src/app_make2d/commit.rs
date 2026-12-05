//! Publish one finished `MAKE2D` product.
//!
//! This is the only place that writes layers and rows. It re-reads the current
//! drawing, refuses a result computed from another scene identity, then adds the
//! visible/hidden/section rows and the three layer rows in one transaction and
//! one undo record — exactly the synchronous command's write path.

use cad_db::{DbEntity, DbObject, Layer, LayerAttributes, LayerRow};
use cad_domain::{
    CadError, CadResult, EntityId, LayerId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_history::{drawing_patch, layer_patch, DrawingPatch, DrawingUndoRecord};

use crate::app_drawing::next_transaction_id;
use crate::*;

use super::{Make2DPlan, Make2DProduct};

/// What one committed job wrote; the host uses it for its completion status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Make2DCommit {
    pub(crate) visible: usize,
    pub(crate) hidden: usize,
    pub(crate) section: usize,
}

fn layer_name(drawing: &cad_db::DrawingDatabase, base: &str) -> String {
    if !drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case(base))
    {
        return base.to_string();
    }
    for index in 2.. {
        let candidate = format!("{base}_{index}");
        if !drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
    }
    unreachable!("the numeric layer suffix search is unbounded")
}

fn layer_row(id: LayerId, name: String) -> LayerRow {
    LayerRow {
        layer: Layer {
            id,
            name,
            visible: true,
        },
        attributes: LayerAttributes::default(),
    }
}

fn polyline_entity(id: EntityId, layer: LayerId, points: &[Point3], order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: points.to_vec(),
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        draw_order: order,
    }
}

pub(crate) fn commit(
    application: &mut Application,
    plan: &Make2DPlan,
    product: &Make2DProduct,
) -> CadResult<Make2DCommit> {
    let current = application.drawing(plan.document)?;
    // The worker read a frozen snapshot. Any edit (including another command's
    // commit) since then makes this product describe a drawing that no longer
    // exists; write nothing rather than mix two scenes.
    if current.scene_identity() != plan.scene {
        return Err(CadError::StaleResult);
    }
    let mut candidate = current.clone();

    let visible_name = layer_name(&candidate, "MAKE2D_VISIBLE");
    let visible_layer = candidate.next_layer_id();
    let mut layer_rows: Vec<(LayerId, Option<LayerRow>)> =
        vec![(visible_layer, Some(layer_row(visible_layer, visible_name)))];
    let mut layer_patches = Vec::new();
    let mut next_layer = LayerId(visible_layer.0 + 1);
    let hidden_layer = if !product.hidden.is_empty() {
        let name = layer_name(&candidate, "MAKE2D_HIDDEN");
        let row = layer_row(next_layer, name);
        layer_patches.push(layer_patch(next_layer, None, Some(row.clone())));
        layer_rows.push((next_layer, Some(row)));
        let layer = next_layer;
        next_layer = LayerId(next_layer.0 + 1);
        Some(layer)
    } else {
        None
    };
    let section_layer = if !product.section.is_empty() {
        let name = layer_name(&candidate, "MAKE2D_SECTION");
        let row = layer_row(next_layer, name);
        layer_patches.push(layer_patch(next_layer, None, Some(row.clone())));
        layer_rows.push((next_layer, Some(row)));
        Some(next_layer)
    } else {
        None
    };

    let mut patches: Vec<DrawingPatch> = Vec::new();
    let mut entities: Vec<DbEntity> = Vec::new();
    for (index, points) in product.visible.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        let entity = polyline_entity(id, visible_layer, points, 1000 + index as i64);
        patches.push(drawing_patch(id, None, Some(entity.clone())));
        entities.push(entity);
    }
    if let Some(layer) = hidden_layer {
        for (index, points) in product.hidden.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            let entity = polyline_entity(id, layer, points, 900 + index as i64);
            patches.push(drawing_patch(id, None, Some(entity.clone())));
            entities.push(entity);
        }
    }
    if let Some(layer) = section_layer {
        for (index, points) in product.section.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            let entity = polyline_entity(id, layer, points, 1100 + index as i64);
            patches.push(drawing_patch(id, None, Some(entity.clone())));
            entities.push(entity);
        }
    }
    if let Some((_, Some(row))) = layer_rows.first() {
        layer_patches.insert(0, layer_patch(visible_layer, None, Some(row.clone())));
    }
    let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
        .iter()
        .map(|entity| (entity.id, Some(entity.clone())))
        .collect();
    let transaction = next_transaction_id();
    let mut change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
        "make2d",
        transaction,
        &[],
        entity_changes,
        &[],
        &layer_rows,
        &[],
    )?;
    change_set.scope.header();
    application.publish_candidate(
        plan.document,
        candidate,
        DrawingUndoRecord {
            transaction,
            label: "make2d".into(),
            patches,
            block_patches: Vec::new(),
            layer_patches,
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            layout_patches: Vec::new(),
            merge_key: None,
        },
    )?;
    Ok(Make2DCommit {
        visible: product.visible.len(),
        hidden: product.hidden.len(),
        section: product.section.len(),
    })
}
