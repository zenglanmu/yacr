//! `ASSEMBLYRENAME <old> <new>`: rename one static assembly grouping marker
//! without moving it or touching its members.
//!
//! # Grammar
//!
//! The command takes exactly two whitespace-separated fields, `old` and `new`.
//! Each field is either an unquoted run of non-whitespace characters (a `"` that
//! is not the first character stays literal) or a double-quoted field where the
//! content may contain spaces, `\"` yields `"` and `\\` yields `\` (every other
//! backslash stays literal) and the closing quote must be followed by
//! whitespace or the end of the argument. [`parse_assembly_rename_argument`]
//! owns this grammar and the argument layer maps its refusals to
//! `assemblyrename.payload`, the same marker the application uses when the
//! payload is not `ArchCommand::AssemblyRename`.
//!
//! # Name validation
//!
//! Both fields are trimmed and must be `1..=64` characters long with no control
//! characters (`U+0000..=U+001F` and `U+007F..=U+009F`); internal spaces are
//! allowed and case is preserved. A bad old or new name is refused as
//! `assemblyrename.name` and the message names which field was rejected.
//!
//! # Lookup and refusals
//!
//! The target is the `assembly` category BIM element of the command document
//! whose BIM `name` **or** `Identity Data/Name` equals the trimmed `old` name
//! exactly (case-sensitive). No match is `assemblyrename.not_found`. When
//! several elements match, the lowest `EntityId` is chosen and the diagnostic
//! names the candidate count and every candidate id, so the choice is never
//! silent. When the trimmed `old` and `new` names are equal the command is a
//! successful no-op: no revision, no undo step, `outcome.changes == None` and
//! the `assembly.renamed` diagnostic says `nothing written`. A `new` name that
//! any **other** `assembly` element already uses through its BIM `name` or
//! `Identity Data/Name` (the target itself is excluded) is refused as
//! `assemblyrename.duplicate`. Every refusal writes nothing.
//!
//! # What a rename writes
//!
//! For the chosen entity and its BIM block, in one revision and one undo step
//! through `apply_entity_changes_with_bim`:
//!
//! * when the marker entity row is a `TEXT`, its content becomes the new name
//!   and every other field (position, height, rotation, alignment/style
//!   settings, wrap, layer, space and `draw_order`) is preserved verbatim; a
//!   non-`TEXT` entity (for example a pre-seeded assembly row) is left
//!   geometrically unchanged; a chosen BIM row whose marker entity is already
//!   absent is refused as `assemblyrename.not_found` with zero writes;
//! * the BIM `name` becomes the new name;
//! * `Identity Data/Name` and `Identity Data/Title` become the new name;
//! * `Assembly Data/Name` becomes the new name.
//!
//! Missing property slots are inserted into the named property set so a
//! pre-seeded assembly with only `Identity Data/Name` still renames; every
//! other property (notably `Assembly Data/MemberCount`, `Members` and
//! `OriginX`/`OriginY`/`OriginZ`) and every other property set is preserved.
//! Member entities are never touched. The `assembly.renamed` diagnostic carries
//! the old name, the new name, the entity id and the candidate note; `objects`
//! reports the renamed entity id. One undo restores the old TEXT content and
//! the exact before BIM block; redo replays the rename.

use super::*;

/// The stable refusal marker for a malformed `ASSEMBLYRENAME` argument line.
const RENAME_PAYLOAD: &str = "assemblyrename.payload";
/// The stable refusal marker for an unusable old/new name.
const RENAME_NAME: &str = "assemblyrename.name";
/// The stable refusal marker when the old name matches no assembly.
const RENAME_NOT_FOUND: &str = "assemblyrename.not_found";
/// The stable refusal marker when another assembly uses the new name.
const RENAME_DUPLICATE: &str = "assemblyrename.duplicate";

/// Why an `ASSEMBLYRENAME` argument line is outside the two-field grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssemblyRenameArgumentError {
    /// No field was typed.
    Empty,
    /// A quoted field has no closing `"`.
    UnclosedQuote,
    /// Non-whitespace text follows a closing quote.
    TrailingCharacters,
    /// A raw control character appeared in the argument.
    ControlCharacter,
    /// The argument carries a different number of fields than two.
    FieldCount(usize),
}

