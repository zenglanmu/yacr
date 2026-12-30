//! `FAMILYTYPE DELETE` / `FAMILYTYPE RENAME`: manage one loaded BIM family
//! type row in the document's shared `tables/bim-definitions.json` table.
//!
//! `LOADFAMILY`/`LOADFAMILYTYPE` write Revit family type rows (`BimDefinition::Type`)
//! into the definition table; `FAMILYTYPEEDIT` edits one stored parameter text
//! of one row; `SETTYPE` points selected elements at an existing row. This
//! module adds the two row-lifecycle operations on the same table:
//!
//! * `FAMILYTYPE DELETE <family> <type>` removes one unused type row;
//! * `FAMILYTYPE RENAME <family> <type> <new-type>` changes the display name
//!   (`name`) of one type row.
//!
//! Both go through the same whole-table validated write path
//! (`DrawingDatabase::apply_bim_definitions`) as the loader and `FAMILYTYPEEDIT`,
//! so the change is validated, persisted and replayed by undo/redo as one
//! revision and one undo step.
//!
//! # Grammar
//!
//! `FAMILYTYPE DELETE <family> <type>`
//! `FAMILYTYPE RENAME <family> <type> <new-type>`
//!
//! The session layer turns the command line into `FamilyTypeInput`
//! (`ArchCommand::FamilyType`); this module also exports
//! [`parse_family_type_argument`] so the argument layer and the tests share one
//! grammar. The field quote/escape rules are exactly `FAMILYTYPEEDIT`'s:
//!
//! * a double-quoted field (`"Family A"`, `""` for an empty value): the content
//!   may contain spaces; `\"` yields `"` and `\\` yields `\`, every other
//!   backslash is kept literally (`"\n"` is a backslash and an `n`, not a
//!   newline), and the closing quote must be followed by whitespace or the end
//!   of the argument; or
//! * an unquoted token: a run of non-whitespace characters; a `"` that is not
//!   the first character is a literal character.
//!
//! Fields are separated by whitespace. The parser accepts three or four fields
//! (the first is the action; four fields always mean a fourth `new_name` slot)
//! and reports `familytype.argument` at the argument layer for anything else,
//! an unterminated quote, text attached to a closing quote or a raw control
//! character. The application refuses a payload of the wrong shape or an action
//! that does not take the supplied shape as `familytype.payload`.
//!
//! # Validation
//!
//! * `action` is matched case-insensitively after trimming; anything other than
//!   `DELETE`/`RENAME` is `familytype.action` (the action is also
//!   control-character free and `1..=64` characters).
//! * `family`, `type` and `new-type` are trimmed and must be `1..=64`
//!   characters with no control character (`familytype.family`,
//!   `familytype.type`, `familytype.name`). The trimmed strings are matched
//!   **exactly** (case-sensitive, no other normalisation) against the stored
//!   row.
//!
//! # Matching
//!
//! * A matching type row is a `BimDefinition::Type` whose own `name` equals
//!   `<type>` and whose `Family` property set carries a `Name` text equal to
//!   `<family>` (the same lookup `SETTYPE`/`FAMILYTYPEEDIT` use). Two families
//!   that both define a `Type A` are distinguished by the family name.
//! * No matching row is `familytype.not_found`. More than one matching row (an
//!   ambiguous table), a matching row that fails the `cad_db` definition shape
//!   check, a matching row with a non-text `Family/Name`, or a matching row
//!   whose `Family/Name` values conflict is `familytype.type`; nothing is
//!   written in any of these cases.
//!
//! # RENAME semantics
//!
//! * Only the matched row's own `name` field changes; its composite `id`
//!   (for example `type:rvt-family:<family>:<type>`), `class`, `category`,
//!   property sets, `source` and `evidence` stay as loaded. The family
//!   identity (`Family`/`Name`) is untouched, so the row still belongs to the
//!   same family.
//! * The composite id is kept **unchanged** even though the loaded id embeds
//!   the original type-name token. The `cad_db` definition validator only
//!   requires the `type:` prefix and a non-empty remainder; it does not
//!   require the id to match `name`. Keeping the id means every element's
//!   `element_type` reference remains valid and resolves the new display name
//!   through `selection_bim::type_name` (which reads the row's `name`), so no
//!   element rows are rewritten. The old name becomes free for a future
//!   rename, and the id stays a stable identity token (it is a directory key,
//!   not a promise that its text tracks the display name).
//! * Renaming to a name another `Type` row already carries **in the same
//!   family** is `familytype.duplicate` with zero writes; the same name in a
//!   different family is allowed.
//! * When the trimmed `new-type` equals the stored name the command is a
//!   successful no-op: no revision, no undo step, `outcome.changes == None`,
//!   and the `familytype.renamed` diagnostic says `nothing written`.
//! * A rename is allowed while elements reference the type: it only changes
//!   the row's display name and the id reference is unchanged.
//! * The successful `familytype.renamed` diagnostic names the family, the old
//!   name, the new name and the definition id.
//!
//! # DELETE semantics
//!
//! * A type referenced by any BIM element (`drawing.bim_elements()` where
//!   `element_type == Some(id)`) is **in use** and is refused as
//!   `familytype.in_use` with zero writes; the command never clears or retypes
//!   references on its own.
//! * An unused type row is removed from the definition table; other types of
//!   the same family, other families' same-named types, levels and materials
//!   stay untouched. The successful `familytype.deleted` diagnostic names the
//!   family, the type and the removed definition id.
//! * Every refusal writes nothing: no revision, no undo step, unchanged
//!   definition table and element rows.
//!
//! # One revision, one undo step
//!
//! A real write goes through `apply_bim_definitions` on a candidate database
//! (one revision, one `ChangeSet` marking `tables/bim-definitions.json` dirty)
//! and is recorded as one undo step carrying the before/after
//! `BimDefinitionsPatch`. Undo restores the previous table (old name or the
//! deleted row) and redo replays the edited table through the existing
//! `app_drawing::bim_definition_replay` path. A validation/recording failure is
//! `familytype.definitions` with zero document writes.
//!
//! # Honest limits
//!
//! The command manages stored definition rows only. It does not rename family
//! identity (`Family`/`Name`), does not re-evaluate geometry or parameters, and
//! does not cascade a delete into elements. Reloading a family through
//! `LOADFAMILY` can re-add a row under the loader's deterministic
//! `type:rvt-family:<family>:<type>` id (for example after a rename left the
//! original id in place or after a delete); this command does not rewrite the
//! loader's id scheme.

