// Split out of `editor-input.ts` (piece 2) to keep both files within the 500-line gate.
import type { ObjectId } from './database-services.ts';
import { objectId } from './database-services.ts';
import { invalidArgument } from './errors.ts';
import type { Point3d } from './geometry.ts';
import { point3d } from './geometry.ts';
import type { CadApiWire } from './internal/capability.ts';
import { isRecord, requireAnswerObject } from './internal/capability.ts';
import { CadApiError } from './errors.ts';
import { unsupportedReason } from './abi.ts';


/** What an `Editor` needs beyond the wire. */
export interface EditorOptions {
  /** The host's plugin message sink; absent means `writeMessage` refuses. */
  readonly onMessage?: (text: string) => void;
}

/** The five prompt outcomes AutoCAD's `PromptStatus` distinguishes. */
export const PromptStatus = {
  Ok: 'Ok',
  Cancel: 'Cancel',
  Error: 'Error',
  Keyword: 'Keyword',
  None: 'None',
} as const;

/** `'Ok' | 'Cancel' | 'Error' | 'Keyword' | 'None'`. */
export type PromptStatus = (typeof PromptStatus)[keyof typeof PromptStatus];

/**
 * One prompt outcome.
 *
 * `Ok` carries the value, `Cancel`/`None` carry nothing (the user dismissed the
 * prompt or it never ran), `Error` carries the host's message and `Keyword`
 * carries the matched keyword.
 */
export type PromptResult<T> =
  | { readonly status: 'Ok'; readonly value: T }
  | { readonly status: 'Cancel' }
  | { readonly status: 'Error'; readonly message: string }
  | { readonly status: 'Keyword'; readonly keyword: string }
  | { readonly status: 'None' };

/** A resolved selection: an ordered, immutable list of object ids. */
export interface SelectionSet {
  readonly count: number;
  getObjectIds(): readonly ObjectId[];
}

/** One camera projection, mirroring the host's `cad_set_view` shape. */
export type CameraProjection =
  | { readonly kind: 'orthographic'; readonly scale: number }
  | { readonly kind: 'perspective'; readonly verticalFovRadians: number };

/**
 * The view camera, in the exact shape `cad_set_view` accepts.
 *
 * `mode` is the session's own view mode (`'2d' | '3d'`), and `projection`
 * carries the orthographic scale or the perspective vertical FOV. A read answer
 * can be passed back to `setCamera` unchanged.
 */
export interface Camera {
  readonly eye: readonly [number, number, number];
  readonly target: readonly [number, number, number];
  readonly up: readonly [number, number, number];
  readonly projection: CameraProjection;
  readonly mode: '2d' | '3d';
}

/** One captured CAD-layer frame: lossless PNG bytes plus pixel dimensions. */
export interface CapturedImage {
  /** Physical-pixel width of the captured frame. */
  readonly width: number;
  /** Physical-pixel height of the captured frame. */
  readonly height: number;
  /** Lossless PNG bytes, base64 (standard alphabet, padded). */
  readonly pngBase64: string;
}

/** Build a selection set from ids the host returned (no wire involved). */
export function selectionSet(ids: readonly ObjectId[]): SelectionSet {
  const frozen = Object.freeze([...ids]);
  return {
    count: frozen.length,
    getObjectIds: () => frozen,
  };
}

/**
 * Options for `Editor.getPoint`.
 *
 * Only `message` is transmitted; `basePoint`/`useBasePoint` are part of the
 * AutoCAD shape and are not part of this contract's prompt wire yet.
 */
export interface PromptPointOptions {
  readonly message?: string;
  readonly basePoint?: Point3d;
  readonly useBasePoint?: boolean;
}

/**
 * Options for `Editor.getEntity`.
 *
 * `message` and `rejectMessage` are transmitted; `allowNone` is not part of this
 * contract's prompt wire yet.
 */
export interface PromptEntityOptions {
  readonly message?: string;
  readonly allowNone?: boolean;
  readonly rejectMessage?: string;
}

/** Which objects a selection may contain. */
export interface SelectionFilter {
  readonly objectTypes?: readonly string[];
  readonly layerNames?: readonly string[];
}

/**
 * Options for `Editor.getSelection`.
 *
 * Only `message` is transmitted; `singleOnly`/`filter` are not part of this
 * contract's prompt wire yet.
 */
export interface PromptSelectionOptions {
  readonly message?: string;
  readonly singleOnly?: boolean;
  readonly filter?: SelectionFilter;
}

/** Options for `Editor.getString`; `message` and `defaultValue` are transmitted. */
export interface PromptStringOptions {
  readonly message?: string;
  readonly allowSpaces?: boolean;
  readonly defaultValue?: string;
}

/** Options for `Editor.getDouble`; `message` and `defaultValue` are transmitted. */
export interface PromptDoubleOptions {
  readonly message?: string;
  readonly defaultValue?: number;
  readonly minimum?: number;
  readonly maximum?: number;
}

