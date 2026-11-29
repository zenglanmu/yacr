/** A pre-selection tool's two prompts: waiting for a selection, and ready. */
export interface PreselectPrompt {
  readonly idle: string;
  readonly ready: string;
}

/**
 * Pre-selection tools: the boundary already exists before the command starts, so
 * the chip has no pick to name and cannot use a point index (ADR 0018 decision D,
 * P6b).
 *
 * HATCH's point arity is the zero-point exact complement — `tool.points` stays 0
 * from the moment the tool starts to the moment it commits — so an entry in
 * [`TOOL_STEP_PROMPTS`] could not express it: an empty step list makes that
 * derivation report "ready" before anything is selected, and any non-empty list
 * would invent a pick the tool never takes. The host's real `tool.ready`
 * (`DrawPreview::can_confirm`, true only for a non-empty selection) is the
 * authority, so idle and ready are the only two states. Keeping this in its own
 * table also guarantees a pre-selection tool can never inherit the shared
 * dimension ready copy.
 */
export const PRESELECT_PROMPTS: Readonly<Record<string, PreselectPrompt>> = Object.freeze({
  'draw.hatch': Object.freeze({
    idle: 'tool.prompt.hatch.select_boundary',
    ready: 'tool.prompt.hatch.ready',
  }),
  // DIVIDE (2026-11-01) takes no pick either: one preselected curve is the whole
  // input, so its only two states are "nothing usable selected" and "the host can
  // divide it". The ready copy names the next thing the user can act on (the
  // segment count), because the capture itself has nothing left to click.
  'draw.divide': Object.freeze({
    idle: 'tool.prompt.divide.select_curve',
    ready: 'tool.prompt.divide.ready',
  }),
  // LENGTHEN is the same zero-pick shape; its ready copy names both of its
  // parameters (mode and value) rather than a point, and it never implies the
  // start point moves — the host always lengthens the **end**.
  'draw.lengthen': Object.freeze({
    idle: 'tool.prompt.lengthen.select_curve',
    ready: 'tool.prompt.lengthen.ready',
  }),
  // SCALETEXT takes no pick either: the selected Text/MTEXT objects are the whole
  // input and the one `scaleTextFactor` row is the only setting, so its two
  // states are "nothing usable selected" and "the host can scale the selection".
  // It must not also carry a step list: any entry there would invent a pick the
  // command never takes.
  'draw.scaletext': Object.freeze({
    idle: 'tool.prompt.scaletext.select_text',
    ready: 'tool.prompt.scaletext.ready',
  }),
});
