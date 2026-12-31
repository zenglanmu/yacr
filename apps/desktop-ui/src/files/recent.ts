// Recent drawings on the start screen.
//
// Two typed IPC seams, validated here (a malformed answer is an explicit
// `recent.invalid_payload` failure, never an empty list), plus the small hook the
// start panel reads. The host owns the list, the open request and the persisted
// pinned marker; this module only parses, caps at ten rows defensively, sorts
// pinned rows first for display and maps the one carrier refusal that means
// "this carrier cannot track recents" (`unsupported-runtime: cad_recent_files`,
// e.g. the Web build) to a real unsupported state. Every other rejection keeps
// the host's own reason.
//
// The `invoke` import is the sanctioned transport seam (`host/invoke.ts`), the
// same one Options uses — never `@tauri-apps/api` directly.
import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../host/invoke.ts';
import type { Invoke } from '../host/invoke.ts';

/** The list IPC. */
export const RECENT_LIST_COMMAND = 'cad_recent_files';

/** The open IPC; `{ opaque, displayName }` is the whole payload. */
export const RECENT_OPEN_COMMAND = 'cad_open_recent';

/** The pin IPC; `{ opaque, displayName, pinned }` is the whole payload. */
export const RECENT_PIN_COMMAND = 'cad_set_recent_pinned';

/** The one carrier limitation that means "recents are not tracked here". */
export const RECENT_UNSUPPORTED = 'unsupported-runtime: cad_recent_files';

/** Stable code for a payload that does not match the wire contract. */
export const RECENT_INVALID_PAYLOAD = 'recent.invalid_payload';

/** The start panel's own defence; the host already caps its list. */
export const MAX_RECENT_ENTRIES = 10;

/** One recent drawing. `opaque` is the host's token; the UI never decodes it. */
export interface RecentFileEntry {
  readonly displayName: string;
  readonly opaque: string;
  /** A real location when the host has one, otherwise `null` (never invented). */
  readonly location: string | null;
  /** Host tick, in milliseconds. */
  readonly openedAtMs: number;
  /** The host's persisted marker; an older host omits it and it reads as false. */
  readonly pinned: boolean;
}

/** The neutral placeholder for a value the host did not supply. */
const RECENT_UNKNOWN = '\u2014';

/** The last path component of a display name or location. */
function baseName(value: string): string {
  const parts = value.split(/[\\/]/);
  return parts[parts.length - 1] ?? '';
}

/** Whether a value uses either path separator (desktop or Android/Windows). */
function hasPathSeparator(value: string): boolean {
  return value.includes('/') || value.includes('\\');
}

/** The separator a location uses: backslash for a Windows-only path, else `/`. */
function separatorOf(value: string): string {
  return value.includes('\\') && !value.includes('/') ? '\\' : '/';
}

/**
 * The complete path of one recent row, kept for the name's title and search.
 *
 * The host's `displayName` is a path on the desktop carriers (a bare file name
 * on some others), while `location` is the platform's real hint. When the
 * display name already carries a separator it is the complete path; otherwise
 * the location is used when it already names the same file, or the name is
 * appended to it. Nothing is invented: with neither a path nor a location the
 * display name is the whole answer.
 */
export function recentRowTitle(entry: Pick<RecentFileEntry, 'displayName' | 'location'>): string {
  const name = entry.displayName.trim();
  if (hasPathSeparator(name)) return name;
  const location = entry.location?.trim() ?? '';
  if (location === '') return name;
  if (baseName(location) === name) return location;
  if (location.endsWith('/') || location.endsWith('\\')) return `${location}${name}`;
  return `${location}${separatorOf(location)}${name}`;
}

/**
 * The row's primary label: the file name (last path component) of the host's
 * display name, or the display name itself when it carries no separator.
 *
 * A full absolute path in `displayName` therefore renders as the drawing's
 * name, while the directory is shown on the secondary line. A name that is
 * already just a label is returned unchanged.
 */
export function recentRowName(entry: Pick<RecentFileEntry, 'displayName'>): string {
  const name = entry.displayName.trim();
  if (!hasPathSeparator(name)) return name;
  const base = baseName(name);
  return base === '' ? name : base;
}