/** Options for `Editor.getInteger`; `message` and `defaultValue` are transmitted. */
export interface PromptIntegerOptions {
  readonly message?: string;
  readonly defaultValue?: number;
  readonly minimum?: number;
  readonly maximum?: number;
}

/**
 * Options for `Editor.getKeyword`; at least one keyword is required.
 *
 * `message` and `keywords` are transmitted. `defaultKeyword` is not part of this
 * contract's prompt wire yet (the host's keyword prompt has no Enter default).
 */
export interface PromptKeywordOptions {
  readonly message?: string;
  readonly keywords: readonly string[];
  readonly defaultKeyword?: string;
}

/**
 * The editor for one document.
 *
 * Prompts and `selectAll` cross the wire (submit lane); `currentSelection` is a
 * reflected read; `writeMessage` is local to the host's message sink.
 */
export interface Editor {
  getPoint(options?: PromptPointOptions): Promise<PromptResult<Point3d>>;
  getEntity(options?: PromptEntityOptions): Promise<PromptResult<ObjectId>>;
  getSelection(options?: PromptSelectionOptions): Promise<PromptResult<SelectionSet>>;
  getString(options?: PromptStringOptions): Promise<PromptResult<string>>;
  getDouble(options?: PromptDoubleOptions): Promise<PromptResult<number>>;
  getInteger(options?: PromptIntegerOptions): Promise<PromptResult<number>>;
  getKeyword(options: PromptKeywordOptions): Promise<PromptResult<string>>;
  writeMessage(message: string): Promise<void>;
  /**
   * Every object in the drawing, immediately (no prompt).
   *
   * Goes over the submit lane; the host's answer is the prompt envelope
   * (`{status: "Ok", objectIds}`). The optional filter is part of the AutoCAD
   * shape and is not part of this contract's prompt wire yet.
   */
  selectAll(filter?: SelectionFilter): Promise<SelectionSet>;
  /**
   * The selection the user holds **right now**, without prompting.
   *
   * Gated on `EditorInput.editor.currentSelection` (served by `cad_api_call` in
   * this build). `objectIds` are the host's entity ids in selection order,
   * deduplicated by the host; an empty set is the real "nothing is selected", and
   * a host with no document refuses `cad_api.no_document` instead of answering an
   * empty set. Both answers reach the caller unchanged.
   */
  currentSelection(): Promise<SelectionSet>;
  /**
   * Replace the user's selection with `objectIds` (submit lane).
   *
   * An empty array clears the selection. The host validates every id against the
   * open drawing and the active space before applying anything: an unknown id is
   * `cad_api.unknown_object: <id>`, a foreign-space id is
   * `api.invalid_argument: objectIds.space: <id>`, and nothing is partially
   * selected. Resolves with the number of ids the host accepted (one value per
   * call, never a fabricated selection).
   */
  setSelection(objectIds: readonly ObjectId[]): Promise<number>;
  /**
   * The authoritative view camera (read lane).
   *
   * Returns the same eye/target/up/projection/mode object `setCamera` accepts.
   * A host with no document refuses `cad_api.no_document`, never a fabricated
   * default camera.
   */
  getCamera(): Promise<Camera>;
  /**
   * Place the view camera (submit lane).
   *
   * The host validates the placement through the same typed-view parser
   * `cad_set_view` uses, so an invalid projection/mode pair is refused by name
   * and the camera is left unchanged.
   */
  setCamera(camera: Camera): Promise<void>;
  /**
   * Capture the current CAD-layer frame as a lossless PNG (submit lane).
   *
   * This is an explicit one-shot readback on the host's owner thread — the image
   * is the viewport (base scene + transient overlay), not a paper-space plot.
   * `width`/`height` are physical pixels. A missing document or frame is an
   * explicit refusal, never an empty image.
   */
  capture(): Promise<CapturedImage>;
}

type Answer = Readonly<Record<string, unknown>>;

function requireString(record: Answer, field: string): string {
  const value = record[field];
  if (typeof value !== 'string') throw invalidArgument(`bridge.answer.${field}`);
  return value;
}

function requireNumber(record: Answer, field: string): number {
  const value = record[field];
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    throw invalidArgument(`bridge.answer.${field}`);
  }
  return value;
}

/** Map a host prompt answer to `PromptResult<T>`; unknown states are refused. */
function toPromptResult<T>(answer: unknown, read: (record: Answer) => T): PromptResult<T> {
  const record = requireAnswerObject(answer, 'bridge.answer');
  const status = record['status'];
  if (status === 'Cancel' || status === 'None') return { status };
  if (status === 'Error') return { status, message: requireString(record, 'message') };
  if (status === 'Keyword') return { status, keyword: requireString(record, 'keyword') };
  if (status === 'Ok') return { status, value: read(record) };
  throw invalidArgument('bridge.answer.status');
}

function readObjectIds(record: Answer): readonly ObjectId[] {
  const value = record['objectIds'];
  if (!Array.isArray(value)) throw invalidArgument('bridge.answer.objectIds');
  return value.map((entry, index) => {
    // The host sends decimal EntityId strings; anything else is a broken answer,
    // named by position so the host bug is diagnosable from the rejection.
    if (typeof entry !== 'string' || entry.trim().length === 0) {
      throw invalidArgument(`bridge.answer.objectIds[${index}]`);
    }
    return objectId(entry);
  });
}

