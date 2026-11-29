// Loading the dom-canvas wasm session: the served artifact names, the public
// bootstrap module the loader injects, and the single-flight loader itself.
// The long rationale lives in canvas-host.ts (this module's consumer).

/** The single canvas the wasm session presents on (ADR 0024 D3). */
export const CANVAS_ID = 'cad-canvas';

/** The dist-root directory both generated artifact sets are served from. */
export const CANVAS_BASE = '/canvas/';

/** The wasm-bindgen ES module: the session itself (also used by `apps/app-web/web`). */
export const CANVAS_MODULE_FILE = 'app_web.js';

/**
 * The bootstrap **module** this loader injects.
 *
 * Generated into `public/canvas/` by `scripts/build-canvas-wasm.sh`; because it
 * lives under `public/`, neither the dev server nor the bundler rewrites its
 * imports (see the file header).
 */
export const CANVAS_BOOTSTRAP_FILE = 'bootstrap.js';

/** The one wasm binary the bootstrap initialises from. */
export const CANVAS_WASM_FILE = 'app_web_bg.wasm';

/** The global the bootstrap publishes `{ ready, ...module }` on. */
export const CANVAS_GLOBAL = '__YACR_CANVAS_MODULE__';

declare global {
  /** The `{ ready, ...module }` object the canvas bootstrap publishes. */
  var __YACR_CANVAS_MODULE__: unknown;
}

/**
 * Failure steps **this module** classifies, for the cases where the wasm session
 * never got far enough to report one of its own.
 *
 * Deliberately *not* reusing the wasm status vocabulary: `webgl2`, `surface`,
 * `import`, ... are the session's words, and a host maps them to its own refusal
 * (`webgl2` -> stable marker `yacr: unsupported-runtime: webgl2`, exit code 6).
 * These three names describe failures that happen outside the session, and the
 * `-` prefix keeps them from ever colliding with a session step.
 */
export const CANVAS_STEP_MODULE = 'ui-module-load';
export const CANVAS_STEP_CALL = 'ui-export-threw';
export const CANVAS_STEP_UNREADABLE = 'ui-status-unreadable';

/** A failure status that carries no step of its own. */
export const CANVAS_STEP_UNCLASSIFIED = 'unclassified';

/**
 * The exports every wasm session module must provide for this transport.
 *
 * `frame` is here because the page carrier's loop is the **host's** (see
 * `cad/frame-loop.ts`): nothing inside wasm starts a timer, so a session whose
 * frame step cannot be called could never repaint and must be refused at load
 * time rather than after a blank canvas.
 */
export const CANVAS_EXPORTS = ['start', 'resize', 'frame'];

/**
 * The session's call surface, after validation. Every call answers with the
 * session's own status JSON (a string); a rejection is a transport failure.
 *
 * `frame()` answers a *frame* line (`{ok, presented, frames, waited, ticks,
 * canvasFrames}`), not a status: it is driven by `cad/frame-loop.ts` and is not a
 * status source here.
 */
export interface CanvasModule {
  readonly ready?: unknown;
  start(canvasId: string, width: number, height: number, dpr: number): unknown;
  /**
   * Start with **no document** (the production page carrier's start page).
   *
   * Optional for an older artifact: [`createCanvasTransport`] falls back to
   * `start` when it is absent. The current bundle always serves it, so the React
   * chrome does not auto-open the synthetic fixture that `start` keeps for the
   * standalone smoke harness.
   */
  start_empty?(canvasId: string, width: number, height: number, dpr: number): unknown;
  resize(width: number, height: number, dpr: number): unknown;
  frame(): unknown;
}

/** The page global the loader runs against (`globalThis` in a host). */
export interface CanvasEnv {
  readonly document?: Document;
  readonly location?: { readonly origin?: string; readonly href?: string };
  readonly fetch?: typeof fetch;
  readonly __YACR_CANVAS_MODULE__?: unknown;
}

/** One classified failure: everything the host needs for its refusal line. */
export interface CanvasFailure {
  /** The session's step, or one of this module's `ui-*` steps. */
  readonly step: string;
  /** The session's own `error`, or the raw status text. Never invented copy. */
  readonly detail: string;
  /** The stable marker the status carried (`yacr: unsupported-runtime: …`). */
  readonly marker: string | null;
  /** Which export the call failed on, when the failure came from a call. */
  readonly at?: string;
}

/**
 * The served directory both artifact sets live in.
 *
 * Accepts a directory (`/canvas/`, `/canvas`, an absolute URL ending in a slash)
 * or a URL naming one of the files themselves (`…/bootstrap.js`), so a
 * caller may pass either what it configured or what it resolved. Anything else is
 * not a base: the default is used rather than a broken specifier.
 */
export function canvasBaseDir(base: unknown = CANVAS_BASE): string {
  const value = typeof base === 'string' && base.length > 0 ? base : CANVAS_BASE;
  if (value.endsWith('/')) return value;
  // A trailing file name is dropped; a bare directory gets its slash.
  return /\.[a-z0-9]+$/i.test(value) ? value.slice(0, value.lastIndexOf('/') + 1) : `${value}/`;
}

/** The bootstrap-module URL this loader injects. */
export function canvasScriptUrl(base: unknown = CANVAS_BASE): string {
  return `${canvasBaseDir(base)}${CANVAS_BOOTSTRAP_FILE}`;
}

/** The wasm binary the bootstrap names explicitly (also used in failure text). */
export function canvasWasmUrl(base: unknown = CANVAS_BASE): string {
  return `${canvasBaseDir(base)}${CANVAS_WASM_FILE}`;
}

/** The bootstrap URL, by its historical name (`App.tsx` passes it to the loader). */
export function canvasModuleUrl(base: unknown = CANVAS_BASE): string {
  return canvasScriptUrl(base);
}