/**
 * The row's secondary line: the directory holding the drawing, or `''` when no
 * directory is known (a bare name with no location, never invented).
 *
 * It is derived from the complete path ([`recentRowTitle`]) so a full-path
 * display name and a bare name plus `location` show the same directory. The
 * stylesheet ellipsizes this line (`recent-files__path`); the name's `title`
 * still carries the complete path.
 */
export function recentRowDirectory(entry: Pick<RecentFileEntry, 'displayName' | 'location'>): string {
  const full = recentRowTitle(entry);
  const cut = Math.max(full.lastIndexOf('/'), full.lastIndexOf('\\'));
  if (cut < 0) return '';
  const directory = full.slice(0, cut);
  // A filesystem root (`/plan.dwg`) is `/`, not the empty string.
  if (directory === '') return full.slice(0, 1);
  // A Windows drive root (`C:\plan.dwg`) keeps its separator: `C:` alone is not
  // the directory its path names.
  if (directory.endsWith(':')) return full.slice(0, cut + 1);
  return directory;
}

/** The uppercased extension of one name, or the empty string when it has none. */
function extensionOf(value: string): string {
  const base = baseName(value.trim());
  const dot = base.lastIndexOf('.');
  if (dot <= 0 || dot === base.length - 1) return '';
  const extension = base.slice(dot + 1).trim();
  if (extension === '' || /[\s\\/]/.test(extension)) return '';
  return extension.toUpperCase();
}

/**
 * The File Type column for one recent row.
 *
 * Derived from the display name first, then the real location when the host
 * supplied one; the UI never guesses a type from the opaque token. An entry
 * with no usable extension shows the neutral em dash.
 */
export function recentFileType(entry: Pick<RecentFileEntry, 'displayName' | 'location'>): string {
  const fromName = extensionOf(entry.displayName);
  if (fromName !== '') return fromName;
  const fromLocation = entry.location === null ? '' : extensionOf(entry.location);
  return fromLocation !== '' ? fromLocation : RECENT_UNKNOWN;
}

/**
 * The Last Opened column for one host tick.
 *
 * A fixed-width local `YYYY-MM-DD HH:mm` string (16 characters), or the neutral
 * em dash when the tick is missing, non-finite, non-positive or outside the
 * four-digit-year range. A fabricated timestamp is never shown.
 */
export function recentLastOpened(openedAtMs: number): string {
  if (typeof openedAtMs !== 'number' || !Number.isFinite(openedAtMs) || openedAtMs <= 0) return RECENT_UNKNOWN;
  const date = new Date(openedAtMs);
  if (Number.isNaN(date.getTime())) return RECENT_UNKNOWN;
  const year = date.getFullYear();
  if (year < 1000 || year > 9999) return RECENT_UNKNOWN;
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${year}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/**
 * Filter recent rows by a local search query.
 *
 * Case-insensitive substring match over the visible name and the real location
 * (when present). An empty or blank query returns the input order unchanged;
 * the input array is never mutated.
 */
export function filterRecentEntries(
  entries: readonly RecentFileEntry[],
  query: string,
): readonly RecentFileEntry[] {
  const needle = query.trim().toLowerCase();
  if (needle === '') return entries;
  return entries.filter(entry => {
    if (entry.displayName.toLowerCase().includes(needle)) return true;
    return entry.location !== null && entry.location.toLowerCase().includes(needle);
  });
}

/**
 * Order recent rows for display: pinned rows first, then every other row.
 *
 * Both groups keep their original host order (newest first), so the sort is
 * stable and never rewrites the host's list. The input array is not mutated; the
 * host's durable order stays exactly as sent (pinned is only a marker).
 */
export function sortRecentEntries(
  entries: readonly RecentFileEntry[],
): readonly RecentFileEntry[] {
  return [...entries.filter(entry => entry.pinned), ...entries.filter(entry => !entry.pinned)];
}

/** A well-formed answer to `cad_recent_files`. */
export type RecentFilesRead =
  | { readonly kind: 'supported'; readonly entries: readonly RecentFileEntry[] }
  | { readonly kind: 'unsupported'; readonly reason: string | null };

/** What the start panel renders for the list after the read settles. */
export type RecentFilesState = RecentFilesRead | { readonly kind: 'failed'; readonly reason: string };

/** A failed reopen, with the real row name and the host's reason. */
export interface RecentOpenFailure {
  readonly name: string;
  readonly reason: string;
}

/** A failed pin toggle, with the real row name and the host's reason. */
export interface RecentPinFailure {
  readonly name: string;
  readonly reason: string;
}

/** The hook's whole surface. */
export interface RecentFilesController {
  readonly state: RecentFilesState | { readonly kind: 'loading' };
  readonly openError: RecentOpenFailure | null;
  readonly pinError: RecentPinFailure | null;
  /** True while a pin write is in flight (pins are disabled to avoid races). */
  readonly pinBusy: boolean;
  /** Reopen one row; clears any earlier inline error first. */
  readonly open: (entry: RecentFileEntry) => void;
  /** Set one row's pinned marker through the host; the list updates only from its answer. */
  readonly pin: (entry: RecentFileEntry, pinned: boolean) => void;
}

/** Throw the one explicit malformed-payload error. */
function invalidPayload(): never {
  throw Error(RECENT_INVALID_PAYLOAD);
}

/** A plain JSON object (not `null`, not an array). */
function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/**
 * The host's verbatim refusal text.
 *
 * The sanctioned transport rejects with an `Error` whose `message` is the host's
 * own sentence on both carriers (`host/invoke.ts`), so unwrap it instead of
 * prefixing `Error: `; a bare string (the unit-test doubles) is already the text.
 */
function failureReason(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error ?? '');
}

