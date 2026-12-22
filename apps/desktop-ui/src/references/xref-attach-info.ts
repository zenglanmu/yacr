// The XREF Attach dialog's source-unit/path read (`cad_xref_attach_info` /
// `kind: "xrefAttachInfo"`).
//
// The host reads only the named source drawing through the same external-
// reference policy the attach command uses and returns its real `$INSUNITS`
// token, the open drawing's unit token, the source→host factor when both are
// known, the resolved path/folder and the saved-path spelling for the chosen
// path type. Nothing here guesses a unit or factor: an unknown unit is the
// token `unknown`, a missing factor is `null` with `factorKnown: false`, and a
// failed/old-host read falls back to the lexical path display with the Block
// Unit fields disabled.
import type { Invoke } from '../host/invoke.ts';
import { attachPathInfo, parseXrefPathType } from './xref-attach.ts';
import type { AttachPathInfo, XrefPathType } from './xref-attach.ts';

/** The request-carrying host read for the Attach dialog's source information. */
export const XREF_ATTACH_INFO_COMMAND = 'cad_xref_attach_info';

/** The wire `kind` the host answers with. */
export const XREF_ATTACH_INFO_KIND = 'xrefAttachInfo';

/** Wait this long after the last path/type edit before asking the host. */
export const XREF_ATTACH_INFO_DEBOUNCE_MS = 250;

/** The closed unit tokens the host can report. */
export const XREF_ATTACH_UNIT_TOKENS = Object.freeze([
  'mm', 'cm', 'm', 'in', 'ft', 'unknown',
] as const);

export type XrefAttachUnitToken = (typeof XREF_ATTACH_UNIT_TOKENS)[number];

/** One validated `cad_xref_attach_info` answer. */
export interface XrefAttachInfoAnswer {
  readonly readOnly: true;
  readonly path: string;
  readonly pathType: XrefPathType;
  readonly resolvedPath: string | null;
  readonly foundIn: string | null;
  readonly savedPath: string | null;
  readonly format: 'dxf' | 'dwg' | null;
  readonly sourceUnit: XrefAttachUnitToken;
  readonly hostUnit: XrefAttachUnitToken;
  readonly factor: number | null;
  readonly factorKnown: boolean;
}

export type XrefAttachInfoPhase = 'idle' | 'loading' | 'ready' | 'error';

export interface XrefAttachInfoState {
  readonly phase: XrefAttachInfoPhase;
  readonly answer: XrefAttachInfoAnswer | null;
}

