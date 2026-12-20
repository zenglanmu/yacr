// HATCH *Pick points* creation-time boundary options (Boundary Set / Remove /
// Add) on the chrome side.
//
// The three options are **session-only** selectors: the host resolves the
// real current selection at apply time, so a row never carries an entity id or
// fabricates an object source. A click on the ribbon row submits the selector
// through the one command funnel (`cad_command`), exactly like `GRIPCOPY` /
// `GRIPBASE`; a typed line uses the same word. The resulting option state is
// carried by the active `HatchPick` capture and projected back on
// `cad_status.tool.hatchPick` for the prompt-row summary.
import type { CadTool } from '../cad/cad-status.ts';
import type { Translator } from '../i18n.ts';

/** The three creation-time boundary option actions. */
export type HatchPickOptionAction = 'boundarySet' | 'removeBoundaries' | 'addBoundaries';

/**
 * The session selector each option action submits, in reference order
 * (Boundary Set, Remove Boundaries, Add Boundaries).
 */
export const HATCH_PICK_OPTION_COMMANDS: Readonly<Record<HatchPickOptionAction, string>> = Object.freeze({
  boundarySet: 'HATCHBOUNDARYSET',
  removeBoundaries: 'HATCHREMOVEBOUNDARIES',
  addBoundaries: 'HATCHADDBOUNDARIES',
});

/** Every hatch boundary option selector, in reference order. */
export const HATCH_PICK_OPTION_SELECTORS: readonly string[] = Object.freeze([
  HATCH_PICK_OPTION_COMMANDS.boundarySet,
  HATCH_PICK_OPTION_COMMANDS.removeBoundaries,
  HATCH_PICK_OPTION_COMMANDS.addBoundaries,
]);

/** The one selector a boundary option action submits. */
export function hatchPickOptionCommand(action: HatchPickOptionAction): string {
  return HATCH_PICK_OPTION_COMMANDS[action];
}

/** The prompt-row summary sentence (`{boundarySet}`, `{removed}`, `{added}`). */
export const HATCH_PICK_OPTION_SUMMARY_KEY = 'tool.prompt.hatchpick.options';
/** The summary's "whole drawing" boundary-set word. */
export const HATCH_PICK_OPTION_WHOLE_DRAWING_KEY =
  'tool.prompt.hatchpick.options.whole_drawing';

/** The real option summary projected by the host. */
export interface HatchPickOptionSummary {
  /** Distinct boundary-set entities, or `null` for whole-drawing discovery. */
  readonly boundarySet: number | null;
  /** Distinct Remove-boundaries entities. */
  readonly removed: number;
  /** Distinct Add-boundaries entities. */
  readonly added: number;
}

function nonNegativeInteger(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
    ? value
    : null;
}

/**
 * Read the host-projected boundary-option summary of a live `draw.hatchpick`
 * capture, or `null` when the active tool is another kind, the host predates
 * the block, or any projected count is malformed.
 *
 * Nothing is defaulted: a malformed/missing block yields `null` (no summary
 * suffix) instead of inventing zeros or a boundary set.
 */
export function hatchPickOptionSummary(
  tool: CadTool | null | undefined,
): HatchPickOptionSummary | null {
  if (!tool || typeof tool !== 'object' || tool.key !== 'draw.hatchpick') return null;
  const raw: unknown = tool.hatchPick;
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const record = raw as Record<string, unknown>;
  const removed = nonNegativeInteger(record.removed);
  const added = nonNegativeInteger(record.added);
  const rawBoundary = record.boundarySet;
  const boundarySet = rawBoundary === null ? null : nonNegativeInteger(rawBoundary);
  if (removed === null || added === null) return null;
  if (rawBoundary !== null && boundarySet === null) return null;
  return Object.freeze({ boundarySet, removed, added });
}

/**
 * The localized prompt-row summary of the live capture's boundary options, or
 * `null` when there is nothing real to show.
 */
export function hatchPickOptionSummaryText(
  tool: CadTool | null | undefined,
  t: Translator,
): string | null {
  const summary = hatchPickOptionSummary(tool);
  if (summary === null) return null;
  const boundarySet = summary.boundarySet === null
    ? t(HATCH_PICK_OPTION_WHOLE_DRAWING_KEY)
    : summary.boundarySet;
  return t(HATCH_PICK_OPTION_SUMMARY_KEY, {
    boundarySet,
    removed: summary.removed,
    added: summary.added,
  });
}
