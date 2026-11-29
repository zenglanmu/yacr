/*
 * Carrier plumbing for the wasm CAD shell (`surfaceMode: dom-canvas`).
 *
 * `main.js` keeps the page entry point, the wasm calls it makes directly and the
 * font package. This module owns the bookkeeping both carriers share: the worker
 * bridge, the isolation probe, the page's carrier/ready state and the status and
 * document reporting. Keeping it here means the isolated and main-thread branches
 * cannot diverge in what they print or when input is accepted; nothing here holds
 * geometry, a scene or a camera.
 *
 * `configureSession()` is called once by `main.js` with the DOM elements and the
 * wasm exports the reporting prints through.
 */

/**
 * How long the worker may take to answer the capability probe. It instantiates a
 * ~10 MB wasm module first, so this is generous; a timeout means "cannot prove
 * isolation", which falls back to the main-thread carrier with that reason.
 */
const CAPABILITY_TIMEOUT_MS = 15000;

/** Live session is required by every navigation export. */
let ready = false;
/** A resize request already scheduled for the next animation frame. */
let resizePending = false;
/**
 * The carrier actually in use: `{kind: 'worker', bridge}` or
 * `{kind: 'main-thread', reason}`. `null` until `boot()` has decided.
 */
let carrier = null;
/** DOM elements + wasm exports the reporting helpers use; set once by `main.js`. */
let deps = null;

/** Install the DOM/wasm hooks the reporting helpers print through (once). */
export function configureSession(hooks) {
  deps = hooks;
}

/** Record whether a live session is open; the page's input gates read it. */
export function setReady(value) {
  ready = value;
}

/** Whether a live session is open. */
export function isReady() {
  return ready;
}

/** Record the carrier `boot()` chose. */
export function setCarrier(value) {
  carrier = value;
}

/** The bridge of the carrier in use, or `null` before `boot()` decided. */
export function carrierBridge() {
  return carrier === null ? null : carrier.bridge;
}

export function devicePixelRatio() {
  const ratio = window.devicePixelRatio;
  return Number.isFinite(ratio) && ratio > 0 ? ratio : 1;
}

/** The canvas CSS size; a zero-sized element is reported as 1 px, not 0. */
export function cssSize() {
  const rect = deps.canvas.getBoundingClientRect();
  return { w: Math.max(rect.width, 1), h: Math.max(rect.height, 1) };
}

/** Canvas-local CSS position of a pointer/mouse event. */
export function localPoint(event) {
  const rect = deps.canvas.getBoundingClientRect();
  return { x: event.clientX - rect.left, y: event.clientY - rect.top };
}
/** Show which file the wasm session has open (`status.label`, or `-`). */
function showLabel(label) {
  deps.fileName.textContent = typeof label === 'string' && label !== '' ? label : 'no file open';
}
/** Whether the isolated (Worker) carrier is in use. */
export function isIsolated() {
  return carrier !== null && carrier.kind === 'worker';
}
/**
 * The isolation actually used, as it appears on the status line.
 *
 * `worker` only when a Worker really renders this canvas. Every fallback keeps its
 * measured reason, so `isolation=main-thread (no WebGL2 in worker)` on WebKitGTK can
 * never be misread as an unexplained choice.
 */
export function isolationText() {
  if (carrier === null) {
    return 'isolation=pending (probing worker WebGL2)';
  }
  if (carrier.kind === 'worker') {
    return 'isolation=worker';
  }
  return `isolation=main-thread (${carrier.reason})`;
}
// ---------------------------------------------------------------------------
// Worker bridge
// ---------------------------------------------------------------------------

/**
 * Request/reply channel to the module Worker that owns the isolated session.
 *
 * Keep-alive is the caller's business (`dispose()` terminates the worker, which
 * ends its session and frees its canvas).
 */
