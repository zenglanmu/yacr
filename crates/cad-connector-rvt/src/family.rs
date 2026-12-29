//! Revit family (`PartAtom`) metadata: family identity, categories and types.
//!
//! A Revit family / family template (`.rfa`/`.rft`) has no `ProjectInformation`
//! stream. Its Atom metadata lives in the `PartAtom` stream as plain XML: the
//! entry's `<title>` names the family, its categories/taxonomies describe what
//! it is, and its `<A:family>` table lists one `<A:part>` per family type with
//! the type's saved parameter values and parameter metadata.
//!
//! Everything here is read from `rvt::part_atom` as `rvt` parsed it:
//!
//! * the family name is `entry_title.or(title)` (trimmed, non-empty); only when
//!   both are absent/blank does it fall back to the non-empty constant
//!   `"Family"`;
//! * a type whose own name is empty is **skipped and counted** — no type name
//!   is invented;
//! * `parameter.value` is kept verbatim as Revit printed it (for example
//!   `762.00` in `units`, or `2' - 0"` on an imperial family). The metadata
//!   attributes (`displayName`, `typeOfParameter`, `units`, `type`) are kept
//!   beside it, never folded into the value.

use cad_connector_core::ImportLimits;
use cad_domain::{CadError, CadResult};
use rvt::reader::OpenLimits;
use rvt::RevitFile;

use crate::{FAMILY_NO_GEOMETRY, NOT_A_REVIT_FILE, RVT_OPEN_LIMITS};

/// One taxonomy entry from the family's Atom metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyTaxonomy {
    pub term: String,
    pub label: String,
}

/// One saved type parameter of a [`FamilyType`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyParameter {
    /// The element's name in the type table (`Width`).
    pub name: String,
    /// `displayName` (`Width`), when Revit wrote one.
    pub display_name: Option<String>,
    /// `type` (`system`, `custom`, `shared`), when present.
    pub kind: Option<String>,
    /// `typeOfParameter` (`Length`, `Material`, ...), when present.
    pub type_of_parameter: Option<String>,
    /// `units` (`mm`), absent on imperial lengths.
    pub units: Option<String>,
    /// The value exactly as Revit printed it.
    pub value: String,
}

/// One family type recovered from the `PartAtom` type table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyType {
    /// The type's name (`600 x 2100mm`); never empty in a read metadata block.
    pub name: String,
    pub parameters: Vec<FamilyParameter>,
}

/// Family identity and type table read from `PartAtom`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyMetadata {
    /// The family's own name (`entry_title` or `title`, trimmed).
    pub name: String,
    pub id: Option<String>,
    pub updated: Option<String>,
    /// Non-empty category terms, in the stream's order.
    pub categories: Vec<String>,
    pub taxonomies: Vec<FamilyTaxonomy>,
    pub omniclass: Option<String>,
    /// Named types, in the stream's order. Types with an empty name are not
    /// listed; [`Self::skipped_unnamed_types`] counts them.
    pub types: Vec<FamilyType>,
    /// Types the stream listed whose name was empty, so none was invented.
    pub skipped_unnamed_types: usize,
    /// Parameters across all types whose name and `displayName` were both
    /// empty, so no property could be named for them.
    pub skipped_unnamed_parameters: usize,
}

