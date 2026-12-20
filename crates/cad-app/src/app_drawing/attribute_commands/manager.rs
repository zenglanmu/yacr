//! `BATTMAN EDIT`, `BATTMAN REMOVE` and `BATTMAN APPLY`: the Block Attribute
//! Manager's definition-level writes and its Apply action.
//!
//! Both commands write **one** transaction / **one** revision / **one** undo
//! step through the database's combined block+entity path:
//!
//! * `BATTMAN EDIT` rewrites the definition's `tag`/`prompt`/`default_value`/
//!   `flags` (only the fields the payload names; `None` keeps the stored value).
//!   A **tag rename** additionally migrates every referencing `INSERT`'s stored
//!   `AttributeValue::tag` in the same batch — the stored value, placement,
//!   flags and layer are preserved. Values whose tag matches no current
//!   definition stay untouched and are reported (`battman.edit.unmatched_value`).
//!   `prompt`/`default_value`/flag changes live on the definition only; the
//!   references receive them through the real `ATTSYNC`, or through `BATTMAN
//!   APPLY` while the session's "Apply changes to existing references" switch
//!   is on.
//! * `BATTMAN REMOVE` deletes the definition member, updates the block row's
//!   member list and drops every referencing `INSERT`'s stored value for that tag
//!   in the same batch. The last attribute definition of a block is refused
//!   (`attribute.last_attribute`); a block with no attributes left would make the
//!   manager meaningless.
//! * `BATTMAN APPLY` propagates the block's current definitions to every
//!   referencing `INSERT` in one transaction / one undo step. Stored values are
//!   preserved (a tag rename already migrated them in `BATTMAN EDIT`), missing
//!   tags are materialized from the definition, constants take the definition's
//!   default, a `locked_position` placement is kept and a stale value with no
//!   current definition is dropped and reported. `ATTSYNC` deliberately ignores
//!   the session switch.
//!
//! A `constant` definition refuses a tag or mode change (`attribute.constant_tag`
//! / `attribute.constant_mode`) before any write, matching the reference
//! manager's disabled Tag/Mode controls. Every refusal happens before the
//! combined write, so the block table, references, allocators and revision are
//! left untouched.

use super::*;
use cad_db::BlockDefinition;
use cad_domain::AttributeDefinition;

/// The block row for `block` after removing one member from its member list.
///
/// The combined path re-validates that the stored list is exactly the post-batch
/// entities in the block's space ordered by `draw_order`; removing one member
/// keeps that order.
fn block_row_without_member(
    drawing: &DrawingDatabase,
    block: BlockId,
    member: EntityId,
) -> CadResult<BlockRow> {
    let stored = drawing
        .block(block)
        .ok_or_else(|| unsupported("unknown_block", format!("block {} is not stored", block.0)))?
        .clone();
    let mut entities = stored.entities;
    let before = entities.len();
    entities.retain(|candidate| *candidate != member);
    if entities.len() == before {
        return Err(unsupported(
            "definition_missing",
            format!(
                "definition entity {} is not a member of block {}",
                member.0, block.0
            ),
        ));
    }
    Ok(BlockRow {
        definition: BlockDefinition {
            id: block,
            entities,
            dynamic_visibility: stored.dynamic_visibility,
        },
        metadata: drawing.block_metadata(block).cloned(),
    })
}

/// Validate the new tag spelling (same rules as `ATTDEF`).
fn validated_tag(requested: &str) -> CadResult<String> {
    let tag = requested.trim();
    if tag.is_empty() || tag.contains(['\r', '\n']) {
        return Err(refusal(
            "invalid_tag",
            "an attribute tag must be a non-empty single line",
        ));
    }
    if tag.chars().count() > MAX_TOOL_TEXT_CHARS {
        return Err(refusal(
            "invalid_tag",
            format!(
                "an attribute tag allows at most {MAX_TOOL_TEXT_CHARS} characters, got {}",
                tag.chars().count()
            ),
        ));
    }
    Ok(tag.to_string())
}

