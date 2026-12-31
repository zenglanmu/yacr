// Split out of `hatch-edit.ts` (piece 2) to keep both files within the 500-line gate.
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
  /**
   * The stored pattern phase displacement `[x, y]` (pattern fill only), the
   * value `HATCHEDIT ORIGIN` writes back. `null` for a non-pattern fill and
   * when a host that predates the field omits it; the dialog then keeps the
   * origin controls disabled instead of inventing a value.
   */
  readonly patternOrigin: readonly [number, number] | null;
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
  | 'origin'
  | 'color'
  | 'transparency'
  | 'layer'
  | 'style'
  | 'drawOrder';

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
    id: 'origin', labelKey: 'hatch_edit.field.origin', option: 'ORIGIN', patternOnly: true,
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
  Object.freeze({
    id: 'drawOrder', labelKey: 'hatch_edit.field.draw_order', option: 'DRAWORDER', patternOnly: false,
  }),
]);

/** One reference control this build cannot write, with the reason it says. */
export interface HatchEditPendingRow {
  readonly id: string;
  readonly labelKey: string;
  /** The sentence the disabled control explains itself with. */
  readonly reasonKey: string;
}

/** The label of each unwritable control, in one table. */
const PENDING_LABEL_KEYS: Readonly<Record<string, string>> = Object.freeze({
  background: 'ribbon.hatch.create.background_color',
  swatch: 'hatch_edit.field.swatch',
  customPatternFile: 'ribbon.hatch.create.custom_pattern',
  double: 'ribbon.hatch.create.double',
  relativeToPaperSpace: 'ribbon.hatch.create.relative_paper_space',
  spacing: 'hatch_edit.field.spacing',
  isoPenWidth: 'ribbon.hatch.create.iso_pen_width',
  pickPoints: 'hatch_edit.boundary.add_pick_points',
  selectObjects: 'hatch_edit.boundary.add_select_objects',
  removeBoundaries: 'hatch_edit.boundary.remove',
  selectBoundaryObjects: 'hatch_edit.boundary.select_objects',
  annotative: 'ribbon.hatch.create.annotative',
  inheritProperties: 'hatch_edit.option.inherit',
  preview: 'hatch_edit.preview',
  clickToSetOrigin: 'hatch_edit.origin.set_new',
  defaultBoundaryExtents: 'hatch_edit.origin.default_extents',
  storeDefaultOrigin: 'ribbon.hatch.create.store_default_origin',
  oneColor: 'hatch_edit.gradient.one_color',
  twoColor: 'hatch_edit.gradient.two_color',
  gradientColors: 'hatch_edit.gradient.colors',
  gradientShade: 'hatch_edit.gradient.shade',
  gradientPatterns: 'ribbon.hatch.create.gradient_pattern',
  gradientCentered: 'hatch_edit.gradient.centered',
  gradientAngle: 'hatch_edit.gradient.angle',
  drawOrderBoundary: 'hatch_edit.draw_order.boundary',
  boundaryRetention: 'ribbon.hatch.create.retain_boundaries',
  gapTolerance: 'ribbon.hatch.create.gap_tolerance',
  boundarySet: 'hatch_edit.boundary_set',
});

/**
 * The reference dialog's controls this build has no model for.
 *
 * Every row carries the same short neutral sentence (`hatch_edit.unavailable`),
 * so the dialog shows a disabled control instead of a fake edit or a long
 * development explanation.
 */
export const HATCH_EDIT_PENDING: readonly HatchEditPendingRow[] = Object.freeze([
  'background',
  'swatch',
  'customPatternFile',
  'double',
  'relativeToPaperSpace',
  'spacing',
  'isoPenWidth',
  'pickPoints',
  'selectObjects',
  'removeBoundaries',
  'selectBoundaryObjects',
  'annotative',
  'inheritProperties',
  'preview',
  'clickToSetOrigin',
  'defaultBoundaryExtents',
  'storeDefaultOrigin',
  'oneColor',
  'twoColor',
  'gradientColors',
  'gradientShade',
  'gradientPatterns',
  'gradientCentered',
  'gradientAngle',
  'drawOrderBoundary',
  'boundaryRetention',
  'gapTolerance',
  'boundarySet',
].map(id => Object.freeze({
  id,
  labelKey: PENDING_LABEL_KEYS[id] ?? '',
  reasonKey: 'hatch_edit.unavailable',
})));

