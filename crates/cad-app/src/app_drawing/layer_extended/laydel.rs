#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `LAYDEL` / `-LAYDEL`: delete the selection's layers and everything on them.
    ///
    /// The source layers are the distinct layers of the selection, which names a
    /// layer through a **top-level** object in model space *or* a paper-space
    /// layout (see [`laydel_layer_of`]). A layer is referenced by **one** table
    /// here — `cad-db` stores model-space entities, every paper-space layout's
    /// entities and every block definition's members in the same `entities` map —
    /// so deleting by layer covers all three spaces and `delete_layer` afterwards
    /// sees no reference. The other stored reference to a layer row is a paper
    /// viewport's per-layer override map (`VPLAYER`/`LAYVPI`); those keys are
    /// pruned in the same transaction so no override outlives its layer.
    ///
    /// Entities, the pruned viewport rows and the layer rows are all staged on
    /// **one** candidate with **one** transaction and one undo record (entity
    /// patches with the display state a delete prunes, one layout patch per pruned
    /// layout, one layer patch per deleted row), so one undo restores all of it.
    /// A delete the database refuses (a locked layer's entities: `layer.locked`)
    /// publishes nothing, so a failure never becomes a silent success. The active
    /// layer (`laydel.current_layer`), the default layer `0`
    /// (`laydel.default_layer`) and an empty selection are refused.
    pub(crate) fn laydel(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        ensure_no_payload(command, "laydel", "LAYDEL")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        // A top-level drawing-space object names a layer (model or paper space).
        let mut sources: Vec<LayerId> = Vec::new();
        for reference in session.selection.refs() {
            let layer = laydel_layer_of(drawing.as_ref(), command, reference)?;
            if !sources.contains(&layer) {
                sources.push(layer);
            }
        }
        if sources.is_empty() {
            return Err(invalid(
                "laydel",
                "selection",
                "LAYDEL needs at least one selected object in model space or a paper-space layout",
            ));
        }

        let active_layer = session.active_layer;
        if sources.contains(&active_layer) {
            let name = drawing
                .layer(active_layer)
                .map(|row| row.name.as_str())
                .unwrap_or("<unknown>");
            return Err(invalid(
                "laydel",
                "current_layer",
                format!(
                    "layer '{name}' is the current layer and cannot be deleted; switch the \
                     current layer first"
                ),
            ));
        }
        for source in &sources {
            let row = drawing.layer(*source).ok_or_else(|| {
                invalid(
                    "laydel",
                    "unknown_layer",
                    format!("layer {} does not exist in this drawing", source.0),
                )
            })?;
            if row.name == DEFAULT_LAYER_NAME {
                return Err(invalid(
                    "laydel",
                    "default_layer",
                    format!(
                        "layer '{}' is the drawing's default layer and cannot be deleted",
                        DEFAULT_LAYER_NAME
                    ),
                ));
            }
        }
        let entity_rows: Vec<DbEntity> = drawing
            .entities()
            .filter(|entity| sources.contains(&entity.layer))
            .cloned()
            .collect();
        let display_states: Vec<_> = entity_rows
            .iter()
            .map(|entity| drawing.entity_display_state(entity.id))
            .collect();
        let before_revision = drawing.revision();
        let transaction = next_transaction_id();
        // All halves share one candidate, one transaction and one undo record;
        // nothing is published until the layer rows are deleted below.
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("delete layer entities", transaction)?;
            for entity in &entity_rows {
                staged.delete_entity(entity.id)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(entity_rows.len());
        for (entity, state) in entity_rows.into_iter().zip(display_states) {
            patches.push(drawing_patch_deleted(entity.id, entity, state));
        }
        let entity_count = patches.len();
        let layout_patches = prune_views(drawing.as_ref(), &mut candidate, &sources, transaction)?;
        let mut layer_patches = Vec::with_capacity(sources.len());
        for source in &sources {
            let before = layer_row(drawing.as_ref(), *source);
            candidate.delete_layer(*source, transaction, "delete layer")?;
            layer_patches.push(cad_history::layer_patch(*source, before, None));
        }
        for source in &sources {
            session.layer_overrides.remove(*source);
        }
        let after_revision = candidate.revision();
        // Entity deletes + viewport prune + layer deletes in one revision span:
        // union every half's dirty scope.
        let mut scope: ChangeScope = change_set.scope.clone();
        scope.table(TableKind::Layers);
        if !layout_patches.is_empty() {
            scope.table(TableKind::Layouts);
        }
        let combined = ChangeSet {
            database: candidate.id(),
            before: before_revision,
            after: after_revision,
            transaction,
            reason: "laydel".to_string(),
            changes: change_set.changes.clone(),
            scope,
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "laydel".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches,
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
        )?;
        // The deleted entities must not stay in the session selection.
        self.reconcile_selection(session);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(combined)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "laydel.applied".into(),
                message: format!(
                    "LAYDEL: deleted {entity_count} entities (model space, paper space and block \
                     definitions) and {} layer(s) in one transaction / one undo step",
                    sources.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `LAYWALK <name>[,<name>...]`: show only the named layers plus the active layer.
    ///
    /// Each entry is either a layer **name** (exact first, then a unique
    /// case-insensitive match) or a layer-name **filter** — the same anchored
    /// `*`/`?`, case-insensitive AutoCAD wildcard `-LAYER ? <pattern>` uses. A
    /// filter matching no layer refuses the whole command
    /// (`layers.walk.unknown_filter`), so a typo never silently walks nothing.
    ///
    /// Overrides only: the drawing layer table, its revision and `cad-history` are
    /// untouched. The hides go through the same validated atomic batch as `LAYISO`
    /// (`hide_layers_atomically`), so a refusal changes nothing. `LAYUNISO` /
    /// `RESTORELAYERS` clears the result, exactly as it clears an isolation.
    pub(crate) fn laywalk(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::LayerWalk(names) = &command.payload else {
            return Err(invalid(
                "layers.walk",
                "needs_argument",
                "LAYWALK needs one or more layer names separated by commas",
            ));
        };
        if names.is_empty() {
            return Err(invalid(
                "layers.walk",
                "needs_argument",
                "LAYWALK needs at least one layer name",
            ));
        }
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        let mut keep: BTreeSet<LayerId> = BTreeSet::new();
        keep.insert(session.active_layer);
        let mut filters = 0usize;
        for name in names {
            let entry = name.trim();
            if entry.is_empty() {
                return Err(invalid(
                    "layers.walk",
                    "needs_argument",
                    "LAYWALK entries must not be empty",
                ));
            }
            if entry.contains('*') || entry.contains('?') {
                filters += 1;
                let matched: Vec<LayerId> = drawing
                    .layers()
                    .filter(|layer| {
                        crate::app_extended_w10_layer::layer_name_matches(entry, &layer.name)
                    })
                    .map(|layer| layer.id)
                    .collect();
                if matched.is_empty() {
                    return Err(invalid(
                        "layers.walk",
                        "unknown_filter",
                        format!("no drawing layer name matches the filter '{entry}'"),
                    ));
                }
                keep.extend(matched);
                continue;
            }
            let id = resolve_layer(drawing.as_ref(), entry).map_err(|error| {
                invalid(
                    "layers.walk",
                    "unknown_layer",
                    format!("cannot resolve layer '{entry}': {error}"),
                )
            })?;
            keep.insert(id);
        }
        let hide: Vec<LayerId> = drawing
            .layers()
            .filter(|layer| !keep.contains(&layer.id))
            .map(|layer| layer.id)
            .collect();
        if hide.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "layers.walk.noop".into(),
                    message: "LAYWALK: every layer is already in the keep-set; no override written"
                        .into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut outcome = self.hide_layers_atomically(session, document_id, &hide)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "layers.walk.applied".into(),
            message: format!(
                "LAYWALK: {} name(s)/filter(s) plus the current layer {} kept visible, {} hidden \
                 (session overrides only; LAYUNISO/RESTORELAYERS clears it)",
                names.len(),
                session.active_layer.0,
                hide.len()
            ),
        });
        if filters > 0 {
            outcome.diagnostics.push(Diagnostic {
                object: None,
                code: "layers.walk.filters".into(),
                message: format!(
                    "LAYWALK: {filters} wildcard filter(s) expanded to {} kept layer(s)",
                    keep.len()
                ),
            });
        }
        Ok(outcome)
    }
}
/// `LAYDEL`'s selection rule: one top-level **drawing-space** object (model space
/// or any paper-space layout — the delete covers every space) names one layer;
/// block-instance members, sub-elements and block-definition members are refused
/// by name (`laydel.block_space`).
pub(crate) fn laydel_layer_of(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
) -> CadResult<LayerId> {
    let id = reference.entity.0;
    let blocked = format!(
        "entity {id} is a block-instance member, a sub-element or a block-definition member; \
         LAYDEL needs a top-level object in model space or a paper-space layout"
    );
    if reference.document != command.document {
        return Err(invalid(
            "laydel",
            "not_addressable",
            format!("the selected ref for entity {id} belongs to another document"),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(invalid("laydel", "block_space", &blocked));
    }
    match drawing.entity(reference.entity) {
        None => Err(invalid(
            "laydel",
            "not_addressable",
            format!("entity {id} does not exist in this drawing"),
        )),
        Some(entity) if matches!(entity.space, SpaceId::Model | SpaceId::Paper(_)) => {
            Ok(entity.layer)
        }
        Some(_) => Err(invalid("laydel", "block_space", &blocked)),
    }
}
/// Prune every deleted source layer from each layout viewport's `layer_overrides`
/// map, staging the rewritten layouts on `candidate` as layout patches of its one
/// undo step so **no override outlives its layer**.
pub(crate) fn prune_views(
    drawing: &DrawingDatabase,
    candidate: &mut DrawingDatabase,
    sources: &[LayerId],
    transaction: TransactionId,
) -> CadResult<Vec<cad_db::LayoutPatch>> {
    let mut patches = Vec::new();
    for layout in drawing.layouts() {
        let mut viewports = layout.viewports.clone();
        let mut pruned = false;
        for viewport in &mut viewports {
            for source in sources {
                pruned |= viewport.layer_overrides.remove(source).is_some();
            }
        }
        if pruned {
            let before = layout_row(drawing, layout.id);
            candidate.set_layout_viewports(layout.id, viewports, transaction, "prune overrides")?;
            let after = layout_row(candidate, layout.id);
            patches.push(cad_history::layout_patch(layout.id, before, after));
        }
    }
    Ok(patches)
}