/** One row, strictly typed: blank names/tokens are unusable, so they are invalid. */
function parseEntry(value: unknown): RecentFileEntry {
  if (!isRecord(value)) return invalidPayload();
  const { displayName, opaque, location, openedAtMs } = value;
  // An older host omits `pinned`; a present value must be a real boolean (a
  // wrong type is a malformed payload, never coerced into a fake pin state).
  const pinned = value.pinned === undefined ? false : value.pinned;
  if (typeof displayName !== 'string' || displayName.trim() === '') return invalidPayload();
  if (typeof opaque !== 'string' || opaque.trim() === '') return invalidPayload();
  if (location !== null && typeof location !== 'string') return invalidPayload();
  if (typeof openedAtMs !== 'number' || !Number.isFinite(openedAtMs)) return invalidPayload();
  if (typeof pinned !== 'boolean') return invalidPayload();
  return { displayName, opaque, location, openedAtMs, pinned };
}

/**
 * Validate one `cad_recent_files` answer.
 *
 * `supported`, `entries` and `reason` are all required: a missing field is a
 * malformed payload, not an empty list. Every entry is validated before the
 * defensive ten-row cap, so a bad eleventh row cannot hide behind the cap.
 */
export function parseRecentFiles(payload: unknown): RecentFilesRead {
  if (!isRecord(payload)) return invalidPayload();
  const { supported, entries, reason } = payload;
  if (typeof supported !== 'boolean') return invalidPayload();
  if (!Array.isArray(entries)) return invalidPayload();
  if (reason !== null && typeof reason !== 'string') return invalidPayload();
  const parsed = entries.map(parseEntry).slice(0, MAX_RECENT_ENTRIES);
  if (!supported) return { kind: 'unsupported', reason };
  return { kind: 'supported', entries: parsed };
}

/**
 * Read the list once.
 *
 * A rejected read is either the named carrier limitation (unsupported) or a real
 * failure whose reason is preserved. A resolved but malformed answer becomes a
 * `failed` state with `recent.invalid_payload`; it is never shown as "no recent
 * drawings", because those are different facts.
 */
export async function loadRecentFiles(call: Invoke = invoke): Promise<RecentFilesState> {
  let payload: unknown;
  try {
    payload = await call(RECENT_LIST_COMMAND);
  } catch (error) {
    const reason = failureReason(error);
    if (reason.includes(RECENT_UNSUPPORTED)) return { kind: 'unsupported', reason };
    return { kind: 'failed', reason };
  }
  try {
    return parseRecentFiles(payload);
  } catch {
    return { kind: 'failed', reason: RECENT_INVALID_PAYLOAD };
  }
}

/** One reopen request: admission (resolve) or the host's real refusal. */
export type RecentOpenResult =
  | { readonly kind: 'accepted' }
  | { readonly kind: 'refused'; readonly reason: string };