impl std::fmt::Display for AssemblyRenameArgumentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(formatter, "expected two fields, got none"),
            Self::UnclosedQuote => write!(formatter, "unterminated double quote"),
            Self::TrailingCharacters => {
                write!(formatter, "unexpected characters after a closing quote")
            }
            Self::ControlCharacter => {
                write!(formatter, "the argument contains a control character")
            }
            Self::FieldCount(count) => write!(formatter, "expected two fields, got {count}"),
        }
    }
}

/// Parse one `ASSEMBLYRENAME <old> <new>` argument line into the two fields.
///
/// The grammar is documented at the module level: exactly two whitespace-
/// separated fields, each an unquoted run of non-whitespace characters or a
/// double-quoted field with `\"`/`\\` escapes (other backslashes stay literal).
/// Empty quoted fields are preserved here; the application rejects an empty,
/// over-long or control-bearing name.
pub fn parse_assembly_rename_argument(
    argument: &str,
) -> Result<AssemblyRenameInput, AssemblyRenameArgumentError> {
    if argument.chars().any(char::is_control) {
        return Err(AssemblyRenameArgumentError::ControlCharacter);
    }
    let mut chars = argument.chars().peekable();
    let mut fields: Vec<String> = Vec::with_capacity(2);
    loop {
        while chars.peek().is_some_and(|ch| ch.is_whitespace()) {
            chars.next();
        }
        let Some(&first) = chars.peek() else {
            break;
        };
        let mut field = String::new();
        if first == '"' {
            chars.next();
            let mut closed = false;
            while let Some(ch) = chars.next() {
                match ch {
                    '\\' => match chars.peek().copied() {
                        Some('"') => {
                            chars.next();
                            field.push('"');
                        }
                        Some('\\') => {
                            chars.next();
                            field.push('\\');
                        }
                        _ => field.push('\\'),
                    },
                    '"' => {
                        closed = true;
                        break;
                    }
                    other => field.push(other),
                }
            }
            if !closed {
                return Err(AssemblyRenameArgumentError::UnclosedQuote);
            }
            if let Some(&next) = chars.peek() {
                if !next.is_whitespace() {
                    return Err(AssemblyRenameArgumentError::TrailingCharacters);
                }
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() {
                    break;
                }
                field.push(ch);
                chars.next();
            }
        }
        fields.push(field);
        if fields.len() > 2 {
            return Err(AssemblyRenameArgumentError::FieldCount(fields.len()));
        }
    }
    if fields.is_empty() {
        return Err(AssemblyRenameArgumentError::Empty);
    }
    if fields.len() != 2 {
        return Err(AssemblyRenameArgumentError::FieldCount(fields.len()));
    }
    let mut fields = fields.into_iter();
    Ok(AssemblyRenameInput {
        old_name: fields.next().expect("length checked"),
        new_name: fields.next().expect("length checked"),
    })
}

