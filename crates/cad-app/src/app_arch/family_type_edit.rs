//! `FAMILYTYPEEDIT`: edit one parameter of a loaded BIM family type.
//!
//! `LOADFAMILY`/`LOADFAMILYTYPE` write Revit family type rows into the
//! document's shared `tables/bim-definitions.json` table. This command is the
//! first edit path for those rows: it changes one parameter value of one
//! `BimDefinition::Type` row through the same whole-table write path
//! (`DrawingDatabase::apply_bim_definitions`) as the loader, so the change is
//! validated, persisted and replayed by undo/redo as one revision and one undo
//! step.
//!
//! # Grammar
//!
//! `FAMILYTYPEEDIT <family> <type> <parameter> <value>`
//!
//! The session layer turns the command line into `FamilyTypeEditInput`
//! (`ArchCommand::FamilyTypeEdit`); this module also exports
//! [`parse_family_type_edit_argument`] so the argument layer and the tests share
//! one grammar. Each of the four fields is either
//!
//! * a double-quoted field (`"Family A"`, `""` for an empty value): the content
//!   may contain spaces; `\"` yields `"` and `\\` yields `\`, every other
//!   backslash is kept literally (`"\n"` is a backslash and an `n`, not a
//!   newline), and the closing quote must be followed by whitespace or the end
//!   of the argument; or
//! * an unquoted token: a run of non-whitespace characters; a `"` that is not
//!   the first character is a literal character.
//!
//! Fields are separated by whitespace. Anything other than exactly four fields,
//! an unterminated quote, text attached to a closing quote or a raw control
//! character is `familytypeedit.argument` at the argument layer. The
//! application refuses a payload of the wrong shape as `familytypeedit.payload`.
//!
//! # Matching and write rules
//!
//! * `family`, `type` and `parameter` must be non-empty and control-character
//!   free (`familytypeedit.family`, `familytypeedit.type`,
//!   `familytypeedit.parameter`); `value` may be the empty string but must not
//!   contain a control character (`familytypeedit.value`). The strings are
//!   matched exactly as stored (no trimming): a loaded family `Family A` is
//!   addressed as `"Family A"`, not `Family A` unquoted.
//! * A matching type row is a `BimDefinition::Type` whose own `name` equals
//!   `<type>` and whose `Family` property set carries a `Name` text equal to
//!   `<family>`. Rows are visited in definition-id order (the table is a
//!   `BTreeMap`), and the **first** match is edited. Two rows with the same
//!   `(family, type)` pair are not an error; the lowest id deterministically
//!   wins.
//! * The parameter is first looked up by exact name in the
//!   `Revit Type Parameters` set(s); when absent there, the remaining sets are
//!   searched in stored order, skipping the `Family` and
//!   `Revit Type Parameter Metadata` sets. A missing parameter is
//!   `familytypeedit.parameter_not_found`.
//! * The value is replaced with `BimValue::Text(value)` (the form `LOADFAMILY`
//!   stores type parameter values in). The whole table is written through
//!   `apply_bim_definitions`; a validation/recording failure is
//!   `familytypeedit.definitions` with zero document writes.
//! * An edit whose stored value is already exactly that text writes nothing:
//!   no revision, no undo step, `outcome.changes == None`, and the successful
//!   `familytypeedit.applied` diagnostic says `nothing written`.
//! * Every successful write is one revision and one undo step carrying a
//!   before/after `BimDefinitionsPatch`; undo restores the previous table and
//!   redo replays the edited one. The `bim_definition_patches` history lane is
//!   replayed by the existing `app_drawing::bim_definition_replay` path.
//! * `cad_status.bimFamilies` is a derived projection
//!   (`CadBimFamilyStatus::from_database`) of the same definition table, so it
//!   shows the new value on the next snapshot without any command-side cache.
//!
//! # Honest limits
//!
//! The command edits stored parameter **text** only. It does not re-evaluate
//! geometry, validate the value against the parameter's unit/type metadata, or
//! rename the type/family. `Revit Type Parameter Metadata` entries are metadata,
//! not editable type parameters, and are not targets.

use std::fmt;

use cad_db::{BimDefinition, BimDefinitionsPatch, BimPropertySet, BimValue};
use cad_history::DrawingUndoRecord;

use super::*;
use crate::app_drawing::next_transaction_id;

