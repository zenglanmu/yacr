// DimStyle Batch A3 (`.ymodel` minor 75): Annotative, extension-line linetypes,
// sub-unit factors/suffixes and the derived scale-for-dimension-features
// controls (`DIMANNO` + `DIMSCALE 0`). Pure data/helpers: no React/DOM.
import type { CadDimStyleStatus } from '../cad/cad-status.ts';
import type {
  DimStyleDraft,
  DimStyleField,
  DimStyleFieldSpec,
  DimStyleSelectFieldSpec,
} from './dimension-style.ts';

/** The seven stored-only Batch A3 fields. */
export type DimStyleA3Field =
  | 'annotative' | 'extLineLinetype1' | 'extLineLinetype2'
  | 'subUnitsFactor' | 'subUnitSuffix' | 'altSubUnitsFactor' | 'altSubUnitSuffix';

/** Every Batch A3 stored field in layout order. */
export const DIM_STYLE_A3_FIELDS: readonly DimStyleA3Field[] = Object.freeze([
  'annotative', 'extLineLinetype1', 'extLineLinetype2',
  'subUnitsFactor', 'subUnitSuffix', 'altSubUnitsFactor', 'altSubUnitSuffix',
]);

/** The positive numeric Batch A3 field specs. */
export const DIM_STYLE_A3_NUMERIC_FIELDS: readonly DimStyleFieldSpec[] = Object.freeze([
  Object.freeze({ key: 'subUnitsFactor', variable: 'DIMTMZF', kind: 'positive' }),
  Object.freeze({ key: 'altSubUnitsFactor', variable: 'DIMALTMZF', kind: 'positive' }),
]);

/** The boolean Batch A3 field. */
export const DIM_STYLE_A3_BOOLEAN_FIELDS: readonly {
  readonly key: DimStyleA3Field;
  readonly variable: string;
}[] = Object.freeze([
  Object.freeze({ key: 'annotative', variable: 'DIMANNO' }),
]);

/** The extension-line linetype selects (`DIMLTEX1`/`DIMLTEX2`). */
export const DIM_STYLE_A3_SELECT_FIELDS: readonly DimStyleSelectFieldSpec[] = Object.freeze([
  Object.freeze({ key: 'extLineLinetype1', variable: 'DIMLTEX1', emptyAllowed: false, defaultValue: 'ByBlock' }),
  Object.freeze({ key: 'extLineLinetype2', variable: 'DIMLTEX2', emptyAllowed: false, defaultValue: 'ByBlock' }),
]);

type DimStyleA3TextField = 'subUnitSuffix' | 'altSubUnitSuffix';

/** The plain-text Batch A3 suffix fields. */
export const DIM_STYLE_A3_TEXT_FIELDS: readonly {
  readonly key: DimStyleA3TextField;
  readonly variable: string;
  readonly defaultValue: string;
}[] = Object.freeze([
  Object.freeze({ key: 'subUnitSuffix', variable: 'DIMTMZS', defaultValue: '' }),
  Object.freeze({ key: 'altSubUnitSuffix', variable: 'DIMALTMZS', defaultValue: '' }),
]);

/** The host variable name for each Batch A3 field. */
export const DIM_STYLE_A3_FIELD_VARIABLES: Readonly<Record<DimStyleA3Field, string>> = Object.freeze({
  annotative: 'DIMANNO',
  extLineLinetype1: 'DIMLTEX1',
  extLineLinetype2: 'DIMLTEX2',
  subUnitsFactor: 'DIMTMZF',
  subUnitSuffix: 'DIMTMZS',
  altSubUnitsFactor: 'DIMALTMZF',
  altSubUnitSuffix: 'DIMALTMZS',
});

/** Pinned metric defaults for the numeric Batch A3 fields. */
export const DIM_STYLE_A3_NUMERIC_DEFAULTS: Readonly<Record<string, number>> = Object.freeze({
  subUnitsFactor: 100,
  altSubUnitsFactor: 100,
});

