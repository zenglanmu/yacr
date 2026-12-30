// Pure model for inline editing of the BIM Properties palette's instance rows.
//
// The host's `cad_status.selection.rows` are the only value source. A row is
// editable only when the host marked it `editable` and did not mark it
// `mixed`; the editor kind follows the row's own `kind`/`options` (boolean and
// enumerated rows are selects, text/number rows are decimal text fields, any
// unknown kind stays read-only). Drafts live only in this module's transient
// state and are keyed by the row key plus the selection scope, so a draft can
// never leak onto another selection. A commit reuses the existing
// `properties.ts` contract (`propertyCommit` / `setSelectedProperty`) and only
// interprets its answer; nothing here writes `shell.status` or does I/O.
import type { Translator } from '../../i18n.ts';
import { propertyRowLabel } from '../../properties/property-labels.ts';
import {
  propertyCommit,
  propertyErrorCode,
  type PropertyCommit,
} from '../../properties/properties.ts';

/** The subset of a selection row this model reads (the wire row fits). */
export interface BimPropertyRowLike {
  readonly key: string;
  /** The source's own name for a dynamic row (`Pset.Property`), or omitted. */
  readonly label?: string | null;
  readonly value: string | null;
  readonly mixed: boolean;
  readonly editable: boolean;
  readonly kind: string;
  readonly options?: readonly string[];
}

/** One selectable choice of a boolean/enumerated row. */
export interface BimPropertyChoice {
  readonly value: string;
  readonly label: string;
}

/** The control a row offers: read-only value, select, or decimal text field. */
export type BimPropertyEditor =
  | { readonly kind: 'value' }
  | { readonly kind: 'select'; readonly choices: readonly BimPropertyChoice[] }
  | { readonly kind: 'text' };

/** One row's transient edit: its draft and queued write, never the status value. */
export interface BimPropertyEditEntry {
  /** Selection scope the draft belongs to; a changed scope ignores the entry. */
  readonly scope: string;
  /** The input text while the user is editing; `null` shows the host value. */
  readonly draft: string | null;
  /** The host row value the draft was typed against. */
  readonly base: string | null;
  /** The value queued through the existing selected-property write, awaiting echo/refusal. */
  readonly sent: string | null;
  /** True only while the write invoke is in flight. */
  readonly pending: boolean;
  /** Stable refusal code shown inline, or `null`. */
  readonly error: string | null;
  /** The status error code that predated this write (stale errors never attach). */
  readonly errorAtStart: string | null;
}

/** Per-row transient edit state, keyed by the host row key. */
export type BimPropertyEditState = Readonly<Record<string, BimPropertyEditEntry>>;

/** No drafts; the initial state before the user changes an editable row. */
export const EMPTY_BIM_PROPERTY_EDITS: BimPropertyEditState = Object.freeze({});

/** The effective visible edit state of one row after the host status is read. */
export interface BimPropertyEditView {
  /** The input text to show: the draft, or `null` to show the host value. */
  readonly draft: string | null;
  /** Whether the write is still in flight (the field is disabled). */
  readonly pending: boolean;
  /** Stable refusal code for the inline alert, or `null`. */
  readonly error: string | null;
}

function hasOwn(state: BimPropertyEditState, key: string): boolean {
  return Object.prototype.hasOwnProperty.call(state, key);
}

/**
 * The display label of one row: the source's own dynamic name verbatim when
 * present, otherwise the shared property catalog's label for the key.
 */
export function bimPropertyLabel(t: Translator, row: BimPropertyRowLike): string {
  const label = typeof row.label === 'string' && row.label.length > 0 ? row.label : null;
  return label ?? propertyRowLabel(t, row.key);
}

/**
 * The editor a row offers.
 *
 * Non-editable and mixed rows stay read-only, exactly like the existing span.
 * A boolean or a populated enum is a select (the current value is kept even if
 * it is stale); text and number rows are text inputs with a decimal keyboard
 * hint. An enum without options falls back to the text input, matching the
 * main palette's `propertyEditor`.
 */
export function bimPropertyEditor(
  row: BimPropertyRowLike | null | undefined,
  t: Translator,
): BimPropertyEditor {
  if (!row || row.editable !== true || row.mixed === true) return { kind: 'value' };
  const current = typeof row.value === 'string' ? row.value : '';
  if (row.kind === 'bool') {
    const values = ['true', 'false'];
    if (current !== '' && !values.includes(current)) values.unshift(current);
    return {
      kind: 'select',
      choices: values.map(value => ({
        value,
        label: value === 'true'
          ? t('properties.value.true')
          : value === 'false' ? t('properties.value.false') : value,
      })),
    };
  }
  if (row.kind === 'enum') {
    const options = Array.isArray(row.options) ? row.options : [];
    if (options.length === 0) return { kind: 'text' };
    const values = options.slice();
    if (current !== '' && !values.includes(current)) values.unshift(current);
    return { kind: 'select', choices: values.map(value => ({ value, label: value })) };
  }
  if (row.kind === 'text' || row.kind === 'number') return { kind: 'text' };
  return { kind: 'value' };
}

/**
 * The scope a draft belongs to: the document, the host selection identity, the
 * count and the row keys. Host value updates (the write echo) leave the scope
 * unchanged so a queued write can still be followed; a selection change does
 * not, so stale drafts are ignored instead of applied to another object.
 */