/// Validate one rename field: trim, then require `1..=64` characters without
/// control characters. `which` is `"old"` or `"new"` and appears in the message.
fn rename_name(which: &str, raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > MAX_ASSEMBLY_NAME_CHARS
        || has_control_character(name)
    {
        return Err(invalid(
            RENAME_NAME,
            format!(
                "the {which} name {raw:?} must be 1..={MAX_ASSEMBLY_NAME_CHARS} characters \
                 without control characters after trimming"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Another `assembly` element (not `target`) already using `name` through its
/// BIM `name` or `Identity Data/Name`, or `None` when the name is free.
fn duplicate_assembly(drawing: &DrawingDatabase, target: EntityId, name: &str) -> Option<EntityId> {
    drawing
        .bim_elements()
        .iter()
        .filter(|(id, element)| {
            **id != target && element.category.as_deref() == Some(ASSEMBLY_CATEGORY)
        })
        .find(|(_, element)| {
            element.name.as_deref() == Some(name)
                || element.pset_text("Identity Data", "Name") == Some(name)
        })
        .map(|(id, _)| *id)
}

/// Set one text property to `value`, preserving every other property and pset.
/// A missing property is appended to its existing pset; a missing pset is
/// appended with that single property.
fn set_rename_text(element: &mut cad_db::BimElement, set_name: &str, property: &str, value: &str) {
    if let Some(set) = element.psets.iter_mut().find(|set| set.name == set_name) {
        if let Some(slot) = set
            .properties
            .iter_mut()
            .find(|property_slot| property_slot.name == property)
        {
            slot.value = BimValue::Text(value.to_string());
            return;
        }
        set.properties.push(text_property(property, value));
        return;
    }
    element
        .psets
        .push(pset(set_name, vec![text_property(property, value)]));
}

/// The candidate note appended to diagnostics when several assemblies matched.
fn candidate_note(candidates: &[EntityId]) -> String {
    if candidates.len() <= 1 {
        return String::new();
    }
    let ids = candidates
        .iter()
        .map(|id| id.0.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "; {} assembly elements matched and the lowest entity id was chosen (candidates: {ids})",
        candidates.len()
    )
}

impl Application {
    /// `ASSEMBLYRENAME <old> <new>`: rename one static assembly marker.
    ///
    /// One revision and one undo step when anything changes; a successful
    /// no-op when the trimmed names are equal; every refusal writes nothing.
    pub(crate) fn assembly_rename(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::AssemblyRename(input)) => input,
            _ => {
                return Err(invalid(
                    RENAME_PAYLOAD,
                    "ASSEMBLYRENAME takes <old> <new>: two whitespace-separated quoted or \
                     unquoted field names of 1..=64 characters",
                ))
            }
        };
        let old_name = rename_name("old", &input.old_name)?;
        let new_name = rename_name("new", &input.new_name)?;
        let document_id = command.document;
        let (target, candidates, old_entity, old_element) = {
            let drawing = self.drawing(document_id)?;
            let candidates = matching_assembly_ids(drawing, &old_name);
            let Some(&target) = candidates.first() else {
                return Err(invalid(
                    RENAME_NOT_FOUND,
                    format!("no assembly named `{old_name}` is stored in this document"),
                ));
            };
            let old_element = drawing.bim_element(target).cloned().ok_or_else(|| {
                invalid(
                    RENAME_NOT_FOUND,
                    format!(
                        "assembly `{old_name}` at entity {} has no BIM block",
                        target.0
                    ),
                )
            })?;
            let old_entity = drawing.entity(target).cloned();
            (target, candidates, old_entity, old_element)
        };
        let Some(old_entity) = old_entity else {
            return Err(invalid(
                RENAME_NOT_FOUND,
                format!(
                    "assembly `{old_name}` at entity {} has no marker entity row",
                    target.0
                ),
            ));
        };
        let notes = candidate_note(&candidates);
        if old_name == new_name {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(target.0)),
                    code: "assembly.renamed".into(),
                    message: format!(
                        "ASSEMBLYRENAME: assembly `{old_name}` at entity {} is already named \
                         `{new_name}` (nothing written){notes}",
                        target.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        {
            let drawing = self.drawing(document_id)?;
            if let Some(other) = duplicate_assembly(drawing, target, &new_name) {
                return Err(invalid(
                    RENAME_DUPLICATE,
                    format!(
                        "assembly `{new_name}` already exists as entity {}; renaming `{old_name}` \
                         (entity {}) would create a duplicate assembly name",
                        other.0, target.0
                    ),
                ));
            }
        }

        let mut new_element = old_element.clone();
        new_element.name = Some(new_name.clone());
        set_rename_text(&mut new_element, "Identity Data", "Name", &new_name);
        set_rename_text(&mut new_element, "Identity Data", "Title", &new_name);
        set_rename_text(&mut new_element, "Assembly Data", "Name", &new_name);

        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();

        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches = Vec::new();
        let mut new_marker = old_entity.clone();
        let marker_note;
        if let SemanticGeometry::Text { text, .. } = &mut new_marker.geometry {
            *text = new_name.clone();
            marker_note = "its marker TEXT and BIM names were updated";
        } else {
            marker_note = "its marker entity is not TEXT, so its geometry was left unchanged";
        }
        entity_changes.push((target, Some(new_marker.clone())));
        patches.push(cad_history::drawing_patch(
            target,
            Some(old_entity),
            Some(new_marker),
        ));
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            "ASSEMBLYRENAME",
            transaction,
            entity_changes,
            &[(target, Some(new_element.clone()))],
        )?;
        let bim_patches = vec![BimPatch {
            id: target,
            before: Some(old_element),
            after: Some(new_element),
        }];
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "ASSEMBLYRENAME".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            bim_patches,
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(target.0)],
            changes: Some(std::sync::Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(target.0)),
                code: "assembly.renamed".into(),
                message: format!(
                    "ASSEMBLYRENAME: renamed assembly `{old_name}` to `{new_name}` at entity {}; \
                     {marker_note}{notes}",
                    target.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
