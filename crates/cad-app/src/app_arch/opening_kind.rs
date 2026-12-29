use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

/// Which hosted opening a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpeningKind {
    Door,
    Window,
    Opening,
}

impl OpeningKind {
    fn category(self) -> &'static str {
        match self {
            OpeningKind::Door => "door",
            OpeningKind::Window => "window",
            OpeningKind::Opening => "opening",
        }
    }

    fn label(self) -> &'static str {
        match self {
            OpeningKind::Door => "door",
            OpeningKind::Window => "window",
            OpeningKind::Opening => "opening",
        }
    }

    /// The declared defaults of the bare (ribbon) form; the typed form always
    /// carries explicit values.
    fn defaults(self) -> (f64, f64, f64) {
        match self {
            // (width, height, sill)
            OpeningKind::Door => (0.9, 2.1, 0.0),
            OpeningKind::Window => (1.2, 1.5, 0.9),
            OpeningKind::Opening => (1.0, 1.0, 0.9),
        }
    }

    /// Only doors and windows carry a leaf panel; `OPENING` is the bare hole.
    fn has_leaf(self) -> bool {
        matches!(self, OpeningKind::Door | OpeningKind::Window)
    }

    /// The typed forms that take a sill: `WINDOW` and `OPENING`.
    fn takes_sill(self) -> bool {
        matches!(self, OpeningKind::Window | OpeningKind::Opening)
    }
}

/// The wall an opening is hosted in, read from its stored BIM psets.
struct WallHost {
    id: EntityId,
    entity: DbEntity,
    body: Body3d,
    start: Point3,
    end: Point3,
    thickness: f64,
    base: f64,
    height: f64,
    /// The host wall's `Level` pset, copied onto the opening so it follows the
    /// same level move.
    level: Option<BimPropertySet>,
}

fn pset_real(element: &BimElement, set: &str, name: &str) -> Option<f64> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match property.value {
            cad_db::BimValue::Real { value, .. } => Some(value),
            _ => None,
        })
}
