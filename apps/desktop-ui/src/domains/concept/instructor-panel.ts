// The concept Instructor panel's read-only projection of the active tool.
//
// The host owns the active tool (`cad_status.tool`); this module only maps its
// real key and captured state onto the existing catalog labels, the shared
// step-prompt resolver and the concept hint table. Nothing here invents a
// step, a description, a media item or a tool list: a tool the catalogs know
// through none of those sources reports its empty state.
import type { CadTool } from '../../cad/cad-status.ts';
import { toolStepPromptKey } from '../../cad/cad.ts';
import { toolLabelKey } from '../../commands/commands.ts';
import type { IconName } from '../../icons.tsx';
import { conceptHelpEntryForToolKey } from './help.ts';
import { CONCEPT_TOOL_HINTS } from './status-hints.ts';

/**
 * Existing chrome glyphs for the host's real tool keys. A tool with no
 * matching glyph keeps the neutral `info` icon instead of borrowing a wrong
 * one; the map names only glyphs already in the shared icon set.
 */
export const INSTRUCTOR_TOOL_ICONS: Readonly<Record<string, IconName>> = Object.freeze({
  'draw.align': 'align',
  'draw.arc': 'arc',
  'draw.arc2point': 'arc',
  'draw.arc3point': 'arc',
  'draw.arraypolar': 'arraypolar',
  'draw.arrayrect': 'arrayrect',
  'draw.chamfer': 'chamfer',
  'draw.chamferedge': 'chamfer',
  'draw.circle': 'circle',
  'draw.circle2p': 'circle',
  'draw.circle3p': 'circle',
  'draw.circlediameter': 'circle',
  'draw.copy': 'copy',
  'draw.copybase': 'copy',
  'draw.cutbase': 'cut',
  'draw.datumplane': 'bimReferencePlane',
  'draw.dimaligned': 'dimaligned',
  'draw.dimangular': 'dimangular',
  'draw.dimbaseline': 'dimbaseline',
  'draw.dimcenter': 'dimcenter',
  'draw.dimcontinue': 'dimcontinue',
  'draw.dimdiameter': 'dimdiameter',
  'draw.dimlinear': 'dimlinear',
  'draw.dimordinate': 'dimordinate',
  'draw.dimradius': 'dimradius',
  'draw.dimrotated': 'dimrotated',
  'draw.ellipse': 'ellipse',
  'draw.erase': 'erase',
  'draw.extend': 'extend',
  'draw.extrude': 'pushPull',
  'draw.fillet': 'fillet',
  'draw.freehand': 'spline',
  'draw.hatch': 'hatch',
  'draw.hatchpick': 'hatch',
  'draw.hatchpoint': 'hatch',
  'draw.lengthen': 'extend',
  'draw.line': 'line',
  'draw.loft': 'bimLoft',
  'draw.mirror': 'mirror',
  'draw.mleader': 'mleader',
  'draw.move': 'move',
  'draw.mtext': 'mtext',
  'draw.offset': 'offset',
  'draw.pasteblock': 'paste',
  'draw.pasteclip': 'paste',
  'draw.pie': 'circle',
  'draw.point': 'point',
  'draw.polygon': 'polygon',
  'draw.polyline': 'polyline',
  'draw.presspull': 'pushPull',
  'draw.ray': 'ray',
  'draw.rectang': 'rectang',
  'draw.rectangrotated': 'rectang',
  'draw.revolve': 'bimRevolve',
  'draw.rotate': 'rotate',
  'draw.scale': 'scale',
  'draw.scaletext': 'text',
  'draw.spline': 'spline',
  'draw.stretch': 'stretch',
  'draw.sweep': 'bimSweep',
  'draw.text': 'text',
  'draw.textedit': 'text',
  'draw.trim': 'trim',
  'draw.xline': 'xline',
  'measure.angle': 'angle',
  'measure.area': 'area',
  'measure.distance': 'distance',
  'measure.id': 'info',
  'measure.polyline': 'polyline',
  'select': 'select',
});

/** The neutral glyph for an active tool with no matching shared glyph. */
export const INSTRUCTOR_DEFAULT_ICON: IconName = 'info';

/** The glyph for one active tool key, read verbatim from the shared icon set. */
export function instructorToolIcon(toolKey: unknown): IconName {
  const key = typeof toolKey === 'string' ? toolKey.trim().toLowerCase() : '';
  return INSTRUCTOR_TOOL_ICONS[key] ?? INSTRUCTOR_DEFAULT_ICON;
}

/**
 * The real Help Center command for the host's active tool, or `null` when the
 * tool key maps to no catalog command. Only a live help row may be linked.
 */
export function instructorHelpCommand(tool: CadTool | null | undefined): string | null {
  const key = normalizedToolKey(tool);
  if (key === null) return null;
  return conceptHelpEntryForToolKey(key)?.command ?? null;
}

/** The canonical machine key for one host tool snapshot, or `null`. */
function normalizedToolKey(tool: CadTool | null | undefined): string | null {
  if (tool === null || tool === undefined || typeof tool !== 'object') return null;
  if (typeof tool.key !== 'string') return null;
  const key = tool.key.trim().toLowerCase();
  return key === '' ? null : key;
}

/** The real content keys the panel may render for one active tool. */
export interface InstructorToolView {
  /** The catalog key of the real tool name, or `null` when it has no label. */
  readonly nameKey: string | null;
  /** The shared resolver's current step prompt, or `null`. */
  readonly stepKey: string | null;
  /** The concept hint sentence for the tool, or `null`. */
  readonly hintKey: string | null;
  /** The existing glyph that matches the tool, else the neutral icon. */
  readonly icon: IconName;
}

/** What the Instructor body shows for the host's current tool snapshot. */
export type InstructorModel =
  | { readonly kind: 'idle' }
  | { readonly kind: 'empty' }
  | ({ readonly kind: 'active' } & InstructorToolView);

/**
 * Resolve the Instructor body for one host tool snapshot.
 *
 * `hasKey` is the catalog membership test (`t(key) !== key` in the component);
 * the default treats every key as present for pure mapping tests. A tool with
 * none of the three real sources (catalog name, step prompt, hint sentence)
 * reports `empty`; no tool or a blank key reports `idle`.
 */
export function instructorToolModel(
  tool: CadTool | null | undefined,
  hasKey: (key: string) => boolean = () => true,
): InstructorModel {
  const key = normalizedToolKey(tool);
  if (key === null || tool === null || tool === undefined) return { kind: 'idle' };
  const canonicalTool: CadTool = { ...tool, key };
  const labelKey = toolLabelKey(key);
  const nameKey = labelKey !== null && hasKey(labelKey) ? labelKey : null;
  const rawStep = toolStepPromptKey(canonicalTool);
  const stepKey = rawStep !== null && hasKey(rawStep) ? rawStep : null;
  const rawHint = CONCEPT_TOOL_HINTS[key] ?? null;
  const hintKey = rawHint !== null && hasKey(rawHint) ? rawHint : null;
  if (nameKey === null && stepKey === null && hintKey === null) {
    return { kind: 'empty' };
  }
  return {
    kind: 'active',
    nameKey,
    stepKey,
    hintKey,
    icon: instructorToolIcon(key),
  };
}
