#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawToolKind {
    /// The point complement of the kind's **extended** form, when the first step
    /// captured a point instead of an entity pick, or `None` for every kind with
    /// a single fixed complement.
    ///
    /// DIMANGULAR is the one kind: the two-line form is two line picks plus the
    /// dimension-arc location ([`Self::arity`] = 3), and the three-point form is
    /// the vertex, the two side points and the same location = one more point.
    /// Both forms end in exactly one `DIMENSION` entity through the same command.
    pub fn extended_point_count(self) -> Option<usize> {
        match self {
            Self::DimAngular => Some(4),
            _ => None,
        }
    }

    /// Whether this operation captures **any** existing entity (an entity pick) as
    /// a step.
    ///
    /// TRIM/EXTEND are the two AutoCAD commands whose arguments are object
    /// selections, not arbitrary coordinates: the click is an entity pick, and
    /// an empty-space click is refused instead of being accepted as a point and
    /// resolved later. CHAMFER/FILLET share that shape (each step picks a straight
    /// line). DIMRADIUS/DIMDIAMETER/DIMCENTER add the radial family, whose **only**
    /// entry point is an arc/circle pick (ADR 0017 decision C): their first step is
    /// an entity pick even though a later step may be a free point.
    ///
    /// These kinds resolve their refs at capture time, so they are only ready once
    /// every entity-pick step has a real entity behind it.
    pub fn needs_picked_entities(self) -> bool {
        self.picked_step_count() > 0
    }

    /// Whether this operation's **last** step is a typed string rather than a
    /// point (ADR 0019 decision A.1).
    ///
    /// TEXT, TEXTEDIT, MLEADER and MTEXT carry the text step today. This is the
    /// single authority the capture state machine, the status projection
    /// (`awaiting_text`) and the UI prompt phase read; a UI must never infer
    /// "needs text" from `key` plus the point count, because `ready` alone cannot
    /// tell "missing points" from "missing text".
    pub fn requires_text(self) -> bool {
        matches!(
            self,
            Self::Text
                | Self::TextEdit
                | Self::MLeader
                | Self::MText
                | Self::InsertBlock
                | Self::BlockDefine
        )
    }
}
