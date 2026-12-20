// External references: the chrome-local selectors (`RESOURCES`, `XREF`,
// `EXTERNALREFERENCES`, `EXTERNALREFERENCESCLOSE`) plus the display rows the
// References panel and the classic panel render from the one host source
// `cad_status.references`.
//
// The host owns the reference graph and reports it in `cad_status.references`
// (additive, absent on an older host). The xref table is import-time
// (builder-only) and has no write API, so this module never resolves a path,
// never retries a load, never attaches/detaches/reloads/unloads/binds and never
// changes a path: the panel shows what the status already says and its action
// buttons stay disabled with that reason. A row's `status` is a closed machine
// value; the panel words it from the catalog and keeps the host's stable reason
// code visible instead of inventing prose.
import { referencesOf } from '../cad/cad-status.ts';
import type { CadReferenceKind, CadReferenceStatus, CadStatus } from '../cad/cad-status.ts';

/** The chrome-local selector for the References panel. */
export const RESOURCES_COMMAND = 'RESOURCES';

/** The typed `XREF` selector; opens the same References panel as `RESOURCES`. */
export const XREF_COMMAND = 'XREF';

/** The typed `EXTERNALREFERENCES` selector; opens the same References panel. */
export const EXTERNALREFERENCES_COMMAND = 'EXTERNALREFERENCES';

/** The typed `EXTERNALREFERENCESCLOSE` selector; closes the References panel. */
export const EXTERNALREFERENCESCLOSE_COMMAND = 'EXTERNALREFERENCESCLOSE';

function normalizedCommand(text: string): string {
  return text.trim().toUpperCase();
}

/** Whether typed text is the local `RESOURCES` selector (case-insensitive). */
export function isResourcesCommand(text: string): boolean {
  return normalizedCommand(text) === RESOURCES_COMMAND;
}

/**
 * Whether typed text is `XREF` or `EXTERNALREFERENCES` (case-insensitive).
 *
 * Both open the existing References panel; `-XREF` stays the router's
 * command-line provenance report and is deliberately not matched here.
 */
export function isXrefPanelCommand(text: string): boolean {
  const word = normalizedCommand(text);
  return word === XREF_COMMAND || word === EXTERNALREFERENCES_COMMAND;
}

/**
 * Whether typed text is the bare `EXTERNALREFERENCESCLOSE` selector.
 *
 * Closing an already closed panel is an idempotent success, like the other
 * chrome close words.
 */
export function isExternalReferencesCloseCommand(text: string): boolean {
  return normalizedCommand(text) === EXTERNALREFERENCESCLOSE_COMMAND;
}

/** Catalog key for each reference state (wire values are the Rust kebab-case set). */
export const REFERENCE_STATUS_KEYS: Readonly<Record<CadReferenceKind, string>> = Object.freeze({
  'loaded': 'references.status.loaded',
  'missing': 'references.status.missing',
  'browser-unavailable': 'references.status.browser_unavailable',
  'refused-path': 'references.status.refused_path',
  'unloaded': 'references.status.unloaded',
  'cycle': 'references.status.cycle',
  'depth-exceeded': 'references.status.depth_exceeded',
  'skipped-overlay': 'references.status.skipped_overlay',
  'unsupported': 'references.status.unsupported',
});

/** The visual tone of a state badge (the class suffix the panel renders). */
export type ReferenceTone = 'ok' | 'error' | 'muted';

/** The attachment kind derived from the wire's real `overlay` flag. */
export type ReferenceAttachmentKind = 'attached' | 'overlay';

/** Catalog key for each attachment kind. */
export const REFERENCE_KIND_KEYS: Readonly<Record<ReferenceAttachmentKind, string>> = Object.freeze({
  attached: 'references.kind.attached',
  overlay: 'references.kind.overlay',
});

const ERROR_STATES: ReadonlySet<CadReferenceKind> = new Set([
  'missing', 'browser-unavailable', 'refused-path', 'cycle', 'depth-exceeded',
]);

