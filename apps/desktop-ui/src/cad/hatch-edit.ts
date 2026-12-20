// The Hatch Edit dialog model (pure data, no React/DOM).
//
// The dialog itself is chrome-local (`HATCHEDIT` with no argument is a surface,
// see `commands/local-selectors.ts`); the *authority* stays the host: the fields
// are seeded from the additive `cad_status.hatchEdit` block — the stored state of
// the one selected hatch — and every change is sent back as the typed
// `HATCHEDIT <option>` line the host already implements.
//
// Real vs pending is decided here, in one table:
//
//   * `HATCH_EDIT_FIELDS` are the fields this build can really write. Each one
//     names the option it assembles, so a field cannot exist without a command.
//   * `HATCH_EDIT_ASSOCIATION` carries the two typed association commands the
//     dialog's real association row uses (`HATCHEDIT DISASSOCIATE`, and the
//     hint pointing at the pre-selection `HATCHEDIT ASSOCIATE` form).
//   * `HATCH_EDIT_PENDING` are the reference controls this build has no model
//     for. Every row carries the reason (and, where the host answers the typed
//     form with a named refusal, that refusal is quoted), so the dialog shows a
//     disabled control that explains itself instead of a fake edit.
//
// Units are the **command's** units, so a projected value can be sent straight
// back: `angle` is degrees (`HATCHEDIT ANGLE`), `transparency.percent` is percent
// transparent (`HATCHEDIT TRANSPARENCY`), `color.aci` is the ACI index
// (`HATCHEDIT COLOR <aci>`).
import type { CadStatus } from './cad-status.ts';

/** The fill variant of the selected hatch (`hatchEdit.fill`). */
export type HatchEditFill = 'solid' | 'pattern' | 'gradient';

/** The `HATCHEDIT PATTERNTYPE` tokens (DXF group 76). */
export type HatchEditPatternType = 'USER' | 'PREDEFINED' | 'CUSTOM';

/** The `HATCHEDIT STYLE` tokens (DXF group 75, island detection). */
export type HatchEditStyle = 'IGNORE' | 'OUTER' | 'NORMAL';

/** The stored colour of the selected hatch (`hatchEdit.color`). */
export interface CadHatchEditColorStatus {
  readonly mode: 'bylayer' | 'byblock' | 'explicit';
  readonly rgb: readonly [number, number, number] | null;
  /** The canonical ACI index of `rgb`, or `null` for a true colour. */
  readonly aci: number | null;
}

/** The stored opacity of the selected hatch (`hatchEdit.transparency`). */
export interface CadHatchEditTransparencyStatus {
  readonly mode: 'bylayer' | 'byblock' | 'explicit';
  /** Percent transparent (`0..=100`), or `null` for a symbolic opacity. */
  readonly percent: number | null;
}

/** The stored gradient block of a gradient fill (`hatchEdit.gradient`). */
export interface CadHatchEditGradientStatus {
  readonly name: string;
  readonly twoColor: boolean;
}

/**
 * The selected hatch's stored state (`cad_status.hatchEdit`).
 *
 * The block is only present when the selection is exactly one directly
 * addressable `HATCH`; without it the dialog has nothing to seed and says so.
 */
export interface CadHatchEditStatus {
  readonly entityId: string;
  readonly layer: string;
  readonly fill: HatchEditFill;
  readonly patternType: HatchEditPatternType;
  readonly pattern: string | null;
  readonly scale: number | null;
  /** Degrees, the `HATCHEDIT ANGLE` unit. */
  readonly angle: number | null;
  readonly style: HatchEditStyle;
  readonly color: CadHatchEditColorStatus;
  readonly transparency: CadHatchEditTransparencyStatus;
  readonly gradient: CadHatchEditGradientStatus | null;
  /** The number of stored boundary loops. */
  readonly loopCount: number;
  /** Whether the hatch carries a recorded boundary association (record only). */
  readonly associative: boolean;
}

/** The fields the dialog really writes, in form order. */
export type HatchEditField =
  | 'patternType'
  | 'pattern'
  | 'angle'
  | 'scale'
  | 'color'
  | 'transparency'
  | 'layer'
  | 'style';