/// `BATTMAN EDIT <block> <tag> [TAG <new>] [PROMPT <text>] [DEFAULT <text>]
/// [MODES <list>]`: patch one definition and migrate a renamed tag on every
/// reference.
pub(super) fn edit(app: &mut Application, command: &Command) -> CadResult<CommandOutcome> {
    let CommandPayload::Attribute(AttributeCommand::ManagerEdit(payload)) = &command.payload else {
        return Err(refusal(
            "manager_edit_payload",
            "BATTMAN EDIT needs a typed attribute manager edit",
        ));
    };
    if payload.new_tag.is_none()
        && payload.prompt.is_none()
        && payload.default_value.is_none()
        && payload.flags.is_none()
    {
        return Err(refusal(
            "edit_empty",
            "BATTMAN EDIT needs at least one of TAG, PROMPT, DEFAULT or MODES",
        ));
    }
    let (_, candidate) = drawing_of(app, command)?;
    let block = resolve_block(&candidate, &payload.block)?;
    let current = definitions(&candidate, block)?;
    if current.is_empty() {
        return Err(refusal(
            "no_definitions",
            format!("block '{}' has no attribute definitions", payload.block),
        ));
    }
    let index = current
        .iter()
        .position(|(_, definition)| tags_equal(&definition.tag, &payload.tag))
        .ok_or_else(|| {
            refusal(
                "unknown_tag",
                format!(
                    "block '{}' has no attribute tag '{}'",
                    payload.block, payload.tag
                ),
            )
        })?;
    let (definition_id, old_definition) = current[index].clone();

    let mut new_definition = old_definition.clone();
    // `Some` only when the stored spelling changes: that is the condition under
    // which every referencing value's tag must be rewritten.
    let mut rename_from: Option<String> = None;

    if let Some(requested) = payload.new_tag.as_deref() {
        let tag = validated_tag(requested)?;
        if !tags_equal(&old_definition.tag, &tag) {
            if current
                .iter()
                .enumerate()
                .any(|(other_index, (_, definition))| {
                    other_index != index && tags_equal(&definition.tag, &tag)
                })
            {
                return Err(refusal(
                    "duplicate_tag",
                    format!(
                        "block '{}' already defines attribute tag '{tag}'; tags are unique \
                         case-insensitively inside one block",
                        payload.block
                    ),
                ));
            }
        }
        if old_definition.tag != tag {
            if old_definition.flags.constant {
                return Err(refusal(
                    "constant_tag",
                    format!(
                        "attribute '{}' is constant; a constant attribute cannot change its tag",
                        old_definition.tag
                    ),
                ));
            }
            rename_from = Some(old_definition.tag.clone());
        }
        new_definition.tag = tag;
    }
    if let Some(prompt) = &payload.prompt {
        new_definition.prompt = prompt.clone();
    }
    if let Some(default_value) = &payload.default_value {
        new_definition.default_value = default_value.clone();
    }
    if let Some(flags) = payload.flags {
        if old_definition.flags.constant && flags != old_definition.flags {
            return Err(refusal(
                "constant_mode",
                format!(
                    "attribute '{}' is constant; a constant attribute cannot change its modes",
                    old_definition.tag
                ),
            ));
        }
        new_definition.flags = flags;
    }

    let definition_changed = new_definition.tag != old_definition.tag
        || new_definition.prompt != old_definition.prompt
        || new_definition.default_value != old_definition.default_value
        || new_definition.flags != old_definition.flags;
    if !definition_changed {
        return Ok(unchanged(format!(
            "BATTMAN EDIT: attribute '{}' of block '{}' already matches the requested values; \
             nothing was written",
            old_definition.tag, payload.block
        )));
    }

    // The definition rows after the patch: the same declared order and the same
    // member entity; only the addressed definition's data changes.
    let mut new_definitions = current.clone();
    new_definitions[index].1 = new_definition.clone();

    let mut before = Vec::new();
    let mut changed = Vec::new();
    let definition_entity = candidate
        .entity(definition_id)
        .cloned()
        .ok_or_else(|| unsupported("definition_missing", "attribute definition vanished"))?;
    let mut after_definition = definition_entity.clone();
    after_definition.geometry =
        SemanticGeometry::AttributeDefinition(Box::new(new_definition.clone()));
    before.push((definition_id, Some(definition_entity)));
    changed.push((definition_id, Some(after_definition)));

    // The tag migration is part of the same transaction. Only the stored `tag`
    // changes: the value, placement, flags, layer and appearance are preserved.
    let mut migrated_values = 0usize;
    let mut rewritten_references = 0usize;
    let mut unmatched_values = 0usize;
    for id in references(&candidate, block) {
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
        let mut next = attributes.clone();
        let mut touched = false;
        if let Some(old_tag) = rename_from.as_deref() {
            for value in &mut next {
                if tags_equal(&value.tag, old_tag) && value.tag != new_definition.tag {
                    value.tag = new_definition.tag.clone();
                    migrated_values += 1;
                    touched = true;
                }
            }
        }
        // A stored value whose tag matches no current definition is reported as
        // left untouched — never silently dropped, and never mistaken for the
        // definition being renamed.
        unmatched_values += next
            .iter()
            .filter(|value| {
                !new_definitions
                    .iter()
                    .any(|(_, definition)| tags_equal(&definition.tag, &value.tag))
            })
            .count();
        if !touched {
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
        rewritten_references += 1;
    }

    let mut fields: Vec<String> = Vec::new();
    if rename_from.is_some() {
        fields.push(format!(
            "tag '{}' -> '{}'",
            old_definition.tag, new_definition.tag
        ));
    }
    if new_definition.prompt != old_definition.prompt {
        fields.push("prompt".into());
    }
    if new_definition.default_value != old_definition.default_value {
        fields.push("default".into());
    }
    if new_definition.flags != old_definition.flags {
        fields.push("modes".into());
    }
    let migration = if rename_from.is_some() {
        format!(
            "; the tag rename migrated {migrated_values} stored value(s) on \
             {rewritten_references} reference(s) in the same transaction"
        )
    } else {
        String::new()
    };
    let mut diagnostics = vec![Diagnostic {
        object: Some(ObjectId(definition_id.0)),
        code: "battman.edit.updated".into(),
        message: format!(
            "BATTMAN EDIT: attribute '{}' of block '{}' updated ({}){migration}; prompt, default \
             and mode changes live on the definition and existing references keep their stored \
             values until ATTSYNC; one undo step",
            old_definition.tag,
            payload.block,
            fields.join(", ")
        ),
    }];
    if unmatched_values > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "battman.edit.unmatched_value".into(),
            message: format!(
                "BATTMAN EDIT: left {unmatched_values} stored value(s) whose tag matches no \
                 current definition untouched (reported, not dropped)"
            ),
        });
    }
    commit_attribute_write(
        app,
        command,
        candidate,
        "edit attribute definition",
        Vec::new(),
        Vec::new(),
        changed,
        before,
        diagnostics,
    )
}

