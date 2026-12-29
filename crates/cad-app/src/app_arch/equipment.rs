//! `MECHANICALEQUIPMENT`, `PLUMBINGFIXTURE`, `ELECTRICALEQUIPMENT` and
//! `LIGHTINGFIXTURE` (stub refusals until the Wave-2 implementation replaces
//! this file).

use super::*;

/// The four equipment kinds sharing one box-shaped command family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EquipmentKind {
    Mechanical,
    Plumbing,
    Electrical,
    Lighting,
}

impl EquipmentKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Mechanical => "mechanicalequipment",
            Self::Plumbing => "plumbingfixture",
            Self::Electrical => "electricalequipment",
            Self::Lighting => "lightingfixture",
        }
    }
}

impl Application {
    /// `MECHANICALEQUIPMENT|PLUMBINGFIXTURE|ELECTRICALEQUIPMENT|LIGHTINGFIXTURE
    /// <x> <y> <width> <depth> <height> [name]`.
    pub(crate) fn build_equipment(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
        kind: EquipmentKind,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            &format!("{}.not_implemented", kind.label()),
            format!("{} is not implemented yet", kind.label()),
        ))
    }
}
