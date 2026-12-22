// External references: the chrome-local selectors (`RESOURCES`, `XREF`,
// `EXTERNALREFERENCES`, `EXTERNALREFERENCESCLOSE`) plus the display rows the
// References panel and the classic panel render from the one host source
// `cad_status.references`.
//
// The host owns the reference graph and reports it in `cad_status.references`
// (additive, absent on an older host). Detach (`-XREF DETACH "<name>"`, one
// transaction/one undo step, with instance/block/xref-only-layer cascade on the
// host), Reload (`-XREF RELOAD "<name>"`, one transaction/one undo step, which
// re-reads the saved source file and rolls the whole reload back on any error),
// Unload (`-XREF UNLOAD "<name>"`, one transaction/one undo step, keeping the
// row/blocks/layers/members and only marking the reference `unloaded` so its
// instances stop displaying), Change Path (`-XREF PATH "<name>" "<newpath>"`,
// which resolves, reads and merges the new source first and only then updates
// the stored path, resolved path and content in one transaction/one undo step)
// Attach (`-XREF ATTACH "<name>" "<path>" ...`, which reads and merges a new
// source and creates its row/instances in one transaction/one undo step) and
// Bind (`-XREF BIND "<name>"`, which keeps the xref namespace as
// `<prefix>$<n>$<name>` and removes its row) and Insert
// (`-XREF INSERT "<name>"`, which strips the xref name to local names, reusing
// same-name local objects without incrementing, and removes its row) are real
// host commands too, each in one transaction/one undo step; the
// panels submit every action through the one command funnel and re-read the
// host rows. This module itself never resolves a path, never retries a load,
// never mutates a row and never invents a detached/reloaded/unloaded/
// path-changed/attached/bound/inserted result. A row's `status` is a closed
// machine value; the panel words it
// from the catalog and keeps the host's stable reason code visible instead of
// inventing prose.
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
 * command-line report (and its DETACH/UNLOAD forms stay host commands), so it
 * is deliberately not matched here.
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
  /** Stored path type (`full`/`relative`/`none`), or `null` for a legacy row. */
  readonly pathType: 'full' | 'relative' | 'none' | null;
  /**
   * The host-reported byte size when a newer host sends it; the frozen wire has
   * no size field, so an absent value stays `null` and is not rendered.
   */
  readonly size: number | null;
}

/** One action row in the References panel's footer. */
export interface ReferenceAction {
  readonly id: 'attach' | 'detach' | 'reload' | 'unload' | 'bind' | 'change_path';
  readonly labelKey: string;
  /**
   * The disabled reason; `null` for the live actions: Attach sends
   * `-XREF ATTACH "<name>" "<path>" ...` from its dialog, and the per-row
   * actions send `-XREF DETACH "<name>"`, `-XREF RELOAD "<name>"`,
   * `-XREF UNLOAD "<name>"`, `-XREF PATH "<name>" "<newpath>"` and
   * `-XREF BIND "<name>"` or `-XREF INSERT "<name>"` through the host command
   * funnel.
   */
  readonly refusalKey: string | null;
}

/**
 * Every action the References panel knows about.
 *
 * Every action is live: Attach through its dialog (see `xref-attach.ts`);
 * Detach, Reload, Unload, Change Path and Bind on eligible rows (see
 * `xref-detach.ts`, `xref-reload.ts`, `xref-unload.ts`, `xref-change-path.ts`
 * and `xref-bind.ts`). Bind is offered on loaded top-level rows; the host still
 * judges every semantic refusal in its own words.
 */
export const REFERENCE_ACTIONS: readonly ReferenceAction[] = Object.freeze([
  { id: 'attach', labelKey: 'references.action.attach', refusalKey: null },
  { id: 'detach', labelKey: 'references.action.detach', refusalKey: null },
  { id: 'reload', labelKey: 'references.action.reload', refusalKey: null },
  { id: 'unload', labelKey: 'references.action.unload', refusalKey: null },
  { id: 'bind', labelKey: 'references.action.bind', refusalKey: null },
  {
    id: 'change_path',
    labelKey: 'references.action.change_path',
    refusalKey: null,
  },
]);

/** The actions that stay disabled: every References action is live now. */
export interface DisabledReferenceAction extends ReferenceAction {
  readonly refusalKey: string;
}

export const REFERENCE_DISABLED_ACTIONS: readonly DisabledReferenceAction[] = Object.freeze(
  REFERENCE_ACTIONS.filter((action): action is DisabledReferenceAction => action.refusalKey !== null),
);

/** One classic-panel action that remains disabled (none: all are live). */
export interface ClassicXrefDisabledAction {
  readonly id: 'bind';
  readonly labelKey: string;
  readonly refusalKey: string;
  readonly code: string;
}

/**
 * The classic panel's remaining disabled actions and their stable codes.
 *
 * Attach, Detach, Reload, Unload, Change Path and Bind are all live through the
 * shared dialog/row actions (`-XREF ATTACH` / `-XREF DETACH "<name>"` /
 * `-XREF RELOAD "<name>"` / `-XREF UNLOAD "<name>"` /
 * `-XREF PATH "<name>" "<newpath>"` / `-XREF BIND "<name>"` / `-XREF INSERT
 * "<name>"`), so the list is empty and the classic footer no longer renders a
 * disabled placeholder.
 */
export const CLASSIC_XREF_DISABLED_ACTIONS: readonly ClassicXrefDisabledAction[] = Object.freeze([]);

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
      pathType: reference.pathType === 'full' || reference.pathType === 'relative'
        || reference.pathType === 'none'
        ? reference.pathType
        : null,
      size: typeof reference.size === 'number' ? reference.size : null,
    };
  });
}
