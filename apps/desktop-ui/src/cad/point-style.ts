// Point Style dialog model (pure data, no React/DOM).
//
// The reference opens the Point Style dialog from `Format ▸ Point Style`, whose
// command word is `DDPTYPE`; this build also answers the bare `PTYPE` spelling
// for the same dialog. It reads the drawing's real $PDMODE/$PDSIZE from
// `cad_status.systemVariables[]` (the same modelled SETVAR rows the System
// Variables dialog shows) and writes through the existing typed
// `PTYPE <code> [<size>]` command — `DDPTYPE` never carries the value form.
// The renderer's supported domain is base bits 0..4 (0 dot, 1 none, 2 plus,
// 3 cross, 4 vertical tick) plus surround bits 32 circle / 64 square; anything
// else is reported, never silently rewritten here.
import { systemVariablesOf } from './cad-status.ts';
import type { CadStatus } from './cad-status.ts';

export type PointBaseKey = 'dot' | 'none' | 'plus' | 'cross' | 'tick';
export type PointSurroundKey = 'none' | 'circle' | 'square' | 'both';
export type PointSizeMode = 'default' | 'relative' | 'absolute';

export interface PointBaseStyle {
  readonly key: PointBaseKey;
  readonly bits: number;
}

export interface PointSurroundStyle {
  readonly key: PointSurroundKey;
  readonly bits: number;
}

export const POINT_BASE_STYLES: readonly PointBaseStyle[] = Object.freeze([
  { key: 'dot', bits: 0 },
  { key: 'none', bits: 1 },
  { key: 'plus', bits: 2 },
  { key: 'cross', bits: 3 },
  { key: 'tick', bits: 4 },
]);

export const POINT_SURROUNDS: readonly PointSurroundStyle[] = Object.freeze([
  { key: 'none', bits: 0 },
  { key: 'circle', bits: 32 },
  { key: 'square', bits: 64 },
  { key: 'both', bits: 96 },
]);

export const POINT_SURROUND_BITS = 32 | 64;
export const POINT_BASE_MASK = 0x1f;

export interface PointStyleState {
  readonly mode: number;
  readonly size: number;
}

export interface DecodedPointMode {
  readonly base: PointBaseKey | null;
  readonly surround: PointSurroundKey;
  /** True when the stored mode uses only the renderer's supported bits. */
  readonly supported: boolean;
}

export interface PointStyleDraft {
  readonly base: PointBaseKey | null;
  readonly surround: PointSurroundKey;
  readonly sizeMode: PointSizeMode;
  readonly sizeInput: string;
}

const SIZE_INPUT = /^\d+(?:\.\d+)?$/;

/** The dialog selector words: the reference `DDPTYPE` and this build's `PTYPE`. */
const POINT_STYLE_DIALOG_COMMANDS: readonly string[] = Object.freeze(['PTYPE', 'DDPTYPE']);

/** Whether typed text is the bare `PTYPE`/`DDPTYPE` dialog selector. */
export function isPointStyleDialogCommand(text: unknown): boolean {
  return POINT_STYLE_DIALOG_COMMANDS.includes(String(text ?? '').trim().toUpperCase());
}

/** Read the drawing's live PDMODE/PDSIZE from the modelled system-variable rows. */
export function pointStyleState(
  status: Partial<CadStatus> | null | undefined,
): PointStyleState | null {
  const rows = systemVariablesOf(status);
  const mode = rows.find(row => row.name === 'PDMODE')?.value;
  const size = rows.find(row => row.name === 'PDSIZE')?.value;
  if (mode === null || mode === undefined || size === null || size === undefined) return null;
  const modeValue = Number(mode);
  const sizeValue = Number(size);
  if (!Number.isInteger(modeValue) || modeValue < -32768 || modeValue > 32767) return null;
  if (!Number.isFinite(sizeValue)) return null;
  return { mode: modeValue, size: sizeValue };
}

