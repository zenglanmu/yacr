//! `SETTYPE <family> <type>`: switch the selected BIM elements to a loaded
//! family type definition.
//!
//! `LOADFAMILY`/`LOADFAMILYTYPE` write Revit family type rows into the
//! document's shared `tables/bim-definitions.json` table (id
//! `type:rvt-family:<family>:<type>`, family name in the `Family`/`Name` text
//! property). Each BIM element references one of those rows verbatim through
//! its `element_type` field (`"type"` in the persisted block), and
//! `selection_bim::type_name` resolves that reference back to the row's display
//! name. This command is the official type-selector write path: it points the
//! selected elements at a row that already exists in the document; it never
//! creates, renames or edits a definition row.
//!
//! # Grammar
//!
//! `SETTYPE <family> <type>`
//!
//! The session layer turns the command line into `SetTypeInput`
//! (`ArchCommand::SetType`); this module also exports
//! [`parse_set_type_argument`] so the argument layer and the tests share one
//! two-field grammar, identical to `FAMILYTYPEEDIT`'s four-field grammar: each
//! field is either a double-quoted field (spaces allowed; `\"` yields `"` and
//! `\\` yields `\`, every other backslash stays literal, and the closing quote
//! must be followed by whitespace or the end of the argument) or an unquoted run
//! of non-whitespace characters (a `"` that is not the first character is a
//! literal character). Fields are separated by whitespace. Anything other than
//! exactly two fields, an unterminated quote, text attached to a closing quote
//! or a raw control character is `settype.argument` at the argument layer. The
//! application refuses a payload of the wrong shape as `settype.payload`.
//!
//! # Matching and selection rules
//!
//! * `family` and `type` must be non-blank and control-character free after
//!   trimming (`settype.family`, `settype.type`); a blank selector is refused,
//!   never treated as a wildcard. The trimmed strings are matched **exactly**
//!   (case-sensitive, no other normalisation) against the stored row: the type
//!   row's own `name` and the `Family`/`Name` text property of its `Family`
//!   property set. There is no separate `family` field on
//!   `BimDefinition::Type`; the family name only lives in that property set
//!   (the same lookup `FAMILYTYPEEDIT` uses).
//! * The family selector locates the row across all loaded families: two
//!   families that both define a `Type A` are distinguished by the family
//!   name. The reference written to `element_type` is the definition row's own
//!   composite id (`BimDefinition::id`), the exact string `LOADFAMILY` wrote
//!   and `selection_bim::type_name` resolves.
//! * No matching type row is `settype.not_found` and the message names both
//!   the family and the type. More than one matching row (an ambiguous table)
//!   or a matching row that is malformed (fails the `cad_db` definition shape
//!   check, carries conflicting `Family/Name` values or a non-text
//!   `Family/Name`) is `settype.type` and nothing is written.
//! * The selection is the session selection (`session.selection`) and has the
//!   same whole top-level entity rule as `WORKSETS`/`DESIGNOPTIONS`: 1..=64
//!   references, all in the command document, all existing, no block-member
//!   instance path and no sub-element (`settype.selection` otherwise).
//! * Every selected entity must already carry a BIM element
//!   (`drawing.bim_element(id)`); a selection containing an entity without one
//!   is `settype.not_bim` and the whole command refuses before any write.
//! * For every selected entity whose `element_type` is not already the chosen
//!   reference, `element_type` is set to `Some(reference)` and every other
//!   BIM field (`category`, `name`, `source`, `level`, `material`, `psets`,
//!   `evidence`) is preserved. Entity geometry is untouched.
//!
//! # One revision, one undo step
//!
//! The changed BIM rows are written through
//! [`cad_db::DrawingDatabase::apply_bim_updates`] in one transaction (one
//! revision, one `ChangeSet`, the addressed element shards marked dirty) and
//! recorded as one undo step carrying the exact before/after rows
//! ([`cad_db::BimPatch`]) via `publish_candidate_with_bim`. Undo restores the
//! previous `element_type` and every other original field; redo replays the
//! switched rows. When every selected element already carries the chosen type
//! the command is a successful no-op: no revision, no undo step, no change
//! set, and the `settype.applied` diagnostic says `nothing written`.
//! `outcome.objects` is the selected entity ids in ascending order; the
//! successful `settype.applied` message records the family, the type name, the
//! resolved definition reference, the selected count, the changed count and
//! the entity ids. Every refusal happens before the document is touched.

