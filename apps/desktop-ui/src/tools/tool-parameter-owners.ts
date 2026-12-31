// Which parameters belong to an active tool, and the command that gates them.

/** Which parameters belong to an active tool, and the command that gates them. */
export interface ToolParameterOwner {
  readonly command: string;
  readonly keys: readonly string[];
}

/** Every tool that owns typed parameters, keyed by its stable tool key. */
export type ToolParameterMap = Readonly<Record<string, ToolParameterOwner>>;

/**
 * Which parameters belong to which active tool (`cad_status.tool.key`), and the
 * command whose admission gates the control (`shell.canCommand`).
 *
 * Five kinds are reachable today, and each is reachable because the host really
 * projects the value while that tool runs: `draw.polygon` (its side count),
 * `draw.hatch` (its ten fill parameters; the zero-point pre-selection form),
 * `draw.hatchpick` (the same ten rows for bare HATCH's *Pick points* capture),
 * `draw.text` / `draw.mtext` (the one shared text height and the one shared
 * creation rotation, plus the MTEXT-only attachment), and the two zero-pick curve
 * edits `draw.divide` / `draw.lengthen` (2026-11-01: the segment count, and the
 * mode plus the amount). HATCH's point-pick entry
 * (`draw.hatchpoint`) reads the **same** ten keys under its own command — one
 * parameter set, two ways to pick the boundary, so the two commands can never
 * disagree about the fill. The other tools are
 * not implemented and the host projects no value for their parameters, so nothing
 * renders for them (a control appears only when the tool is active **and** its
 * value is projected). A later phase makes a tool live by adding one row here
 * (and, in the host, projecting its values). The remaining tool keys are the
 * anticipated `draw.<kind>` form of the frozen `CadTool.key` convention (ADR 0016
 * decisions B–E); the host must use the same key for the row to light up.
 */