/** The one short neutral sentence every unwritable control shows. */
export const HATCH_EDIT_UNAVAILABLE_KEY = 'hatch_edit.unavailable';

/** The short neutral sentence for a pattern-only field on a non-pattern fill. */
export const HATCH_EDIT_PATTERN_ONLY_KEY = 'hatch_edit.pattern_only';

/**
 * The two result actions the dialog runs immediately (they are not draft
 * fields: the host applies them as one transaction and the stored state changes).
 */
export const HATCH_EDIT_ACTIONS = Object.freeze({
  recreateBoundary: 'HATCHEDIT RECREATEBOUNDARY',
  separate: 'HATCHEDIT SEPARATE',
});

/** The two fill-variant commands the Gradient page drafts (`SOLID`/`GRADIENT`). */
export const HATCH_EDIT_FILL_SWITCH = Object.freeze({
  solid: 'HATCHEDIT SOLID',
  gradient: 'HATCHEDIT GRADIENT',
});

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
  // The origin row is additive and optional: a host that predates it omits the
  // key and the dialog disables the origin controls, never inventing a value.
  let patternOrigin: readonly [number, number] | null = null;
  if (row.patternOrigin !== null && row.patternOrigin !== undefined) {
    if (!Array.isArray(row.patternOrigin) || row.patternOrigin.length !== 2) return null;
    const x = finiteNumber(row.patternOrigin[0]);
    const y = finiteNumber(row.patternOrigin[1]);
    if (x === null || y === null) return null;
    patternOrigin = [x, y];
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
    patternOrigin,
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
  /** The fill-variant switch; `keep` = no write. */
  readonly fill: HatchEditFillDraft;
  /** `current` = write `ORIGIN 0 0`; `specified` = write the X/Y fields. */
  readonly originMode: HatchEditOriginMode;
  /** The specified origin as typed, hatch-plane coordinates. */
  readonly originX: string;
  readonly originY: string;
  /** The draw-order action; `keep` = no write. */
  readonly drawOrder: HatchEditDrawOrderDraft;
}

/** The fill variant the Gradient page drafts (`keep` writes nothing). */
export type HatchEditFillDraft = 'keep' | 'solid' | 'gradient';

/** Which origin the Hatch origin group drafts. */
export type HatchEditOriginMode = 'current' | 'specified';

/** The draw-order action the Options group drafts (`keep` writes nothing). */
export type HatchEditDrawOrderDraft = 'keep' | 'front' | 'behind';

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
    fill: 'keep',
    originMode: edit.patternOrigin !== null
      && (edit.patternOrigin[0] !== 0 || edit.patternOrigin[1] !== 0)
      ? 'specified'
      : 'current',
    originX: edit.patternOrigin === null ? '' : decimal(edit.patternOrigin[0], 12),
    originY: edit.patternOrigin === null ? '' : decimal(edit.patternOrigin[1], 12),
    drawOrder: 'keep',
  };
}

/** Whether the origin controls have a real stored origin to seed from. */
export function hatchEditOriginAvailable(edit: CadHatchEditStatus | null): boolean {
  return edit !== null && edit.fill === 'pattern' && edit.patternOrigin !== null;
}

/** Whether `SEPARATE` has more than one stored loop to split. */
export function hatchEditCanSeparate(edit: CadHatchEditStatus | null): boolean {
  return edit !== null && edit.loopCount > 1;
}

/** Whether `RECREATEBOUNDARY` has at least one stored loop to trace. */
export function hatchEditCanRecreate(edit: CadHatchEditStatus | null): boolean {
  return edit !== null && edit.loopCount > 0;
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
  // `toFixed` returns an exponent spelling once the magnitude reaches 1e21;
  // the host's decimal grammar refuses exponents, so such a value is refused
  // here instead of printing a line the grammar cannot parse.
  if (/e/i.test(text_)) return '';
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
export { PENDING_LABEL_KEYS, finiteNumber, oneOf, parseColor, parseHatchEdit, parseTransparency, text };