/** Pinned defaults for the boolean Batch A3 field. */
export const DIM_STYLE_A3_BOOLEAN_DEFAULTS: Readonly<Record<string, boolean>> = Object.freeze({
  annotative: false,
});

/** One style row with the Batch A3 fields resolved to their documented defaults. */
export interface ResolvedDimStyleA3 {
  readonly annotative: boolean;
  readonly extLineLinetype1: string;
  readonly extLineLinetype2: string;
  readonly subUnitsFactor: number;
  readonly subUnitSuffix: string;
  readonly altSubUnitsFactor: number;
  readonly altSubUnitSuffix: string;
}

function positiveFinite(raw: unknown, fallback: number): number {
  return typeof raw === 'number' && Number.isFinite(raw) && raw > 0 ? raw : fallback;
}

/** Resolve missing or malformed Batch A3 fields to their documented defaults. */
export function resolveDimStyleA3(
  style: Partial<CadDimStyleStatus> | null | undefined,
): ResolvedDimStyleA3 {
  const raw = style ?? {};
  return Object.freeze({
    annotative: typeof raw.annotative === 'boolean' ? raw.annotative : false,
    extLineLinetype1: typeof raw.extLineLinetype1 === 'string' ? raw.extLineLinetype1 : 'ByBlock',
    extLineLinetype2: typeof raw.extLineLinetype2 === 'string' ? raw.extLineLinetype2 : 'ByBlock',
    subUnitsFactor: positiveFinite(raw.subUnitsFactor, 100),
    subUnitSuffix: typeof raw.subUnitSuffix === 'string' ? raw.subUnitSuffix : '',
    altSubUnitsFactor: positiveFinite(raw.altSubUnitsFactor, 100),
    altSubUnitSuffix: typeof raw.altSubUnitSuffix === 'string' ? raw.altSubUnitSuffix : '',
  });
}

/** One style row with every Batch A3 field filled; other fields are untouched. */
export function resolveDimStyleStatus(style: CadDimStyleStatus): CadDimStyleStatus {
  return { ...style, ...resolveDimStyleA3(style) };
}

/** The editable draft strings for the Batch A3 fields of one style row. */
export function dimStyleA3DraftValues(
  style: CadDimStyleStatus,
): Record<DimStyleA3Field, string> {
  const resolved = resolveDimStyleA3(style);
  return {
    annotative: String(resolved.annotative),
    extLineLinetype1: resolved.extLineLinetype1,
    extLineLinetype2: resolved.extLineLinetype2,
    subUnitsFactor: String(resolved.subUnitsFactor),
    subUnitSuffix: resolved.subUnitSuffix,
    altSubUnitsFactor: String(resolved.altSubUnitsFactor),
    altSubUnitSuffix: resolved.altSubUnitSuffix,
  };
}

/** Control family contributed by Batch A3, or null for every other field. */
export function dimStyleA3FieldKind(field: DimStyleField): 'select' | 'text' | null {
  if (field === 'extLineLinetype1' || field === 'extLineLinetype2') return 'select';
  if (field === 'subUnitSuffix' || field === 'altSubUnitSuffix') return 'text';
  return null;
}

const CONTROL = /[\u0000-\u001f\u007f]/;

/**
 * Local validation for a Batch A3 plain-text field. Returns `undefined` for
 * fields outside that family so the shared grammar keeps owning them.
 */
export function dimStyleA3FieldErrorKey(
  field: DimStyleField,
  raw: unknown,
): string | null | undefined {
  if (field !== 'subUnitSuffix' && field !== 'altSubUnitSuffix') return undefined;
  const text = String(raw ?? '');
  return CONTROL.test(text) || text.includes('"') ? 'dim_style.error.value' : null;
}

export interface DimStyleA3TextPlan {
  readonly assignments: readonly (readonly [string, string])[];
  readonly errorKey: string | null;
}

