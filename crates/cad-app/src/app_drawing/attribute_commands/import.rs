//! `ATTIN <path.csv>`: apply one attribute-value file as one transaction.
//!
//! The session owns the file (path grammar, read, CSV parse) and hands the
//! rows here as [`AttributeImportCommand`]. This module is the **drawing
//! authority**: it validates every row against the open document *before*
//! writing anything, then applies all changes through the one combined
//! block+entity commit path
//! ([`cad_db::DrawingDatabase::apply_drawing_changes_with_blocks`]).
//!
//! Validation order (each refusal happens before any row is written):
//!
//! * `attin.duplicate` — the same `(entity, tag)` pair appears twice;
//! * `attin.unknown_entity` — the decimal id names no entity;
//! * `attin.not_insert` — the entity is not a block reference;
//! * `attin.block_mismatch` — the row's block name does not resolve to the
//!   block the `INSERT` actually references;
//! * `attin.unknown_tag` — the `INSERT` stores no value with that tag.
//!
//! Tag identity is ASCII case-insensitive (ADR-0055 D2), so a file may write
//! `room` for a stored `ROOM`; the stored spelling is kept. Only the value text
//! changes: flags, layer, appearance and text placement stay as the drawing
//! stores them. A file whose values all match the drawing is a named no-op
//! (`attribute.unchanged`), not a rewrite.
//!
//! Viewer mode is `PermissionDenied`: unlike the read-only `ATTOUT`, this is a
//! drawing write. The command is deliberately **not** in the global
//! `requires_work_mode` list so a bare `ATTIN` still answers the Wave-5
//! `attin.unsupported` fallback (the same reason a direct API caller sees); the
//! typed lane reaches this write path and is refused here instead.

use super::*;
use std::collections::BTreeMap;

/// A stable `attin.<code>: <detail>` refusal (the file lane's own prefix).
fn attin_refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("attin.{code}: {detail}"))
}

/// Apply one validated `ATTIN` import.
pub(super) fn attin(
    app: &mut Application,
    session: &SessionState,
    command: &Command,
) -> CadResult<CommandOutcome> {
    if session.app_mode() == AppMode::Viewer {
        return Err(CadError::PermissionDenied);
    }
    let CommandPayload::Attribute(AttributeCommand::Import(payload)) = &command.payload else {
        return Err(refusal(
            "import_payload",
            "ATTIN needs a typed attribute import; the payload-free form is refused",
        ));
    };
    if payload.rows.is_empty() {
        return Err(attin_refusal("empty", "the import carries no rows"));
    }

    let (_, candidate) = drawing_of(app, command)?;

    // --- Validate the whole file before writing a single row. -------------
    let mut updates: BTreeMap<u128, Vec<(String, String)>> = BTreeMap::new();
    let mut seen: Vec<(u128, String)> = Vec::new();
    for row in &payload.rows {
        if row.tag.trim().is_empty() {
            return Err(attin_refusal(
                "unknown_tag",
                "a row has an empty attribute tag",
            ));
        }
        if seen
            .iter()
            .any(|(entity, tag)| *entity == row.entity && tags_equal(tag, &row.tag))
        {
            return Err(attin_refusal(
                "duplicate",
                format!(
                    "entity {} tag '{}' appears more than once",
                    row.entity, row.tag
                ),
            ));
        }
        seen.push((row.entity, row.tag.clone()));

        let id = EntityId(row.entity);
        let entity = candidate.entity(id).ok_or_else(|| {
            attin_refusal(
                "unknown_entity",
                format!("entity {} does not exist in this drawing", row.entity),
            )
        })?;
        let SemanticGeometry::Insert {
            block: referenced,
            attributes,
            ..
        } = &entity.geometry
        else {
            return Err(attin_refusal(
                "not_insert",
                format!("entity {} is not an INSERT", entity.id.0),
            ));
        };
        let Some(named) = candidate.block_by_name(&row.block) else {
            return Err(attin_refusal(
                "block_mismatch",
                format!(
                    "no block named '{}' exists; entity {} cannot be written from this row",
                    row.block, entity.id.0
                ),
            ));
        };
        if named.id != *referenced {
            return Err(attin_refusal(
                "block_mismatch",
                format!(
                    "entity {} references block '{}', not '{}'",
                    entity.id.0,
                    candidate.block_name(*referenced).unwrap_or("<unnamed>"),
                    row.block
                ),
            ));
        }
        let stored = attributes
            .iter()
            .find(|value| tags_equal(&value.tag, &row.tag))
            .ok_or_else(|| {
                attin_refusal(
                    "unknown_tag",
                    format!("entity {} has no attribute tag '{}'", entity.id.0, row.tag),
                )
            })?;
        updates
            .entry(entity.id.0)
            .or_default()
            .push((stored.tag.clone(), row.value.clone()));
    }

    // --- Apply every value through one transaction / one undo step. -------
    let mut before = Vec::new();
    let mut changed = Vec::new();
    for (id, values) in updates {
        let id = EntityId(id);
        let Some(entity) = candidate.entity(id).cloned() else {
            continue;
        };
        let SemanticGeometry::Insert {
            block,
            transform,
            mut attributes,
        } = entity.geometry.clone()
        else {
            continue;
        };
        let mut touched = false;
        for (tag, value) in values {
            if let Some(stored) = attributes
                .iter_mut()
                .find(|stored| tags_equal(&stored.tag, &tag))
            {
                if stored.value != value {
                    stored.value = value;
                    touched = true;
                }
            }
        }
        if !touched {
            continue;
        }
        let mut after = entity.clone();
        after.geometry = SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        };
        before.push((id, Some(entity)));
        changed.push((id, Some(after)));
    }
    if changed.is_empty() {
        return Ok(unchanged(
            "ATTIN: every imported value already matches the drawing; nothing was written",
        ));
    }
    let references_written = changed.len();
    let diagnostics = vec![Diagnostic {
        object: None,
        code: "attin.changed".into(),
        message: format!(
            "ATTIN: applied {} value(s) across {references_written} block reference(s); one \
             transaction, one undo step",
            payload.rows.len()
        ),
    }];
    commit_attribute_write(
        app,
        command,
        candidate,
        "import attribute values",
        Vec::new(),
        Vec::new(),
        changed,
        before,
        diagnostics,
    )
}
