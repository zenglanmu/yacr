// The browser transport: a **thin forwarder** to the wasm CAD session
// (`apps/app-web`), which serves the desktop command set in-process.
//
// The session on the page is the real one (`apps/app-web/src/page.rs`): a real
// `CadSession`, the real command router, the real `cad-db`, the real input seam
// and the real popup state machine. Its `invoke(name, args_json)` export serves
// exactly the 20 wire commands the desktop `#[tauri::command]`s serve, answering
// one envelope: `{"ok":true,"value":…}` or `{"ok":false,"error":"<reason>"}`. So
// there is nothing to map here — one name in, one envelope out — and three rules
// shape every line of this module:
//
// 1. **Nothing is invented.** The status, the command vocabulary and the alias
//    table are the session's own JSON, parsed and handed on; the command answers
//    are the session's own `value`, and a payload that cannot be read is a thrown
//    `web-adapter:` error, never an empty object the chrome would render as "no
//    document, nothing wrong".
// 2. **No empty success.** A refusal is `{ok:false,error}` and is rethrown
//    **verbatim**, so the command line shows the host's own words
//    (`unsupported-runtime: <name>` for a name the carrier does not serve,
//    `popup.no_text_selection: …` for a refused dialog, …). An envelope that is
//    neither shape is a loud failure, never a success.
// 3. **One host-specific behaviour: `OPEN`.** The wasm session has no
//    filesystem: a picker is a DOM capability and the bytes come from the page, so
//    `OPEN` is intercepted here (a hidden `<input type="file">` plus the session's
//    `open_bytes`) and everything else is forwarded. `cad_status.canOpen` is
//    lifted the same way and for the same reason: the session reports it `false`
//    because the session cannot open, the transport reports `true` because it can.
//    The lift lives in `host/transport-capabilities.ts`, the one overlay both this
//    adapter and the wasm push transport (`cad/cad-events.ts`) apply, so a pushed
//    `status-changed` frame cannot reset it.
//    The input carries **no** `accept` filter (it sends Android to the media
//    picker) and the selected file is validated by extension instead — see
//    `pickDrawingFile`/`openThroughHost`. That gate advertises exactly what the
//    wasm bundle is compiled with: the DWG/DXF connector tail (`cad-app`'s
//    `formats-*` features stay off) plus `.ymodel`, which the session decodes
//    through its own archive adapter (`apps/app-web/src/ymodel_archive.rs`), not
//    through an importer. Every other format is refused by the registry with
//    `unsupported-runtime: import.<id>`, and this page must not pretend the
//    bundle can read one.
//
// The two other names that are not forwarded are reports the chrome *sends*, not
// asks for: `canvas_session_status` (the session's own drawing identity) and
// `canvas_runtime_failed` (a failure step). On this carrier the session already
// owns both facts, so there is nobody to relay them to: the adapter remembers
// them (for diagnostics and tests) and resolves - which is not an empty success,
// because the command has no answer by contract. The failure is also printed as
// the stable marker line, so a dead session is loud in the console as well.
// (`host/invoke.ts` prefers the Tauri bridge for these two when one exists, which
// is where the X11 host's marker line and exit code live.)
//
// The three **vendor** names (`cad_vendor_records` / `cad_vendor_apply` /
// `cad_vendor_status`) are forwarded too, but to the session's own exports rather
// than its `invoke` envelope: the wasm session owns the carrier-neutral pass
// (`apps/app-web/src/vendor.rs`), so there is no Tauri command to reach. The
// adapter only validates the argument shape, converts the `u64` pass numbers to
// the `bigint` wasm-bindgen requires, and hands the records frame on as a real
// `ArrayBuffer`; a module without those exports refuses **by name**
// (`unsupported-runtime: cad_vendor_records: …`), never with an empty frame.
//
// The module arrives as `unknown` from the page global the `dom-canvas` bootstrap
// publishes (`src/cad/canvas-host.ts`), is awaited through its `ready`, and its
// exports are checked before anything is called. A rejected init or a missing
// export fails loudly with `web-adapter: canvas module unavailable: …` - the
// honest recovery is a page reload, never a fabricated status.
//
// # Why this loader also publishes the bootstrap
//
// The bootstrap is injected by the `dom-canvas` **pixel** transport
// (`loadCanvasModule`, `src/cad/canvas-host.ts`), and that transport is only
// mounted once the chrome sees `surfaceMode: "dom-canvas"` - which is a field of
// the `cad_status` answer this adapter serves. In a plain browser nothing else
// injects it, so "the global is absent, fail" would deadlock the page: no status,
// no carrier flag, no transport, no module, no status.
//
// So an absent global is not reported as absent; the loader asks the one module
// that knows how to inject `/canvas/bootstrap.js` to bring it up (`loadCanvasModule`
// is cached per page, so the transport's later call reuses this very attempt), and
// only then fails - with the loader's own words, which name the URL and the fetch
// probe. A page that genuinely cannot load the session (missing artifact, CSP
// without `'wasm-unsafe-eval'`, a rejected init) still gets a loud
// `web-adapter: canvas module unavailable: …`, never a fabricated status.

