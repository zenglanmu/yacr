
/// `BATTMAN APPLY <block>`: apply the block's attribute definition changes to
/// every existing reference (the manager's Apply action).
///
/// The propagation rules are the same explicit reconciliation `ATTSYNC` uses
/// (ADR-0055 D3): every referencing `INSERT` is rewritten in one transaction,
/// a stored value is preserved, a missing tag is materialized from the
/// definition, a constant takes the definition's default, a `locked_position`
/// placement is kept, prompt/default/mode/text updates reach the reference and
/// a stale value with no current definition is dropped and reported. Unlike
/// `ATTSYNC`, this command is the manager's Apply action; the session's
/// "Apply changes to existing references" switch decides whether the shell
/// admits it (see `cad-ui-core`), while `ATTSYNC` always propagates.
pub(super) fn apply(app: &mut Application, command: &Command) -> CadResult<CommandOutcome> {
    let CommandPayload::Attribute(AttributeCommand::ManagerApply(payload)) = &command.payload
    else {
        return Err(refusal(
            "manager_apply_payload",
            "BATTMAN APPLY needs a typed attribute manager apply",
        ));
    };
    let (_, candidate) = drawing_of(app, command)?;
    let block = resolve_block(&candidate, &payload.block)?;
    let definitions = definitions(&candidate, block)?;
    let layers: Vec<LayerId> = definitions
        .iter()
        .map(|(id, _)| {
            candidate
                .entity(*id)
                .map(|entity| entity.layer)
                .unwrap_or(LayerId(0))
        })
        .collect();
    let reference_ids = references(&candidate, block);
    let mut before = Vec::new();
    let mut changed = Vec::new();
    let mut unmatched = 0usize;
    for id in reference_ids {
        let Some(entity) = candidate.entity(id).cloned() else {
            continue;
        };
        let SemanticGeometry::Insert {
            block: referenced,
            transform,
            attributes,
        } = entity.geometry.clone()
        else {
            continue;
        };
        if referenced != block {
            continue;
        }
        let known: Vec<&AttributeDefinition> = definitions
            .iter()
            .map(|(_, definition)| definition)
            .collect();
        unmatched += attributes
            .iter()
            .filter(|value| {
                !known
                    .iter()
                    .any(|definition| tags_equal(&definition.tag, &value.tag))
            })
            .count();
        let next = sync_values(&definitions, &layers, &attributes);
        if next == attributes {
            continue;
        }
        let mut after = entity.clone();
        after.geometry = SemanticGeometry::Insert {
            block: referenced,
            transform,
            attributes: next,
        };
        before.push((id, Some(entity)));
        changed.push((id, Some(after)));
    }
    if changed.is_empty() {
        return Ok(unchanged(format!(
            "BATTMAN APPLY: block '{}' has {} definition(s) and every existing reference \
             already matches; nothing was written",
            sync::block_name(&candidate, block),
            definitions.len()
        )));
    }
    let written = changed.len();
    let mut diagnostics = vec![Diagnostic {
        object: None,
        code: "battman.apply.changed".into(),
        message: format!(
            "BATTMAN APPLY: applied {} attribute definition(s) of block '{}' to {written} \
             existing reference(s); stored values preserved; one transaction, one undo step",
            definitions.len(),
            sync::block_name(&candidate, block)
        ),
    }];
    if unmatched > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "battman.apply.unmatched_value".into(),
            message: format!(
                "BATTMAN APPLY: dropped {unmatched} stored value(s) whose tag no current \
                 definition declares, so no reference retains a stale value"
            ),
        });
    }
    commit_attribute_write(
        app,
        command,
        candidate,
        "apply attribute changes",
        Vec::new(),
        Vec::new(),
        changed,
        before,
        diagnostics,
    )
}