/// `BATTMAN REMOVE <block> <tag>`: delete one definition member and every
/// reference's stored value for that tag in one transaction.
pub(super) fn remove(app: &mut Application, command: &Command) -> CadResult<CommandOutcome> {
    let CommandPayload::Attribute(AttributeCommand::ManagerRemove(payload)) = &command.payload
    else {
        return Err(refusal(
            "manager_remove_payload",
            "BATTMAN REMOVE needs a typed attribute manager removal",
        ));
    };
    let (_, candidate) = drawing_of(app, command)?;
    let block = resolve_block(&candidate, &payload.block)?;
    let current = definitions(&candidate, block)?;
    let index = current
        .iter()
        .position(|(_, definition)| tags_equal(&definition.tag, &payload.tag))
        .ok_or_else(|| {
            refusal(
                "unknown_tag",
                format!(
                    "block '{}' has no attribute tag '{}'",
                    payload.block, payload.tag
                ),
            )
        })?;
    if current.len() == 1 {
        return Err(refusal(
            "last_attribute",
            format!(
                "attribute '{}' is the last attribute definition of block '{}'; a block keeps at \
                 least one definition",
                current[index].1.tag, payload.block
            ),
        ));
    }
    let (definition_id, old_definition) = current[index].clone();
    let old_tag = old_definition.tag.clone();

    let before_row = BlockRow {
        definition: candidate.block(block).cloned().ok_or_else(|| {
            unsupported("unknown_block", format!("block {} is not stored", block.0))
        })?,
        metadata: candidate.block_metadata(block).cloned(),
    };
    let after_row = block_row_without_member(&candidate, block, definition_id)?;

    let definition_entity = candidate
        .entity(definition_id)
        .cloned()
        .ok_or_else(|| unsupported("definition_missing", "attribute definition vanished"))?;
    let mut before = vec![(definition_id, Some(definition_entity))];
    let mut changed = vec![(definition_id, None)];

    let mut dropped_values = 0usize;
    let mut rewritten_references = 0usize;
    for id in references(&candidate, block) {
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
        let next: Vec<AttributeValue> = attributes
            .iter()
            .filter(|value| !tags_equal(&value.tag, &old_tag))
            .cloned()
            .collect();
        let dropped = attributes.len() - next.len();
        if dropped == 0 {
            continue;
        }
        dropped_values += dropped;
        let mut after = entity.clone();
        after.geometry = SemanticGeometry::Insert {
            block: referenced,
            transform,
            attributes: next,
        };
        before.push((id, Some(entity)));
        changed.push((id, Some(after)));
        rewritten_references += 1;
    }

    let remaining = current.len() - 1;
    let diagnostics = vec![Diagnostic {
        object: Some(ObjectId(definition_id.0)),
        code: "battman.removed".into(),
        message: format!(
            "BATTMAN REMOVE: removed attribute '{}' from block '{}' ({remaining} definition(s) \
             remain); dropped {dropped_values} stored value(s) on {rewritten_references} \
             reference(s) in the same transaction; one undo step",
            old_tag, payload.block
        ),
    }];
    commit_attribute_write(
        app,
        command,
        candidate,
        "remove attribute definition",
        vec![(block, Some(after_row.clone()))],
        vec![BlockPatch {
            id: block,
            before: Some(before_row),
            after: Some(after_row),
        }],
        changed,
        before,
        diagnostics,
    )
}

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