use std::collections::BTreeSet;
use std::fmt;

use cad_db::{
    BimDefinition, BimElement, BimPatch, BimPropertySet, BimValue, DrawingDatabase,
    BIM_MAX_STRING_BYTES,
};
use cad_history::DrawingUndoRecord;

use super::*;
use crate::app_drawing::next_transaction_id;

/// Most selected whole entities one `SETTYPE` accepts.
const MAX_SET_TYPE_SELECTION: usize = 64;
/// The property set that carries the family identity on a type row.
const FAMILY_SET: &str = "Family";
/// The family-name property inside [`FAMILY_SET`].
const FAMILY_NAME_PROPERTY: &str = "Name";

/// Why a `SETTYPE` argument line is outside the two-field grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetTypeArgumentError {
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

impl fmt::Display for SetTypeArgumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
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

/// Parse one `SETTYPE` argument line into the two payload fields.
///
/// The grammar is documented at the module level: two whitespace-separated
/// fields, each an unquoted run of non-whitespace characters or a double-quoted
/// field with `\"`/`\\` escapes (other backslashes stay literal). Empty quoted
/// fields are preserved here; the application rejects an empty family or type.
pub fn parse_set_type_argument(argument: &str) -> Result<SetTypeInput, SetTypeArgumentError> {
    if argument.chars().any(char::is_control) {
        return Err(SetTypeArgumentError::ControlCharacter);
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
                return Err(SetTypeArgumentError::UnclosedQuote);
            }
            if let Some(&next) = chars.peek() {
                if !next.is_whitespace() {
                    return Err(SetTypeArgumentError::TrailingCharacters);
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
            return Err(SetTypeArgumentError::FieldCount(fields.len()));
        }
    }
    if fields.is_empty() {
        return Err(SetTypeArgumentError::Empty);
    }
    if fields.len() != 2 {
        return Err(SetTypeArgumentError::FieldCount(fields.len()));
    }
    let mut fields = fields.into_iter();
    Ok(SetTypeInput {
        family: fields.next().expect("length checked"),
        type_name: fields.next().expect("length checked"),
    })
}

impl Application {
    /// `SETTYPE <family> <type>`: switch the selected BIM elements to one
    /// loaded family type definition.
    ///
    /// One revision and one undo step when anything changes; a successful
    /// no-op when every selected element already carries the chosen type; every
    /// refusal writes nothing.
    pub(crate) fn set_type(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SetType(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "settype.payload",
                    "SETTYPE needs <family> <type> as the typed SetType payload",
                ))
            }
        };
        let family = validate_selector("family", &input.family, "settype.family")?;
        let type_name = validate_selector("type", &input.type_name, "settype.type")?;

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("settype.selection", "document not open"))?
            .drawing
            .clone();

        let type_reference = find_type_reference(drawing.as_ref(), &family, &type_name)?;
        let selected = selected_entities(drawing.as_ref(), session, document_id)?;

        let mut updates: Vec<(EntityId, BimElement)> = Vec::new();
        let mut before_elements: Vec<(EntityId, BimElement)> = Vec::new();
        for id in &selected {
            let before = drawing
                .bim_element(*id)
                .ok_or_else(|| {
                    invalid(
                        "settype.not_bim",
                        format!(
                            "selected entity {} has no BIM element; SETTYPE only switches \
                             elements with a BIM identity",
                            id.0
                        ),
                    )
                })?
                .clone();
            if before.element_type.as_deref() == Some(type_reference.as_str()) {
                continue;
            }
            let mut after = before.clone();
            after.element_type = Some(type_reference.clone());
            DrawingDatabase::validate_bim_element_row(&after).map_err(|error| {
                invalid(
                    "settype.type",
                    format!(
                        "selected entity {} cannot carry type reference `{type_reference}`: \
                         {error}",
                        id.0
                    ),
                )
            })?;
            before_elements.push((*id, before));
            updates.push((*id, after));
        }

        let ids: Vec<ObjectId> = selected.iter().map(|id| ObjectId(id.0)).collect();
        let ids_text = selected
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let applied_message = |changed: usize, suffix: &str| Diagnostic {
            object: None,
            code: "settype.applied".into(),
            message: format!(
                "SETTYPE: family `{family}` type `{type_name}` -> type definition \
                 `{type_reference}`; {} selected, {changed} changed (ids: {ids_text}){suffix}",
                selected.len()
            ),
        };

        if updates.is_empty() {
            return Ok(CommandOutcome {
                objects: ids,
                changes: None,
                diagnostics: vec![applied_message(0, " (nothing written)")],
                measurement: None,
                point_report: None,
            });
        }

        let transaction = next_transaction_id();
        let reason = format!("SETTYPE {family} {type_name}");
        let changed = updates.len();
        let mut candidate = drawing.as_ref().clone();
        let change_set = candidate
            .apply_bim_updates(&reason, transaction, &updates)
            .map_err(|error| {
                invalid(
                    "settype.type",
                    format!("writing the selected element type: {error}"),
                )
            })?;
        let mut patches: Vec<BimPatch> = Vec::with_capacity(before_elements.len());
        for (id, before) in before_elements {
            let after = candidate.bim_element(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("SETTYPE: BIM element {} vanished", id.0))
            })?;
            patches.push(BimPatch {
                id,
                before: Some(before),
                after: Some(after),
            });
        }
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(change_set.transaction, reason, Vec::new()),
            patches,
        )?;
        Ok(CommandOutcome {
            objects: ids,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![applied_message(changed, "")],
            measurement: None,
            point_report: None,
        })
    }
}

