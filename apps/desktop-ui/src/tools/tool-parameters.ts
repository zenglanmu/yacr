// The active tool's typed parameters (ADR 0016 decision A): the one IPC that
// writes a value and the typed-entry draft model. The status-bar views and the
// bounded pending delta live in the sibling `tool-parameter-views.ts` and are
// re-exported here.
import type { Invoke } from '../cad/cad-status.ts';
import { TOOL_PARAMETER_SPECS } from './tool-parameter-specs.ts';
export * from './tool-parameter-views.ts';

/**
 * The one general typed tool-parameter IPC (ADR 0016 decision A). It replaces
 * the removed narrow, polygon-only side-count IPC: every parameter now travels
 * this channel, carrying its stable machine key plus exactly one of
 * `number`/`flag`.
 *
 * `{accepted:true}` means **queued**, exactly like `cad_command` — never
 * completed. A malformed request (an unknown key, or neither/both value fields)
 * rejects with a string; the per-parameter range/kind and Viewer-mode refusals
 * surface later through `cad_status.error`.
 */
export const TOOL_PARAMETER_COMMAND = 'cad_set_tool_parameter';

/** What one tool-parameter IPC did: queue admission, an explicit refusal, a failure. */
export type ToolParameterResult =
  | { readonly kind: 'accepted' }
  | { readonly kind: 'refused'; readonly error: string }
  | { readonly kind: 'failed'; readonly error: string };

/**
 * Ask the host to set one numeric tool parameter.
 *
 * `cad_set_tool_parameter` is the one IPC for every parameter. A
 * `{accepted:true}` result is **queue admission**, exactly like `cad_command`:
 * the next real `cad_status` carries the new value, so the caller must not
 * optimistically mirror it. A value the host would refuse is refused here before
 * IPC (the host refuses it too rather than clamping); a pre-queue refusal rejects
 * with a string, returned as an explicit `failed` — never a silent success or a
 * fabricated local value.
 */
export async function setToolParameterNumber(
  invoke: Invoke,
  key: string,
  number: number,
): Promise<ToolParameterResult> {
  const spec = TOOL_PARAMETER_SPECS[key];
  if (!spec || spec.kind !== 'number' || !spec.offered(number)) {
    return { kind: 'refused', error: 'CAD_TOOL_PARAMETER_OUT_OF_RANGE' };
  }
  try {
    const response = await invoke(TOOL_PARAMETER_COMMAND, { parameter: key, number });
    if (!response || (response as { accepted?: unknown }).accepted !== true) throw Error('CAD_TOOL_PARAMETER_NOT_ACCEPTED');
    return { kind: 'accepted' };
  } catch (error) { return { kind: 'failed', error: String(error) }; }
}

/**
 * Ask the host to set one flag tool parameter.
 *
 * The caller passes the **opposite** of the value it read from the status (never
 * a fabricated one). Admission semantics match [`setToolParameterNumber`]: the
 * result is queue admission, and a refusal is explicit.
 */
export async function setToolParameterFlag(
  invoke: Invoke,
  key: string,
  flag: boolean,
): Promise<ToolParameterResult> {
  const spec = TOOL_PARAMETER_SPECS[key];
  if (!spec || spec.kind !== 'flag' || typeof flag !== 'boolean') {
    return { kind: 'refused', error: 'CAD_TOOL_PARAMETER_KIND' };
  }
  try {
    const response = await invoke(TOOL_PARAMETER_COMMAND, { parameter: key, flag });
    if (!response || (response as { accepted?: unknown }).accepted !== true) throw Error('CAD_TOOL_PARAMETER_NOT_ACCEPTED');
    return { kind: 'accepted' };
  } catch (error) { return { kind: 'failed', error: String(error) }; }
}

/**
 * The catalog key of the refusal shown for a typed value the host would refuse.
 *
 * It is a catalog key, not copy: the strip translates it with the parameter's own
 * localized name, so the message can never drift from the label it is about.
 */
export const TOOL_PARAMETER_INVALID_KEY = 'status.tool_parameter.invalid';

/**
 * The catalog key of the reason a scoped row is inert right now.
 *
 * It is a catalog key, not copy: the strip prefixes it to the row's own hint, so a
 * greyed chooser says *why* it is greyed without a second hand-written sentence
 * per parameter. Scope is not capability — the host would still accept the write —
 * so the sentence talks about what the current setting uses, never about support.
 */
export const TOOL_PARAMETER_INACTIVE_KEY = 'status.tool_parameter.inactive';

/**
 * The local draft of one typed numeric parameter.
 *
 * A draft is **text the user is typing**, never a copy of the host value: while
 * `text` is `null` the field renders the live `cad_status` number, and once the
 * user types, only what they typed is shown — a poll landing mid-edit can never
 * overwrite it. `messageKey` is the catalog refusal the field is currently
 * showing, and it is cleared by the next keystroke and by Escape.
 */