fn trimmed(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn trim_opt(value: Option<&str>) -> Option<String> {
    value.and_then(trimmed)
}

/// The family name: `entry_title`, else `title`, trimmed; `"Family"` only when
/// both are missing/blank.
fn family_name(entry_title: Option<&str>, title: Option<&str>) -> String {
    entry_title
        .and_then(trimmed)
        .or_else(|| title.and_then(trimmed))
        .unwrap_or_else(|| "Family".to_string())
}

/// Read the family metadata from an open `RevitFile`.
///
/// Returns `None` when the `PartAtom` stream cannot be read or parsed, or its
/// type table cannot be parsed (the caller keeps the explicit family refusal
/// for that case). A readable stream with zero useful types still yields
/// metadata; no type name is ever invented.
pub fn read_family(file: &mut RevitFile) -> Option<FamilyMetadata> {
    let atom = file.part_atom().ok()?;
    let upstream_types = atom.family_types().ok()?;

    let mut types = Vec::new();
    let mut skipped_unnamed_types = 0usize;
    let mut skipped_unnamed_parameters = 0usize;
    for upstream_type in upstream_types {
        let Some(name) = trimmed(&upstream_type.name) else {
            skipped_unnamed_types += 1;
            continue;
        };
        let mut parameters = Vec::new();
        for parameter in upstream_type.parameters {
            let parameter_name = trimmed(&parameter.name)
                .or_else(|| parameter.display_name.as_deref().and_then(trimmed));
            if parameter_name.is_none() {
                skipped_unnamed_parameters += 1;
                continue;
            }
            parameters.push(FamilyParameter {
                // Keep the raw name and display name; the mapping falls back to
                // `display_name` only when `name` is blank.
                name: parameter.name.trim().to_string(),
                display_name: trim_opt(parameter.display_name.as_deref()),
                kind: trim_opt(parameter.kind.as_deref()),
                type_of_parameter: trim_opt(parameter.type_of_parameter.as_deref()),
                units: trim_opt(parameter.units.as_deref()),
                value: parameter.value.trim().to_string(),
            });
        }
        types.push(FamilyType { name, parameters });
    }

    let categories = atom
        .categories
        .iter()
        .filter_map(|category| trimmed(&category.term))
        .collect();
    let taxonomies = atom
        .taxonomies
        .iter()
        .filter_map(|taxonomy| {
            let term = trimmed(&taxonomy.term)?;
            let label = taxonomy.label.trim().to_string();
            Some(FamilyTaxonomy { term, label })
        })
        .collect();

    Some(FamilyMetadata {
        name: family_name(atom.entry_title.as_deref(), atom.title.as_deref()),
        id: trim_opt(atom.id.as_deref()),
        updated: trim_opt(atom.updated.as_deref()),
        categories,
        taxonomies,
        omniclass: trim_opt(atom.omniclass.as_deref()),
        types,
        skipped_unnamed_types,
        skipped_unnamed_parameters,
    })
}

/// Open one `.rfa`/`.rft` container and read its `PartAtom` family metadata.
///
/// This is the family-only entry point for a command that imports a family's
/// type table into an existing document (`LOADFAMILY`/`LOADFAMILYTYPE`). It
/// uses the same [`OpenLimits`] as the RVT import lane and refuses anything
/// whose `PartAtom` type table cannot be read, rather than reporting an empty
/// family. It never runs the geometry export.
///
/// A real family without a `PartAtom` stream is refused here with the stable
/// [`FAMILY_NO_GEOMETRY`] marker: the native `FamilyTypeTable` reader
/// (`rvt::research::native_family_types`) carries no family name, taxonomy or
/// printed parameter units, so turning it into these metadata rows would
/// invent values; it is not used as a fallback.
pub fn read_family_bytes(bytes: Vec<u8>, limits: &ImportLimits) -> CadResult<FamilyMetadata> {
    let open_limits = OpenLimits {
        max_file_bytes: limits.max_file_bytes as u64,
        ..OpenLimits::default()
    };
    let mut file =
        RevitFile::open_bytes_with_limits(bytes, open_limits).map_err(|error| match error {
            rvt::Error::Cancelled => CadError::Cancelled,
            rvt::Error::TooLarge { what, size, limit } => CadError::InvalidInput(format!(
                "{RVT_OPEN_LIMITS}: rvt reading {what} needs {size} bytes, over the \
                 {limit} byte limit"
            )),
            rvt::Error::NotACfbFile => CadError::CorruptData(format!(
                "{NOT_A_REVIT_FILE}: the input does not start with the OLE/CFB magic \
                 D0 CF 11 E0 A1 B1 1A E1"
            )),
            other => CadError::CorruptData(format!(
                "loadfamily.parse: rvt could not open the container: {other}"
            )),
        })?;
    read_family(&mut file).ok_or_else(|| {
        CadError::Unsupported(format!(
            "{FAMILY_NO_GEOMETRY}: this is not a readable Revit family / family template \
             (.rfa/.rft): its PartAtom metadata / type table could not be read"
        ))
    })
}