/** One real field: its label and the `HATCHEDIT` option it assembles. */
export interface HatchEditFieldSpec {
  readonly id: HatchEditField;
  readonly labelKey: string;
  /** The typed option the field's write uses (for the dialog's own sentence). */
  readonly option: string;
  /** Whether the host refuses the option on a non-pattern fill by name. */
  readonly patternOnly: boolean;
}

/** The real fields, in the reference dialog's order. */
export const HATCH_EDIT_FIELDS: readonly HatchEditFieldSpec[] = Object.freeze([
  Object.freeze({
    id: 'patternType', labelKey: 'hatch_edit.field.pattern_type', option: 'PATTERNTYPE', patternOnly: false,
  }),
  Object.freeze({
    id: 'pattern', labelKey: 'hatch_edit.field.pattern', option: 'PATTERN', patternOnly: true,
  }),
  Object.freeze({
    id: 'angle', labelKey: 'hatch_edit.field.angle', option: 'ANGLE', patternOnly: true,
  }),
  Object.freeze({
    id: 'scale', labelKey: 'hatch_edit.field.scale', option: 'SCALE', patternOnly: true,
  }),
  Object.freeze({
    id: 'color', labelKey: 'hatch_edit.field.color', option: 'COLOR', patternOnly: false,
  }),
  Object.freeze({
    id: 'transparency', labelKey: 'hatch_edit.field.transparency', option: 'TRANSPARENCY', patternOnly: false,
  }),
  Object.freeze({
    id: 'layer', labelKey: 'hatch_edit.field.layer', option: 'LAYER', patternOnly: false,
  }),
  Object.freeze({
    id: 'style', labelKey: 'hatch_edit.field.style', option: 'STYLE', patternOnly: false,
  }),
]);

/** One reference control this build cannot write, with the reason it says. */
export interface HatchEditPendingRow {
  readonly id: string;
  readonly labelKey: string;
  /** The sentence the disabled control explains itself with. */
  readonly reasonKey: string;
}

/**
 * The reference dialog's controls this build has no model for.
 *
 * Each reason names the real limitation (and the host's own named refusal where
 * one exists), and the ones the ribbon already words reuse that sentence instead
 * of restating it: one source per claim.
 */
export const HATCH_EDIT_PENDING: readonly HatchEditPendingRow[] = Object.freeze([
  Object.freeze({
    id: 'gradient',
    labelKey: 'hatch_edit.pending.gradient',
    reasonKey: 'hatch_edit.pending.gradient.reason',
  }),
  Object.freeze({
    id: 'customPatternFile',
    labelKey: 'ribbon.hatch.create.custom_pattern',
    reasonKey: 'ribbon.hatch.pending.edit_pattern_file',
  }),
  Object.freeze({
    id: 'boundaries',
    labelKey: 'ribbon.panel.hatch_boundaries',
    reasonKey: 'hatch_edit.pending.boundaries.reason',
  }),
  Object.freeze({
    id: 'annotative',
    labelKey: 'ribbon.hatch.create.annotative',
    reasonKey: 'ribbon.hatch.pending.annotative',
  }),
  Object.freeze({
    id: 'preview',
    labelKey: 'hatch_edit.pending.preview',
    reasonKey: 'hatch_edit.pending.preview.reason',
  }),
  Object.freeze({
    id: 'inheritProperties',
    labelKey: 'ribbon.hatch.create.match_properties',
    reasonKey: 'ribbon.hatch.pending.match_properties',
  }),
]);

/**
 * The two typed association commands the dialog and the contextual ribbon
 * submit. `ASSOCIATE` needs the hatch plus its boundary objects in the current
 * selection, so the single-hatch dialog can only offer `DISASSOCIATE` directly
 * and points at the command form for associating.
 */
export const HATCH_EDIT_ASSOCIATION = Object.freeze({
  associate: 'HATCHEDIT ASSOCIATE',
  disassociate: 'HATCHEDIT DISASSOCIATE',
});

/** The real association state of the seeded hatch. */
export type HatchEditAssociationState = 'associated' | 'unassociated' | 'missing';

/** Whether the seeded hatch stores an association record (or has no seed). */
export function hatchEditAssociationState(
  edit: CadHatchEditStatus | null,
): HatchEditAssociationState {
  if (edit === null) return 'missing';
  return edit.associative ? 'associated' : 'unassociated';
}

/** Whether typed text is the bare `HATCHEDIT` dialog selector. */
export function isHatchEditDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'HATCHEDIT';
}

