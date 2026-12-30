//! `PROJECTINFO LIST|SET <field> <value...>|CLEAR <field>` payload.

/// `PROJECTINFO <action> [field] [value]`: the typed arguments of one
/// document project-information command. `action`, `field` and `value` are
/// validated by the action handler; the text parser validates the field token
/// case-insensitively and joins value tokens with one space.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectInfoInput {
    pub action: String,
    pub field: Option<String>,
    pub value: Option<String>,
}
