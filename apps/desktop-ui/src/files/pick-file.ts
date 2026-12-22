// The local file chooser's host facts and carrier gate.
//
// `cad_pick_file` is a host file capability, not a CAD wire command: it asks
// the carrier for one local absolute file (XREF Attach Browse first) and the
// answer is the chosen path, `null` for a cancelled dialog, or an explicit
// `pick_file.*` / `unsupported-runtime: pick_file` refusal. The gate is the
// reported `hostProfile.surfaceMode` (`cad/surface.ts`), never the build target.
//
// A browser carrier cannot name a local path, so it never gets a fake
// browser file-input element behind this helper: the chrome disables the
// control and the carrier's own transport refuses by marker.
import type { Invoke } from '../host/invoke.ts';
import { SURFACE_MODE_NATIVE_BELOW, surfaceModeFromShell } from '../cad/surface.ts';
import type { SurfaceModeReading } from '../cad/surface.ts';

/** The IPC that opens the host's local file picker. */
export const PICK_FILE_COMMAND = 'cad_pick_file';

/** The most extensions one request may carry (after de-duplication). */
export const MAX_PICK_FILE_EXTENSIONS = 8;

/** The longest accepted extension (after normalisation). */
export const MAX_PICK_FILE_EXTENSION_LEN = 16;

/** The longest dialog title kept (in code points) after flattening. */
export const MAX_PICK_FILE_TITLE_CHARS = 120;

/** Optional title and extension allow-list for one file pick. */
export interface PickFileOptions {
  readonly title?: string;
  readonly extensions?: readonly string[];
}

/**
 * Whether the carrier can open a local file picker.
 *
 * Only the exact reported `native-below` carrier qualifies (Linux native,
 * Windows, macOS, Android, iOS). `dom-canvas` and an unrecognised mode answer
 * `false`.
 */
export function canPickFile(shell: unknown): boolean {
  return surfaceModeFromShell(shell) === SURFACE_MODE_NATIVE_BELOW;
}

/** The same decision for a mode the caller already read. */
export function pickerAvailable(mode: SurfaceModeReading): boolean {
  return mode === SURFACE_MODE_NATIVE_BELOW;
}

/** Flatten control characters/whitespace and bound the optional title. */
function normalizeTitle(value: unknown): string | undefined {
  if (typeof value !== 'string') return undefined;
  const flat = value
    .replace(/[\u0000-\u001f\u007f-\u009f]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
  if (flat.length === 0) return undefined;
  const points = Array.from(flat);
  const bounded = points.length <= MAX_PICK_FILE_TITLE_CHARS
    ? flat
    : points.slice(0, MAX_PICK_FILE_TITLE_CHARS).join('').trimEnd();
  return bounded.length > 0 ? bounded : undefined;
}

/**
 * Validate and normalise the optional extension list.
 *
 * Every entry is trimmed, ASCII-lowercased and must match `[a-z0-9]{1,16}`;
 * duplicates are dropped and at most eight distinct entries are kept. An
 * invalid request throws `pick_file.invalid_filter: …` before any IPC call, the
 * same namespace the host uses.
 */
function normalizeExtensions(value: unknown): string[] {
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    throw new Error('pick_file.invalid_filter: extensions must be an array');
  }
  const out: string[] = [];
  for (const raw of value) {
    if (typeof raw !== 'string') {
      throw new Error('pick_file.invalid_filter: extension must be a string');
    }
    const candidate = raw.trim().toLowerCase();
    if (!/^[a-z0-9]{1,16}$/.test(candidate)) {
      throw new Error(
        `pick_file.invalid_filter: extension ${JSON.stringify(raw)} must be 1-16 ASCII letters or digits`,
      );
    }
    if (out.includes(candidate)) continue;
    if (out.length >= MAX_PICK_FILE_EXTENSIONS) {
      throw new Error(
        `pick_file.invalid_filter: at most ${MAX_PICK_FILE_EXTENSIONS} extensions are allowed`,
      );
    }
    out.push(candidate);
  }
  return out;
}

/**
 * Open the host's local file picker.
 *
 * Returns the chosen path, or `null` when the user cancelled or the host
 * answered with no path. A refusal (a carrier without a picker, a busy/lost
 * chooser, a failed portal call) is thrown unchanged, so the caller reports it
 * instead of pretending the user cancelled — those are different facts.
 */
export async function pickFile(
  invoke: Invoke,
  options?: PickFileOptions,
): Promise<string | null> {
  const title = normalizeTitle(options?.title);
  const extensions = normalizeExtensions(options?.extensions);
  const answer = await invoke<unknown>(PICK_FILE_COMMAND, { title, extensions });
  if (typeof answer !== 'string') return null;
  const path = answer.trim();
  return path.length > 0 ? path : null;
}
