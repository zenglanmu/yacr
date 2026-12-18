// Argument and answer parsing for the thin forwarder: every wire payload is
// validated here and never coerced.
import {
  WEB_COMMANDS_COMMAND,
  WEB_HOST_COMMANDS,
  WEB_VENDOR_APPLY_COMMAND,
  WEB_VENDOR_RECORDS_COMMAND,
  WEB_VENDOR_STATUS_COMMAND,
} from './web-adapter-contract.ts';
import type { WebShellModule } from './web-adapter-contract.ts';

/** A plain JSON object, or `null` for anything else (arrays included). */
export function plainRecord(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/**
 * One command's JSON answer, parsed.
 *
 * `shape` is the JSON kind the wire contract promises (`object` for the status and
 * for every command envelope, `array` for the two vocabularies). A non-string
 * answer, unparsable JSON or the wrong kind is a `web-adapter: <command>: …`
 * error - the chrome never receives a coerced or guessed payload.
 */
export function parseJson(command: string, raw: unknown, shape: 'object' | 'array'): unknown {
  if (typeof raw !== 'string') {
    throw new Error(`web-adapter: ${command}: expected a JSON string from the canvas module`);
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch (error) {
    throw new Error(`web-adapter: ${command}: ${String(error)}`, { cause: error });
  }
  const ok = shape === 'array'
    ? Array.isArray(parsed)
    : parsed !== null && typeof parsed === 'object' && !Array.isArray(parsed);
  if (!ok) throw new Error(`web-adapter: ${command}: expected a JSON ${shape} from the canvas module`);
  return parsed;
}

/** One argument object as the JSON string the session's `invoke` takes. */
export function commandArgs(args: unknown): string {
  if (args === undefined || args === null) return '{}';
  try {
    return JSON.stringify(args) ?? '{}';
  } catch (error) {
    throw new Error(`web-adapter: the arguments are not JSON: ${String(error)}`, { cause: error });
  }
}

/**
 * One vendor pass number (`token`/`generation`) as the `bigint` the wasm export
 * takes.
 *
 * The wire event carries a plain JSON number, and the export signature is `u64` -
 * which wasm-bindgen maps to JS `bigint` (the WebAssembly `i64` rule, not a
 * choice). A non-number, a negative value or a value outside the safe-integer
 * range is refused here instead of being rounded into a token the host never
 * issued.
 */
function passNumber(command: string, field: string, value: unknown): bigint {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error(`web-adapter: ${command}: ${field} must be a non-negative safe integer`);
  }
  return BigInt(value);
}

/**
 * The vendor records frame as an `ArrayBuffer`.
 *
 * The session answers a `Uint8Array` (wasm-bindgen's `Vec<u8>`), but the plugin
 * contract is `ArrayBuffer`, and a test double (or an older artifact) may hand
 * back a view, an `ArrayBuffer` or a plain byte array. Anything else is a named
 * failure: a refused or stale token must never look like an empty frame.
 */
function asBinary(command: string, value: unknown): ArrayBuffer {
  if (value instanceof ArrayBuffer) return value;
  if (ArrayBuffer.isView(value)) {
    const view = value as ArrayBufferView;
    return view.buffer.slice(view.byteOffset, view.byteOffset + view.byteLength) as ArrayBuffer;
  }
  if (Array.isArray(value)) {
    const bytes = value as unknown[];
    if (!bytes.every(byte => typeof byte === 'number' && Number.isInteger(byte) && byte >= 0 && byte <= 255)) {
      throw new Error(`web-adapter: ${command}: the record frame is not a byte array`);
    }
    return Uint8Array.from(bytes as number[]).buffer;
  }
  throw new Error(`unsupported-runtime: ${command}: the canvas module answered with ${typeof value}, not binary records`);
}

/**
 * The vocabulary the chrome should load: the session's names **plus** the
 * transport's own ([`WEB_HOST_COMMANDS`]), deduped, first occurrence winning.
 *
 * Order is the session's order first, then the host command, so the list is stable
 * across polls and the session's own vocabulary keeps its published order. Every
 * name is trimmed and upper-cased exactly like `setCommandCatalog` normalises it,
 * so two spellings of one selector cannot both be advertised.
 */
export function commandVocabulary(names: readonly unknown[]): string[] {
  const merged: string[] = [];
  const seen = new Set<string>();
  for (const raw of [...names, ...WEB_HOST_COMMANDS]) {
    if (typeof raw !== 'string') {
      throw new Error(`web-adapter: ${WEB_COMMANDS_COMMAND}: the canvas module reported a non-string command name`);
    }
    const name = raw.trim().toUpperCase();
    if (!name || seen.has(name)) continue;
    seen.add(name);
    merged.push(name);
  }
  return merged;
}

/** The argument record of a report command (`{}` for anything else). */
export function argRecord(args: unknown): Record<string, unknown> {
  return plainRecord(args) ?? {};
}

/**
 * The `vendor_records` / `vendor_apply` / `vendor_status` cases.
 *
 * Split out of the `switch` only to keep `invoke` readable; it is the same code
 * path. A module without the export refuses **by name** (`unsupported-runtime:
 * <command>: …`), never with an empty frame or an invented ack - that would turn
 * "the pass cannot run here" into a fake settled pass.
 */
export async function invokeVendor(module: WebShellModule, command: string, args: unknown): Promise<unknown> {
  switch (command) {
    case WEB_VENDOR_RECORDS_COMMAND: {
      const token = passNumber(command, 'token', argRecord(args).token);
      if (typeof module.vendor_records !== 'function') {
        throw new Error(`unsupported-runtime: ${command}: the canvas module has no vendor_records export`);
      }
      return asBinary(command, await module.vendor_records(token));
    }
    case WEB_VENDOR_APPLY_COMMAND: {
      const record = argRecord(args);
      const token = passNumber(command, 'token', record.token);
      const generation = passNumber(command, 'generation', record.generation);
      const payload = record.payload;
      if (typeof payload !== 'string') {
        throw new Error(`web-adapter: ${command}: payload must be the base64 result frame`);
      }
      const semantics = record.semantics;
      if (semantics !== undefined && typeof semantics !== 'string') {
        throw new Error(`web-adapter: ${command}: semantics must be the base64 YANE frame`);
      }
      const spatial = record.spatial;
      if (spatial !== undefined && typeof spatial !== 'string') {
        throw new Error(`web-adapter: ${command}: spatial must be the base64 YANR frame`);
      }
      if (typeof module.vendor_apply !== 'function') {
        throw new Error(`unsupported-runtime: ${command}: the canvas module has no vendor_apply export`);
      }
      return parseJson(
        command,
        await module.vendor_apply(token, generation, payload, semantics, spatial),
        'object',
      );
    }
    case WEB_VENDOR_STATUS_COMMAND: {
      if (typeof module.vendor_status !== 'function') {
        throw new Error(`unsupported-runtime: ${command}: the canvas module has no vendor_status export`);
      }
      return parseJson(command, module.vendor_status(), 'object');
    }
    default:
      throw new Error(`web-adapter: ${command}: not a vendor command`);
  }
}
