//! The selector -> interactive-tool routing table.
//!
//! Split out of `commands.rs` (which is at the file-size ceiling) with the
//! function body unchanged. `commands` re-exports it, so the
//! `commands::interaction_request_for` call site in `session` is unchanged.

use cad_app::CommandId;

/// The typed interaction request a selector starts, or `None` when the command
/// runs as an ordinary command (it needs a payload, or is a session-only toggle).
///
/// This is the **single** routing table between the command vocabulary and the
/// interactive tool captures: an `Some` value is submitted as
/// [`cad_app::interaction::InteractionRequest::BeginDraw`]/`BeginMeasurement`
/// and the tool owns the pointer from then on, while `None` falls through to
/// `dispatch_command` and the application refuses a payload-requiring command
/// explicitly instead of fabricating one.
///
/// Split out of `session::mod` (which stays inside the code-size limit) with its
/// body unchanged. The clipboard cluster is the one place where a kind pair
/// (`CopyBase`/`CutBase`) exists only because the typed request carries no
/// `CommandId`; the session records the command so the host can map the confirmed
/// payload by it.
pub(crate) fn interaction_request_for(
    id: CommandId,
) -> Option<cad_app::interaction::InteractionRequest> {
    use cad_app::interaction::InteractionRequest;
    use cad_app::DrawToolKind;
    use cad_app::MeasurementToolKind;

    match id {
        CommandId::CreateLine => Some(InteractionRequest::BeginDraw(DrawToolKind::Line)),
        // XLINE/RAY start their two-point construction-line capture (base, then a
        // through point); the commit stores one finite clipped segment.
        CommandId::CreateXLine => Some(InteractionRequest::BeginDraw(DrawToolKind::XLine)),
        CommandId::CreateRay => Some(InteractionRequest::BeginDraw(DrawToolKind::Ray)),
        CommandId::CreateCircle => Some(InteractionRequest::BeginDraw(DrawToolKind::Circle)),
        // The CIRCLE construction options start their own captures: two diameter
        // endpoints (2P), three points (3P) and a centre plus a diameter point (D).
        CommandId::CreateCircle2P => Some(InteractionRequest::BeginDraw(DrawToolKind::Circle2P)),
        CommandId::CreateCircle3P => Some(InteractionRequest::BeginDraw(DrawToolKind::Circle3P)),
        CommandId::CreateCircleDiameter => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::CircleDiameter))
        }
        CommandId::CreateCircleTtr => Some(InteractionRequest::BeginDraw(DrawToolKind::CircleTtr)),
        CommandId::CreateArc => Some(InteractionRequest::BeginDraw(DrawToolKind::Arc)),
        CommandId::CreateArc2Point => Some(InteractionRequest::BeginDraw(DrawToolKind::Arc2Point)),
        CommandId::CreatePolyline => Some(InteractionRequest::BeginDraw(DrawToolKind::Polyline)),
        // SKETCH is the freehand capture: the press starts the stroke, the
        // release commits it through the same command with the sampled points.
        CommandId::Sketch => Some(InteractionRequest::BeginDraw(DrawToolKind::Freehand)),
        // CAMERA is the two-point eye/target placement (view-only).
        CommandId::PositionCamera => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::PositionCamera))
        }
        // WALK / LOOK AROUND are one-point view navigation captures.
        CommandId::Walk => Some(InteractionRequest::BeginDraw(DrawToolKind::Walk)),
        CommandId::LookAround => Some(InteractionRequest::BeginDraw(DrawToolKind::LookAround)),
        // WIPEOUT starts the open-ended polygon capture (first point, then every
        // further boundary point, Enter finishes); the command stores one mask.
        CommandId::Wipeout => Some(InteractionRequest::BeginDraw(DrawToolKind::Wipeout)),
        CommandId::CreateRectangle => Some(InteractionRequest::BeginDraw(DrawToolKind::Rectang)),
        CommandId::CreateEllipse => Some(InteractionRequest::BeginDraw(DrawToolKind::Ellipse)),
        CommandId::CreatePolygon => Some(InteractionRequest::BeginDraw(DrawToolKind::Polygon)),
        // POLYGON CIRCUMSCRIBED starts its own two-point capture (centre, then a
        // point on the tangent circle); the command derives the tangent ring.
        CommandId::CreatePolygonCircumscribed => Some(InteractionRequest::BeginDraw(
            DrawToolKind::PolygonCircumscribed,
        )),
        CommandId::CreatePoint => Some(InteractionRequest::BeginDraw(DrawToolKind::Point)),
        CommandId::CreateSpline => Some(InteractionRequest::BeginDraw(DrawToolKind::Spline)),
        // INSERT starts the point-then-name capture: one insertion point, then the
        // block name through the same terminal `cad_set_tool_text` channel TEXT
        // uses. The name resolves against the drawing's block metadata.
        CommandId::InsertBlock => Some(InteractionRequest::BeginDraw(DrawToolKind::InsertBlock)),
        // BLOCK takes the current selection as its members, one base point, then
        // the new block name through the same terminal `cad_set_tool_text`
        // channel. Work-only.
        CommandId::DefineBlock => Some(InteractionRequest::BeginDraw(DrawToolKind::BlockDefine)),
        // TEXT starts the text tool: its point complement is one insertion
        // point, then the terminal text arrives through the dedicated
        // `cad_set_tool_text` channel (ADR 0019 decision A.1) — never through
        // this command line, which carries a command name only.
        CommandId::CreateText => Some(InteractionRequest::BeginDraw(DrawToolKind::Text)),
        // MTEXT starts the two-corner text tool: the first corner is the
        // insertion point, the opposite corner supplies the wrap width, and
        // the terminal text arrives through the same `cad_set_tool_text`
        // channel TEXT uses (one text step, no second capture path).
        CommandId::CreateMText => Some(InteractionRequest::BeginDraw(DrawToolKind::MText)),
        // MLEADER starts the leader tool: two points (arrow, landing) then the
        // same terminal text channel TEXT uses (ADR 0019 decision F.2).
        CommandId::MLeader => Some(InteractionRequest::BeginDraw(DrawToolKind::MLeader)),
        // TEXTEDIT starts the edit tool: an entity pick of the text to edit,
        // then the same terminal text channel (ADR 0020 amendment A).
        CommandId::TextEdit => Some(InteractionRequest::BeginDraw(DrawToolKind::TextEdit)),
        CommandId::DimLinear => Some(InteractionRequest::BeginDraw(DrawToolKind::DimLinear)),
        CommandId::DimAligned => Some(InteractionRequest::BeginDraw(DrawToolKind::DimAligned)),
        CommandId::DimRadius => Some(InteractionRequest::BeginDraw(DrawToolKind::DimRadius)),
        CommandId::DimDiameter => Some(InteractionRequest::BeginDraw(DrawToolKind::DimDiameter)),
        CommandId::DimCenter => Some(InteractionRequest::BeginDraw(DrawToolKind::DimCenter)),
        CommandId::DimAngular => Some(InteractionRequest::BeginDraw(DrawToolKind::DimAngular)),
        CommandId::DimOrdinate => Some(InteractionRequest::BeginDraw(DrawToolKind::DimOrdinate)),
        CommandId::DimBaseline => Some(InteractionRequest::BeginDraw(DrawToolKind::DimBaseline)),
        CommandId::DimContinue => Some(InteractionRequest::BeginDraw(DrawToolKind::DimContinue)),
        CommandId::DimRotated => Some(InteractionRequest::BeginDraw(DrawToolKind::DimRotated)),
        CommandId::MoveEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Move)),
        CommandId::CopyEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Copy)),
        CommandId::RotateEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Rotate)),
        CommandId::ScaleEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Scale)),
        CommandId::MirrorEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Mirror)),
        CommandId::OffsetEntity => Some(InteractionRequest::BeginDraw(DrawToolKind::Offset)),
        // The clipboard cluster (`COPYCLIP`/`CUTCLIP` are instant commands, not
        // tools):
        //
        // * `COPYBASE` / `CUTBASE` capture a base point over the current
        //   selection. They share one capture shape but two kinds, because the
        //   typed `BeginDraw` request carries the kind and **no** `CommandId`
        //   while the two commands differ in authorization (`COPYBASE` is
        //   Viewer-legal, `CUTBASE` is work-only) and in the confirmed payload
        //   (capture only vs capture **and** delete). The session records the
        //   command, and the host maps the confirmed intent to the payload by
        //   it.
        // * `PASTECLIP` captures one insertion point (no selection: the
        //   clipboard is the input) and is work-only through its command.
        // * `PASTEORIG` takes no point at all, so it falls through to
        //   `dispatch_command` and inserts at the original coordinates.
        CommandId::CopyToClipboardBase => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::CopyBase))
        }
        CommandId::CutToClipboardBase => Some(InteractionRequest::BeginDraw(DrawToolKind::CutBase)),
        CommandId::PasteFromClipboard => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::PasteClip))
        }
        // PASTEBLOCK captures one insertion point over the clipboard and turns it
        // into a new auto-named block definition; work-only through its command.
        CommandId::PasteBlock => Some(InteractionRequest::BeginDraw(DrawToolKind::PasteBlock)),
        CommandId::TrimEntity => Some(InteractionRequest::BeginDraw(DrawToolKind::Trim)),
        CommandId::ExtendEntity => Some(InteractionRequest::BeginDraw(DrawToolKind::Extend)),
        // BREAK: the first click is the entity pick **and** the first break
        // point, then the second break point.
        CommandId::Break => Some(InteractionRequest::BeginDraw(DrawToolKind::Break)),
        // BREAKATPOINT: entity pick, then a projected break point.
        CommandId::BreakAtPoint => Some(InteractionRequest::BeginDraw(DrawToolKind::BreakAtPoint)),
        // DIVIDE/LENGTHEN are the zero-point pre-selection shape: the selected
        // curve is the whole input, so the selector only starts the tool.
        CommandId::Divide => Some(InteractionRequest::BeginDraw(DrawToolKind::Divide)),
        CommandId::Lengthen => Some(InteractionRequest::BeginDraw(DrawToolKind::Lengthen)),
        // SCALETEXT is the same zero-point pre-selection shape: the selected text
        // entities are the whole input, so the selector only starts the tool.
        CommandId::ScaleText => Some(InteractionRequest::BeginDraw(DrawToolKind::ScaleText)),
        CommandId::ChamferLines => Some(InteractionRequest::BeginDraw(DrawToolKind::Chamfer)),
        // CHAMFEREDGE (ADR-0036 P2.0) is a **one-pick** tool over the selected
        // exact solid: the pick is the pixel hit point the kernel uses as its
        // nearest-edge seed, and the body comes from the current selection. The
        // host validates both (modeler + selection) at tool start.
        CommandId::Extended(cad_app::ExtendedCommandId::ChamferEdge) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::ChamferEdge))
        }
        // FILLETEDGE (ADR-0036 P2.1c-2) is the same one-pick tool over the
        // selected exact solid; the radius is the session typed channel. The host
        // validates modeler + selection at tool start.
        CommandId::Extended(cad_app::ExtendedCommandId::FilletEdge) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::FilletEdge))
        }
        // PRESSPULL is the same one-pick tool shape over the selected exact
        // solid: the pick names a face, and the signed distance is the session
        // typed channel. The host validates modeler + selection at tool start.
        CommandId::Extended(cad_app::ExtendedCommandId::PressPull) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::PressPull))
        }
        // EXTRUDE is the zero-point pre-selection shape: the selected closed
        // profile is the input and the distance is the session typed channel.
        CommandId::Extended(cad_app::ExtendedCommandId::Extrude) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Extrude))
        }
        CommandId::Extended(cad_app::ExtendedCommandId::Revolve) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Revolve))
        }
        // WELDSYMBOL is the zero-point pre-selection shape over one weld bead;
        // the typed argument form (WELDSYMBOL <kind> <length> <angle>) is handled
        // before routing and still dispatches directly.
        CommandId::WeldSymbol => Some(InteractionRequest::BeginDraw(DrawToolKind::WeldSymbol)),
        // DATUMPLANE is the zero-point tool over world axis/offset parameters; the
        // typed argument form is handled before routing and dispatches directly.
        CommandId::DatumPlane => Some(InteractionRequest::BeginDraw(DrawToolKind::DatumPlane)),
        CommandId::DatumAxis => Some(InteractionRequest::BeginDraw(DrawToolKind::DatumAxis)),
        CommandId::DraftCheck => Some(InteractionRequest::BeginDraw(DrawToolKind::DraftCheck)),
        CommandId::Extended(cad_app::ExtendedCommandId::Thicken) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Thicken))
        }
        CommandId::Extended(cad_app::ExtendedCommandId::Sweep) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Sweep))
        }
        CommandId::Extended(cad_app::ExtendedCommandId::Loft) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Loft))
        }
        // FOLLOWME is the same zero-point pre-selection shape: the selected
        // closed profile and open path are the whole input, there is no parameter.
        CommandId::Extended(cad_app::ExtendedCommandId::FollowMe) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::FollowMe))
        }
        // RECTANGROTATED/PIE are three-point construction captures.
        CommandId::Extended(cad_app::ExtendedCommandId::RectangRotated) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::RectangRotated))
        }
        CommandId::Extended(cad_app::ExtendedCommandId::Pie) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Pie))
        }
        // SLICE is a three-point cutting-plane capture over the selected exact
        // closed solid; the points define the plane, the command replaces the
        // solid with both halves.
        CommandId::Extended(cad_app::ExtendedCommandId::Slice) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Slice))
        }
        CommandId::FilletLines => Some(InteractionRequest::BeginDraw(DrawToolKind::Fillet)),
        CommandId::ArrayRectangular => Some(InteractionRequest::BeginDraw(DrawToolKind::ArrayRect)),
        CommandId::ArrayPolar => Some(InteractionRequest::BeginDraw(DrawToolKind::ArrayPolar)),
        // Bare HATCH starts the *Pick points* capture: the user picks internal
        // points (one or more) and Enter applies the fill. It is **not** the
        // pre-selection form any more, so the selector opens `HatchPick`; the
        // zero-point `Hatch` kind stays reachable for a direct `BeginDraw`.
        CommandId::Hatch => Some(InteractionRequest::BeginDraw(DrawToolKind::HatchPick)),
        // HATCHPOINT captures one internal point; the command discovers the
        // boundary from it (the selection is not its input).
        CommandId::HatchPoint => Some(InteractionRequest::BeginDraw(DrawToolKind::HatchPoint)),
        // BOUNDARY captures one internal point; the command discovers the
        // containing boundary and creates closed polylines (the selection is not
        // its input, exactly like HATCHPOINT).
        CommandId::Boundary => Some(InteractionRequest::BeginDraw(DrawToolKind::Boundary)),
        CommandId::AlignEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Align)),
        // 3DALIGN is the six-pick (three point pairs) 3D rigid alignment
        // capture; the command is the extended `ThreeDAlign` write.
        CommandId::Extended(cad_app::ExtendedCommandId::ThreeDAlign) => {
            Some(InteractionRequest::BeginDraw(DrawToolKind::Align3D))
        }
        CommandId::StretchEntities => Some(InteractionRequest::BeginDraw(DrawToolKind::Stretch)),
        CommandId::Measure => Some(InteractionRequest::BeginMeasurement(
            MeasurementToolKind::Distance,
        )),
        // The bare `PAN` selector is the modal-pan affordance, exactly like
        // the other interactive tools: `Application::pan` needs a `Points`
        // world delta a selector cannot supply, so routing it through
        // `BeginPan` is what makes the button work instead of erroring.
        CommandId::Pan => Some(InteractionRequest::BeginPan),
        CommandId::ConfirmMeasurement => Some(InteractionRequest::Confirm),
        CommandId::CancelLoading => Some(InteractionRequest::Cancel),
        // MTEXT has its own arm above (the two-corner tool). Every remaining
        // selector either needs a payload or is handled by a typed channel, so
        // it falls through to `dispatch_command` with `CommandPayload::None`;
        // the application then refuses it explicitly instead of fabricating a
        // payload. Such names are nonetheless real, advertised selectors: the
        // payload path (CLI/host IPC) uses them.
        _ => None,
    }
}