export const TOOL_PARAMETERS: ToolParameterMap = Object.freeze({
  // LINE owns the typed length and direction; the host projects both only while
  // a LINE capture is active.
  'draw.line': { command: 'LINE', keys: ['lineLength', 'lineAngle'] },
  // RECTANG owns the two typed extents; width comes first to match the order a
  // rectangle is usually described ("10 × 6").
  'draw.rectang': { command: 'RECTANG', keys: ['rectWidth', 'rectHeight'] },
  // CIRCLE owns the one typed radius; the command's other forms (2P/3P/D) do
  // not consume it, so they have no row.
  // CIRCLE owns the radius and the SketchUp side count; `0` sides keeps the
  // analytic circle, a positive count commits a segmented closed polyline.
  'draw.circle': { command: 'CIRCLE', keys: ['circleRadius', 'circleSides'] },
  // ROTATE owns the one typed absolute angle.
  'draw.rotate': { command: 'ROTATE', keys: ['rotateAngle'] },
  // MOVE owns the typed distance plus the `3x`/`3*`/`3/` array suffix rows.
  'draw.move': { command: 'MOVE', keys: ['moveDistance', 'moveArrayCount', 'moveArrayMode'] },
  // SCALE owns the one typed factor.
  'draw.scale': { command: 'SCALE', keys: ['scaleFactor'] },
  // OFFSET owns the one typed distance (the side point still picks the side).
  'draw.offset': { command: 'OFFSET', keys: ['offsetDistance'] },
  // PRESSPULL owns the signed face-move distance.
  'draw.presspull': { command: 'PRESSPULL', keys: ['pressPullDistance'] },
  // EXTRUDE owns the signed profile-extrusion distance and the mid-plane flag.
  'draw.extrude': { command: 'EXTRUDE', keys: ['extrudeDistance', 'extrudeSymmetric'] },
  'draw.polygon': { command: 'POLYGON', keys: ['polygonSides'] },
  // PLINE reads the one `polylineWidth` value when it builds the polyline, so it
  // owns the row. RECTANG does **not** consume the parameter in the host (its
  // captured rectangle is always hairline), so it deliberately has no row here —
  // adding one would offer a control whose value the command ignores.
  'draw.polyline': { command: 'PLINE', keys: ['polylineWidth'] },
  // The fill kind first, then the rows that kind scopes (the predefined pattern,
  // then the whole gradient), then the pattern-only rows and the style last. Only
  // one group is in effect at a time, but every row stays visible: a scoped row is
  // greyed with its reason rather than disappearing, so switching the fill kind
  // never moves the strip under the pointer.
  'draw.hatch': {
    command: 'HATCH',
    keys: [
      'hatchPatternType',
      'hatchPattern',
      'hatchGradientKind',
      'hatchGradientAngle',
      'hatchGradientColorA',
      'hatchGradientColorB',
      'hatchSpacing',
      'hatchAngle',
      'hatchDouble',
      'hatchStyle',
    ],
  },
  // HATCHPOINT takes one internal pick instead of a pre-selection, but the fill
  // it creates is the same entity from the same ten host parameters. It therefore
  // owns exactly HATCH's key list under its own command: no new control, and no
  // second set of values the two entry points could drift apart on.
  'draw.hatchpoint': {
    command: 'HATCHPOINT',
    keys: [
      'hatchPatternType',
      'hatchPattern',
      'hatchGradientKind',
      'hatchGradientAngle',
      'hatchGradientColorA',
      'hatchGradientColorB',
      'hatchSpacing',
      'hatchAngle',
      'hatchDouble',
      'hatchStyle',
    ],
  },
  // Bare HATCH now starts the official *Pick points* capture (`draw.hatchpick`),
  // which is the same HATCH command with a different capture shape: one or more
  // internal points instead of a pre-selection. It therefore owns HATCH's ten
  // keys under HATCH's own command, so the strip and the Hatch Creation tab keep
  // showing one fill parameter set for every entry point. The list is spelled out
  // rather than shared so a future change to one entry point cannot silently
  // change the other.
  'draw.hatchpick': {
    command: 'HATCH',
    keys: [
      'hatchPatternType',
      'hatchPattern',
      'hatchGradientKind',
      'hatchGradientAngle',
      'hatchGradientColorA',
      'hatchGradientColorB',
      'hatchSpacing',
      'hatchAngle',
      'hatchDouble',
      'hatchStyle',
    ],
  },
  'draw.fillet': { command: 'FILLET', keys: ['filletRadius'] },
  'draw.chamfer': { command: 'CHAMFER', keys: ['chamferDistanceA', 'chamferDistanceB'] },
  // CHAMFEREDGE (ADR-0036 P2.0) reads the **same** two set-back distances the 2D
  // CHAMFER does, from the one session channel: the host validates them at
  // execute time, so the strip offers exactly those two rows under this command
  // and no new control is added.
  'draw.chamferedge': { command: 'CHAMFEREDGE', keys: ['chamferDistanceA', 'chamferDistanceB'] },
  // FILLETEDGE (ADR-0036 P2.1c-2) reads the **same** 2D `filletRadius` channel;
  // the command refuses the 2D default 0 by name (`filletedge.radius_invalid`),
  // so the strip reuses that one row and no new control is added.
  'draw.filletedge': { command: 'FILLETEDGE', keys: ['filletRadius'] },
  // REVOLVE reads the world axis and the angle (degrees) from the session channel.
  'draw.revolve': { command: 'REVOLVE', keys: ['revolveAxis', 'revolveAngle'] },
  'draw.explodeassembly': { command: 'EXPLODEASSEMBLY', keys: ['explodeDistance'] },
  'draw.weldsymbol': { command: 'WELDSYMBOL', keys: ['weldSymbolKind', 'weldSymbolLength', 'weldSymbolAngle'] },
  'draw.datumplane': { command: 'DATUMPLANE', keys: ['datumPlaneAxis', 'datumPlaneOffset'] },
  'draw.datumaxis': { command: 'DATUMAXIS', keys: ['datumAxisAxis', 'datumAxisOffset'] },
  'draw.draftcheck': { command: 'DRAFTCHECK', keys: ['draftCheckAxis', 'draftCheckMinAngle'] },
  'draw.thicken': { command: 'THICKEN', keys: ['thickenDistance'] },
  // SWEEP reads one total twist (degrees) when it builds the swept solid; zero
  // keeps the translated-section path, a non-zero value twists about the path.
  'draw.sweep': { command: 'SWEEP', keys: ['sweepTwist', 'sweepTwistLaw'] },
  // ALIGN's pair count selects the capture shape (1/2/3 pairs); the scale flag
  // only applies to the two-pair path, so it follows the count in the strip.
  'draw.align': { command: 'ALIGN', keys: ['alignPairs', 'alignScale'] },
  // BREAK's one row selects the `F` first-point form: the host then captures an
  // entity pick plus two break points instead of the plain two-click form.
  'draw.break': { command: 'BREAK', keys: ['breakFirstPoint'] },
  'draw.arrayrect': { command: 'ARRAYRECT', keys: ['arrayRows', 'arrayColumns', 'arrayRowSpacing', 'arrayColumnSpacing'] },
  'draw.arraypolar': { command: 'ARRAYPOLAR', keys: ['arrayItems', 'arrayFillAngle', 'arrayRotateItems'] },
  // TEXT and MTEXT create their glyphs with the **one** session `textHeight`
  // (ADR 0019 F.1; the host projects it for both kinds) and read the **one**
  // `textRotation` (degrees) at creation, so both tools own those two rows. MTEXT
  // alone owns `mtextAttachment`: TEXT is single-line at its insertion point and
  // has no attachment code. The gating command is the running tool's own, and the
  // order is the order the strip shows (height, rotation, then the MTEXT-only
  // attachment).
  'draw.text': { command: 'TEXT', keys: ['textHeight', 'textRotation'] },
  'draw.mtext': { command: 'MTEXT', keys: ['textHeight', 'textRotation', 'mtextAttachment'] },
  // DIVIDE and LENGTHEN (2026-11-01) are pre-selection tools: the one selected
  // curve is the whole input, and the rows below are the only settings each
  // command reads. DIVIDE owns the segment count alone; LENGTHEN owns the mode
  // and the amount, in that order — the mode first because the amount's meaning
  // depends on it. Their gating command is the running tool's own, exactly like
  // the other rows here.
  'draw.divide': { command: 'DIVIDE', keys: ['divideSegments', 'divideUseBlock', 'divideAlignBlock'] },
  'draw.lengthen': { command: 'LENGTHEN', keys: ['lengthenMode', 'lengthenValue'] },
  // SCALETEXT (2026-11-01) is another zero-pick tool shape: the current
  // selection (one or more Text/MTEXT objects) is the input and the single
  // `scaleTextFactor` row is its only setting, so the command projects exactly
  // that one value while it runs.
  'draw.scaletext': { command: 'SCALETEXT', keys: ['scaleTextFactor'] },
  // DIMROTATED (AutoCAD 2026) owns the one `dimRotation` row: the three picks are
  // the geometry and the angle is the only setting the command reads besides the
  // resolved `Standard` style.
  'draw.dimrotated': { command: 'DIMROTATED', keys: ['dimRotation'] },
  // STRETCH owns exactly one row: the crossing-window capture mode. The rectangle
  // is the four-click shape this tool always had; polygon/lasso add a free-form
  // ring step in front of the same two displacement picks, so the strip's one
  // control decides how the **window** is captured and nothing else.
  'draw.stretch': { command: 'STRETCH', keys: ['stretchWindow'] },
});

