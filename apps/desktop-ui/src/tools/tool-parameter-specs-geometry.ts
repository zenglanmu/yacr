// The geometry and text parameter specs: text, annotation, and the typed
// length/angle/factor rows of the drawing and editing commands.
import type { ToolParameterSpecMap } from './tool-parameter-spec-types.ts';
import {
  closedSet,
  finiteAbove,
  finiteAny,
  finiteAtLeast,
  finiteMagnitudeAtMost,
  integerInRange,
} from './tool-parameter-spec-types.ts';

export const TOOL_PARAMETER_SPECS_GEOMETRY: ToolParameterSpecMap = Object.freeze({
  // TEXT / MTEXT glyph height (ADR 0019 decision F.1). The host accepts any
  // finite value strictly above 0 (`ToolParameter::TextHeight`,
  // `finite_greater_than(0.0)`) and never clamps — the same rule the typed field
  // and the steps below enforce. A height is a real world-unit length, so the
  // value is `typed`: a 0.5 step reaches 2.0 and 3.0, but a drawing needs 1.75.
  // Both creation tools read the one session parameter, so both tools own the
  // row (see `TOOL_PARAMETERS`) and TEXT/MTEXT can never disagree about it.
  textHeight: {
    kind: 'number', statusKey: 'textHeight', step: 0.5,
    offered: finiteAbove(0), typed: true,
    labelKey: 'status.tool_parameter.text_height',
    hintKey: 'status.tool_parameter.text_height.hint',
  },
  // TEXT / MTEXT creation rotation, in **degrees** (the unit AutoCAD prompts
  // with, exactly like the two HATCH angle rows). The host accepts any finite
  // value and never wraps it — `-30` stays `-30`, and a full turn is not folded
  // into `0` — so `offered` is plain finiteness and both steps stay available.
  // The degrees are converted to radians exactly once by the host, never here.
  // Both creation tools own the row (see `TOOL_PARAMETERS`).
  //
  // It steps by 15° like the other angle rows and is also `typed`: a rotation is
  // routinely a value no fixed increment reaches (`12`, `22.5`, `-33.75`), and a
  // typed value travels the same one IPC through the same `offered` guard.
  textRotation: {
    kind: 'number', statusKey: 'textRotation', step: 15,
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.text_rotation',
    hintKey: 'status.tool_parameter.text_rotation.hint',
  },
  // MTEXT attachment: AutoCAD's **nine** attachment codes (DXF group 71), a
  // closed set `1..=9` — `1..=3` are the top row (left/centre/right), `4..=6` the
  // middle row and `7..=9` the bottom row. Unlike a pattern index, the code is a
  // position, so the nine codes are read **by name** and laid out as the 3×3 grid
  // they describe (`choiceLayout: 'grid'`): a name plus its place in the grid is
  // the whole meaning, and a raw 1..9 stepper would be a number nobody decodes.
  // The wire keeps the integer, exactly as the host's `validate` demands.
  //
  // MTEXT is the only owner: TEXT stays single-line at its insertion point and
  // has no attachment, so this row never appears for `draw.text`. MTEXT's line
  // spacing, columns, background fill and drawing direction are NOT IMPLEMENTED
  // and therefore have no parameter (and no control) here.
  mtextAttachment: {
    kind: 'number', statusKey: 'mtextAttachment', step: 1,
    ...closedSet(1, 2, 3, 4, 5, 6, 7, 8, 9),
    choiceLabelKeys: Object.freeze({
      1: 'status.tool_parameter.mtext_attachment.top_left',
      2: 'status.tool_parameter.mtext_attachment.top_center',
      3: 'status.tool_parameter.mtext_attachment.top_right',
      4: 'status.tool_parameter.mtext_attachment.middle_left',
      5: 'status.tool_parameter.mtext_attachment.middle_center',
      6: 'status.tool_parameter.mtext_attachment.middle_right',
      7: 'status.tool_parameter.mtext_attachment.bottom_left',
      8: 'status.tool_parameter.mtext_attachment.bottom_center',
      9: 'status.tool_parameter.mtext_attachment.bottom_right',
    }),
    choiceLayout: 'grid',
    labelKey: 'status.tool_parameter.mtext_attachment',
    hintKey: 'status.tool_parameter.mtext_attachment.hint',
  },
  // SCALETEXT's one factor (2026-11-01): the host accepts any finite value
  // strictly above 0 and refuses 1.0 explicitly — 1.0 would be a no-op, so it is
  // never offered as a **target**. It is still `projectable`, because 1.0 is the
  // parameter's default and the row must be visible (and steppable away from it)
  // while the tool runs. `offered` therefore excludes exactly that no-op value;
  // every step is disabled rather than clamped when it lands on 1.0.
  scaleTextFactor: {
    kind: 'number', statusKey: 'scaleTextFactor', step: 0.1,
    offered: (value: number): boolean => Number.isFinite(value) && value > 0 && value !== 1,
    projectable: finiteAbove(0),
    labelKey: 'status.tool_parameter.scale_text_factor',
    hintKey: 'status.tool_parameter.scale_text_factor.hint',
  },
  // DIMROTATED's dimension-line angle, in **degrees** (AutoCAD's prompt unit,
  // exactly like the HATCH/TEXT angle rows). The host accepts any finite value
  // and never wraps or normalises it — `-30` stays `-30` — so `offered` is plain
  // finiteness; the degrees are converted to radians exactly once by the host. It
  // steps by 15° and is also `typed`, because a rotated dimension is routinely an
  // angle no fixed increment reaches (`22.5`, `-33.75`).
  dimRotation: {
    kind: 'number', statusKey: 'dimRotation', step: 15,
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.dim_rotation',
    hintKey: 'status.tool_parameter.dim_rotation.hint',
  },
  // --- single-curve edits (2026-11-01) --------------------------------------
  // DIVIDE's segment count is the one row the command reads: the host splits the
  // selected curve into N equal parts and places POINTs at the division
  // parameters, so the same integer is both "how many pieces" and "how many
  // marks". `2..=1024` is the host's own closed range (`ToolParameter::Divide`),
  // and it is a count, never a length, so it steps by 1 and stays untyped.
  divideSegments: {
    kind: 'number', statusKey: 'divideSegments', step: 1,
    offered: integerInRange(2, 1024),
    labelKey: 'status.tool_parameter.divide_segments',
    hintKey: 'status.tool_parameter.divide_segments.hint',
  },
  // DIVIDE's block option switches the marks from POINTs to insertions of an
  // existing block; the host then adds the terminal block-name text step, which
  // the UI names from `awaiting_text`.
  divideUseBlock: {
    kind: 'flag', statusKey: 'divideUseBlock',
    labelKey: 'status.tool_parameter.divide_use_block',
    hintKey: 'status.tool_parameter.divide_use_block.hint',
  },
  // DIVIDE's block-align option (AutoCAD 2026's "Align block with object?
  // [Yes/No]"): on rotates each inserted block to the object's local tangent at
  // its division point; off keeps rotation 0. Uniform scale stays 1.
  divideAlignBlock: {
    kind: 'flag', statusKey: 'divideAlignBlock',
    labelKey: 'status.tool_parameter.divide_align_block',
    hintKey: 'status.tool_parameter.divide_align_block.hint',
  },
  // BREAK's `F` override: the first click only selects the object, and two more
  // picks define the break span. Off keeps the plain two-click form.
  breakFirstPoint: {
    kind: 'flag', statusKey: 'breakFirstPoint',
    labelKey: 'status.tool_parameter.break_first_point',
    hintKey: 'status.tool_parameter.break_first_point.hint',
  },
  // LENGTHEN's mode is a **closed set of three codes** — `0` delta, `1` percent,
  // `2` total — so the strip can only reach a code the host accepts, and the
  // codes are read **by name** (a raw 0/1/2 stepper would be a number nobody
  // decodes), the same treatment HATCH's fill kinds and MTEXT's attachment get.
  lengthenMode: {
    kind: 'number', statusKey: 'lengthenMode', step: 1,
    ...closedSet(0, 1, 2, 3),
    choiceLabelKeys: Object.freeze({
      0: 'status.tool_parameter.lengthen_mode.delta',
      1: 'status.tool_parameter.lengthen_mode.percent',
      2: 'status.tool_parameter.lengthen_mode.total',
      3: 'status.tool_parameter.lengthen_mode.dynamic',
    }),
    labelKey: 'status.tool_parameter.lengthen_mode',
    hintKey: 'status.tool_parameter.lengthen_mode.hint',
  },
  // The amount is a **signed** quantity: delta may shorten as well as lengthen,
  // so the host refuses only zero and non-finite values and offers both signs.
  // Percent and total additionally require a positive number, which the host
  // refuses by name; the row therefore offers the union (non-zero) rather than
  // narrowing per mode, and its hint states the stricter rule — the same split
  // HATCH's scoped rows use instead of hiding a row.
  lengthenValue: {
    kind: 'number', statusKey: 'lengthenValue', step: 1,
    offered: (value: number): boolean => Number.isFinite(value) && value !== 0,
    labelKey: 'status.tool_parameter.lengthen_value',
    hintKey: 'status.tool_parameter.lengthen_value.hint',
  },
  // PLINE's **uniform** width, centred on the vertices (the host stores one
  // width per polyline; per-vertex start/end taper is not modeled). It is a real
  // length, so it steps by 0.5 and may also be typed — the host accepts any
  // finite value `>= 0`, and `0` is the valid hairline draw, not an absence.
  polylineWidth: {
    kind: 'number', statusKey: 'polylineWidth', step: 0.5,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.polyline_width',
    hintKey: 'status.tool_parameter.polyline_width.hint',
  },
  // LINE's typed dimensions (2026-11-25): a real length and a direction in
  // degrees. `0` is the host's unset sentinel for both, so the row stays visible
  // while the capture runs and typing a positive length commits the endpoint.
  // The angle is consulted only with a positive length; `0` there keeps the
  // cursor direction, which the hint states.
  lineLength: {
    kind: 'number', statusKey: 'lineLength', step: 0.5,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.line_length',
    hintKey: 'status.tool_parameter.line_length.hint',
  },
  lineAngle: {
    kind: 'number', statusKey: 'lineAngle', step: 15,
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.line_angle',
    hintKey: 'status.tool_parameter.line_angle.hint',
  },
  // RECTANG's typed extents (2026-11-25): real lengths with `0` as the unset
  // sentinel, so the row stays visible while the capture runs. A typed extent
  // owns its axis and keeps the cursor's sign; the other axis stays cursor-led.
  rectWidth: {
    kind: 'number', statusKey: 'rectWidth', step: 0.5,
    // Signed: a negative value is SketchUp's "opposite to the indicated
    // direction"; `0` is the unset sentinel.
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.rect_width',
    hintKey: 'status.tool_parameter.rect_width.hint',
  },
  rectHeight: {
    kind: 'number', statusKey: 'rectHeight', step: 0.5,
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.rect_height',
    hintKey: 'status.tool_parameter.rect_height.hint',
  },
  // CIRCLE's typed radius (2026-11-25): a real length with `0` as the unset
  // sentinel; the direction stays the cursor's.
  circleRadius: {
    kind: 'number', statusKey: 'circleRadius', step: 0.5,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.circle_radius',
    hintKey: 'status.tool_parameter.circle_radius.hint',
  },
  // CIRCLE's SketchUp side count: `0` keeps the analytic circle, otherwise an
  // integer `3..=1024`. `1`/`2`/fractions are refused by the host's own channel,
  // so the control never offers them.
  circleSides: {
    kind: 'number', statusKey: 'circleSides', step: 1,
    offered: (value: number): boolean =>
      value === 0 || (Number.isInteger(value) && value >= 3 && value <= 1024),
    typed: true,
    labelKey: 'status.tool_parameter.circle_sides',
    hintKey: 'status.tool_parameter.circle_sides.hint',
  },
  // ROTATE's typed absolute angle (2026-11-25): `0` is the unset sentinel; any
  // finite degrees value is offered and typed, and the radius stays the cursor's.
  rotateAngle: {
    kind: 'number', statusKey: 'rotateAngle', step: 15,
    offered: finiteAny(), typed: true,
    labelKey: 'status.tool_parameter.rotate_angle',
    hintKey: 'status.tool_parameter.rotate_angle.hint',
  },
  // MOVE's typed distance (2026-11-25): `0` is the unset sentinel; the cursor
  // direction is kept and only the magnitude changes.
  moveDistance: {
    kind: 'number', statusKey: 'moveDistance', step: 0.5,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.move_distance',
    hintKey: 'status.tool_parameter.move_distance.hint',
  },
  // MOVE array suffix (`3x`/`3*`/`3/`): the copy count and spacing mode the
  // distance field's suffix writes. `0` count is the ordinary in-place move.
  moveArrayCount: {
    kind: 'number', statusKey: 'moveArrayCount', step: 1,
    offered: (value: number): boolean =>
      value === 0 || (Number.isInteger(value) && value >= 1 && value <= 1024),
    typed: true,
    labelKey: 'status.tool_parameter.move_array_count',
    hintKey: 'status.tool_parameter.move_array_count.hint',
  },
  moveArrayMode: {
    kind: 'number', statusKey: 'moveArrayMode', step: 1,
    offered: (value: number): boolean => value === 0 || value === 1,
    typed: true,
    labelKey: 'status.tool_parameter.move_array_mode',
    hintKey: 'status.tool_parameter.move_array_mode.hint',
  },
  // SCALE's typed factor (2026-11-25): `0` is the unset sentinel; the reference
  // direction comes from the capture's second point.
  scaleFactor: {
    kind: 'number', statusKey: 'scaleFactor', step: 0.1,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.scale_factor',
    hintKey: 'status.tool_parameter.scale_factor.hint',
  },
  // OFFSET's typed distance (2026-11-25): `0` is the unset sentinel; the side
  // point still selects which side, and the distance comes from the payload.
  offsetDistance: {
    kind: 'number', statusKey: 'offsetDistance', step: 0.5,
    offered: finiteAtLeast(0), typed: true,
    labelKey: 'status.tool_parameter.offset_distance',
    hintKey: 'status.tool_parameter.offset_distance.hint',
  },
  // PRESSPULL's signed distance (2026-11-25): either sign is meaningful, `0` is
  // the unset sentinel the host refuses at execute. The seam's own magnitude
  // bound (1e6) is mirrored here so the control never offers a refused value.
  pressPullDistance: {
    kind: 'number', statusKey: 'pressPullDistance', step: 0.5,
    offered: finiteMagnitudeAtMost(1e6), typed: true,
    labelKey: 'status.tool_parameter.press_pull_distance',
    hintKey: 'status.tool_parameter.press_pull_distance.hint',
  },
  // EXTRUDE's signed distance (2026-11-25): either sign is meaningful (`+Z`/`-Z`),
  // `0` is the unset sentinel the host refuses at execute.
  extrudeDistance: {
    kind: 'number', statusKey: 'extrudeDistance', step: 0.5,
    offered: finiteMagnitudeAtMost(1e6), typed: true,
    labelKey: 'status.tool_parameter.extrude_distance',
    hintKey: 'status.tool_parameter.extrude_distance.hint',
  },
  // EXTRUDE/EXTRUDECUT's mid-plane flag: a closed two-code set (`0` one side,
  // `1` both sides), read by name. The host ignores the distance sign when the
  // flag is `1` and uses its magnitude as the total length.
  extrudeSymmetric: {
    kind: 'number', statusKey: 'extrudeSymmetric', step: 1,
    ...closedSet(0, 1),
    choiceLabelKeys: Object.freeze({
      0: 'status.tool_parameter.extrude_symmetric.one_side',
      1: 'status.tool_parameter.extrude_symmetric.both_sides',
    }),
    labelKey: 'status.tool_parameter.extrude_symmetric',
    hintKey: 'status.tool_parameter.extrude_symmetric.hint',
  },
  // STRETCH's crossing-window capture mode: a **closed set of three codes** —
  // `0` rectangle (two opposite corners, AutoCAD's default), `1` polygon
  // (successive boundary clicks, closed by a click on the first vertex or Enter),
  // `2` lasso (one freehand drag traces the ring). The codes are read **by name**
  // (a raw 0/1/2 stepper would be a number nobody decodes), the same treatment
  // ALIGN's pair count and LENGTHEN's modes get. The host fixes the capture's
  // first phase from this value when the tool starts, and all three end in the
  // same crossing-window planner, so the chooser selects a *capture shape* and
  // never a different command.
  stretchWindow: {
    kind: 'number', statusKey: 'stretchWindow', step: 1,
    ...closedSet(0, 1, 2),
    choiceLabelKeys: Object.freeze({
      0: 'status.tool_parameter.stretch_window.rect',
      1: 'status.tool_parameter.stretch_window.polygon',
      2: 'status.tool_parameter.stretch_window.lasso',
    }),
    labelKey: 'status.tool_parameter.stretch_window',
    hintKey: 'status.tool_parameter.stretch_window.hint',
  },
  // INTERFERE's "Create interference solids?" session switch (Round 58): a
  // boolean flag, default off, read by INTERFERE when it runs and written
  // through the one `cad_set_tool_parameter {parameter, flag}` channel. The
  // command is a zero-capture row (it acts on the current selection at once),
  // so no `cad_status.tool.params` field ever projects it; since round 60 the
  // host publishes it in `cad_status.toolParameters` (the session's retained
  // Flag set), which the control reads as its authoritative value. The owner is
  // `SESSION_TOOL_PARAMETERS.INTERFERE` rather than a `draw.*` tool key, and
  // the control is built by `tools/interference-create.ts` from this spec. The
  // wire key is the host's machine key `interfereCreate`
  // (`ToolParameter::from_key`), never a UI-invented spelling.
  interfereCreate: {
    kind: 'flag', statusKey: 'interfereCreate',
    labelKey: 'status.tool_parameter.interfere_create',
    hintKey: 'status.tool_parameter.interfere_create.hint',
  },
});