/**
 * Diagnostic suffix for a failed load: page origin/href plus the plain-`fetch`
 * outcome for the same URL.
 *
 * Kept from the first version of this loader, where it turned an opaque WebKit
 * "Importing a module script failed." into
 * `[origin=… href=… fetch=200 text/javascript]` — the evidence that identified
 * the Vite `?import` rewrite as the cause. A script `error` event is just as
 * opaque, so the same probe is attached to it.
 */
async function assetProbe(env: CanvasEnv, url: string): Promise<string> {
  const where = `origin=${env.location?.origin ?? '?'} href=${env.location?.href ?? '?'}`;
  if (typeof env.fetch !== 'function') return ` [${where} fetch=unavailable]`;
  try {
    const response = await env.fetch(url, { cache: 'no-store' });
    const type = response.headers?.get?.('content-type') ?? '?';
    return ` [${where} fetch=${response.status} ${type}]`;
  } catch (error) {
    return ` [${where} fetch-threw=${String(error)}]`;
  }
}

/**
 * Inject one `<script type="module">` and resolve once its module graph has run.
 *
 * `type="module"` is what the bootstrap is; the `load` event fires after the
 * bootstrap's top-level code has executed (so the global it publishes is there,
 * though its wasm may still be initialising behind `ready`). A fetch, parse or
 * evaluation failure fires `error`.
 */
function injectModuleScript(env: CanvasEnv, url: string): Promise<HTMLScriptElement> {
  return new Promise((resolve, reject) => {
    const doc = env.document;
    if (!doc || typeof doc.createElement !== 'function') {
      reject(new Error(`script ${url} failed: no document`));
      return;
    }
    const script = doc.createElement('script');
    script.type = 'module';
    script.src = url;
    // Dynamically created scripts default to `async`; insertion order does not
    // matter for a single tag, but a deterministic load does.
    script.async = false;
    script.addEventListener('load', () => resolve(script));
    script.addEventListener('error', () => {
      script.remove?.();
      reject(new Error(`script ${url} failed: error event`));
    });
    const parent = doc.head ?? doc.body ?? doc.documentElement;
    parent.appendChild(script);
  });
}

/**
 * Load the wasm session bootstrap once per environment.
 *
 * One `<script>` tag, one wasm fetch, one init: the promise is cached per `env`
 * (the page's global), so a second caller - a remount, a second effect run - waits
 * on the first attempt instead of appending a second tag.
 */
const bootstrapByEnv = new WeakMap<object, Promise<CanvasModule>>();

/**
 * Load the bootstrap module, await the session's init, and check the exports.
 *
 * `target` is the served directory, or the bootstrap URL [`canvasModuleUrl`]
 * returns. The bootstrap itself names the wasm binary (`app_web_bg.wasm` next to
 * it) and publishes `{ ready, ...module }`; `ready` is awaited so an init
 * rejection is reported here instead of surfacing later as a random export throw.
 *
 * Failures name the URL and the failing step (`script … failed` when the tag
 * cannot load, `init … failed` when the wasm cannot be instantiated) and carry the
 * origin/fetch probe, so the host's refusal line is actionable.
 */
export function loadCanvasModule(target: unknown = CANVAS_BASE, env: CanvasEnv = globalThis): Promise<CanvasModule> {
  let pending = bootstrapByEnv.get(env);
  if (pending === undefined) {
    // Single-flight while in flight, but a **failed** bootstrap is not cached: a
    // transient script fetch or wasm instantiation error on a cold load would
    // otherwise poison every later caller for the life of the page (the shell
    // vocabulary then never loads and every command reports "not supported").
    // The next caller simply starts a fresh attempt.
    pending = bootstrap(env, target).catch(error => {
      bootstrapByEnv.delete(env);
      throw error;
    });
    bootstrapByEnv.set(env, pending);
  }
  return pending;
}

async function bootstrap(env: CanvasEnv, target: unknown): Promise<CanvasModule> {
  const script = canvasScriptUrl(target);
  const wasm = canvasWasmUrl(target);
  try {
    await injectModuleScript(env, script);
  } catch (error) {
    const probe = await assetProbe(env, script);
    throw new Error(`${(error as Error).message}${probe}`, { cause: error });
  }
  const loaded = env[CANVAS_GLOBAL];
  if (!loaded || typeof loaded !== 'object') {
    const probe = await assetProbe(env, script);
    throw new Error(`script ${script} failed: no ${CANVAS_GLOBAL} after load${probe}`);
  }
  const module = loaded as Record<string, unknown>;
  if (module.ready === undefined) {
    const probe = await assetProbe(env, script);
    throw new Error(`script ${script} failed: ${CANVAS_GLOBAL}.ready is missing${probe}`);
  }
  try {
    await module.ready;
  } catch (error) {
    const failure = (error ?? {}) as { readonly name?: unknown; readonly message?: unknown };
    const name = typeof failure.name === 'string' && failure.name ? failure.name : 'Error';
    const message = typeof failure.message === 'string' && failure.message ? failure.message : String(error);
    const probe = await assetProbe(env, wasm);
    throw new Error(`init ${wasm} failed: ${name}: ${message}${probe}`, { cause: error });
  }
  // The bootstrap spreads the wasm-bindgen module namespace next to `ready`, so the
  // transport's `module.start(...)` contract is met by this object. A half-working
  // artifact is rejected here instead of failing later on a random call.
  for (const name of CANVAS_EXPORTS) {
    if (typeof module[name] !== 'function') {
      throw new Error(`canvas module ${script}: missing export ${name}`);
    }
  }
  // Every export this transport calls was just checked to be a function; the rest
  // of the namespace is forwarded untouched.
  return loaded as CanvasModule;
}