use std::collections::BTreeSet;
use std::fmt;

use cad_db::{
    BimDefinition, BimDefinitions, BimDefinitionsPatch, BimPropertySet, BimValue, ChangeSet,
    DrawingDatabase,
};
use cad_history::DrawingUndoRecord;

use super::*;
use crate::app_drawing::next_transaction_id;

/// The property set that carries the family identity on a type row.
const FAMILY_SET: &str = "Family";
/// The family-name property inside [`FAMILY_SET`].
const FAMILY_NAME_PROPERTY: &str = "Name";

/// Why a `FAMILYTYPE` argument line is outside the grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyTypeArgumentError {
    /// No field was typed.
    Empty,
    /// A quoted field has no closing `"`.
    UnclosedQuote,
    /// Non-whitespace text follows a closing quote.
    TrailingCharacters,
    /// A raw control character appeared in the argument.
    ControlCharacter,
    /// The argument carries a different number of fields than three or four.
    FieldCount(usize),
}

impl fmt::Display for FamilyTypeArgumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "expected three or four fields, got none"),
            Self::UnclosedQuote => write!(formatter, "unterminated double quote"),
            Self::TrailingCharacters => {
                write!(formatter, "unexpected characters after a closing quote")
            }
            Self::ControlCharacter => {
                write!(formatter, "the argument contains a control character")
            }
            Self::FieldCount(count) => {
                write!(formatter, "expected three or four fields, got {count}")
            }
        }
    }
}

