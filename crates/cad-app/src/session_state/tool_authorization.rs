//! The Work-only command(s) each session tool parameter is authorized against.
//!
//! Split out of `session_state.rs` to keep that module inside the code-size limit;
//! the mapping function keeps its original body (now a slice, so one parameter can
//! belong to more than one Work-only command) and is re-exported by the parent so
//! the parameter channel's authorization is unchanged.

use super::*;

/// The Work-only commands a [`ToolParameter`] is authorized against.
///
/// `PolygonSides` keeps its original authorization (`CreatePolygon`) exactly as
/// before the migration. `FilletRadius` belongs to the FILLET edit command and the
/// two `ChamferDistance`s belong to **both** corner commands that read them: the
/// 2D CHAMFER (ADR 0016 decision C) and the 3D `CHAMFEREDGE` (ADR-0036 P2.0). The
/// array parameters belong to the ARRAYRECT/ARRAYPOLAR edit commands (ADR 0016
/// decision D). A Viewer-mode set is refused exactly like the create commands.
pub(crate) fn authorizing_commands(parameter: ToolParameter) -> &'static [CommandId] {
    match parameter {
        ToolParameter::PolygonSides => &[CommandId::CreatePolygon],
        // LINE's typed dimensions are read by the LINE create command, so a
        // Viewer-mode set is refused exactly like the other create parameters.
        ToolParameter::LineLength | ToolParameter::LineAngle => &[CommandId::CreateLine],
        // RECTANG's typed extents are read by the rectangle create command.
        ToolParameter::RectWidth | ToolParameter::RectHeight => &[CommandId::CreateRectangle],
        // CIRCLE's typed radius and side count are read by the centre/edge
        // create command.
        ToolParameter::CircleRadius | ToolParameter::CircleSides => &[CommandId::CreateCircle],
        // ROTATE's typed angle is read by the rotate edit command.
        ToolParameter::RotateAngle => &[CommandId::RotateEntities],
        // MOVE's typed distance and its array suffix are read by the move edit
        // command.
        ToolParameter::MoveDistance
        | ToolParameter::MoveArrayCount
        | ToolParameter::MoveArrayMode => &[CommandId::MoveEntities],
        // SCALE's typed factor is read by the scale edit command.
        ToolParameter::ScaleFactor => &[CommandId::ScaleEntities],
        // OFFSET's typed distance is read by the offset edit command.
        ToolParameter::OffsetDistance => &[CommandId::OffsetEntity],
        // PRESSPULL's signed distance is read by the face-move command.
        ToolParameter::PressPullDistance => {
            &[CommandId::Extended(crate::ExtendedCommandId::PressPull)]
        }
        // EXTRUDE's signed distance is read by the profile-extrusion command.
        ToolParameter::ExtrudeDistance => &[CommandId::Extended(crate::ExtendedCommandId::Extrude)],
        // The mid-plane flag is read by both the profile extrusion and the
        // through-all profile cut; both are Work-only commands.
        ToolParameter::ExtrudeSymmetric => &[
            CommandId::Extended(crate::ExtendedCommandId::Extrude),
            CommandId::Extended(crate::ExtendedCommandId::ExtrudeCut),
        ],
        ToolParameter::RevolveAngle | ToolParameter::RevolveAxis => {
            &[CommandId::Extended(crate::ExtendedCommandId::Revolve)]
        }
        ToolParameter::ExplodeDistance => &[CommandId::Extended(
            crate::ExtendedCommandId::ExplodeAssembly,
        )],
        ToolParameter::WeldSymbolKind
        | ToolParameter::WeldSymbolLength
        | ToolParameter::WeldSymbolAngle => &[CommandId::WeldSymbol],
        ToolParameter::DatumPlaneAxis | ToolParameter::DatumPlaneOffset => &[CommandId::DatumPlane],
        ToolParameter::DatumAxisAxis | ToolParameter::DatumAxisOffset => &[CommandId::DatumAxis],
        ToolParameter::DraftCheckAxis | ToolParameter::DraftCheckMinAngle => {
            &[CommandId::DraftCheck]
        }
        ToolParameter::ThickenDistance => &[CommandId::Extended(crate::ExtendedCommandId::Thicken)],
        // INTERFERE's create flag is read only by INTERFERE, so a Viewer-mode set
        // is refused exactly like the other Work-only parameters.
        ToolParameter::InterfereCreate => {
            &[CommandId::Extended(crate::ExtendedCommandId::Interfere)]
        }
        // SWEEP reads the total twist when it builds the swept solid, so a
        // Viewer-mode set is refused exactly like the other Work-only tools.
        ToolParameter::SweepTwist | ToolParameter::SweepTwistLaw => {
            &[CommandId::Extended(crate::ExtendedCommandId::Sweep)]
        }
        ToolParameter::FilletRadius => &[
            CommandId::FilletLines,
            // ADR-0036 P2.1c-2: FILLETEDGE reads the one session radius.
            CommandId::Extended(crate::ExtendedCommandId::FilletEdge),
        ],
        ToolParameter::ChamferDistanceA | ToolParameter::ChamferDistanceB => &[
            CommandId::ChamferLines,
            CommandId::Extended(crate::ExtendedCommandId::ChamferEdge),
        ],
        ToolParameter::ArrayRows
        | ToolParameter::ArrayColumns
        | ToolParameter::ArrayRowSpacing
        | ToolParameter::ArrayColumnSpacing => &[CommandId::ArrayRectangular],
        ToolParameter::ArrayItems
        | ToolParameter::ArrayFillAngle
        | ToolParameter::ArrayRotateItems => &[CommandId::ArrayPolar],
        // ALIGN (P4d): `AlignScale` is authorized against the ALIGN edit command,
        // so a Viewer-mode set is refused exactly like the other edit parameters.
        ToolParameter::AlignScale => &[CommandId::AlignEntities],
        // HATCH (P6b): every hatch parameter is authorized against the HATCH
        // create command, so a Viewer-mode set is refused exactly like the create
        // commands. HATCHPOINT (`hatch.internal_point`) reads the **same** channel
        // and is Work-only too, so this one authorization is exactly the mode gate
        // both captures need — there is no per-tool parameter gate and no second
        // hatch parameter set.
        ToolParameter::HatchPatternType
        | ToolParameter::HatchPattern
        | ToolParameter::HatchSpacing
        | ToolParameter::HatchAngle
        | ToolParameter::HatchDouble
        | ToolParameter::HatchStyle
        | ToolParameter::HatchGradientKind
        | ToolParameter::HatchGradientAngle
        | ToolParameter::HatchGradientColorA
        | ToolParameter::HatchGradientColorB => &[CommandId::Hatch],
        // TEXT (P7a): the glyph height is authorized against the TEXT create
        // command, so a Viewer-mode set is refused exactly like the other create
        // parameters. MTEXT captures with the **same** parameter (its only height
        // channel) and `CreateMText` is Work-only too, so this one authorization is
        // exactly the gate MTEXT needs — there is no second height parameter and no
        // per-kind authorization to drift.
        ToolParameter::TextHeight => &[CommandId::CreateText],
        // TEXT creation also owns the rotation: the `Text` payload has no rotation
        // field, so `textRotation` is read straight from this channel by
        // `create_text`. MTEXT consumes the same parameter (it has no rotation
        // parameter of its own), and `CreateMText` is Work-only too, so the one
        // authorization is exactly the gate both create commands need.
        ToolParameter::TextRotation => &[CommandId::CreateText],
        // MTEXT attachment is MTEXT-only, so it is authorized against the MTEXT
        // create command (`CreateMText` is Work-only, like every other parameter
        // command here).
        ToolParameter::MTextAttachment => &[CommandId::CreateMText],
        // The single-curve edit pair (2026-11-01): DIVIDE's segment count is
        // authorized against the DIVIDE command, and LENGTHEN's mode/amount
        // against the LENGTHEN command, so a Viewer-mode set is refused exactly
        // like every other Work-only parameter and there is no second gate.
        ToolParameter::DivideSegments => &[CommandId::Divide],
        ToolParameter::LengthenMode | ToolParameter::LengthenValue => &[CommandId::Lengthen],
        // SCALETEXT's factor is authorized against the SCALETEXT command, so a
        // Viewer-mode set is refused exactly like every other Work-only parameter.
        ToolParameter::ScaleTextFactor => &[CommandId::ScaleText],
        // DIMROTATED's dimension-line angle is authorized against the
        // DIMROTATED create command, so a Viewer-mode set is refused exactly
        // like every other Work-only parameter.
        ToolParameter::DimRotation => &[CommandId::DimRotated],
        // The interactive-shape selectors belong to their own edit command, so a
        // Viewer-mode set is refused exactly like the parameters above.
        ToolParameter::AlignPairs => &[CommandId::AlignEntities],
        ToolParameter::BreakFirstPoint => &[CommandId::Break],
        ToolParameter::DivideUseBlock => &[CommandId::Divide],
        ToolParameter::DivideAlignBlock => &[CommandId::Divide],
        // PLINE's uniform width belongs to the polyline create command, so a
        // Viewer-mode set is refused exactly like every other create parameter.
        ToolParameter::PolylineWidth => &[CommandId::CreatePolyline],
        // STRETCH's crossing-window mode belongs to the STRETCH edit command, so a
        // Viewer-mode set is refused exactly like every other Work-only parameter.
        ToolParameter::StretchWindow => &[CommandId::StretchEntities],
        // The transient dynamic-input lock keys are intercepted by
        // `SessionState::set_tool_parameter` before this table (their own
        // `apply_dyn_lock_parameter` refuses Viewer mode); the arm keeps the
        // match total and names a Work-only point command if the order changes.
        ToolParameter::DynLockX
        | ToolParameter::DynLockY
        | ToolParameter::DynLockDistance
        | ToolParameter::DynLockAngle
        | ToolParameter::DynLockClear => &[CommandId::CreateLine],
    }
}
