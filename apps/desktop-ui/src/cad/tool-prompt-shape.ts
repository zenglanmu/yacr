// The parameter-selected capture shapes and the one step-prompt resolver.
import { OPEN_ENDED_PROMPTS } from '../tools/tool-open-ended.ts';
import { textStepPromptKey, toolAwaitingText } from '../tools/text.ts';
import type { CadTool } from './cad-status.ts';
import { PRESELECT_PROMPTS } from './tool-preselect-prompts.ts';
import { TOOL_STEP_PROMPTS } from './tool-prompt-steps.ts';
import { TOOL_READY_PROMPTS } from './tool-ready-prompts.ts';
import { selectionCount } from './selection-wire.ts';
import type { SelectionCountSlice } from './selection-wire.ts';

/** The shared ready prompt for a capture that produced a dimension entity. */
const DEFAULT_READY_PROMPT: string = 'tool.prompt.dim.ready';

/**
 * ALIGN's picks in AutoCAD's order: source then destination, three pairs deep.
 *
 * The live pair count (`alignPairs`) slices this list, so a one-pair capture
 * names only the first two picks and a two-pair capture stops before the third
 * pair — the tool never asks for a pick the host is not going to capture.
 */
const ALIGN_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.align.source_1',
  'tool.prompt.align.dest_1',
  'tool.prompt.align.source_2',
  'tool.prompt.align.dest_2',
  'tool.prompt.align.source_3',
  'tool.prompt.align.dest_3',
]);

/** BREAK's three picks with the `F` first-point override on. */
const BREAK_FIRST_POINT_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.break.select_entity',
  'tool.prompt.break.first_point',
  'tool.prompt.break.second_point',
]);

/** LENGTHEN's static DE/PER/TOT pick: the end nearest the pick moves. */
const LENGTHEN_STATIC_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.lengthen.static_pick',
  'tool.prompt.lengthen.ready',
]);

/** LENGTHEN's two picks in `DY` (dynamic) mode. */
const LENGTHEN_DYNAMIC_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.lengthen.dynamic_pick',
  'tool.prompt.lengthen.dynamic_new_end',
]);

/**
 * STRETCH's rectangle window: the two crossing-window corners, then the base and
 * the displacement point (the four picks the rectangle capture always had).
 */
const STRETCH_RECT_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.stretch.window_first',
  'tool.prompt.stretch.window_second',
  'tool.prompt.stretch.base',
  'tool.prompt.stretch.delta',
]);

/**
 * STRETCH's two displacement picks once its free-form window ring is **closed**.
 *
 * The ring's vertices are not part of the tool's captured point count (they are
 * the window step, reported through `openEnded`), so the count here selects
 * base-then-displacement for both the polygon and the lasso — the one thing that
 * differs between them is how the ring was collected.
 */
const STRETCH_RING_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.stretch.base',
  'tool.prompt.stretch.delta',
]);

/**
 * SLICE's host "Select objects" phase sentence, used only while the capture is
 * waiting for its one exact closed solid (never a positional point step).
 */
const SLICE_SELECT_STEP_PROMPT: string = 'tool.prompt.slice.select_solid';

/**
 * SLICE's point prompt for a plane option that takes **one** point: the
 * axis-aligned `XY`/`YZ`/`ZX` planes and the `View` plane. The copy is the
 * existing "first point of the cutting plane" sentence — the one point really
 * is the plane's first (and only) point — so no new i18n key is added.
 */
const SLICE_PLANE_POINT_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.slice.first_point',
]);

/**
 * SLICE's `Zaxis` prompt sequence: the base point on the plane, then the point
 * on the plane's Z-axis (its normal). The second pick reuses the existing
 * "second point of the cutting plane" sentence (the official "point on the
 * Z-axis" wording is not a separate key; the option hint names the axis).
 */
const SLICE_ZAXIS_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.slice.first_point',
  'tool.prompt.slice.second_point',
]);

/**
 * SLICE's `Object` prompt: one picked planar 2D object (a CIRCLE, ARC, ELLIPSE
 * or planar POLYLINE) defines the cutting plane. The pick stores its click
 * point, so the capture is ready after the one pick.
 */
const SLICE_OBJECT_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.slice.pick_object',
]);

/**
 * SLICE's `Surface` prompt: one picked planar B-rep face of an exact body
 * defines the cutting plane.
 */
const SLICE_SURFACE_STEP_PROMPTS: readonly string[] = Object.freeze([
  'tool.prompt.slice.pick_surface',
]);

/** A numeric tool parameter if the host projects one, otherwise `null`. */
function parameterNumber(tool: CadTool, key: string): number | null {
  const value = tool.params?.[key];
  return typeof value === 'number' && Number.isFinite(value) ? value : null;
}

/** A boolean tool parameter if the host projects one, otherwise `null`. */
function parameterFlag(tool: CadTool, key: string): boolean | null {
  const value = tool.params?.[key];
  return typeof value === 'boolean' ? value : null;
}

