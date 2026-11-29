#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `HATCHGENERATEBOUNDARY`: one closed polyline per loop of every selected
    /// hatch, in one transaction.
    ///
    /// The selection is the whole input (`CommandPayload::None`). Every ref must
    /// be a directly addressable `SemanticGeometry::Hatch` in **model space or a
    /// paper layout**; a block-definition member, a sub-element, a missing ref or
    /// another document's ref is refused by name before a write. Each loop is
    /// mapped from the hatch's own OCS 2D frame through [`HatchPlane::to_world`]
    /// — the same arbitrary-axis projection the fill/display uses — and stored as
    /// an `AcDbPolyline` with the loop's bulges and the closed flag. A repeated
    /// last point is dropped (with the degenerate closing bulge when the source
    /// carried one) before the world mapping.
    ///
    /// The boundary polylines inherit the source hatch's layer **and space** (a
    /// paper-layout hatch produces paper-layout boundaries through the same
    /// `insert_entity` path layouts already use), and the draw order is the next
    /// one in that space's own sequence. They are a snapshot, not an associative
    /// boundary: editing the hatch afterwards does not update them, and
    /// associativity remains a global (run-wide) declaration rather than a
    /// per-object record.
    pub(crate) fn hatch_generate_boundary(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(refusal(
                "hatchgenerateboundary.payload",
                "HATCHGENERATEBOUNDARY takes no payload; the selection is the input",
            ));
        }
        let refs = session.selection.refs();
        if refs.is_empty() {
            return Err(refusal(
                "hatchgenerateboundary.selection",
                "HATCHGENERATEBOUNDARY needs at least one selected hatch",
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        // 1. Classify every ref (and every loop) before allocating an id.
        let mut planned: Vec<(LayerId, SpaceId, SemanticGeometry)> = Vec::new();
        let mut hatch_count = 0usize;
        for reference in refs {
            if reference.document != document_id {
                return Err(not_addressable(
                    reference.entity,
                    "it belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(not_addressable(
                    reference.entity,
                    "it is referenced through a block instance or a sub-element",
                ));
            }
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                not_addressable(reference.entity, "it does not exist in this drawing")
            })?;
            match &source.space {
                SpaceId::Model | SpaceId::Paper(_) => {}
                SpaceId::Block(_) => {
                    return Err(not_addressable(
                        reference.entity,
                        "it is inside a block definition; the boundary is written for model \
                         space or a paper layout only",
                    ))
                }
            }
            let SemanticGeometry::Hatch(hatch) = &source.geometry else {
                return Err(refusal(
                    "hatchgenerateboundary.not_hatch",
                    format!(
                        "entity {} is {}, not a hatch",
                        reference.entity.0,
                        geometry_kind(&source.geometry)
                    ),
                ));
            };
            hatch_count += 1;
            let plane = hatch.plane();
            for loop_ in hatch.loops() {
                let geometry = boundary_polyline(loop_, plane, reference.entity)?;
                planned.push((source.layer, source.space.clone(), geometry));
            }
        }
        if planned.is_empty() {
            return Err(refusal(
                "hatchgenerateboundary.empty",
                "the selected hatch(es) store no boundary loops",
            ));
        }
        let loop_count = planned.len();

        // 2. One draw-order run after the highest row **of the same space**,
        //    exactly like the shared create funnel groups model/layout/block
        //    sequences (a new paper boundary does not inherit a model order).
        let mut next_orders: std::collections::BTreeMap<DrawOrderScope, i64> =
            std::collections::BTreeMap::new();
        for entity in drawing.entities() {
            let scope = DrawOrderScope::of(&entity.space);
            let entry = next_orders.entry(scope).or_insert(0);
            *entry = (*entry).max(entity.draw_order.saturating_add(1));
        }
        let mut entities = Vec::with_capacity(planned.len());
        for (layer, space, geometry) in planned.into_iter() {
            let entity_id = drawing.allocate_entity_id();
            let scope = DrawOrderScope::of(&space);
            let order = next_orders.entry(scope).or_insert(0);
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(entity_id.0),
                    type_key: class_name(&geometry).to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: entity_id,
                layer,
                space,
                geometry,
                draw_order: *order,
            });
            *order = order.saturating_add(1);
        }

        // 3. One transaction / one undo step; the hatches themselves are untouched.
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged =
                drawing.begin_drawing_transaction("hatch generate boundary", transaction)?;
            for entity in &entities {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "hatch generate boundary".into(),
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

        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "hatchgenerateboundary.applied".into(),
                message: format!(
                    "HATCHGENERATEBOUNDARY: created {loop_count} boundary polyline(s) from \
                     {hatch_count} hatch(es)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `HATCHTOBACK`: put every hatch behind all other objects **of its own
    /// draw-order scope** by rewriting their stored `draw_order` in one
    /// transaction / one undo step.
    ///
    /// A scope is everything that shares one draw-order sequence: model space,
    /// one paper layout, or one block definition (`SpaceId`, the same field every
    /// consumer of `DbEntity::draw_order` already groups by — no second ordering
    /// mechanism). Each scope is planned independently: the hatches in it keep
    /// their relative order and receive the contiguous block
    /// `min_non_hatch_order - n ..= min_non_hatch_order - 1`. A scope with no
    /// hatch, or whose hatches are already strictly below its lowest non-hatch
    /// order, is reported and left alone (a no-op, never an error). The
    /// arithmetic is checked per scope, so an `i64` underflow is the explicit
    /// `hatchtoback.order_exhausted` refusal for the whole run — every scope is
    /// planned before anything is staged, so a refusal writes nothing.
    ///
    /// Nothing at all is staged when no scope has a hatch (`hatchtoback.none`) or
    /// when every hatch is already behind (`hatchtoback.unchanged`); the
    /// diagnostic lists what happened per space/block either way.
    pub(crate) fn hatch_to_back(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(refusal(
                "hatchtoback.payload",
                "HATCHTOBACK takes no payload and no selection",
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        // 1. Group every row by the draw-order sequence it belongs to, then plan
        //    every scope before staging anything (a refusal writes nothing).
        let mut scopes: std::collections::BTreeMap<DrawOrderScope, Vec<DbEntity>> =
            std::collections::BTreeMap::new();
        for entity in drawing.entities() {
            scopes
                .entry(DrawOrderScope::of(&entity.space))
                .or_default()
                .push(entity.clone());
        }
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        let mut reports: Vec<ScopeReport> = Vec::new();
        for (scope, rows) in scopes {
            let plan = plan_scope_behind(&rows)?;
            let hatches = rows.iter().filter(|row| is_hatch(row)).count();
            reports.push(ScopeReport {
                label: scope.label(drawing),
                hatches,
                moved: plan.len(),
            });
            planned.extend(plan);
        }
        if reports.iter().all(|report| report.hatches == 0) {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "hatchtoback.none".into(),
                    message: "HATCHTOBACK: no hatches in the drawing".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(&reports));
        }

        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("hatch to back", transaction)?;
            for (_, after) in &planned {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let ids: Vec<ObjectId> = planned
            .iter()
            .map(|(before, _)| ObjectId(before.id.0))
            .collect();
        let moved = ids.len();
        let patches: Vec<DrawingPatch> = planned
            .into_iter()
            .map(|(before, after)| drawing_patch(before.id, Some(before), Some(after)))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "hatch to back".into(),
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

        Ok(CommandOutcome {
            objects: ids,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "hatchtoback.applied".into(),
                message: format!(
                    "HATCHTOBACK: moved {moved} hatch(es) behind every other object — {}",
                    describe(&reports)
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// One draw-order scope: a `SpaceId` without its `Ord`/`Hash` (the domain enum
/// has neither), so the scopes iterate in a stable model → layout → block order.
///
/// `CDORDER` reuses this same scope model, so "a draw-order sequence" is one
/// definition for every colour/draw-order command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DrawOrderScope {
    Model,
    Paper(LayoutId),
    Block(BlockId),
}
impl DrawOrderScope {
    pub(crate) fn of(space: &SpaceId) -> Self {
        match space {
            SpaceId::Model => DrawOrderScope::Model,
            SpaceId::Paper(layout) => DrawOrderScope::Paper(*layout),
            SpaceId::Block(block) => DrawOrderScope::Block(*block),
        }
    }

    /// The report label: the space's own name where the drawing has one.
    pub(crate) fn label(self, drawing: &DrawingDatabase) -> String {
        match self {
            DrawOrderScope::Model => "model space".into(),
            DrawOrderScope::Paper(layout) => match drawing.layout(layout) {
                Some(row) if !row.name.trim().is_empty() => format!("layout '{}'", row.name),
                _ => format!("layout #{}", layout.0),
            },
            DrawOrderScope::Block(block) => match drawing.block_name(block) {
                Some(name) if !name.trim().is_empty() => format!("block '{name}'"),
                _ => format!("block #{}", block.0),
            },
        }
    }
}
/// What one scope did, for the run's single diagnostic.
pub(crate) struct ScopeReport {
    label: String,
    hatches: usize,
    moved: usize,
}
pub(crate) fn describe(reports: &[ScopeReport]) -> String {
    let parts: Vec<String> = reports
        .iter()
        .map(|report| {
            if report.hatches == 0 {
                format!("{}: no hatch", report.label)
            } else if report.moved == 0 {
                format!(
                    "{}: {} hatch(es) already behind",
                    report.label, report.hatches
                )
            } else {
                format!("{}: {} moved", report.label, report.moved)
            }
        })
        .collect();
    parts.join("; ")
}
pub(crate) fn is_hatch(entity: &DbEntity) -> bool {
    matches!(entity.geometry, SemanticGeometry::Hatch(_))
}