/** One reference's badge tone: loaded is ok, real failures are error. */
export function referenceTone(status: CadReferenceKind): ReferenceTone {
  if (status === 'loaded') return 'ok';
  return ERROR_STATES.has(status) ? 'error' : 'muted';
}

/**
 * The one explanatory sentence a state needs beyond its badge, or `null`.
 *
 * Only two states get extra words, and both are grounded in what the carrier
 * really did: a browser row cannot read local files, and a missing row's saved
 * path is not a readable file. No other state is embellished.
 */
export function referenceHintKey(status: CadReferenceKind): string | null {
  if (status === 'browser-unavailable') return 'references.hint.browser_unavailable';
  if (status === 'missing') return 'references.hint.missing';
  return null;
}

/**
 * The stable reason code: the text before the first `:`. The host may append a
 * human message; the panel shows the code only, so no host prose leaks into a
 * second language.
 */
export function referenceReasonCode(reason: string | null | undefined): string | null {
  if (typeof reason !== 'string') return null;
  const code = reason.split(':', 1)[0]?.trim() ?? '';
  return code.length > 0 ? code : null;
}

/** One renderable reference row (all values are the host's, never inferred). */
export interface ReferenceRow {
  readonly name: string;
  readonly path: string;
  readonly resolvedPath: string | null;
  readonly status: CadReferenceKind;
  readonly statusKey: string;
  readonly tone: ReferenceTone;
  readonly hintKey: string | null;
  readonly reasonCode: string | null;
  readonly overlay: boolean;
  readonly kind: ReferenceAttachmentKind;
  readonly kindKey: string;
  readonly depth: number;
  /**
   * The host-reported byte size when a newer host sends it; the frozen wire has
   * no size field, so an absent value stays `null` and is not rendered.
   */
  readonly size: number | null;
}

/** One disabled action in the References panel's footer. */
export interface ReferenceAction {
  readonly id: 'attach' | 'detach' | 'reload' | 'unload' | 'bind' | 'change_path';
  readonly labelKey: string;
  readonly refusalKey: string;
}

/**
 * Every action the References panel shows as disabled.
 *
 * No host write API exists for the builder-only xref table, so none of these
 * dispatches a command; the disabled buttons name the reason instead of faking
 * an edit.
 */
export const REFERENCE_ACTIONS: readonly ReferenceAction[] = Object.freeze([
  { id: 'attach', labelKey: 'references.action.attach', refusalKey: 'references.refusal.attach' },
  { id: 'detach', labelKey: 'references.action.detach', refusalKey: 'references.refusal.detach' },
  { id: 'reload', labelKey: 'references.action.reload', refusalKey: 'references.refusal.reload' },
  { id: 'unload', labelKey: 'references.action.unload', refusalKey: 'references.refusal.unload' },
  { id: 'bind', labelKey: 'references.action.bind', refusalKey: 'references.refusal.bind' },
  {
    id: 'change_path',
    labelKey: 'references.action.change_path',
    refusalKey: 'references.refusal.change_path',
  },
]);

/** Project the host's rows; an absent block is an empty list, never invented. */
export function referenceRows(status: Partial<CadStatus> | null | undefined): readonly ReferenceRow[] {
  return referencesOf(status).map((reference: CadReferenceStatus): ReferenceRow => {
    const kind: ReferenceAttachmentKind = reference.overlay ? 'overlay' : 'attached';
    return {
      name: reference.name,
      path: reference.path,
      resolvedPath: reference.resolvedPath,
      status: reference.status,
      statusKey: REFERENCE_STATUS_KEYS[reference.status] ?? 'references.status.unsupported',
      tone: referenceTone(reference.status),
      hintKey: referenceHintKey(reference.status),
      reasonCode: referenceReasonCode(reference.reason),
      overlay: reference.overlay,
      kind,
      kindKey: REFERENCE_KIND_KEYS[kind],
      depth: reference.depth,
      size: typeof reference.size === 'number' ? reference.size : null,
    };
  });
}