const FAMILY_SET: &str = "Family";
const REVIT_TYPE_PARAMETERS: &str = "Revit Type Parameters";
const REVIT_TYPE_METADATA: &str = "Revit Type Parameter Metadata";
const FAMILY_NAME_PROPERTY: &str = "Name";

/// Why a `FAMILYTYPEEDIT` argument line is outside the four-field grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyTypeEditArgumentError {
    /// No field was typed.
    Empty,
    /// A quoted field has no closing `"`.
    UnclosedQuote,
    /// Non-whitespace text follows a closing quote.
    TrailingCharacters,
    /// A raw control character appeared in the argument.
    ControlCharacter,
    /// The argument carries a different number of fields than four.
    FieldCount(usize),
}

impl fmt::Display for FamilyTypeEditArgumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "expected four fields, got none"),
            Self::UnclosedQuote => write!(formatter, "unterminated double quote"),
            Self::TrailingCharacters => {
                write!(formatter, "unexpected characters after a closing quote")
            }
            Self::ControlCharacter => {
                write!(formatter, "the argument contains a control character")
            }
            Self::FieldCount(count) => write!(formatter, "expected four fields, got {count}"),
        }
    }
}

/// Parse one `FAMILYTYPEEDIT` argument line into the four payload fields.
///
/// The grammar is documented at the module level: four whitespace-separated
/// fields, each an unquoted run of non-whitespace characters or a double-quoted
/// field with `\"`/`\\` escapes (other backslashes stay literal). Empty quoted
/// fields are preserved here; the application rejects an empty family, type or
/// parameter and allows an empty value.
pub fn parse_family_type_edit_argument(
    argument: &str,
) -> Result<FamilyTypeEditInput, FamilyTypeEditArgumentError> {
    if argument.chars().any(char::is_control) {
        return Err(FamilyTypeEditArgumentError::ControlCharacter);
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
                return Err(FamilyTypeEditArgumentError::UnclosedQuote);
            }
            if let Some(&next) = chars.peek() {
                if !next.is_whitespace() {
                    return Err(FamilyTypeEditArgumentError::TrailingCharacters);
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
            return Err(FamilyTypeEditArgumentError::FieldCount(fields.len()));
        }
    }
    if fields.is_empty() {
        return Err(FamilyTypeEditArgumentError::Empty);
    }
    if fields.len() != 4 {
        return Err(FamilyTypeEditArgumentError::FieldCount(fields.len()));
    }
    let mut fields = fields.into_iter();
    Ok(FamilyTypeEditInput {
        family: fields.next().expect("length checked"),
        type_name: fields.next().expect("length checked"),
        parameter: fields.next().expect("length checked"),
        value: fields.next().expect("length checked"),
    })
}

impl Application {
    /// `FAMILYTYPEEDIT <family> <type> <parameter> <value>`.
    ///
    /// Edits one parameter of one loaded family type. The first matching
    /// `BimDefinition::Type` in id order wins; the whole definition table is
    /// committed as one revision and one undo step. A value identical to the
    /// stored text is a successful no-op with no revision or history entry.
    pub(crate) fn family_type_edit(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::FamilyTypeEdit(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "familytypeedit.payload",
                    "FAMILYTYPEEDIT needs <family> <type> <parameter> <value> as the typed \
                     FamilyTypeEdit payload",
                ))
            }
        };
        validate_required_field("family", &input.family, "familytypeedit.family")?;
        validate_required_field("type", &input.type_name, "familytypeedit.type")?;
        validate_required_field("parameter", &input.parameter, "familytypeedit.parameter")?;
        if input.value.chars().any(char::is_control) {
            return Err(invalid(
                "familytypeedit.value",
                "value contains a control character",
            ));
        }

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("familytypeedit.definitions", "document not open"))?
            .drawing
            .clone();
        let (id, set_index, property_index, old_value, mut updated) = {
            let definitions = drawing.bim_definitions();
            let Some(definition) = definitions.iter().find(|definition| match *definition {
                BimDefinition::Type { name, psets, .. } => {
                    name == &input.type_name && family_name_matches(psets, &input.family)
                }
                _ => false,
            }) else {
                return Err(invalid(
                    "familytypeedit.not_found",
                    format!(
                        "no loaded family type `{}` of family `{}` in the BIM definition table",
                        input.type_name, input.family
                    ),
                ));
            };
            let updated: BimDefinition = definition.clone();
            let id = updated.id().to_string();
            let BimDefinition::Type { psets, .. } = &updated else {
                unreachable!("the find filter accepts only Type rows");
            };
            let Some((set_index, property_index)) = locate_parameter(psets, &input.parameter)
            else {
                return Err(invalid(
                    "familytypeedit.parameter_not_found",
                    format!(
                        "family type `{}` / `{}` has no editable parameter named `{}`",
                        input.family, input.type_name, input.parameter
                    ),
                ));
            };
            let old_value = psets[set_index].properties[property_index].value.clone();
            (id, set_index, property_index, old_value, updated)
        };

        if matches!(&old_value, BimValue::Text(text) if text == &input.value) {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![applied_diagnostic(
                    &input,
                    &id,
                    &old_value,
                    " (nothing written)",
                )],
                measurement: None,
                point_report: None,
            });
        }

        {
            let BimDefinition::Type { psets, .. } = &mut updated else {
                unreachable!("the matched row is a Type row");
            };
            psets[set_index].properties[property_index].value = BimValue::Text(input.value.clone());
        }
        let mut next = drawing.bim_definitions().clone();
        next.upsert(updated)
            .map_err(|error| invalid("familytypeedit.definitions", error))?;

        let transaction = next_transaction_id();
        let reason = format!(
            "FAMILYTYPEEDIT {} {} {}",
            input.family, input.type_name, input.parameter
        );
        let mut candidate = drawing.as_ref().clone();
        let change_set = candidate
            .apply_bim_definitions(next, transaction, &reason)
            .map_err(|error| invalid("familytypeedit.definitions", error))?;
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
                    "familytypeedit.definitions",
                    format!("recording the undo step: {error}"),
                )
            })?;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| invalid("familytypeedit.definitions", "document not open"))?;
        document.drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![applied_diagnostic(&input, &id, &old_value, "")],
            measurement: None,
            point_report: None,
        })
    }
}