/**
 * The step list of a **parameter-selected** capture shape, or `null` for a tool
 * whose fixed list / pre-selection table applies.
 *
 * These three shapes cannot live in [`TOOL_STEP_PROMPTS`] because their length
 * depends on a live session parameter: ALIGN's pair count, BREAK's `F` flag and
 * LENGTHEN's `DY` mode. Every fallback is the host's own default (2 pairs, `F`
 * off, static mode), so a missing or malformed parameter never invents a pick.
 *
 * STRETCH is here for a different reason: its `stretchWindow` mode decides whether
 * the window is two clicked corners or a free-form ring, and while the ring is
 * still open the tool reports itself open-ended and accepts more vertices. The
 * ring phase names one repeatable prompt; once it is closed the two displacement
 * picks are the same for polygon and lasso alike.
 */
function captureShapeSteps(tool: CadTool): readonly string[] | null {
  if (tool.key === 'draw.align') {
    const pairs = parameterNumber(tool, 'alignPairs');
    const count = pairs === 1 || pairs === 2 || pairs === 3 ? pairs : 2;
    return ALIGN_STEP_PROMPTS.slice(0, 2 * count);
  }
  if (tool.key === 'draw.break' && parameterFlag(tool, 'breakFirstPoint') === true) {
    return BREAK_FIRST_POINT_STEP_PROMPTS;
  }
  if (tool.key === 'draw.lengthen') {
    // DY takes two picks; every static mode takes one pick (the end that moves)
    // and then shows the ready copy. The static list carries the ready sentence
    // as its second entry because this shape's last actual step is a pick.
    return parameterNumber(tool, 'lengthenMode') === 3
      ? LENGTHEN_DYNAMIC_STEP_PROMPTS
      : LENGTHEN_STATIC_STEP_PROMPTS;
  }
  if (tool.key === 'draw.stretch') {
    // The closed set's `0` (and a missing/malformed value) is the rectangle this
    // tool always captured; `1` is the polygon and `2` the lasso.
    const mode = parameterNumber(tool, 'stretchWindow');
    if (mode !== 1 && mode !== 2) return STRETCH_RECT_STEP_PROMPTS;
    // An open ring is the window step: every click (polygon) or the one freehand
    // drag (lasso) belongs to it, so one repeatable sentence names it.
    if (tool.openEnded === true) {
      return [mode === 2 ? 'tool.prompt.stretch.lasso_trace' : 'tool.prompt.stretch.polygon_vertex'];
    }
    return STRETCH_RING_STEP_PROMPTS;
  }
  // SLICE plane options: the host projects the chosen option (`slicePlane`);
  // the default `3points` has no field and keeps the fixed three-point list in
  // TOOL_STEP_PROMPTS. `Object`/`Surface` take one picked planar object/face
  // instead of a point, so after that one capture the ready copy applies.
  if (tool.key === 'draw.slice') {
    if (
      tool.slicePlane === 'xy'
      || tool.slicePlane === 'yz'
      || tool.slicePlane === 'zx'
      || tool.slicePlane === 'view'
    ) {
      return SLICE_PLANE_POINT_STEP_PROMPTS;
    }
    if (tool.slicePlane === 'zaxis') {
      return SLICE_ZAXIS_STEP_PROMPTS;
    }
    if (tool.slicePlane === 'object') {
      return SLICE_OBJECT_STEP_PROMPTS;
    }
    if (tool.slicePlane === 'surface') {
      return SLICE_SURFACE_STEP_PROMPTS;
    }
  }
  return null;
}

/**
 * The catalog key for the next expected pick of the active `tool`, or `null`.
 *
 * A tool the host reports as `awaiting_text` names its **text step** first — that
 * step is terminal and is not a pick, so no point count can express it; the flag
 * is the single source of truth ([`toolAwaitingText`]).
 *
 * A pre-selection tool (see [`PRESELECT_PROMPTS`]) captures no picks at all, so
 * its chip is chosen by the host's readiness instead: the "select the boundary
 * objects first" copy while it waits for a selection, the "boundary ready" copy
 * once the host reports it can be confirmed. `ready` must be the literal `true`;
 * a missing or malformed readiness never claims the selection is sufficient.
 *
 * `null` for a tool with no named steps and no pre-selection prompt (every other
 * existing tool) so the chip stays exactly as it was. Once the exact complement
 * is captured the capture is ready and waits for Enter, so the ready prompt names
 * that instead of repeating the last pick (a per-tool override from
 * [`TOOL_READY_PROMPTS`], else the shared dimension ready prompt). The point
 * count is read as the host's real value; a malformed one is treated as "no
 * points yet" rather than a fabricated later step.
 *
 * `selection` is the host's real selection count slice (`cad_status.selection`)
 * for the callers that have one. SLICE is the one tool whose capture can begin
 * in a host-side **selection phase** (`DrawTool::start_selection_phase`) before
 * its three plane points; `tool.points` is 0 in both phases, so only a provided
 * selection slice can tell them apart (`0` selected → the select-solid
 * sentence). An absent slice never claims that phase is open — the point steps
 * stay in force, and the four-positional-entry misnumbering is avoided.
 *
 * An open-ended tool ([`OPEN_ENDED_PROMPTS`]) has no fixed complement, so the
 * count only distinguishes "base dimension still missing" from "capturing
 * points". The base pick is the tool's first captured step — the same shape
 * DIMRADIUS/DIMCENTER already have — and the command refuses a capture with zero
 * measured points, so `points <= 1` always names the point step and the host's
 * `ready` is what turns the chip into the ready copy. No step count is ever
 * assumed: the point prompt repeats for as many points as the user picks.
 */
