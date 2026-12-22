// Default status-bar hint copy for the concept profile.
//
// The hint line is a pure projection: an active tool's step prompt (from the
// shared `toolStepPromptKey`) wins whenever the host prompt tables name one;
// otherwise this table supplies a concise manual-style hint; with no active
// tool the line shows the Select hint. Values are catalog keys only (the
// catalogs stay the single copy authority), and every row names a real
// `cad_status.tool.key` the host projects — instantaneous commands that never
// leave a tool active (Erase, Paint, Axes, Section Plane, the solid boolean
// commands) have no row and therefore no invented status-bar state.
import type { CadTool } from '../../cad/cad-status.ts';

/** The catalog key of the idle Select hint (no active tool). */
export const CONCEPT_SELECT_HINT_KEY = 'concept.status.hint.select';

/**
 * Default hint keys by the active tool's machine key. These only apply when the
 * shared prompt resolver returned no step key for the live capture.
 */
export const CONCEPT_TOOL_HINTS: Readonly<Record<string, string>> = Object.freeze({
  'draw.line': 'concept.status.hint.line',
  'draw.rectang': 'concept.status.hint.rectangle',
  'draw.circle': 'concept.status.hint.circle',
  'draw.arc': 'concept.status.hint.arc',
  'draw.presspull': 'concept.status.hint.push_pull',
  'draw.move': 'concept.status.hint.move',
  'draw.rotate': 'concept.status.hint.rotate',
  'draw.scale': 'concept.status.hint.scale',
  'draw.offset': 'concept.status.hint.offset',
  'draw.followme': 'concept.status.hint.follow_me',
  'draw.freehand': 'concept.status.hint.freehand',
  'draw.rectangrotated': 'concept.status.hint.rotated_rectangle',
  'draw.pie': 'concept.status.hint.pie',
  'draw.walk': 'concept.status.hint.walk',
  'draw.lookaround': 'concept.status.hint.look_around',
  'draw.positioncamera': 'concept.status.hint.position_camera',
  'draw.text': 'concept.status.hint.text',
  'draw.mtext': 'concept.status.hint.text',
  'measure.distance': 'concept.status.hint.tape_measure',
  'measure.protractor': 'concept.status.hint.protractor',
});

/**
 * Resolve the status-bar hint for one active-tool snapshot.
 *
 * Order: the shared step prompt when the host exposes one, then the concept
 * default row for that tool key, else `null` (an unknown active tool shows no
 * misleading Select copy). With no active tool the localised Select hint is
 * returned. A missing or malformed tool key is treated as no tool.
 */
export function conceptStatusHintKey(
  tool: Pick<CadTool, 'key'> | null | undefined,
  stepKey: string | null | undefined,
): string | null {
  if (typeof stepKey === 'string' && stepKey.length > 0) return stepKey;
  if (tool === null || tool === undefined) return CONCEPT_SELECT_HINT_KEY;
  const key = typeof tool.key === 'string' ? tool.key : '';
  if (key.length === 0) return CONCEPT_SELECT_HINT_KEY;
  return CONCEPT_TOOL_HINTS[key] ?? null;
}