/** The `cad_status.hatchEdit` block, structurally narrowed, or `null`. */
export function hatchEditStatusOf(
  status: Partial<CadStatus> | null | undefined,
): CadHatchEditStatus | null {
  // The block is additive and optional, so it is read structurally: `CadStatus`
  // is the frozen wire contract, and a host that predates the block simply
  // omits it. A block that does not parse is dropped (the dialog then shows its
  // "no single hatch" notice) rather than rendered half-empty.
  const raw = (status as (Partial<CadStatus> & { readonly hatchEdit?: unknown }) | null | undefined)
    ?.hatchEdit;
  return parseHatchEdit(raw);
}

function text(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function finiteNumber(value: unknown): number | null {
  return typeof value === 'number' && Number.isFinite(value) ? value : null;
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T | null {
  return typeof value === 'string' && (allowed as readonly string[]).includes(value)
    ? value as T
    : null;
}

function parseColor(raw: unknown): CadHatchEditColorStatus | null {
  if (!raw || typeof raw !== 'object') return null;
  const row = raw as Record<string, unknown>;
  const mode = oneOf(row.mode, ['bylayer', 'byblock', 'explicit'] as const);
  if (mode === null) return null;
  if (mode !== 'explicit') return { mode, rgb: null, aci: null };
  const triple = Array.isArray(row.rgb) && row.rgb.length === 3
    ? row.rgb.map((channel: unknown) => finiteNumber(channel))
    : null;
  if (!triple || triple.some((channel) => channel === null)) return null;
  const aci = row.aci === null ? null : finiteNumber(row.aci);
  if (aci !== null && (!Number.isInteger(aci) || aci < 1 || aci > 255)) return null;
  return { mode, rgb: triple as readonly number[] as readonly [number, number, number], aci };
}

function parseTransparency(raw: unknown): CadHatchEditTransparencyStatus | null {
  if (!raw || typeof raw !== 'object') return null;
  const row = raw as Record<string, unknown>;
  const mode = oneOf(row.mode, ['bylayer', 'byblock', 'explicit'] as const);
  if (mode === null) return null;
  if (mode !== 'explicit') return { mode, percent: null };
  const percent = finiteNumber(row.percent);
  if (percent === null || !Number.isInteger(percent) || percent < 0 || percent > 100) return null;
  return { mode, percent };
}

function parseHatchEdit(raw: unknown): CadHatchEditStatus | null {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const row = raw as Record<string, unknown>;
  const entityId = text(row.entityId);
  const layer = text(row.layer);
  const fill = oneOf(row.fill, ['solid', 'pattern', 'gradient'] as const);
  const patternType = oneOf(row.patternType, ['USER', 'PREDEFINED', 'CUSTOM'] as const);
  const style = oneOf(row.style, ['IGNORE', 'OUTER', 'NORMAL'] as const);
  const color = parseColor(row.color);
  const transparency = parseTransparency(row.transparency);
  const loopCount = finiteNumber(row.loopCount);
  if (entityId === null || entityId.trim() === '') return null;
  if (layer === null) return null;
  if (fill === null || patternType === null || style === null) return null;
  if (color === null || transparency === null) return null;
  if (loopCount === null || !Number.isInteger(loopCount) || loopCount < 0) return null;
  if (typeof row.associative !== 'boolean') return null;
  let gradient: CadHatchEditGradientStatus | null = null;
  if (row.gradient !== null && row.gradient !== undefined) {
    if (typeof row.gradient !== 'object') return null;
    const block = row.gradient as Record<string, unknown>;
    const name = text(block.name);
    if (name === null || typeof block.twoColor !== 'boolean') return null;
    gradient = { name, twoColor: block.twoColor };
  }
  return {
    entityId,
    layer,
    fill,
    patternType,
    pattern: text(row.pattern),
    scale: finiteNumber(row.scale),
    angle: finiteNumber(row.angle),
    style,
    color,
    transparency,
    gradient,
    loopCount,
    associative: row.associative,
  };
}

/** Whether a field's control is live for the selected hatch's fill. */
export function hatchEditFieldState(
  edit: CadHatchEditStatus | null,
  field: HatchEditField,
): 'live' | 'patternOnly' | 'missing' {
  if (edit === null) return 'missing';
  const spec = HATCH_EDIT_FIELDS.find(candidate => candidate.id === field);
  if (!spec) return 'missing';
  return spec.patternOnly && edit.fill !== 'pattern' ? 'patternOnly' : 'live';
}

/** The dialog's draft: the user's edits, as typed. */
export interface HatchEditDraft {
  readonly patternType: HatchEditPatternType;
  readonly pattern: string;
  /** Degrees, as typed (parsed when the draft is assembled). */
  readonly angle: string;
  /** The scale factor, as typed. */
  readonly scale: string;
  readonly style: HatchEditStyle;
  readonly color: HatchEditColorDraft;
  readonly transparency: HatchEditTransparencyDraft;
  readonly layer: string;
}

/**
 * The colour draft.
 *
 * `keep` is a real state, not a placeholder: a stored `ByBlock` colour or a true
 * colour with no ACI index cannot be expressed by `HATCHEDIT COLOR`, so the
 * dialog shows the stored value and writes nothing for it until the user picks
 * one of the two writable forms.
 */
export type HatchEditColorDraft =
  | { readonly kind: 'keep' }
  | { readonly kind: 'bylayer' }
  | { readonly kind: 'aci'; readonly aci: number };

/** The transparency draft (`keep` = a stored form the command cannot express). */
export type HatchEditTransparencyDraft =
  | { readonly kind: 'keep' }
  | { readonly kind: 'bylayer' }
  | { readonly kind: 'percent'; readonly percent: number };

/** The draft a freshly opened dialog starts from (the stored state, verbatim). */
export function hatchEditDraftFrom(edit: CadHatchEditStatus): HatchEditDraft {
  const color: HatchEditColorDraft = edit.color.mode === 'bylayer'
    ? { kind: 'bylayer' }
    : edit.color.mode === 'explicit' && edit.color.aci !== null
      ? { kind: 'aci', aci: edit.color.aci }
      : { kind: 'keep' };
  const percent = edit.transparency.mode === 'explicit' ? edit.transparency.percent : null;
  const transparency: HatchEditTransparencyDraft = edit.transparency.mode === 'bylayer'
    ? { kind: 'bylayer' }
    : percent !== null && percent <= 90
      ? { kind: 'percent', percent }
      : { kind: 'keep' };
  return {
    patternType: edit.patternType,
    pattern: edit.pattern ?? '',
    angle: edit.angle === null ? '' : decimal(edit.angle, 9),
    scale: edit.scale === null ? '' : decimal(edit.scale, 12),
    style: edit.style,
    color,
    transparency,
    layer: edit.layer,
  };
}

/**
 * A plain decimal spelling of `value` with at most `digits` fraction digits.
 *
 * The host's decimal grammar refuses exponents (`1e-7`), so the dialog must never
 * print one: a value whose magnitude is too small for the digit budget collapses
 * to `0` (or `-0`, normalised to `0`), which the scale validation then refuses
 * instead of sending a factor the host would reject.
 */
export function decimal(value: number, digits: number): string {
  if (!Number.isFinite(value)) return '';
  const text_ = value.toFixed(digits);
  const trimmed = text_.includes('.')
    ? text_.replace(/0+$/, '').replace(/\.$/, '')
    : text_;
  return trimmed === '-0' ? '0' : trimmed;
}

/** One local refusal: the field it belongs to and the sentence it shows. */
export interface HatchEditProblem {
  readonly field: HatchEditField;
  readonly key: string;
}

/** The assembled command lines plus any local refusals that blocked them. */
export interface HatchEditPlan {
  /** The `HATCHEDIT <option>` lines, in the order they must travel. */
  readonly lines: readonly string[];
  /** Local refusals; when non-empty nothing is submitted. */
  readonly problems: readonly HatchEditProblem[];
}

/**
 * The command lines that turn `current` into `draft`.
 *
 * Only changed fields produce a line, and only in the order the host's options
 * depend on each other: `PATTERN` replaces the fill (keeping the stored angle and
 * scale), then `PATTERNTYPE` records the chosen classification, then the pattern
 * properties, then the display/layer fields. A draft the grammar cannot express
 * yields a problem and **no** lines, so a partly-applied edit is impossible.
 */
export function hatchEditPlan(
  current: CadHatchEditStatus,
  draft: HatchEditDraft,
): HatchEditPlan {
  const lines: string[] = [];
  const problems: HatchEditProblem[] = [];
  const patternOnly = current.fill !== 'pattern';

  const wantPattern = draft.pattern.trim();
  if (!patternOnly) {
    if (wantPattern === '') {
      if ((current.pattern ?? '') !== '') {
        problems.push({ field: 'pattern', key: 'hatch_edit.error.pattern_name' });
      }
    } else if (/\s/.test(wantPattern)) {
      problems.push({ field: 'pattern', key: 'hatch_edit.error.pattern_name' });
    } else if (wantPattern.toUpperCase() !== (current.pattern ?? '').toUpperCase()) {
      lines.push(`HATCHEDIT PATTERN ${wantPattern}`);
    }
  }
  if (draft.patternType !== current.patternType) {
    lines.push(`HATCHEDIT PATTERNTYPE ${draft.patternType}`);
  }
  if (!patternOnly) {
    const angle = draft.angle.trim() === '' ? null : Number(draft.angle);
    if (draft.angle.trim() !== '' && (angle === null || !Number.isFinite(angle))) {
      problems.push({ field: 'angle', key: 'hatch_edit.error.angle' });
    } else if (angle !== null) {
      const rounded = Math.round(angle * 1e9) / 1e9;
      if (current.angle === null || rounded !== current.angle) {
        const spelled = decimal(angle, 9);
        if (spelled === '') problems.push({ field: 'angle', key: 'hatch_edit.error.angle' });
        else lines.push(`HATCHEDIT ANGLE ${spelled}`);
      }
    }
    const scale = draft.scale.trim() === '' ? null : Number(draft.scale);
    if (draft.scale.trim() !== '' && (scale === null || !Number.isFinite(scale))) {
      problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
    } else if (scale !== null) {
      if (!(scale > 0)) {
        problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
      } else if (current.scale === null || scale !== current.scale) {
        const spelled = decimal(scale, 12);
        if (spelled === '' || Number(spelled) <= 0) {
          problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
        } else {
          lines.push(`HATCHEDIT SCALE ${spelled}`);
        }
      }
    }
  }
  if (draft.style !== current.style) {
    lines.push(`HATCHEDIT STYLE ${draft.style}`);
  }
  if (draft.color.kind === 'bylayer') {
    if (current.color.mode !== 'bylayer') lines.push('HATCHEDIT COLOR BYLAYER');
  } else if (draft.color.kind === 'aci') {
    const aci = draft.color.aci;
    if (!Number.isInteger(aci) || aci < 1 || aci > 255 || aci !== Math.floor(aci)) {
      problems.push({ field: 'color', key: 'hatch_edit.error.color' });
    } else if (current.color.mode !== 'explicit' || current.color.aci !== aci) {
      lines.push(`HATCHEDIT COLOR ${aci}`);
    }
  }
  if (draft.transparency.kind === 'bylayer') {
    if (current.transparency.mode !== 'bylayer') lines.push('HATCHEDIT TRANSPARENCY BYLAYER');
  } else if (draft.transparency.kind === 'percent') {
    const percent = draft.transparency.percent;
    if (!Number.isInteger(percent) || percent < 0 || percent > 90) {
      problems.push({ field: 'transparency', key: 'hatch_edit.error.transparency' });
    } else if (current.transparency.mode !== 'explicit' || current.transparency.percent !== percent) {
      lines.push(`HATCHEDIT TRANSPARENCY ${percent}`);
    }
  }
  const layer = draft.layer.trim();
  if (layer === '') {
    problems.push({ field: 'layer', key: 'hatch_edit.error.layer' });
  } else if (layer.toUpperCase() !== current.layer.toUpperCase()) {
    lines.push(`HATCHEDIT LAYER ${layer}`);
  }
  return Object.freeze({
    lines: problems.length === 0 ? Object.freeze(lines) : Object.freeze([]),
    problems: Object.freeze(problems),
  });
}

/** The field's label key (from the one table, never a second spelling). */
export function hatchEditFieldKey(field: HatchEditField): string {
  return HATCH_EDIT_FIELDS.find(spec => spec.id === field)?.labelKey ?? '';
}

/** The pending row's reason key, or `null` for an unknown id. */
export function hatchEditPendingReasonKey(id: string): string | null {
  return HATCH_EDIT_PENDING.find(row => row.id === id)?.reasonKey ?? null;
}