import { CANVAS_GLOBAL, CANVAS_STEP_UNCLASSIFIED, loadCanvasModule } from '../cad/canvas-host.ts';
import type { CanvasEnv } from '../cad/canvas-host.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { RELEASE_PAGE_URL } from '../update/config.ts';
import { withTransportCapabilities } from './transport-capabilities.ts';
import { openThroughHost } from './web-adapter-open.ts';
import {
  WEB_ALIASES_COMMAND,
  WEB_COMMANDS_COMMAND,
  WEB_COMMAND_COMMAND,
  WEB_FAILURE_COMMAND,
  WEB_INPUT_COMMAND,
  WEB_MARKER_PREFIX,
  WEB_OPEN_COMMAND,
  WEB_OPEN_PATH_COMMAND,
  WEB_OPEN_RECENT_COMMAND,
  WEB_OPEN_RELEASE_COMMAND,
  WEB_POPUP_BLOCKED,
  WEB_RECENT_FILES_COMMAND,
  WEB_SESSION_COMMAND,
  WEB_SET_RECENT_PINNED_COMMAND,
  WEB_SHELL_EXPORTS,
  WEB_STATUS_COMMAND,
  WEB_UNAVAILABLE_PREFIX,
  WEB_VENDOR_APPLY_COMMAND,
  WEB_VENDOR_RECORDS_COMMAND,
  WEB_VENDOR_STATUS_COMMAND,
} from './web-adapter-contract.ts';
import type { WebModuleEnv, WebShellModule } from './web-adapter-contract.ts';
import { argRecord, commandArgs, commandVocabulary, invokeVendor, parseJson, plainRecord } from './web-adapter-wire.ts';
export * from './web-adapter-contract.ts';
export * from './web-adapter-open.ts';
export * from './web-adapter-wire.ts';

/**
 * Await the published module and hand back its validated call surface.
 *
 * An absent `globalThis.__YACR_CANVAS_MODULE__` first asks the `dom-canvas`
 * loader to inject `/canvas/bootstrap.js` (see the module header for why the page
 * cannot have done it yet); everything else about the load is unchanged: `ready`
 * is awaited (a rejected wasm init must surface here, named, not as a random
 * export throw), then the exports are checked. Every failure is
 * `web-adapter: canvas module unavailable: …` plus the reason.
 */