export function toolStepPromptKey(
  tool: CadTool | null | undefined,
  selection?: SelectionCountSlice | null,
): string | null {
  if (!tool || typeof tool !== 'object' || typeof tool.key !== 'string') return null;
  // The host's `awaiting_text` names the text step outright (ADR 0019 A.2). It is
  // checked before any count-derived step: the text step is not a pick, and the
  // flag is the only source of truth for it. The wording is per tool
  // ([`textStepPromptKey`]) so MTEXT's multiline copy is never TEXT's.
  if (toolAwaitingText(tool)) return textStepPromptKey(tool);
  // SLICE: the host starts the capture in its "Select objects" phase when it
  // begins with nothing selected; the next action is then a selection, not the
  // first plane point. `points` is 0 in that phase and right after Enter, so the
  // real selection slice is the discriminator (an absent slice claims nothing).
  if (
    tool.key === 'draw.slice'
    && tool.points === 0
    && selection !== undefined
    && selectionCount(selection) === 0
  ) {
    return SLICE_SELECT_STEP_PROMPT;
  }
  const points = Number.isSafeInteger(tool.points) && tool.points >= 0 ? tool.points : 0;
  // The parameter-selected capture shapes (ALIGN's pair count, BREAK's `F`
  // override and LENGTHEN's `DY` mode) own their step lists; a mismatch between
  // the parameter and a fixed list would name the wrong pick, so this branch
  // precedes both the pre-selection table (LENGTHEN `DY` is not zero-pick) and the
  // generic list.
  const shape = captureShapeSteps(tool);
  if (shape) {
    return points < shape.length
      ? shape[points]
      : TOOL_READY_PROMPTS[tool.key] ?? DEFAULT_READY_PROMPT;
  }
  const preselect = PRESELECT_PROMPTS[tool.key];
  if (preselect) return tool.ready === true ? preselect.ready : preselect.idle;
  const openEnded = OPEN_ENDED_PROMPTS[tool.key];
  if (openEnded) {
    if (points === 0) return openEnded.select;
    // Readiness never wins without a measured point: a capture with only the base
    // pick is refused by the command, so claiming "ready" there would be false.
    // The ready sentence is the tool's own override when it has one (WIPEOUT must
    // not claim a dimension was defined); otherwise the shared dimension copy.
    if (points > 1 && tool.ready === true) {
      return TOOL_READY_PROMPTS[tool.key] ?? DEFAULT_READY_PROMPT;
    }
    return openEnded.point;
  }
  const steps = TOOL_STEP_PROMPTS[tool.key];
  if (!steps) return null;
  if (points < steps.length) return steps[points];
  return TOOL_READY_PROMPTS[tool.key] ?? DEFAULT_READY_PROMPT;
}

/**
 * The catalog key of the captured-count suffix for HATCH's *Pick points*
 * capture (`tool.prompt.hatchpick.captured`, `{count}`).
 *
 * The prompt key that says *what to pick* is shared with the status bar's hover
 * title, so it stays placeholder-free; the count is appended as its own sentence
 * by the surface that can pass parameters (the command window's prompt row). It
 * exists because this capture is the one whose copy is otherwise identical for
 * one and for N internal points, and because its `U`/`Undo` option makes the
 * number actionable: the user needs to know how many seeds Enter will apply.
 */
export const HATCHPICK_CAPTURED_POINTS_KEY: string = 'tool.prompt.hatchpick.captured';

/**
 * How many internal points the live HATCH *Pick points* capture holds, or `null`
 * for every other tool.
 *
 * This is the host's own `tool.points` count — never a local tally — so it
 * follows an undo immediately (the host re-projects the capture after it drops
 * the last seed). `null` means "render no count": another tool, no tool, or a
 * status without a usable count.
 */
export function hatchPickCapturedPoints(tool: CadTool | null | undefined): number | null {
  if (!tool || typeof tool !== 'object' || tool.key !== 'draw.hatchpick') return null;
  const points = tool.points;
  return Number.isSafeInteger(points) && points >= 0 ? points : null;
}