/** Decode a raw PDMODE value into its base glyph, surround and support flag. */
export function decodePointMode(mode: number): DecodedPointMode {
  const baseBits = mode & POINT_BASE_MASK;
  const surroundBits = mode & POINT_SURROUND_BITS;
  const unknownBits = mode & ~(POINT_BASE_MASK | POINT_SURROUND_BITS);
  const base = mode < 0 ? null : (POINT_BASE_STYLES.find(style => style.bits === baseBits)?.key ?? null);
  const surround: PointSurroundKey = surroundBits === 32 ? 'circle'
    : surroundBits === 64 ? 'square'
      : surroundBits === 96 ? 'both'
        : 'none';
  return { base, surround, supported: mode >= 0 && unknownBits === 0 && base !== null };
}

/** Encode a base + surround choice into its raw PDMODE value. */
export function encodePointMode(base: PointBaseKey, surround: PointSurroundKey): number {
  const baseBits = POINT_BASE_STYLES.find(style => style.key === base)?.bits ?? 0;
  const surroundBits = POINT_SURROUNDS.find(style => style.key === surround)?.bits ?? 0;
  return baseBits | surroundBits;
}

/** The sign-classified size mode of a raw PDSIZE value. */
export function pointSizeMode(rawSize: number): PointSizeMode {
  if (rawSize === 0) return 'default';
  return rawSize < 0 ? 'relative' : 'absolute';
}

/** Format a magnitude for the numeric input without trailing noise. */
export function formatPointSize(rawSize: number): string {
  const magnitude = Math.abs(Object.is(rawSize, -0) ? 0 : rawSize);
  if (!Number.isFinite(magnitude)) return '5';
  return String(Number(magnitude.toPrecision(12)));
}

/** Seed the dialog draft from the live PDMODE/PDSIZE state. */
export function pointStyleDraft(state: PointStyleState): PointStyleDraft {
  const decoded = decodePointMode(state.mode);
  return {
    base: decoded.base,
    surround: decoded.surround,
    sizeMode: pointSizeMode(state.size),
    sizeInput: state.size === 0 ? '5' : formatPointSize(state.size),
  };
}

/** Local validation key for the draft, or `null` when usable. */
export function pointStyleDraftErrorKey(draft: PointStyleDraft): string | null {
  if (draft.base === null) return 'point_style.error.base_required';
  if (draft.sizeMode === 'default') return null;
  const text = draft.sizeInput.trim();
  if (text.length === 0) return 'point_style.error.size_required';
  if (!SIZE_INPUT.test(text)) return 'point_style.error.size_number';
  const value = Number(text);
  if (!Number.isFinite(value)) return 'point_style.error.size_number';
  if (value <= 0) return 'point_style.error.size_positive';
  return null;
}

/** The raw PDMODE the draft selects, or `null` when no base is chosen. */
export function draftPointMode(draft: PointStyleDraft): number | null {
  if (draft.base === null) return null;
  return encodePointMode(draft.base, draft.surround);
}

/** The raw PDSIZE the draft selects, or `null` when the size is invalid. */
export function draftPointSize(draft: PointStyleDraft): number | null {
  if (pointStyleDraftErrorKey(draft) !== null) return null;
  if (draft.sizeMode === 'default') return 0;
  const magnitude = Number(draft.sizeInput.trim());
  return draft.sizeMode === 'relative' ? -magnitude : magnitude;
}

/** Whether the draft changes either raw value from the live state. */
export function pointStyleDraftChanged(state: PointStyleState, draft: PointStyleDraft): boolean {
  if (pointStyleDraftErrorKey(draft) !== null) return false;
  return draftPointMode(draft) !== state.mode || draftPointSize(draft) !== state.size;
}

/** The real `PTYPE <code> <size>` write line, or `null` when the draft is invalid. */
export function pointStyleCommand(draft: PointStyleDraft): string | null {
  const mode = draftPointMode(draft);
  const size = draftPointSize(draft);
  if (mode === null || size === null) return null;
  const sizeText = String(Number(size.toPrecision(12)));
  return `PTYPE ${mode} ${sizeText === '-0' ? '0' : sizeText}`;
}