export async function loadWebShellModule(env: WebModuleEnv = globalThis): Promise<WebShellModule> {
  const scope = env as WebModuleEnv & Partial<CanvasEnv> & Record<string, unknown>;
  let published = scope[CANVAS_GLOBAL];
  if (plainRecord(published) === null) {
    // One attempt, not a retry loop: `loadCanvasModule` shares its in-flight
    // promise per page, so the pixel transport's later call joins this attempt
    // instead of appending a second script tag, and a failed init stays failed.
    try {
      await loadCanvasModule(undefined, scope as CanvasEnv);
    } catch (error) {
      throw new Error(`${WEB_UNAVAILABLE_PREFIX}: ${CANVAS_GLOBAL} is not published and the bootstrap did not load: ${String(error)}`, { cause: error });
    }
    published = scope[CANVAS_GLOBAL];
  }
  const record = plainRecord(published);
  if (record === null) {
    throw new Error(`${WEB_UNAVAILABLE_PREFIX}: ${CANVAS_GLOBAL} is not published (the dom-canvas bootstrap has not run)`);
  }
  if (record.ready === undefined) {
    throw new Error(`${WEB_UNAVAILABLE_PREFIX}: ${CANVAS_GLOBAL}.ready is missing (the dom-canvas bootstrap is incomplete)`);
  }
  try {
    await record.ready;
  } catch (error) {
    throw new Error(`${WEB_UNAVAILABLE_PREFIX}: init failed: ${String(error)}`, { cause: error });
  }
  for (const name of WEB_SHELL_EXPORTS) {
    if (typeof record[name] !== 'function') {
      throw new Error(`${WEB_UNAVAILABLE_PREFIX}: missing export ${name}`);
    }
  }
  return published as WebShellModule;
}

/**
 * The source a [`createWebAdapter`] call takes.
 *
 * A validated module (tests, and any caller that already loaded one) or a
 * loader - the production path, `() => loadWebShellModule()`, so the page global
 * is read **lazily**: the adapter object exists before the bootstrap has run, and
 * a command issued too early fails with the loud unavailable error instead of
 * capturing a stale `undefined`.
 */
export type WebShellSource = WebShellModule | (() => Promise<WebShellModule>);

/** One drawing identity relayed by the session, as this carrier keeps it. */
export interface CanvasSessionRelay {
  readonly label: string | null;
  readonly batches: number | null;
  readonly draws: number | null;
}

/** One failure step reported by the chrome, as this carrier keeps it. */
export interface CanvasRuntimeFailure {
  /** The step the session (or the loader) reported. */
  readonly step: string;
  /** The session's own detail text. */
  readonly detail: string;
  /** The stable marker line printed for this step. */
  readonly marker: string;
}

/** What a caller may inject (the console and the picker's document). */
export interface WebAdapterDeps {
  /** Where the marker line goes; defaults to the global console. */
  readonly console?: { error(...args: unknown[]): void };
  /**
   * The document the `OPEN` picker and the live `#cad-canvas` live in.
   *
   * Defaults to the page's `globalThis.document`; injected so the host flow is
   * exercised against a fake DOM in tests (a real `<input type="file">` cannot be
   * driven from Node).
   */
  readonly document?: Document | null;
  /**
   * The browser's `window.open`, used by `cad_open_release_page`.
   *
   * Defaults to `globalThis.open`; injected so the popup path is testable in
   * Node (where no `window` exists). Returning `null`/`undefined` means the
   * browser blocked the popup.
   */
  readonly openUrl?: (url: string, target: string, features: string) => unknown;
}