/// Parse one `FAMILYTYPE` argument line into the payload fields.
///
/// The grammar is documented at the module level: three or four
/// whitespace-separated fields, each an unquoted run of non-whitespace
/// characters or a double-quoted field with `\"`/`\\` escapes (other
/// backslashes stay literal). The first field is the action, the second the
/// family, the third the type name and the optional fourth the new type name.
/// Empty quoted fields are preserved here; the application rejects an empty
/// action, family, type or new type and enforces which field count each action
/// takes (`DELETE` three fields, `RENAME` four).
pub fn parse_family_type_argument(
    argument: &str,
) -> Result<FamilyTypeInput, FamilyTypeArgumentError> {
    if argument.chars().any(char::is_control) {
        return Err(FamilyTypeArgumentError::ControlCharacter);
    }
    let mut chars = argument.chars().peekable();
    let mut fields: Vec<String> = Vec::with_capacity(4);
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
                return Err(FamilyTypeArgumentError::UnclosedQuote);
            }
            if let Some(&next) = chars.peek() {
                if !next.is_whitespace() {
                    return Err(FamilyTypeArgumentError::TrailingCharacters);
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
        if fields.len() > 4 {
            return Err(FamilyTypeArgumentError::FieldCount(fields.len()));
        }
    }
    if fields.is_empty() {
        return Err(FamilyTypeArgumentError::Empty);
    }
    if fields.len() < 3 {
        return Err(FamilyTypeArgumentError::FieldCount(fields.len()));
    }
    let mut fields = fields.into_iter();
    Ok(FamilyTypeInput {
        action: fields.next().expect("length checked"),
        family: fields.next().expect("length checked"),
        type_name: fields.next().expect("length checked"),
        new_name: fields.next(),
    })
}

/// The two recognised `FAMILYTYPE` actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FamilyTypeAction {
    /// `FAMILYTYPE DELETE <family> <type>`.
    Delete,
    /// `FAMILYTYPE RENAME <family> <type> <new-type>`.
    Rename,
}

impl Application {
    /// `FAMILYTYPE DELETE <family> <type>` /
    /// `FAMILYTYPE RENAME <family> <type> <new-type>`.
    ///
    /// Renames or removes one loaded `BimDefinition::Type` row. A real write is
    /// one revision and one undo step carrying the before/after definition
    /// table; every refusal (including deleting an in-use type) writes nothing.
    pub(crate) fn family_type(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::FamilyType(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "familytype.payload",
                    "FAMILYTYPE needs a typed FamilyType payload: DELETE <family> <type> or \
                     RENAME <family> <type> <new-type>",
                ))
            }
        };
        let action = parse_action(&input.action)?;
        let family = field_value("familytype.family", &input.family)?;
        let type_name = field_value("familytype.type", &input.type_name)?;

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("familytype.definitions", "document not open"))?
            .drawing
            .clone();

        match action {
            FamilyTypeAction::Delete => {
                if input.new_name.is_some() {
                    return Err(invalid(
                        "familytype.payload",
                        "FAMILYTYPE DELETE takes exactly <family> <type>: a new type name was \
                         supplied",
                    ));
                }
                let matched = find_type_definition(drawing.as_ref(), &family, &type_name)?;
                let id = matched.id().to_string();
                let in_use: Vec<EntityId> = drawing
                    .bim_elements()
                    .iter()
                    .filter(|(_, element)| element.element_type.as_deref() == Some(id.as_str()))
                    .map(|(entity, _)| *entity)
                    .collect();
                if !in_use.is_empty() {
                    let ids = in_use
                        .iter()
                        .map(|entity| entity.0.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Err(invalid(
                        "familytype.in_use",
                        format!(
                            "family type `{type_name}` of family `{family}` (`{id}`) is \
                             referenced by {} BIM element(s) ({ids}); retype or clear them before \
                             deleting the type",
                            in_use.len()
                        ),
                    ));
                }
                let mut next = BimDefinitions::new();
                for definition in drawing.bim_definitions().iter() {
                    if definition.id() == id.as_str() {
                        continue;
                    }
                    next.insert(definition.clone())
                        .map_err(|error| invalid("familytype.definitions", error))?;
                }
                let reason = format!("FAMILYTYPE DELETE {family} {type_name}");
                let change_set =
                    self.commit_family_definitions(document_id, drawing.as_ref(), next, &reason)?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![deleted_diagnostic(&family, &type_name, &id)],
                    measurement: None,
                    point_report: None,
                })
            }
            FamilyTypeAction::Rename => {
                let Some(raw_new_name) = input.new_name.as_deref() else {
                    return Err(invalid(
                        "familytype.payload",
                        "FAMILYTYPE RENAME takes <family> <type> <new-type>: a new type name is \
                         missing",
                    ));
                };
                let new_name = field_value("familytype.name", raw_new_name)?;
                let matched = find_type_definition(drawing.as_ref(), &family, &type_name)?;
                let (id, old_name) = match &matched {
                    BimDefinition::Type { id, name, .. } => (id.clone(), name.clone()),
                    _ => unreachable!("find_type_definition returns only Type rows"),
                };
                if old_name == new_name {
                    return Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![renamed_diagnostic(
                            &family,
                            &old_name,
                            &new_name,
                            &id,
                            " (nothing written)",
                        )],
                        measurement: None,
                        point_report: None,
                    });
                }
                if duplicate_type_exists(drawing.as_ref(), &family, &new_name, &id) {
                    return Err(invalid(
                        "familytype.duplicate",
                        format!(
                            "family `{family}` already has a type named `{new_name}`; renaming \
                             `{old_name}` (`{id}`) would create a duplicate"
                        ),
                    ));
                }
                let mut updated = matched;
                let BimDefinition::Type { name, .. } = &mut updated else {
                    unreachable!("find_type_definition returns only Type rows");
                };
                *name = new_name.clone();
                let mut next = drawing.bim_definitions().clone();
                next.upsert(updated)
                    .map_err(|error| invalid("familytype.definitions", error))?;
                let reason = format!("FAMILYTYPE RENAME {family} {type_name} {new_name}");
                let change_set =
                    self.commit_family_definitions(document_id, drawing.as_ref(), next, &reason)?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![renamed_diagnostic(&family, &old_name, &new_name, &id, "")],
                    measurement: None,
                    point_report: None,
                })
            }
        }
    }

    /// Write the next definition table as one revision and one undo step.
    ///
    /// The candidate database is validated and updated through
    /// `apply_bim_definitions`; the before/after table pair is recorded in the
    /// history before the document is replaced, so a validation or recording
    /// failure leaves the open document untouched.
    fn commit_family_definitions(
        &mut self,
        document_id: DocumentId,
        drawing: &DrawingDatabase,
        next: BimDefinitions,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let transaction = next_transaction_id();
        let mut candidate = drawing.clone();
        let change_set = candidate
            .apply_bim_definitions(next, transaction, reason)
            .map_err(|error| invalid("familytype.definitions", error))?;
        let patch = BimDefinitionsPatch {
            before: drawing.bim_definitions().clone(),
            after: candidate.bim_definitions().clone(),
        };
        let record = DrawingUndoRecord::entity_only(transaction, reason, Vec::new());
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing_with_bim_definitions(record, vec![patch])
            .map_err(|error| {
                invalid(
                    "familytype.definitions",
                    format!("recording the undo step: {error}"),
                )
            })?;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| invalid("familytype.definitions", "document not open"))?;
        document.drawing = Arc::new(candidate);
        Ok(change_set)
    }
}