export interface ToolParameterDraft {
  /** What the field shows instead of the host value, or `null` when untouched. */
  readonly text: string | null;
  /** Catalog key of the refusal being shown, or `null` when there is none. */
  readonly messageKey: string | null;
}

/** No draft: the field shows the host value and no refusal. */
export const NO_TOOL_PARAMETER_DRAFT: ToolParameterDraft = Object.freeze({ text: null, messageKey: null });

/** Fold one keystroke into the draft; typing clears the previous refusal. */
export function typeToolParameterDraft(_draft: ToolParameterDraft | null | undefined, text: string): ToolParameterDraft {
  return { text: typeof text === 'string' ? text : '', messageKey: null };
}

/**
 * Drop the draft: Escape (and a `-`/`+` step, which is an absolute target built
 * from the status) puts the host value back in the field.
 */
export function cancelToolParameterDraft(): ToolParameterDraft {
  return NO_TOOL_PARAMETER_DRAFT;
}

/** What one commit of the draft decided. */
export type ToolParameterDraftCommit =
  /** Nothing was typed: no write, no message — an untouched field's blur. */
  | { readonly kind: 'idle' }
  /** Refused before dispatch: the draft keeps the text and names the message. */
  | { readonly kind: 'refused'; readonly draft: ToolParameterDraft }
  /** Accepted by the parameter's own guard: the caller dispatches `number`. */
  | { readonly kind: 'write'; readonly number: number; readonly draft: ToolParameterDraft }
  /**
   * The MOVE array suffix (`3x`/`3*`/`3/`): the caller writes the two array
   * parameters (`moveArrayCount`/`moveArrayMode`), not the distance itself.
   */
  | {
    readonly kind: 'array';
    readonly count: number;
    readonly mode: number;
    readonly draft: ToolParameterDraft;
  };

// A plain decimal (optionally signed, optionally with an exponent) and nothing
// else. This is the field's **syntax**, not its range: `1.75` and `2` parse, an
// empty field and `abc` do not, and the range stays exactly the host's own
// `offered` predicate below — no stricter and no looser bound is invented here.
const DECIMAL_TEXT = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;

/**
 * Decide what one commit of a typed value does — never a silent clamp.
 *
 * `0`, a negative number, `NaN`, an empty field, a non-numeric string and any
 * value the parameter's own `offered` predicate refuses all come back `refused`
 * with [`TOOL_PARAMETER_INVALID_KEY`], so the caller shows the catalog message
 * and **nothing is dispatched**. A value the host accepts (including a decimal
 * such as `1.75`) is returned **verbatim** as a number: no rounding, no
 * re-derivation from the steps.
 */
export function commitToolParameterDraft(
  key: string,
  draft: ToolParameterDraft | null | undefined,
): ToolParameterDraftCommit {
  const raw = typeof draft?.text === 'string' ? draft.text.trim() : null;
  if (raw === null) return { kind: 'idle' };
  // MOVE's official `3x` / `3*` / `3/` array suffix is a composite input: it
  // writes the copy count and the spacing mode, never the distance itself.
  if (key === 'moveDistance') {
    const array = /^(\d+)([x*/])$/.exec(raw);
    if (array !== null) {
      const count = Number(array[1]);
      if (Number.isSafeInteger(count) && count >= 1 && count <= 1024) {
        return {
          kind: 'array',
          count,
          mode: array[2] === '/' ? 1 : 0,
          draft: NO_TOOL_PARAMETER_DRAFT,
        };
      }
    }
  }
  const spec = TOOL_PARAMETER_SPECS[key];
  const number = DECIMAL_TEXT.test(raw) ? Number(raw) : Number.NaN;
  if (!spec || spec.kind !== 'number' || !spec.offered(number)) {
    return { kind: 'refused', draft: { text: draft?.text ?? raw, messageKey: TOOL_PARAMETER_INVALID_KEY } };
  }
  return { kind: 'write', number, draft: NO_TOOL_PARAMETER_DRAFT };
}

/**
 * The value one arrow-key step from the field offers, or `null` when the step is
 * not a value the host accepts.
 *
 * The step starts from the draft when the field holds a usable number and from
 * `base` (the view's effective target, the same one the `-`/`+` buttons step
 * from) otherwise, so an arrow key never composes off half-typed text. A target
 * outside the parameter's range is simply not offered — refused, never clamped.
 */
export function stepToolParameterDraft(
  key: string,
  draft: ToolParameterDraft | null | undefined,
  base: number,
  direction: 1 | -1,
): number | null {
  const spec = TOOL_PARAMETER_SPECS[key];
  if (!spec || spec.kind !== 'number') return null;
  const typed = commitToolParameterDraft(key, draft);
  const from = typed.kind === 'write' ? typed.number : base;
  const target = from + direction * spec.step;
  return Number.isFinite(target) && spec.offered(target) ? target : null;
}