class WorkerBridge {
  constructor(worker) {
    this.worker = worker;
    this.pending = new Map();
    this.nextId = 1;
    worker.addEventListener('message', (event) => {
      const message = event.data;
      if (!message || typeof message.id !== 'number') {
        return;
      }
      const entry = this.pending.get(message.id);
      if (!entry) {
        return;
      }
      this.pending.delete(message.id);
      if (message.ok) {
        entry.resolve(message);
      } else {
        entry.reject(new Error(message.error ?? 'worker command failed'));
      }
    });
    worker.addEventListener('error', (event) => {
      // A module that fails to load (404, syntax error, CSP) fires here and never
      // answers, so every waiter must fail instead of hanging.
      this.failAll(`worker error: ${event.message ?? 'unknown'}`);
    });
  }

  /** Reject every in-flight request (worker gone or unusable). */
  failAll(reason) {
    const entries = [...this.pending.values()];
    this.pending.clear();
    for (const entry of entries) {
      entry.reject(new Error(reason));
    }
  }

  /** Send one command, optionally transferring buffers, and await its reply. */
  call(message, transfer = []) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      try {
        this.worker.postMessage({ ...message, id }, transfer);
      } catch (error) {
        this.pending.delete(id);
        reject(error);
      }
    });
  }

  /** End the worker session (its wasm instance and canvas go with it). */
  dispose() {
    this.failAll('worker session disposed');
    this.worker.terminate();
  }
}

/** Reject if `promise` does not settle within `ms` (never leaves a listener behind). */
function withTimeout(promise, ms) {
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(
      () => reject(new Error(`timed out after ${ms} ms`)),
      ms,
    );
    promise.then(
      (value) => {
        window.clearTimeout(timer);
        resolve(value);
      },
      (error) => {
        window.clearTimeout(timer);
        reject(error);
      },
    );
  });
}

/**
 * Ask a fresh Worker whether it can render at all, and keep it if it can.
 *
 * Returns `{bridge}` on success or `{reason}` when the page must stay on the main
 * thread. The probe is the measured discriminator (`OffscreenCanvas.getContext(
 * 'webgl2')` **inside the Worker**), not a feature sniff: both engines expose
 * `OffscreenCanvas` and `transferControlToOffscreen`.
 */
export async function probeWorkerIsolation() {
  if (typeof deps.canvas.transferControlToOffscreen !== 'function') {
    return { reason: 'transferControlToOffscreen unavailable' };
  }
  let worker;
  try {
    worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
  } catch (error) {
    return { reason: `worker could not be created: ${String(error)}` };
  }
  const bridge = new WorkerBridge(worker);
  try {
    const reply = await withTimeout(
      bridge.call({ type: 'capability' }),
      CAPABILITY_TIMEOUT_MS,
    );
    const report = JSON.parse(reply.capability ?? 'null');
    if (report !== null && report.ok === true && report.isolation === 'worker') {
      // The worker owns the viewer session, which has no CadSession and therefore
      // no font install. The worker names that refusal; keep it visible instead of
      // letting this page imply the package was loaded there.
      if (typeof reply.fontPackage === 'string') {
        globalThis.__YACR_FONT_PACKAGE_ERROR__ = reply.fontPackage;
      }
      return { bridge };
    }
    const reason =
      report !== null && typeof report.reason === 'string'
        ? report.reason
        : 'worker reported no WebGL2 context';
    bridge.dispose();
    return { reason };
  } catch (error) {
    bridge.dispose();
    return { reason: `worker capability probe failed: ${String(error)}` };
  }
}

// ---------------------------------------------------------------------------
// Status reporting
// ---------------------------------------------------------------------------

/** Print one status object (or one rejection) on the status line. */
export function report(label, json) {
  let parsed;
  try {
    parsed = JSON.parse(json);
  } catch (error) {
    deps.statusLine.textContent = `${label}: unreadable status (${String(error)}): ${json}`;
    return;
  }
  if (parsed.label) {
    showLabel(parsed.label);
  }
  const parts = [
    `${label}: ${parsed.ok ? 'ok' : 'FAILED'}`,
    `file=${parsed.label ?? '-'}`,
    `bytes=${parsed.bytes ?? 0}`,
    `backend=${parsed.backend ?? '-'}`,
    `format=${parsed.format ?? '-'}`,
    // What the wasm session itself reports it draws into (`html-canvas` |
    // `offscreen-canvas`); `isolation` is printed once, from `isolationText()`, so
    // a session status can never restate it with a different value.
    `target=${parsed.target ?? '-'}`,
    `physical=${Array.isArray(parsed.physical) ? parsed.physical.join('x') : '-'}`,
    `batches=${parsed.batches}`,
    `draws=${parsed.draws}`,
    `presented=${parsed.presented}`,
    isolationText(),
  ];
  if (!parsed.ok) {
    parts.push(`step=${parsed.step ?? '-'}`);
    if (parsed.marker) {
      parts.push(`marker=${parsed.marker}`);
    }
    if (parsed.error) {
      parts.push(`error=${parsed.error}`);
    }
  }
  deps.statusLine.textContent = parts.join('  ');
}