/**
 * Parameters a command reads from the **session** with no active capture.
 *
 * `TOOL_PARAMETERS` is keyed by `cad_status.tool.key`: a row lights up only
 * while its interactive tool runs and only for a value the host projects in
 * `cad_status.tool.params`. A command that runs straight off the current
 * selection (no `BeginDraw` capture at all) therefore cannot own a row there.
 *
 * `interfereCreate` is the first such session parameter: `INTERFERE` reads it
 * when it runs (`ToolParameter::InterfereCreate`, a `Flag` whose default is off)
 * and the host never projects it in `tool.params`, because there is no active
 * tool to attach it to. Since round 60 the host publishes the session's retained
 * Flag set on `cad_status.toolParameters` (`interfereCreate` among the seven
 * flags), and that projection is the authoritative value the control reads; a
 * host that omits the block falls back to the last accepted write. It is still
 * written through the same one `cad_set_tool_parameter {parameter, flag}`
 * channel and uses the same `'flag'` spec kind, so its control is the same
 * `ParameterFlag` row as an active-tool toggle (see
 * `tools/interference-create.ts`).
 */
export const SESSION_TOOL_PARAMETERS: Readonly<Record<string, ToolParameterOwner>> = Object.freeze({
  INTERFERE: { command: 'INTERFERE', keys: ['interfereCreate'] },
});