export function bimPropertyScope(
  status: { readonly documentLabel?: unknown; readonly selectionKey?: unknown } | null | undefined,
  selection: {
    readonly count?: unknown;
    readonly rows?: readonly { readonly key?: unknown }[];
  } | null | undefined,
): string {
  const documentLabel = typeof status?.documentLabel === 'string' ? status.documentLabel : '';
  const selectionKey = typeof status?.selectionKey === 'string' ? status.selectionKey : '';
  const count = typeof selection?.count === 'number' ? selection.count : 0;
  const rows = Array.isArray(selection?.rows) ? selection.rows : [];
  const keys = rows
    .map(row => (typeof row?.key === 'string' ? row.key : ''))
    .join('\u0001');
  return `${documentLabel}\u0000${selectionKey}\u0000${count}\u0000${keys}`;
}

/**
 * The fresh `property.*`/`popup.*`/`param.*` code on a host status error, or
 * `null` for an absent or unrelated error. Only these namespaces belong to the
 * property write channel; other shell errors never attach to a row.
 */
export function bimPropertyStatusError(error: unknown): string | null {
  if (error === null || error === undefined || error === '') return null;
  const code = propertyErrorCode(error);
  return code.startsWith('property.') || code.startsWith('popup.') || code.startsWith('param.')
    ? code
    : null;
}

/** The entry for `key` when it belongs to `scope`, otherwise `undefined`. */
export function bimPropertyEditEntry(
  state: BimPropertyEditState,
  key: string,
  scope: string,
): BimPropertyEditEntry | undefined {
  if (!hasOwn(state, key)) return undefined;
  const entry = state[key];
  return entry.scope === scope ? entry : undefined;
}

/** Store one row entry; returns the same object for an identical entry. */
export function setBimPropertyEdit(
  state: BimPropertyEditState,
  key: string,
  entry: BimPropertyEditEntry,
): BimPropertyEditState {
  return { ...state, [key]: entry };
}

/** Drop one row entry (cancel/confirmed), keeping other rows' drafts. */
export function clearBimPropertyEdit(
  state: BimPropertyEditState,
  key: string,
): BimPropertyEditState {
  if (!hasOwn(state, key)) return state;
  const next = { ...state };
  delete next[key];
  return next;
}

/** One typed draft against the host value it was typed against. */
export function bimPropertyDraftEntry(
  scope: string,
  row: BimPropertyRowLike,
  draft: string,
): BimPropertyEditEntry {
  return {
    scope,
    draft,
    base: typeof row.value === 'string' ? row.value : null,
    sent: null,
    pending: false,
    error: null,
    errorAtStart: null,
  };
}

/** One locally invalid draft (nothing was sent): keep the text and the code. */
export function bimPropertyErrorEntry(
  scope: string,
  row: BimPropertyRowLike,
  draft: string,
  code: string,
): BimPropertyEditEntry {
  return {
    scope,
    draft,
    base: typeof row.value === 'string' ? row.value : null,
    sent: null,
    pending: false,
    error: code,
    errorAtStart: null,
  };
}

/** One queued write: keep the draft visible while the invoke is in flight. */
export function bimPropertyPendingEntry(
  scope: string,
  row: BimPropertyRowLike,
  value: string,
  errorAtStart: string | null,
): BimPropertyEditEntry {
  return {
    scope,
    draft: value,
    base: typeof row.value === 'string' ? row.value : null,
    sent: value,
    pending: true,
    error: null,
    errorAtStart,
  };
}

/**
 * The host accepted (queued) the write: clear the draft so the field shows the
 * host's current value until the next `cad_status` push carries the new one.
 */
export function bimPropertyAcceptedEntry(entry: BimPropertyEditEntry): BimPropertyEditEntry {
  return { ...entry, draft: null, pending: false, error: null };
}

/** The invoke refused the write: keep the attempted text and show the code. */
export function bimPropertyRefusedEntry(
  entry: BimPropertyEditEntry,
  code: string,
): BimPropertyEditEntry {
  return {
    ...entry,
    draft: entry.draft ?? entry.sent,
    sent: null,
    pending: false,
    error: code,
  };
}

/**
 * What one row should show and commit right now.
 *
 * Host status always wins: an echoed `sent` value clears the transient edit; a
 * fresh status refusal (a different code than the one present when the write
 * was sent) restores the attempted text with the code; a host value that moved
 * underneath an unsent draft drops that draft. A queued write awaiting its echo
 * never shows the typed value as an optimistic host value.
 */
export function bimPropertyEditView(
  state: BimPropertyEditState,
  row: BimPropertyRowLike,
  scope: string,
  statusError: string | null,
): BimPropertyEditView {
  const entry = bimPropertyEditEntry(state, row.key, scope);
  if (entry === undefined) return { draft: null, pending: false, error: null };
  if (entry.sent !== null) {
    if (row.value === entry.sent) return { draft: null, pending: false, error: null };
    if (statusError !== null && statusError !== entry.errorAtStart) {
      return { draft: entry.draft ?? entry.sent, pending: false, error: statusError };
    }
    return { draft: entry.draft, pending: entry.pending, error: null };
  }
  if (entry.draft === null) {
    return { draft: null, pending: entry.pending, error: entry.error };
  }
  if (entry.base !== null && row.value !== entry.base) {
    return { draft: null, pending: false, error: null };
  }
  return { draft: entry.draft, pending: entry.pending, error: entry.error };
}

/**
 * The existing `propertyCommit` decision for one selection row.
 *
 * The wire row is adapted to `PropertyCommitRow`; a mixed row is always
 * read-only here (the host marks mixed rows non-editable too), and the value
 * grammar stays the one shared implementation in `properties.ts`.
 */
export function bimPropertyCommit(row: BimPropertyRowLike, draft: unknown): PropertyCommit {
  if (row.mixed === true) return { kind: 'skip', reason: 'read_only' };
  return propertyCommit({
    key: row.key,
    editable: row.editable === true,
    mixed: row.mixed === true,
    rawValue: row.value,
    options: Array.isArray(row.options) ? row.options : [],
  }, draft);
}