/// The successful `familytypeedit.applied` diagnostic.
fn applied_diagnostic(
    input: &FamilyTypeEditInput,
    id: &str,
    old_value: &BimValue,
    suffix: &str,
) -> Diagnostic {
    Diagnostic {
        object: None,
        code: "familytypeedit.applied".into(),
        message: format!(
            "FAMILYTYPEEDIT: family `{}` type `{}` parameter `{}` on `{id}`: {} -> {:?}{suffix}",
            input.family,
            input.type_name,
            input.parameter,
            describe_bim_value(old_value),
            input.value,
        ),
    }
}

/// A required field: non-blank and free of control characters.
fn validate_required_field(field: &str, value: &str, code: &str) -> CadResult<()> {
    if value.trim().is_empty() {
        return Err(invalid(code, format!("{field} must not be empty")));
    }
    if value.chars().any(char::is_control) {
        return Err(invalid(
            code,
            format!("{field} contains a control character"),
        ));
    }
    Ok(())
}

/// The `Family/Name` text of a type definition equals `family` exactly.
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

/// The `(pset index, property index)` of an editable parameter.
///
/// `Revit Type Parameters` is searched first; the remaining sets are searched
/// in stored order, skipping the `Family` identity set and the
/// `Revit Type Parameter Metadata` set.
fn locate_parameter(psets: &[BimPropertySet], parameter: &str) -> Option<(usize, usize)> {
    psets
        .iter()
        .enumerate()
        .filter(|(_, set)| set.name == REVIT_TYPE_PARAMETERS)
        .find_map(|(set_index, set)| {
            set.properties
                .iter()
                .position(|property| property.name == parameter)
                .map(|property_index| (set_index, property_index))
        })
        .or_else(|| {
            psets
                .iter()
                .enumerate()
                .filter(|(_, set)| set.name != FAMILY_SET && set.name != REVIT_TYPE_METADATA)
                .find_map(|(set_index, set)| {
                    set.properties
                        .iter()
                        .position(|property| property.name == parameter)
                        .map(|property_index| (set_index, property_index))
                })
        })
}

/// Human-readable stored value for the `familytypeedit.applied` diagnostic.
fn describe_bim_value(value: &BimValue) -> String {
    match value {
        BimValue::Text(text) => format!("{text:?}"),
        BimValue::Real { value, unit, .. } => match unit.as_deref() {
            Some(unit) => format!("{value} {unit}"),
            None => format!("{value}"),
        },
        BimValue::Integer(value) => format!("{value}"),
        BimValue::Bool(value) => format!("{value}"),
        BimValue::Null => "null".to_string(),
    }
}