/// Parse the action token: trimmed, case-insensitive `DELETE`/`RENAME`.
fn parse_action(raw: &str) -> CadResult<FamilyTypeAction> {
    let action = field_value("familytype.action", raw)?;
    if action.eq_ignore_ascii_case("DELETE") {
        Ok(FamilyTypeAction::Delete)
    } else if action.eq_ignore_ascii_case("RENAME") {
        Ok(FamilyTypeAction::Rename)
    } else {
        Err(invalid(
            "familytype.action",
            format!("unknown FAMILYTYPE action `{action}`; expected DELETE or RENAME"),
        ))
    }
}

/// Validate one field: no raw control character, then non-empty after trimming,
/// at most 64 characters. Returns the trimmed value.
fn field_value(code: &str, raw: &str) -> CadResult<String> {
    if raw.chars().any(char::is_control) {
        return Err(invalid(
            code,
            format!("{raw:?} contains a control character"),
        ));
    }
    validate_name(code, raw)
}

/// The one loaded type row named `<type>` in family `<family>`, or a refusal.
///
/// Mirrors `SETTYPE`'s lookup: exact (case-sensitive) match on the row's own
/// `name` and on the `Family`/`Name` text property; a malformed or ambiguous
/// match is `familytype.type`, no match is `familytype.not_found`.
fn find_type_definition(
    drawing: &DrawingDatabase,
    family: &str,
    type_name: &str,
) -> CadResult<BimDefinition> {
    let mut matches: Vec<&BimDefinition> = Vec::new();
    let mut malformed: Option<String> = None;
    for definition in drawing.bim_definitions().iter() {
        let BimDefinition::Type {
            id, name, psets, ..
        } = definition
        else {
            continue;
        };
        if name.as_str() != type_name {
            continue;
        }
        let (family_names, non_text) = family_names(psets);
        if !family_names.contains(&family) {
            continue;
        }
        if let Err(error) = cad_db::validate_definition(definition) {
            malformed = Some(format!(
                "BIM type definition `{id}` for family `{family}` type `{type_name}` is \
                 malformed: {error}"
            ));
            break;
        }
        if non_text {
            malformed = Some(format!(
                "BIM type definition `{id}` for family `{family}` type `{type_name}` carries a \
                 non-text Family/Name property"
            ));
            break;
        }
        let distinct: BTreeSet<&str> = family_names.iter().copied().collect();
        if distinct.len() > 1 {
            malformed = Some(format!(
                "BIM type definition `{id}` for family `{family}` type `{type_name}` carries \
                 conflicting Family/Name values: {distinct:?}"
            ));
            break;
        }
        matches.push(definition);
    }
    if let Some(detail) = malformed {
        return Err(invalid("familytype.type", detail));
    }
    match matches.len() {
        0 => Err(invalid(
            "familytype.not_found",
            format!(
                "no loaded family type `{type_name}` of family `{family}` in the BIM definition \
                 table"
            ),
        )),
        1 => {
            let id = matches[0].id();
            if id.is_empty() {
                return Err(invalid(
                    "familytype.type",
                    format!(
                        "the type definition for family `{family}` type `{type_name}` has an \
                         empty id"
                    ),
                ));
            }
            Ok((*matches[0]).clone())
        }
        count => Err(invalid(
            "familytype.type",
            format!(
                "{count} loaded type definitions match family `{family}` type `{type_name}`; \
                 FAMILYTYPE requires exactly one"
            ),
        )),
    }
}