/** Run one synchronous wasm export (main-thread carrier). */
function runLocal(label, action) {
  try {
    report(label, action());
  } catch (error) {
    // The wasm exports reject with the message that names the failing step.
    deps.statusLine.textContent = `${label} failed: ${String(error)}`;
  }
}

/** Run one command on the isolated carrier's worker. */
async function runWorker(label, message, transfer = []) {
  try {
    const reply = await carrier.bridge.call(message, transfer);
    report(label, reply.status);
  } catch (error) {
    deps.statusLine.textContent = `${label} failed: ${String(error)}  ${isolationText()}`;
  }
}

/**
 * Route one command to whichever carrier owns the session.
 *
 * `localAction` runs the wasm export on this thread; `message` is the equivalent
 * worker command. Both reach the same Rust session implementation, so the two
 * branches cannot diverge in behaviour — only in where they run.
 */
export function command(label, localAction, message) {
  if (isIsolated()) {
    return runWorker(label, message);
  }
  runLocal(label, localAction);
  return Promise.resolve();
}

/** The `document()` object from whichever carrier owns the session. */
export async function documentJson() {
  if (isIsolated()) {
    const reply = await carrier.bridge.call({ type: 'document' });
    return JSON.parse(reply.document);
  }
  return JSON.parse(deps.cadDocument());
}

/** The measured import duration from whichever carrier owns the session. */
export async function lastImportMsFromCarrier() {
  if (isIsolated()) {
    const reply = await carrier.bridge.call({ type: 'lastImportMs' });
    return reply.importMs;
  }
  return deps.lastImportMs();
}

/**
 * The evidence line for one document: the file the session actually holds, its
 * source size, and the measured import duration / wasm heap.
 *
 * `wasm_heap_bytes` is the module's own linear memory, **not** process RSS, and
 * `import_ms` is one measurement of the last open — neither is a performance
 * claim. On the isolated carrier it is the Worker's heap and the Worker's
 * measurement, because the Worker owns the session.
 */
export async function documentSummary() {
  try {
    const doc = await documentJson();
    const heap =
      typeof doc.wasm_heap_bytes === 'number' ? `${doc.wasm_heap_bytes} B` : 'unavailable';
    const importMs =
      typeof doc.import_ms === 'number' && doc.import_ms >= 0 ? `${doc.import_ms} ms` : 'not measured';
    return [
      `document=${doc.ok ? 'ok' : 'none'}`,
      `label=${doc.label ?? '-'}`,
      `bytes=${doc.bytes}`,
      `batches=${doc.batches}`,
      `wasm_heap=${heap}`,
      `import_ms=${importMs}`,
      isolationText(),
    ].join('  ');
  } catch (error) {
    return `document: unreadable (${String(error)})`;
  }
}

/** Whether the session currently holds a file (`document().label`). */
export async function sessionIsOpen() {
  try {
    return (await documentJson()).label !== null;
  } catch (error) {
    return false;
  }
}

/** Print the status line plus the document line (one evidence block per action). */
export async function reportWithDocument(line) {
  deps.statusLine.textContent = `${line}\n${await documentSummary()}`;
}

export function scheduleResize() {
  if (resizePending) {
    return;
  }
  resizePending = true;
  window.requestAnimationFrame(() => {
    resizePending = false;
    if (!ready) {
      return;
    }
    const size = cssSize();
    void command(
      'resize',
      () => deps.resize(size.w, size.h, devicePixelRatio()),
      { type: 'resize', cssW: size.w, cssH: size.h, dpr: devicePixelRatio() },
    );
  });
}
