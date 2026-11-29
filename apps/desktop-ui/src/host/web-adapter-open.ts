// The one host-specific behaviour: the DOM file picker behind OPEN.
import {
  CANVAS_ID, canvasCssSize, parseCanvasStatus,
} from '../cad/canvas-host.ts';
import { rectFromElement } from '../cad/metrics.ts';
import { WEB_COMMAND_COMMAND, WEB_OPEN_EXTENSIONS } from './web-adapter-contract.ts';
import type { WebShellModule } from './web-adapter-contract.ts';

/** The lower-cased extension of `name` (including the dot), or `''`. */
function fileExtension(name: unknown): string {
  if (typeof name !== 'string') return '';
  const dot = name.lastIndexOf('.');
  return dot <= 0 ? '' : name.slice(dot).toLowerCase();
}

/**
 * Whether `name` is a file this carrier's bundle may hand to the session.
 *
 * Checked on the **selected** file's name, because the picker deliberately does
 * not filter by type: the browser's `accept` list would otherwise decide the
 * intent, and on Android it decides the *wrong* one (see [`pickDrawingFile`]).
 */
export function isDrawingFileName(name: unknown): boolean {
  return WEB_OPEN_EXTENSIONS.includes(fileExtension(name));
}

/**
 * The stable refusal for a selected file this carrier cannot read.
 *
 * The extension list is interpolated, never spelled out separately, so the
 * message cannot drift from [`WEB_OPEN_EXTENSIONS`]: one refusal, naming the
 * exact set this carrier accepts.
 */
export function drawingFileRefusal(name: unknown): string {
  return `web-adapter: ${WEB_COMMAND_COMMAND}: OPEN refused ${JSON.stringify(String(name ?? ''))}:`
    + ` only ${WEB_OPEN_EXTENSIONS.join(' / ')} files can be opened on this carrier`;
}

/** The device pixel ratio the picker flow sizes the session with (1 when absent). */
function documentDpr(doc: Document | null): number {
  const ratio = doc?.defaultView?.devicePixelRatio
    ?? (globalThis as { readonly devicePixelRatio?: number }).devicePixelRatio;
  return typeof ratio === 'number' && Number.isFinite(ratio) && ratio > 0 ? ratio : 1;
}

/**
 * Ask the user for a drawing file, resolving `null` when the dialog is dismissed.
 *
 * A hidden `<input type="file">` is created, appended, clicked **inside the user
 * gesture** (the command line's Enter) and removed once it settles:
 *
 * * `change` with a selection -> that file;
 * * `change` with an empty list, or `cancel` (the dismissed dialog, Chromium
 *   113+/WebKit) -> `null`.
 *
 * `cancel` is what keeps a dismissed dialog from hanging the promise forever.
 *
 * # No `accept` filter, deliberately
 *
 * The Chrome/Android intent resolver maps an `accept` list onto MIME types, so
 * `accept=".dwg,.dxf"` becomes `image/vnd.dwg` + `image/vnd.dxf` — both
 * registered **image** types. Android then routes `ACTION_GET_CONTENT` to the
 * media **Photo Picker** ("No photos or videos"), where a drawing saved to
 * `/sdcard/Download` cannot be selected at all. With no `accept` attribute the
 * intent carries no type filter and the system opens the **document** picker
 * (Files/Downloads), which is the only picker that can see a `.dwg` there.
 *
 * The format is therefore validated on the selected file's name
 * ([`isDrawingFileName`], in [`openThroughHost`]), so dropping the filter does not
 * widen what the importer is handed: a wrong type is refused with a named error
 * instead of being passed on. `multiple` stays off: opening replaces the one
 * document this session carries.
 */
function pickDrawingFile(doc: Document): Promise<File | null> {
  return new Promise<File | null>((resolve, reject) => {
    const input = doc.createElement('input');
    input.type = 'file';
    input.multiple = false;
    input.style.display = 'none';
    let settled = false;
    const finish = (file: File | null): void => {
      if (settled) return;
      settled = true;
      input.remove();
      resolve(file);
    };
    input.addEventListener('change', () => finish(input.files?.[0] ?? null));
    input.addEventListener('cancel', () => finish(null));
    (doc.body ?? doc.documentElement).appendChild(input);
    try {
      input.click();
    } catch (error) {
      input.remove();
      reject(new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: the file picker could not open: ${String(error)}`, { cause: error }));
    }
  });
}

/**
 * The host `OPEN` flow: pick a file, check it is a drawing, read its bytes, hand
 * them to the session.
 *
 * Resolves `{accepted: true}` on a completed open **and** on a cancelled dialog: the
 * command was accepted and executed either way, and a cancelled picker is not a
 * failure (the chrome would otherwise paint an error for a deliberate cancel, and
 * nothing about the document changed). A selected file that is not a drawing is a
 * real failure and rejects with [`drawingFileRefusal`] before any byte is read —
 * the picker no longer filters by type (see [`pickDrawingFile`]), so this is the
 * one place that keeps an unreadable format away from the session. Every other
 * real failure — no canvas, no `open_bytes`, an unreadable file, a refused import
 * — rejects with the real message instead.
 */
export async function openThroughHost(module: WebShellModule, doc: Document | null): Promise<unknown> {
  if (doc === null) {
    throw new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: no document to open a file from on this carrier`);
  }
  const canvas = doc.getElementById(CANVAS_ID);
  if (canvas === null) {
    throw new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: no #${CANVAS_ID} element to size the open session from`);
  }
  const size = canvasCssSize(rectFromElement(canvas, documentDpr(doc)));
  if (size === null) {
    throw new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: #${CANVAS_ID} has no usable size to open into`);
  }
  if (typeof module.open_bytes !== 'function') {
    throw new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: the canvas module has no open_bytes export`);
  }
  const file = await pickDrawingFile(doc);
  if (file === null) return { accepted: true };
  // The picker shows every file the document provider offers, so the format gate
  // lives here: a format this bundle cannot read is named and refused, never
  // handed to the session.
  if (!isDrawingFileName(file.name)) throw new Error(drawingFileRefusal(file.name));
  const bytes = new Uint8Array(await file.arrayBuffer());
  let status: unknown;
  try {
    status = await module.open_bytes(CANVAS_ID, file.name, size.width, size.height, size.dpr, bytes);
  } catch (error) {
    // A wasm `Result<_, JsValue>` rejects with a bare string; normalise it so the
    // caller's `String(error)` shows the session's sentence, not `<object>`.
    throw error instanceof Error ? error : new Error(String(error), { cause: error });
  }
  // `open_bytes` answers with the session's own status JSON. A non-`ok` answer
  // would mean the document was not installed, which must not look accepted.
  const parsed = parseCanvasStatus(status);
  if (parsed !== null && parsed.ok === false) {
    const step = typeof parsed.step === 'string' ? parsed.step : 'open';
    const detail = typeof parsed.error === 'string' ? parsed.error : String(status);
    throw new Error(`web-adapter: ${WEB_COMMAND_COMMAND}: ${step}: ${detail}`);
  }
  return { accepted: true };
}