/// Whether another type row of the same family already carries `new_name`.
fn duplicate_type_exists(
    drawing: &DrawingDatabase,
    family: &str,
    new_name: &str,
    matched_id: &str,
) -> bool {
    drawing
        .bim_definitions()
        .iter()
        .any(|definition| match definition {
            BimDefinition::Type {
                id, name, psets, ..
            } => {
                id.as_str() != matched_id
                    && name.as_str() == new_name
                    && family_name_matches(psets, family)
            }
            _ => false,
        })
}

/// The `Family/Name` text values of one type row's property sets, plus whether
/// a `Family/Name` property carried a non-text value.
fn family_names(psets: &[BimPropertySet]) -> (Vec<&str>, bool) {
    let mut names = Vec::new();
    let mut non_text = false;
    for set in psets.iter().filter(|set| set.name == FAMILY_SET) {
        for property in set
            .properties
            .iter()
            .filter(|property| property.name == FAMILY_NAME_PROPERTY)
        {
            match &property.value {
                BimValue::Text(text) => names.push(text.as_str()),
                _ => non_text = true,
            }
        }
    }
    (names, non_text)
}

/// Whether one row's `Family/Name` text equals `family` exactly.
fn family_name_matches(psets: &[BimPropertySet], family: &str) -> bool {
    psets
        .iter()
        .filter(|set| set.name == FAMILY_SET)
        .any(|set| {
            set.properties.iter().any(|property| {
                property.name == FAMILY_NAME_PROPERTY
                    && matches!(&property.value, BimValue::Text(text) if text.as_str() == family)
            })
        })
}

/// The successful `familytype.renamed` diagnostic.
fn renamed_diagnostic(
    family: &str,
    old_name: &str,
    new_name: &str,
    id: &str,
    suffix: &str,
) -> Diagnostic {
    Diagnostic {
        object: None,
        code: "familytype.renamed".into(),
        message: format!(
            "FAMILYTYPE RENAME: family `{family}` type `{old_name}` on `{id}`: \
             `{old_name}` -> `{new_name}`{suffix}"
        ),
    }
}

/// The successful `familytype.deleted` diagnostic.
fn deleted_diagnostic(family: &str, type_name: &str, id: &str) -> Diagnostic {
    Diagnostic {
        object: None,
        code: "familytype.deleted".into(),
        message: format!(
            "FAMILYTYPE DELETE: family `{family}` type `{type_name}` definition `{id}` removed"
        ),
    }
}