function readTriple(record: Answer, field: string): readonly [number, number, number] {
  const value = record[field];
  if (!Array.isArray(value) || value.length !== 3) {
    throw invalidArgument(`bridge.answer.${field}`);
  }
  const [x, y, z] = value;
  for (const component of [x, y, z]) {
    if (typeof component !== 'number' || !Number.isFinite(component)) {
      throw invalidArgument(`bridge.answer.${field}`);
    }
  }
  return [x as number, y as number, z as number];
}

/** Decode the `{camera: …}` answer into the shared camera shape. */
function readCamera(answer: unknown): Camera {
  const record = requireAnswerObject(answer, 'bridge.answer');
  const camera = requireAnswerObject(record['camera'], 'bridge.answer.camera');
  const mode = camera['mode'];
  if (mode !== '2d' && mode !== '3d') throw invalidArgument('bridge.answer.camera.mode');
  const projection = requireAnswerObject(
    camera['projection'],
    'bridge.answer.camera.projection',
  );
  const kind = projection['kind'];
  let decoded: CameraProjection;
  if (kind === 'orthographic') {
    decoded = { kind, scale: requireNumber(projection, 'scale') };
  } else if (kind === 'perspective') {
    decoded = {
      kind,
      verticalFovRadians: requireNumber(projection, 'verticalFovRadians'),
    };
  } else {
    throw invalidArgument('bridge.answer.camera.projection.kind');
  }
  return {
    eye: readTriple(camera, 'eye'),
    target: readTriple(camera, 'target'),
    up: readTriple(camera, 'up'),
    projection: decoded,
    mode,
  };
}

/** Decode one capture answer; a non-PNG/absent body is refused by field. */
function readCapture(answer: unknown): CapturedImage {
  const record = requireAnswerObject(answer, 'bridge.answer');
  const width = requireNumber(record, 'width');
  const height = requireNumber(record, 'height');
  if (!Number.isSafeInteger(width) || width <= 0) throw invalidArgument('bridge.answer.width');
  if (!Number.isSafeInteger(height) || height <= 0) {
    throw invalidArgument('bridge.answer.height');
  }
  const pngBase64 = requireString(record, 'pngBase64');
  return { width, height, pngBase64 };
}

/** The wire parameters a prompt can carry; every field is optional. */
interface PromptWireOptions {
  readonly message?: unknown;
  readonly keywords?: unknown;
  readonly defaultValue?: unknown;
  readonly rejectMessage?: unknown;
}

/**
 * Project one prompt's options onto the wire body.
 *
 * Exactly four keys travel (`message`, `keywords`, `defaultValue`,
 * `rejectMessage`) and each is present only when the caller set it. A value of
 * the wrong shape is a caller error here, instead of something the host has to
 * guess at from a JSON body.
 */
function promptParameters(
  options: PromptWireOptions | undefined,
): Readonly<Record<string, unknown>> {
  if (options === undefined) return {};
  if (!isRecord(options)) throw invalidArgument('options');
  const parameters: Record<string, unknown> = {};

  const message = options.message;
  if (message !== undefined) {
    if (typeof message !== 'string') throw invalidArgument('options.message');
    parameters['message'] = message;
  }
  const rejectMessage = options.rejectMessage;
  if (rejectMessage !== undefined) {
    if (typeof rejectMessage !== 'string') throw invalidArgument('options.rejectMessage');
    parameters['rejectMessage'] = rejectMessage;
  }
  const keywords = options.keywords;
  if (keywords !== undefined) {
    if (!Array.isArray(keywords) || keywords.length === 0) {
      throw invalidArgument('options.keywords');
    }
    for (const keyword of keywords) {
      if (typeof keyword !== 'string' || keyword.trim().length === 0) {
        throw invalidArgument('options.keywords');
      }
    }
    parameters['keywords'] = keywords;
  }
  const defaultValue = options.defaultValue;
  if (defaultValue !== undefined) {
    if (typeof defaultValue !== 'string' && typeof defaultValue !== 'number') {
      throw invalidArgument('options.defaultValue');
    }
    parameters['defaultValue'] = defaultValue;
  }
  return parameters;
}

/**
 * Start one prompt and decode its answer.
 *
 * The **submit** lane is deliberate: a prompt finishes only when the user
 * answers, so the answer is polled instead of arriving in one synchronous reply.
 */
async function ask<T>(
  wire: CadApiWire,
  operation: string,
  options: PromptWireOptions | undefined,
  read: (record: Answer) => T,
): Promise<PromptResult<T>> {
  const parameters = promptParameters(options);
  const answer = await wire.submit('EditorInput', operation, parameters);
  return toPromptResult(answer, read);
}
export { ask, promptParameters, readCamera, readCapture, readObjectIds, readTriple, requireNumber, requireString, toPromptResult };
export type { Answer, PromptWireOptions };