/** The browser transport [`createWebAdapter`] returns. */
export interface WebAdapter {
  /** Serve one command; rejects loudly when the session refuses or the module cannot be read. */
  invoke(command: string, args?: unknown): Promise<unknown>;
  /** The last `canvas_session_status` report, or `null`. */
  readonly lastSession: CanvasSessionRelay | null;
  /** The last `canvas_runtime_failed` report, or `null`. */
  readonly lastFailure: CanvasRuntimeFailure | null;
}
/** A non-negative safe integer, or `null` (never a rounded or coerced count). */
function canvasCount(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

/**
 * The page's `window.open`, called with its global receiver (some browsers throw
 * on a detached call). A page without `open` returns `undefined`, which the
 * caller reports as a blocked popup.
 */
function defaultOpenUrl(url: string, target: string, features: string): unknown {
  const open = (globalThis as {
    readonly open?: (url?: string, target?: string, features?: string) => unknown;
  }).open;
  if (typeof open !== 'function') return undefined;
  return open.call(globalThis, url, target, features);
}

/**
 * Open the release page in a new tab, or refuse by name.
 *
 * A popup that returns `null`/`undefined` was blocked (or there is no `window`
 * at all); that is a real failure the notice can explain, not an accepted action.
 */
function openReleasePage(deps: WebAdapterDeps): unknown {
  const open = deps.openUrl ?? defaultOpenUrl;
  let opened: unknown;
  try {
    opened = open(RELEASE_PAGE_URL, '_blank', 'noopener,noreferrer');
  } catch (error) {
    throw error instanceof Error ? error : new Error(String(error));
  }
  if (opened === null || opened === undefined) throw new Error(WEB_POPUP_BLOCKED);
  return { accepted: true };
}

/**
 * Forward one command to the session's `invoke` and unwrap its envelope.
 *
 * The session composes every word: a success yields the `value` the desktop
 * `#[tauri::command]` would return, and a refusal throws its `error` **unchanged**
 * (including the `unsupported-runtime: <name>` answer for a name this carrier does
 * not serve, which is why this module needs no name list of its own). An answer
 * that is neither shape - or a refusal with no reason at all - is a transport
 * failure, never a success.
 */
async function forward(module: WebShellModule, command: string, args: unknown): Promise<unknown> {
  const answer = parseJson(command, await module.invoke(command, commandArgs(args)), 'object') as Record<string, unknown>;
  if (answer.ok === true) return answer.value;
  if (answer.ok === false) {
    const reason = answer.error;
    if (typeof reason === 'string' && reason.length > 0) throw new Error(reason);
    throw new Error(`web-adapter: ${command}: the session refused without a reason (${JSON.stringify(answer)})`);
  }
  throw new Error(`web-adapter: ${command}: the session answer is not an {ok, value|error} envelope`);
}

/**
 * The browser transport over one wasm session module.
 *
 * See the module header for the forwarding rule and the two no-answer reports.
 */
export function createWebAdapter(source: WebShellSource, deps: WebAdapterDeps = {}): WebAdapter {
  const moduleOf: () => Promise<WebShellModule> = typeof source === 'function'
    ? source
    : async () => source;
  const log = deps.console ?? (globalThis as { readonly console?: { error(...args: unknown[]): void } }).console;
  let lastSession: CanvasSessionRelay | null = null;
  let lastFailure: CanvasRuntimeFailure | null = null;

  /** Read one JSON answer from a named export, loudly on any failure. */
  async function readJson(command: string, name: 'shell_status' | 'shell_commands' | 'shell_aliases', shape: 'object' | 'array'): Promise<unknown> {
    const module = await moduleOf();
    return parseJson(command, module[name](), shape);
  }

  return {
    async invoke(command: string, args?: unknown): Promise<unknown> {
      switch (command) {
        case WEB_STATUS_COMMAND: {
          // The session's own answer, plus the one capability this transport
          // serves ([`withTransportCapabilities`]): the session cannot open a
          // file (no DOM, no picker, no bytes), this transport can
          // ([`openThroughHost`]). Everything else — `canFit` included — stays
          // exactly what the session reported.
          return withTransportCapabilities(await readJson(command, 'shell_status', 'object') as CadStatus);
        }
        case WEB_COMMANDS_COMMAND: {
          const names = await readJson(command, 'shell_commands', 'array') as unknown[];
          return commandVocabulary(names);
        }
        case WEB_ALIASES_COMMAND:
          return readJson(command, 'shell_aliases', 'array');
        case WEB_INPUT_COMMAND: {
          // The lane sends the desktop body (`{ input: ProbeInput }`); the session
          // export takes the `ProbeInput` object itself.
          const module = await moduleOf();
          const wrapped = plainRecord(args);
          const input = wrapped !== null && 'input' in wrapped ? wrapped.input : args;
          return parseJson(command, module.probe_input(commandArgs(input)), 'object');
        }
        case WEB_COMMAND_COMMAND: {
          const module = await moduleOf();
          const name = argRecord(args).command;
          if (typeof name !== 'string' || name.length === 0) {
            throw new Error(`web-adapter: ${command}: missing command`);
          }
          // The one command the transport implements itself (see the header).
          if (name.trim().toUpperCase() === WEB_OPEN_COMMAND) {
            return openThroughHost(module, deps.document ?? globalThis.document ?? null);
          }
          return forward(module, command, args);
        }
        case WEB_SESSION_COMMAND: {
          const record = argRecord(args);
          lastSession = {
            label: typeof record.label === 'string' ? record.label : null,
            batches: canvasCount(record.batches),
            draws: canvasCount(record.draws),
          };
          return undefined;
        }
        case WEB_OPEN_RELEASE_COMMAND:
          // An action this transport performs (like `OPEN`), not a question for
          // the session: a page has no shell to hand the URL to.
          return openReleasePage(deps);
        case WEB_RECENT_FILES_COMMAND:
          // A browser cannot reopen a past file without a fresh user gesture, so
          // this carrier tracks no recents. The contract's unsupported answer is
          // returned as-is — never an empty *supported* list, and never forwarded
          // to a wasm session that owns no filesystem either.
          return {
            supported: false,
            entries: [],
            reason: `unsupported-runtime: ${WEB_RECENT_FILES_COMMAND}`
          };
        case WEB_OPEN_RECENT_COMMAND:
          // There is no recorded handle this page could reopen, so the named
          // refusal is the whole answer (no fabricated acknowledgement).
          throw new Error(`unsupported-runtime: ${WEB_OPEN_RECENT_COMMAND}`);
        case WEB_OPEN_PATH_COMMAND:
          // A page has no local filesystem path the host opener could read, so
          // the explicit-path command refuses by name — never forwarded to the
          // wasm session (which owns no filesystem) and never a fake ack.
          throw new Error(`unsupported-runtime: ${WEB_OPEN_PATH_COMMAND}`);
        case WEB_SET_RECENT_PINNED_COMMAND:
          // There is no durable recent list on a page to mark, so the named
          // refusal is the whole answer (never an ack that reload would drop).
          throw new Error(`unsupported-runtime: ${WEB_SET_RECENT_PINNED_COMMAND}`);
        case WEB_VENDOR_RECORDS_COMMAND:
        case WEB_VENDOR_APPLY_COMMAND:
        case WEB_VENDOR_STATUS_COMMAND:
          return invokeVendor(await moduleOf(), command, args);
        case 'cad_plugin_status':
        case 'cad_plugin_install':
        case 'cad_plugin_enable':
        case 'cad_plugin_uninstall':
        case 'cad_plugin_read_entry':
        case 'cad_plugin_config_read':
        case 'cad_plugin_config_write':
        case 'cad_mcp_status':
        case 'cad_mcp_start':
        case 'cad_mcp_stop':
        case 'cad_mcp_poll':
        case 'cad_mcp_respond':
          // The plugin registry and MCP bridge are the native shell's; this carrier has no
          // registry to read or mutate. The named refusal is the whole answer,
          // never an empty list or a fabricated mutation.
          throw new Error(`unsupported-runtime: ${command}`);
        case WEB_FAILURE_COMMAND: {
          const record = argRecord(args);
          const step = typeof record.step === 'string' && record.step.length > 0 ? record.step : CANVAS_STEP_UNCLASSIFIED;
          const detail = typeof record.detail === 'string' ? record.detail : String(record.detail ?? '');
          lastFailure = { step, detail, marker: `${WEB_MARKER_PREFIX}${step}` };
          log?.error?.(`${WEB_MARKER_PREFIX}${step}`, detail);
          return undefined;
        }
        default:
          // Every wire command (and the honest `unsupported-runtime: <name>` for
          // anything else) is the session's own answer.
          return forward(await moduleOf(), command, args);
      }
    },
    get lastSession(): CanvasSessionRelay | null {
      return lastSession;
    },
    get lastFailure(): CanvasRuntimeFailure | null {
      return lastFailure;
    },
  };
}