/// A required selector field: control-character free, non-blank after trimming,
/// within the BIM per-string budget. Returns the trimmed value.
fn validate_selector(field: &str, value: &str, code: &str) -> CadResult<String> {
    if value.chars().any(char::is_control) {
        return Err(invalid(
            code,
            format!("{field} contains a control character"),
        ));
    }
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid(code, format!("{field} must not be empty")));
    }
    if trimmed.len() > BIM_MAX_STRING_BYTES {
        return Err(invalid(
            code,
            format!(
                "{field} is {} bytes, over the {BIM_MAX_STRING_BYTES}-byte BIM string budget",
                trimmed.len()
            ),
        ));
    }
    Ok(trimmed.to_string())
}

/// The composite id of the one loaded type row named `<type>` in family
/// `<family>`, or a named refusal.
fn find_type_reference(
    drawing: &DrawingDatabase,
    family: &str,
    type_name: &str,
) -> CadResult<String> {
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
        if !family_names.iter().any(|candidate| *candidate == family) {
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
        return Err(invalid("settype.type", detail));
    }
    match matches.len() {
        0 => Err(invalid(
            "settype.not_found",
            format!(
                "no loaded family type `{type_name}` of family `{family}` in the BIM definition \
                 table"
            ),
        )),
        1 => {
            let id = matches[0].id();
            if id.is_empty() {
                return Err(invalid(
                    "settype.type",
                    format!(
                        "the type definition for family `{family}` type `{type_name}` has an \
                         empty id"
                    ),
                ));
            }
            Ok(id.to_string())
        }
        count => Err(invalid(
            "settype.type",
            format!(
                "{count} loaded type definitions match family `{family}` type `{type_name}`; \
                 SETTYPE requires exactly one"
            ),
        )),
    }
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

/// Validate the selection and return the selected whole top-level entity ids in
/// ascending order. Every selected entity must carry a BIM element.
fn selected_entities(
    drawing: &DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
) -> CadResult<Vec<EntityId>> {
    let refs = session.selection.refs();
    if refs.is_empty() || refs.len() > MAX_SET_TYPE_SELECTION {
        return Err(invalid(
            "settype.selection",
            format!(
                "select 1..={MAX_SET_TYPE_SELECTION} whole top-level entities to set the type; \
                 {} row(s) are selected",
                refs.len()
            ),
        ));
    }
    let mut ids = BTreeSet::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "settype.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "settype.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; SETTYPE \
                     takes whole top-level entities",
                    reference.entity.0
                ),
            ));
        }
        if drawing.entity(reference.entity).is_none() {
            return Err(invalid(
                "settype.selection",
                format!("selected entity {} does not exist", reference.entity.0),
            ));
        }
        ids.insert(reference.entity);
    }
    let ids: Vec<EntityId> = ids.into_iter().collect();
    for id in &ids {
        if drawing.bim_element(*id).is_none() {
            return Err(invalid(
                "settype.not_bim",
                format!(
                    "selected entity {} has no BIM element; SETTYPE only switches elements \
                     with a BIM identity",
                    id.0
                ),
            ));
        }
    }
    Ok(ids)
}
