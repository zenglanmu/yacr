//! The small command-payload data types.
//!
//! Split out of `command_payload.rs` (2026-11-12) so both files stay inside the
//! 1000-line code gate. `command_payload.rs` re-exports every item, so the
//! public paths are unchanged.

#![allow(unused_imports, unused_macros)]
use cad_domain::{MLeaderLine, MLeaderPathType, Point3, SelectionRef};

mod m_insert_command;
mod two_line_command;
pub use m_insert_command::{
    AddSelectedCommand, CenterArm, CenterEditPayload, CenterLineCommand, CenterMarkCommand,
    FlipAxis, GuideCommand, MInsertCommand, MaterialCommand, SlotCenterMode,
};
pub use two_line_command::{
    AngularDimensionInput, MLeaderAlignCommand, MLeaderAlignMode, MLeaderAttachment,
    MLeaderContentSpec, MLeaderEditAction, MLeaderEditCommand, MLeaderLineOverrideField,
    MeasureGeomOption, MlEditCommand, MlEditMode, RadialDimensionCommand,
    RotatedLinearDimensionCommand, ShapeCommand, TextCaseMode, ToleranceCommand, TwoLineCommand,
};
