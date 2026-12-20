#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve the current selection to directly addressable entities of `layout_id`.
///
/// Model-space targets are refused by name (`{prefix}.model_space`): these two
/// commands scale **paper-space** objects relative to the sheet, so an entity on
/// the sheet is the only meaningful target.
pub(crate) fn paper_selection(
    drawing: &DrawingDatabase,
    session: &SessionState,
    command: &Command,
    layout_id: LayoutId,
    prefix: &str,
) -> CadResult<Vec<DbEntity>> {
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.needs_selection: {prefix} needs at least one selected paper-space entity"
        )));
    }
    let mut entities = Vec::with_capacity(references.len());
    let mut seen = std::collections::BTreeSet::new();
    for reference in &references {
        if reference.document != command.document {
            return Err(CadError::InvalidInput(format!(
                "{prefix}.not_addressable: target {} belongs to another document",
                reference.entity.0
            )));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(CadError::Unsupported(format!(
                "{prefix}.not_addressable: target {} is a block-instance member or sub-element; \
                 only directly addressable entities are supported",
                reference.entity.0
            )));
        }
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            CadError::InvalidInput(format!(
                "{prefix}.target_missing: target {} does not exist",
                reference.entity.0
            ))
        })?;
        match &entity.space {
            SpaceId::Paper(id) if *id == layout_id => {}
            SpaceId::Model => {
                return Err(CadError::Unsupported(format!(
                    "{prefix}.model_space: target {} is in model space; {prefix} scales \
                     paper-space objects of layout {} only",
                    entity.id.0, layout_id.0
                )))
            }
            other => {
                return Err(CadError::Unsupported(format!(
                    "{prefix}.not_addressable: target {} is not in layout {} ({other:?})",
                    entity.id.0, layout_id.0
                )))
            }
        }
        if seen.insert(entity.id) {
            entities.push(entity);
        }
    }
    Ok(entities)
}
/// Commit every planned entity rewrite in one transaction / one undo step.
pub(crate) fn commit_entity_updates(
    app: &mut Application,
    document_id: DocumentId,
    mut candidate: DrawingDatabase,
    planned: &[(DbEntity, DbEntity)],
    label: &str,
) -> CadResult<(Vec<ObjectId>, Arc<ChangeSet>)> {
    let transaction = next_transaction_id();
    let change_set = {
        let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
        for (_, after) in planned {
            staged.update_entity(after.clone())?;
        }
        staged.commit()?
    };
    let mut patches = Vec::with_capacity(planned.len());
    let mut objects = Vec::with_capacity(planned.len());
    for (before, _) in planned {
        let after = candidate.entity(before.id).cloned().ok_or_else(|| {
            CadError::Invariant(format!(
                "{label}: an updated entity vanished after the commit"
            ))
        })?;
        patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
        objects.push(ObjectId(before.id.0));
    }
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: label.into(),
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
    Ok((objects, Arc::new(change_set)))
}
/// The named no-op outcome: no transaction, no `ChangeSet`, no undo entry.
pub(crate) fn unchanged_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
/// The message of one refusal, without its `CadError` wrapper.
pub(crate) fn error_detail(error: CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => format!("{other:?}"),
    }
}
/// The `VPLAYER` operations this build models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VPlayerAction {
    Freeze,
    Thaw,
    Reset,
    RemoveOverrides,
}
impl VPlayerAction {
    /// Parse the typed operation word; anything else is a named refusal.
    pub(crate) fn parse(token: &str) -> CadResult<Self> {
        let token = token.trim();
        if token.eq_ignore_ascii_case("FREEZE") || token.eq_ignore_ascii_case("F") {
            Ok(Self::Freeze)
        } else if token.eq_ignore_ascii_case("THAW") || token.eq_ignore_ascii_case("T") {
            Ok(Self::Thaw)
        } else if token.eq_ignore_ascii_case("RESET") {
            Ok(Self::Reset)
        } else if token.eq_ignore_ascii_case("REMOVEOVERRIDES") {
            Ok(Self::RemoveOverrides)
        } else {
            Err(CadError::InvalidInput(format!(
                "vplayer.invalid_argument: {:?} is not a VPLAYER operation; this build supports \
                 `VPLAYER FREEZE|THAW|RESET <layer,...> [<viewport-index>]` and \
                 `VPLAYER REMOVEOVERRIDES [ALL|[<viewport-index>]]`",
                token
            )))
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Freeze => "FREEZE",
            Self::Thaw => "THAW",
            Self::Reset => "RESET",
            Self::RemoveOverrides => "REMOVEOVERRIDES",
        }
    }
}
impl Application {
    /// `VPLAYER FREEZE|THAW|RESET <layer,...> [<viewport-index>]`,
    /// `VPLAYER REMOVEOVERRIDES [ALL|[<viewport-index>]]`, or the bare report.
    ///
    /// The write lands in [`cad_db::PaperViewport::layer_overrides`] of **one**
    /// viewport (the explicit index, else the active viewport — see
    /// [`target_viewport_index`]) as one validated `set_layout_viewports` call:
    /// one revision, one `LayoutPatch`, one undo step. The global layer table is
    /// never touched, so this can never turn a layer off for the whole drawing.
    ///
    /// `FREEZE` stores `true`; `THAW` and `RESET` remove the override (the
    /// documented "not overridden in this viewport" state, never `false`, so a
    /// report can list exactly the frozen layers). `REMOVEOVERRIDES` clears every
    /// stored override of the active viewport, one explicit viewport index, or
    /// (`ALL`) every viewport of the active layout, as the same single layout
    /// patch.
    ///
    /// The bare form (`CommandPayload::None`) is the read-only report of the
    /// stored overrides, which is Viewer-legal.
    pub(crate) fn vplayer(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "vplayer")?;
        if matches!(command.payload, CommandPayload::None) {
            return self.vplayer_report(session, command, layout_id);
        }
        require_work(session)?;
        let tokens = argument_tokens(command, "VPLAYER")?;
        let Some((operation, rest)) = tokens.split_first() else {
            return Err(CadError::InvalidInput(
                "vplayer.invalid_argument: VPLAYER needs \
                 `FREEZE|THAW|RESET <layer,...> [<index>]` or `REMOVEOVERRIDES \
                 [ALL|[<index>]]` (or no argument at all for the read-only report)"
                    .into(),
            ));
        };
        let operation = VPlayerAction::parse(operation)?;
        let document_id = command.document;
        if operation == VPlayerAction::RemoveOverrides {
            let drawing = self.drawing(document_id)?.clone();
            return self.vplayer_remove_overrides(session, command, layout_id, drawing, rest);
        }
        if rest.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "vplayer.invalid_argument: VPLAYER {} needs at least one layer name",
                operation.word()
            )));
        }
        let drawing = self.drawing(document_id)?.clone();
        // The optional viewport index is either an explicit `[n]` token (always
        // an index, so a numeric *layer* name stays addressable) or a trailing
        // bare whole number that names no layer. Layer names are resolved
        // against the drawing first, so `FREEZE 2` freezes the layer named "2".
        let (layer_tokens, explicit) = split_viewport_index(&drawing, rest)?;
        if layer_tokens.is_empty() {
            return Err(CadError::InvalidInput(
                "vplayer.invalid_argument: VPLAYER needs at least one layer name before the \
                 viewport index"
                    .into(),
            ));
        }
        // Resolve every name first: an unknown or ambiguous name refuses before
        // anything mutates. Repeated names collapse to one override.
        let mut layers: Vec<(LayerId, String)> = Vec::with_capacity(layer_tokens.len());
        for name in layer_tokens {
            let id = resolve_vplayer_layer(&drawing, name)?;
            if layers.iter().any(|(known, _)| *known == id) {
                continue;
            }
            let canonical = drawing
                .layers()
                .find(|layer| layer.id == id)
                .map(|layer| layer.name.clone())
                .unwrap_or_else(|| name.clone());
            layers.push((id, canonical));
        }
        let mut viewports = layout_viewports(&drawing, layout_id)?;
        let index = target_viewport_index(session, layout_id, explicit, &viewports, "vplayer")?;
        let mut changed = false;
        {
            let viewport = &mut viewports[index];
            for (id, _) in &layers {
                match operation {
                    VPlayerAction::Freeze => {
                        if viewport.layer_overrides.get(id) != Some(&true) {
                            viewport.layer_overrides.insert(*id, true);
                            changed = true;
                        }
                    }
                    VPlayerAction::Thaw => {
                        if viewport.layer_overrides.remove(id).is_some() {
                            changed = true;
                        }
                    }
                    VPlayerAction::Reset => {
                        if viewport.layer_overrides.remove(id).is_some() {
                            changed = true;
                        }
                    }
                    VPlayerAction::RemoveOverrides => {
                        return Err(CadError::Invariant(
                            "VPLAYER: REMOVEOVERRIDES reached the layer-loop path".into(),
                        ))
                    }
                }
            }
        }
        if !changed {
            return Ok(unchanged_outcome(
                "vplayer.unchanged",
                format!(
                    "VPLAYER {}: viewport {index} of layout {} already stores the requested \
                     override(s); no transaction was opened",
                    operation.word(),
                    layout_id.0
                ),
            ));
        }
        let names = layers
            .iter()
            .map(|(_, name)| format!("{name:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let before = layout_row(&drawing, layout_id);
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set =
            candidate.set_layout_viewports(layout_id, viewports, transaction, "vplayer")?;
        let after = layout_row(&candidate, layout_id);
        self.publish_layout_record(
            document_id,
            candidate,
            transaction,
            "vplayer",
            vec![layout_patch(layout_id, before, after)],
        )?;
        let (code, verb) = match operation {
            VPlayerAction::Freeze => ("vplayer.frozen", "froze"),
            VPlayerAction::Thaw => ("vplayer.thawed", "thawed"),
            VPlayerAction::Reset => ("vplayer.reset", "reset"),
            VPlayerAction::RemoveOverrides => {
                return Err(CadError::Invariant(
                    "VPLAYER: REMOVEOVERRIDES reached the layer outcome path".into(),
                ))
            }
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: code.into(),
                message: format!(
                    "VPLAYER: {verb} layer(s) {names} in viewport {index} of layout {} \
                     (per-viewport state; the global layer table is unchanged)",
                    layout_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `VPLAYER REMOVEOVERRIDES [ALL|[<index>]]`: clear stored per-viewport
    /// layer overrides without touching the global layer table.
    ///
    /// With no argument the active viewport is targeted (the same rule as
    /// `FREEZE`/`THAW`/`RESET`), one index targets that viewport, and `ALL`
    /// clears every viewport of the active layout. A layout with no override to
    /// clear is `vplayer.unchanged` (no transaction, no revision, no undo).
    fn vplayer_remove_overrides(
        &mut self,
        session: &SessionState,
        command: &Command,
        layout_id: LayoutId,
        drawing: DrawingDatabase,
        rest: &[String],
    ) -> CadResult<CommandOutcome> {
        let mut viewports = layout_viewports(&drawing, layout_id)?;
        let target = parse_remove_overrides_target(rest)?;
        let indices: Vec<usize> = match target {
            RemoveOverridesTarget::Current => vec![target_viewport_index(
                session,
                layout_id,
                None,
                &viewports,
                "vplayer",
            )?],
            RemoveOverridesTarget::All => {
                if viewports.is_empty() {
                    return Err(CadError::Unsupported(format!(
                        "vplayer.no_viewport: layout {} has no viewport to operate on",
                        layout_id.0
                    )));
                }
                (0..viewports.len()).collect()
            }
            RemoveOverridesTarget::Index(index) => vec![target_viewport_index(
                session,
                layout_id,
                Some(index),
                &viewports,
                "vplayer",
            )?],
        };
        let scope = match target {
            RemoveOverridesTarget::Current => {
                format!("viewport {} of layout {}", indices[0], layout_id.0)
            }
            RemoveOverridesTarget::All => format!("every viewport of layout {}", layout_id.0),
            RemoveOverridesTarget::Index(index) => {
                format!("viewport {index} of layout {}", layout_id.0)
            }
        };
        let mut removed = 0usize;
        for index in &indices {
            removed += viewports[*index].layer_overrides.len();
            viewports[*index].layer_overrides.clear();
        }
        if removed == 0 {
            return Ok(unchanged_outcome(
                "vplayer.unchanged",
                format!(
                    "VPLAYER REMOVEOVERRIDES: {scope} has no layer overrides; no transaction was \
                     opened"
                ),
            ));
        }
        let before = layout_row(&drawing, layout_id);
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set =
            candidate.set_layout_viewports(layout_id, viewports, transaction, "vplayer")?;
        let after = layout_row(&candidate, layout_id);
        self.publish_layout_record(
            command.document,
            candidate,
            transaction,
            "vplayer",
            vec![layout_patch(layout_id, before, after)],
        )?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "vplayer.overrides_removed".into(),
                message: format!(
                    "VPLAYER: removed {removed} layer override(s) from {scope} (per-viewport \
                     state; the global layer table is unchanged)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The bare `VPLAYER` report: every viewport's stored layer overrides.
    fn vplayer_report(
        &self,
        session: &SessionState,
        command: &Command,
        layout_id: LayoutId,
    ) -> CadResult<CommandOutcome> {
        let drawing = self.drawing(command.document)?;
        let viewports = layout_viewports(drawing, layout_id)?;
        if viewports.is_empty() {
            return Ok(unchanged_outcome(
                "vplayer.report.empty",
                format!(
                    "VPLAYER: layout {} has no viewport, so there is no per-viewport layer state \
                     to report",
                    layout_id.0
                ),
            ));
        }
        let active = target_viewport_index(session, layout_id, None, &viewports, "vplayer")?;
        let mut diagnostics = Vec::new();
        for (index, viewport) in viewports.iter().enumerate() {
            let frozen: Vec<String> = drawing
                .layers()
                .filter(|layer| viewport.layer_overrides.get(&layer.id) == Some(&true))
                .map(|layer| layer.name.clone())
                .collect();
            diagnostics.push(Diagnostic {
                object: None,
                code: "vplayer.report".into(),
                message: if frozen.is_empty() {
                    format!(
                        "VPLAYER: viewport {index} of layout {} has no layer overrides",
                        layout_id.0
                    )
                } else {
                    format!(
                        "VPLAYER: viewport {index} of layout {} freezes: {}",
                        layout_id.0,
                        frozen.join(", ")
                    )
                },
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "vplayer.report.active".into(),
            message: format!(
                "VPLAYER: the active viewport of layout {} is index {active} (explicit index, \
                 else the VPMAX-maximized viewport, else 0)",
                layout_id.0
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
/// Split the optional `VPLAYER` viewport index off the layer tokens.
///
/// Two unambiguous spellings are accepted, and nothing else:
///
/// * a trailing `[n]` token — **always** the viewport index, so a layer whose
///   name is a number stays addressable (`FREEZE WALLS [2]`);
/// * a trailing bare whole number that resolves to **no** layer — the
///   convenience form (`FREEZE WALLS 2`). Because layer names are resolved
///   first, `FREEZE 2` freezes the layer named "2" and never viewport 2.
pub(crate) fn split_viewport_index<'a>(
    drawing: &DrawingDatabase,
    rest: &'a [String],
) -> CadResult<(&'a [String], Option<usize>)> {
    let Some((last, head)) = rest.split_last() else {
        return Ok((rest, None));
    };
    let trimmed = last.trim();
    if let Some(inner) = trimmed
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
    {
        if head.is_empty() {
            return Err(CadError::InvalidInput(
                "vplayer.invalid_argument: the viewport index needs at least one layer name \
                 before it"
                    .into(),
            ));
        }
        let index = inner.trim().parse::<usize>().map_err(|_| {
            CadError::InvalidInput(format!(
                "vplayer.invalid_viewport: {:?} is not a viewport index",
                inner.trim()
            ))
        })?;
        return Ok((head, Some(index)));
    }
    if head.is_empty() || name_is_a_layer(drawing, trimmed) {
        return Ok((rest, None));
    }
    match trimmed.parse::<usize>() {
        Ok(index) => Ok((head, Some(index))),
        Err(_) => Ok((rest, None)),
    }
}

/// Which viewports `VPLAYER REMOVEOVERRIDES` clears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RemoveOverridesTarget {
    /// The active viewport (explicit index, maximized viewport, else 0).
    Current,
    /// Every viewport of the active layout.
    All,
    /// One explicit zero-based viewport index.
    Index(usize),
}

/// Parse the `REMOVEOVERRIDES` target tokens.
///
/// No token targets the active viewport, `ALL` targets every viewport of the
/// active layout, and one whole number (bare or bracketed) targets that
/// zero-based viewport index. Unlike `FREEZE`/`THAW`/`RESET`, a numeric token
/// is always an index here because no layer name is accepted.
fn parse_remove_overrides_target(tokens: &[String]) -> CadResult<RemoveOverridesTarget> {
    match tokens {
        [] => Ok(RemoveOverridesTarget::Current),
        [token] => {
            let trimmed = token.trim();
            if trimmed.eq_ignore_ascii_case("ALL") {
                return Ok(RemoveOverridesTarget::All);
            }
            let inner = trimmed
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
                .map(str::trim)
                .unwrap_or(trimmed);
            let index = inner.parse::<usize>().map_err(|_| {
                CadError::InvalidInput(format!(
                    "vplayer.invalid_argument: VPLAYER REMOVEOVERRIDES accepts no argument (the \
                     active viewport), `ALL` (every viewport of the active layout) or one \
                     zero-based viewport index; nothing was changed: {:?}",
                    trimmed
                ))
            })?;
            Ok(RemoveOverridesTarget::Index(index))
        }
        _ => Err(CadError::InvalidInput(
            "vplayer.invalid_argument: VPLAYER REMOVEOVERRIDES accepts no argument (the active \
             viewport), `ALL` (every viewport of the active layout) or one zero-based viewport \
             index; nothing was changed"
                .into(),
        )),
    }
}