/** The Block Unit display for the current input. */
export interface AttachBlockUnitDisplay {
  /** `true` only when the host answered for this exact path and path type. */
  readonly available: boolean;
  /** Real source token, or `unknown` when unavailable/not declared. */
  readonly unit: XrefAttachUnitToken;
  /** Real source→host factor when known, otherwise `null`. */
  readonly factor: number | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function isUnitToken(value: unknown): value is XrefAttachUnitToken {
  return typeof value === 'string'
    && (XREF_ATTACH_UNIT_TOKENS as readonly string[]).includes(value);
}

function nullableString(value: unknown): { ok: boolean; value: string | null } {
  if (value === null || value === undefined) return { ok: true, value: null };
  if (typeof value !== 'string') return { ok: false, value: null };
  return { ok: true, value };
}

/**
 * Parse one `cad_xref_attach_info` answer, or `null` when malformed.
 *
 * A host answer that does not declare `readOnly: true`, carries an unknown
 * path type/unit token, an inconsistent `factorKnown`/`factor` pair, or a
 * malformed path field is refused as a whole instead of partly displayed.
 */
export function parseXrefAttachInfoAnswer(value: unknown): XrefAttachInfoAnswer | null {
  if (!isRecord(value)) return null;
  if (value.readOnly !== true) return null;
  const path = value.path;
  if (typeof path !== 'string' || path.trim().length === 0) return null;
  const pathType = parseXrefPathType(value.pathType);
  if (pathType === null) return null;
  const resolvedPath = nullableString(value.resolvedPath);
  const foundIn = nullableString(value.foundIn);
  const savedPath = nullableString(value.savedPath);
  if (!resolvedPath.ok || !foundIn.ok || !savedPath.ok) return null;
  const format = value.format;
  let parsedFormat: 'dxf' | 'dwg' | null = null;
  if (format === 'dxf' || format === 'dwg') parsedFormat = format;
  else if (format !== null && format !== undefined) return null;
  const sourceUnit = value.sourceUnit;
  const hostUnit = value.hostUnit;
  if (!isUnitToken(sourceUnit) || !isUnitToken(hostUnit)) return null;
  const factorKnown = value.factorKnown;
  if (typeof factorKnown !== 'boolean') return null;
  const factor = value.factor;
  if (factorKnown) {
    if (typeof factor !== 'number' || !Number.isFinite(factor) || factor <= 0) return null;
    if (sourceUnit === 'unknown' || hostUnit === 'unknown') return null;
  } else if (factor !== null && factor !== undefined) {
    return null;
  }
  if (pathType === 'none') {
    if (resolvedPath.value !== null || foundIn.value !== null || savedPath.value !== null) return null;
    if (parsedFormat !== null) return null;
  } else {
    if (resolvedPath.value === null || savedPath.value === null) return null;
    if (parsedFormat === null) return null;
  }
  return Object.freeze({
    readOnly: true,
    path: path.trim(),
    pathType,
    resolvedPath: resolvedPath.value,
    foundIn: foundIn.value,
    savedPath: savedPath.value,
    format: parsedFormat,
    sourceUnit,
    hostUnit,
    factor: factorKnown ? factor as number : null,
    factorKnown,
  });
}

/**
 * Read one source drawing's unit/path information through
 * `cad_xref_attach_info`.
 *
 * A host refusal (missing, unreadable, too large, unsupported format/path, or
 * `unsupported-runtime: xrefAttachInfo` on an old host/carrier) is thrown with
 * the host's verbatim reason; the dialog shows a neutral unavailable state and
 * falls back to the lexical path display instead of inventing a unit. A
 * malformed answer is refused too.
 */
export async function readXrefAttachInfo(
  invoke: Invoke,
  path: string,
  pathType: XrefPathType,
): Promise<XrefAttachInfoAnswer> {
  let answer: unknown;
  try {
    answer = await invoke(XREF_ATTACH_INFO_COMMAND, { path, pathType });
  } catch (error) {
    throw error instanceof Error ? error.message : String(error ?? '');
  }
  const parsed = parseXrefAttachInfoAnswer(answer);
  if (parsed === null || parsed.readOnly !== true) {
    throw new Error(
      'xref.attach_info_invalid_answer: the host did not return read-only source drawing information',
    );
  }
  return parsed;
}

/** Whether an answer belongs to the current typed path and path type. */
export function attachInfoMatches(
  answer: XrefAttachInfoAnswer | null,
  input: { readonly path: string; readonly pathType: XrefPathType },
): boolean {
  if (answer === null) return false;
  return answer.path === input.path.trim() && answer.pathType === input.pathType;
}

/**
 * The display state's answer when it belongs to this input, else `null`.
 * Loading/error/idle states never leak a previous path's answer.
 */
export function attachInfoForInput(
  state: XrefAttachInfoState,
  input: { readonly path: string; readonly pathType: XrefPathType },
): XrefAttachInfoAnswer | null {
  if (state.phase !== 'ready') return null;
  return attachInfoMatches(state.answer, input) ? state.answer : null;
}

/**
 * Found in / Saved path for the details area.
 *
 * A successful host answer for this exact input wins, including its real
 * `null` values (`No path` shows `<None>`); without one (loading, old host,
 * failure, invalid input) the existing lexical derivation is the fallback.
 */
export function attachPathInfoDisplay(
  state: XrefAttachInfoState,
  input: { readonly path: string; readonly pathType: XrefPathType },
): AttachPathInfo {
  const answer = attachInfoForInput(state, input);
  if (answer !== null) {
    return { foundIn: answer.foundIn, savedPath: answer.savedPath };
  }
  return attachPathInfo(input);
}

/**
 * Block Unit Unit/Factor for the current input.
 *
 * Only a real host answer for this exact input makes the fields available; an
 * unknown source unit leaves the factor null (the dialog shows a dash).
 */
export function attachBlockUnitDisplay(
  state: XrefAttachInfoState,
  input: { readonly path: string; readonly pathType: XrefPathType },
): AttachBlockUnitDisplay {
  const answer = attachInfoForInput(state, input);
  if (answer === null) {
    return Object.freeze({ available: false, unit: 'unknown' as const, factor: null });
  }
  return Object.freeze({
    available: true,
    unit: answer.sourceUnit,
    factor: answer.sourceUnit === 'unknown' ? null : answer.factor,
  });
}

/** The i18n key for a known unit token, or `null` for `unknown` (render a dash). */
export function attachUnitLabelKey(token: XrefAttachUnitToken): string | null {
  switch (token) {
    case 'mm': return 'units_dialog.unit.mm';
    case 'cm': return 'units_dialog.unit.cm';
    case 'm': return 'units_dialog.unit.m';
    case 'in': return 'units_dialog.unit.in';
    case 'ft': return 'units_dialog.unit.ft';
    default: return null;
  }
}

/** Display one real factor as its full numeric value; null is rendered as a dash. */
export function formatAttachFactor(factor: number | null): string {
  return factor === null ? '' : String(factor);
}
