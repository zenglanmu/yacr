//! The family type row-management payload (`FAMILYTYPE DELETE|RENAME`).
//!
//! Split from `arch.rs` to keep that file inside the code-size gate; the
//! `ArchCommand::FamilyType` variant lives there and imports this type.

/// `FAMILYTYPE DELETE <family> <type>` /
/// `FAMILYTYPE RENAME <family> <type> <new-type>`: rename or delete one loaded
/// BIM family type row.
#[derive(Debug, Clone, PartialEq)]
pub struct FamilyTypeInput {
    pub action: String,
    pub family: String,
    pub type_name: String,
    pub new_name: Option<String>,
}