/** Changed `DIMTMZS`/`DIMALTMZS` assignments for one draft. */
export function dimStyleA3TextPlan(
  style: CadDimStyleStatus,
  draft: DimStyleDraft,
): DimStyleA3TextPlan {
  const resolved = resolveDimStyleA3(style);
  const assignments: Array<readonly [string, string]> = [];
  for (const spec of DIM_STYLE_A3_TEXT_FIELDS) {
    const raw = String(draft[spec.key] ?? '');
    const errorKey = dimStyleA3FieldErrorKey(spec.key, raw);
    if (errorKey !== null && errorKey !== undefined) {
      return { assignments: [], errorKey };
    }
    if (raw === resolved[spec.key]) continue;
    const token = raw.length === 0 ? '""' : (/\s/.test(raw) ? `"${raw}"` : raw);
    assignments.push([spec.variable, token]);
  }
  return { assignments, errorKey: null };
}

const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;

function scaleNumber(draft: DimStyleDraft): number | null {
  const text = String(draft.scale ?? '').trim();
  if (!NUMBER.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

/** Whether the Annotative checkbox is on. */
export function dimStyleAnnotativeEnabled(draft: DimStyleDraft): boolean {
  return draft.annotative === 'true';
}

/** Whether `DIMSCALE` is exactly zero (the derived scale-to-layout state). */
export function dimStyleScaleToLayout(draft: DimStyleDraft): boolean {
  const value = scaleNumber(draft);
  return value !== null && value === 0;
}

/** Derived `Scale dimensions to layout` / `Use overall scale of` state. */
export type DimStyleScaleMode = 'layout' | 'overall';

export function dimStyleScaleMode(draft: DimStyleDraft): DimStyleScaleMode {
  return dimStyleScaleToLayout(draft) ? 'layout' : 'overall';
}

/**
 * Toggle Annotative. Turning it on forces `DIMSCALE 0`; turning it off keeps a
 * positive scale or restores the default `1` so the field is editable again.
 */
export function dimStyleApplyAnnotative(
  draft: DimStyleDraft,
  checked: boolean,
): DimStyleDraft {
  if (checked) return { ...draft, annotative: 'true', scale: '0' };
  const value = scaleNumber(draft);
  return {
    ...draft,
    annotative: 'false',
    ...(value !== null && value > 0 ? {} : { scale: '1' }),
  };
}

/**
 * Apply one scale-mode radio. `layout` writes `DIMSCALE 0` without turning
 * Annotative on; `overall` keeps a positive scale or restores the default `1`.
 * While Annotative is on the scale is locked at zero.
 */
export function dimStyleApplyScaleMode(
  draft: DimStyleDraft,
  mode: DimStyleScaleMode,
): DimStyleDraft {
  if (dimStyleAnnotativeEnabled(draft)) return draft;
  if (mode === 'layout') return { ...draft, scale: '0' };
  const value = scaleNumber(draft);
  return { ...draft, scale: value !== null && value > 0 ? String(draft.scale).trim() : '1' };
}

/** Edit the overall scale while Annotative is off; Annotative locks it to 0. */
export function dimStyleApplyScale(draft: DimStyleDraft, raw: string): DimStyleDraft {
  if (dimStyleAnnotativeEnabled(draft)) return draft;
  return { ...draft, scale: raw };
}

/** Whether the scale value is locked by the Annotative flag. */
export function dimStyleScaleLocked(draft: DimStyleDraft): boolean {
  return dimStyleAnnotativeEnabled(draft);
}

/** Draft-level consistency error between Annotative and `DIMSCALE`. */
export function dimStyleA3DraftError(draft: DimStyleDraft): string | null {
  if (!dimStyleAnnotativeEnabled(draft)) return null;
  const value = scaleNumber(draft);
  if (value === null) return null;
  return value === 0 ? null : 'dim_style.error.annotative_scale';
}