/**
 * Ask the host to reopen one row.
 *
 * The payload is exactly `{ opaque, displayName }` — the host derives the path
 * from its own opaque token, so the UI never sends a decoded path. A resolve is
 * admission only; the real open (and any later failure) arrives through
 * `cad_status`.
 */
export async function openRecentFile(
  entry: Pick<RecentFileEntry, 'opaque' | 'displayName'>,
  call: Invoke = invoke,
): Promise<RecentOpenResult> {
  try {
    await call(RECENT_OPEN_COMMAND, { opaque: entry.opaque, displayName: entry.displayName });
    return { kind: 'accepted' };
  } catch (error) {
    return { kind: 'refused', reason: failureReason(error) };
  }
}

/** One pin request: the host's updated list or its real refusal. */
export type RecentPinResult =
  | { readonly kind: 'updated'; readonly entries: readonly RecentFileEntry[] }
  | { readonly kind: 'refused'; readonly reason: string };

/**
 * Ask the host to set one row's pinned marker.
 *
 * The payload is exactly `{ opaque, displayName, pinned }` — the host validates
 * the opaque handle against its own durable list and persists the marker. A
 * supported answer is the updated real list (parsed with the same strict rules
 * as the list read); a refusal keeps the host's own reason (including
 * `unsupported-runtime: cad_set_recent_pinned` on a carrier/host that has no
 * such write), and a malformed answer is `recent.invalid_payload` — never a
 * fabricated success or an optimistically flipped row.
 */
export async function setRecentPinned(
  entry: Pick<RecentFileEntry, 'opaque' | 'displayName'>,
  pinned: boolean,
  call: Invoke = invoke,
): Promise<RecentPinResult> {
  let payload: unknown;
  try {
    payload = await call(RECENT_PIN_COMMAND, {
      opaque: entry.opaque,
      displayName: entry.displayName,
      pinned,
    });
  } catch (error) {
    return { kind: 'refused', reason: failureReason(error) };
  }
  try {
    const parsed = parseRecentFiles(payload);
    if (parsed.kind !== 'supported') {
      return { kind: 'refused', reason: parsed.reason ?? RECENT_UNSUPPORTED };
    }
    return { kind: 'updated', entries: parsed.entries };
  } catch {
    return { kind: 'refused', reason: RECENT_INVALID_PAYLOAD };
  }
}

/**
 * The start panel's recent-files state.
 *
 * One read on mount (the panel unmounts as soon as a drawing opens, so there is
 * no polling here). A reopen failure is local inline state and is cleared at the
 * start of the next attempt; the list itself is never optimistically changed —
 * a successful open closes this screen through the host's own status.
 *
 * A pin toggle is the same honest shape: the row flips only when the host
 * answers the updated list, and a refusal keeps the list as it was and exposes
 * the host's real reason for the inline `role=alert`.
 */
export function useRecentFiles(call: Invoke = invoke): RecentFilesController {
  const [state, setState] = useState<RecentFilesState | { readonly kind: 'loading' }>({ kind: 'loading' });
  const [openError, setOpenError] = useState<RecentOpenFailure | null>(null);
  const [pinError, setPinError] = useState<RecentPinFailure | null>(null);
  const [pinBusy, setPinBusy] = useState(false);
  useEffect(() => {
    let cancelled = false;
    void loadRecentFiles(call).then(next => {
      if (!cancelled) setState(next);
    });
    return () => {
      cancelled = true;
    };
  }, [call]);
  const open = useCallback((entry: RecentFileEntry) => {
    setOpenError(null);
    void openRecentFile(entry, call).then(result => {
      if (result.kind === 'refused') setOpenError({ name: entry.displayName, reason: result.reason });
    });
  }, [call]);
  const pin = useCallback((entry: RecentFileEntry, pinned: boolean) => {
    setPinError(null);
    setPinBusy(true);
    void setRecentPinned(entry, pinned, call).then(result => {
      if (result.kind === 'updated') {
        setState({ kind: 'supported', entries: result.entries });
      } else {
        setPinError({ name: entry.displayName, reason: result.reason });
      }
      setPinBusy(false);
    });
  }, [call]);
  return { state, openError, pinError, pinBusy, open, pin };
}
