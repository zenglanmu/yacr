// The typed push event source that replaced the `cad_status` poll (P3).
//
// The host pushes **one JSON object per event** on `cad_event` (Tauri) or through
// `cad_subscribe(cb)` (wasm). `revision` increments by one per event, so a gap is
// evidence that something was lost: the source asks for one fresh snapshot and
// keeps going. The only timer in this module is the **recovery** backoff while a
// transport is broken - there is no steady-state tick, and closing the
// subscription cancels everything.
//
// Both transports are normalised here; the chrome never sees a Tauri event or a
// wasm export. `host/invoke.ts` is the only module that imports
// `@tauri-apps/api`, and it hands this module a plain `listenJson` callback.
import { parseCadStatus } from './cad-status.ts';
import type { Invoke } from './cad-status.ts';
import { withTransportCapabilities } from '../host/transport-capabilities.ts';
import { cadEventBackoff, readEvent } from './cad-event-parse.ts';
import type { ParsedCadEvent } from './cad-event-parse.ts';
import type {
  CadEventClock,
  CadEventFrame,
  CadEventListener,
  CadEventSource,
  StatusOverlay,
  StatusReader,
  WasmEventModule,
} from './cad-event-types.ts';
import { NO_STATUS_OVERLAY } from './cad-event-types.ts';
export * from './cad-event-types.ts';
export * from './cad-event-parse.ts';

/**
 * The shared session machinery: one active transport, gap recovery, and a
 * backoff loop that only exists while the transport is broken.
 */
function createEventSource(
  open: (report: (raw: unknown, initial: boolean) => void) => Promise<() => void>,
  readStatus: StatusReader,
  clock: CadEventClock,
  overlayStatus: StatusOverlay = NO_STATUS_OVERLAY,
): CadEventSource {
  return {
    subscribe(onEvent, onError) {
      let closed = false;
      let broken = false;
      let closer: (() => void) | null = null;
      let timer: ReturnType<typeof setTimeout> | undefined;
      let failures = 0;
      let lastRevision = 0;
      let resyncing = false;
      let starting = false;

      const clearTimer = (): void => {
        if (timer !== undefined) {
          clock.clearTimeout(timer);
          timer = undefined;
        }
      };

      const teardown = (): void => {
        const active = closer;
        closer = null;
        if (active !== null) {
          try { active(); } catch { /* the transport is already gone */ }
        }
      };

      /** One frame as the chrome sees it (a status frame carries the overlay). */
      const lift = (frame: CadEventFrame): CadEventFrame =>
        frame.type === 'status-changed' ? { ...frame, status: overlayStatus(frame.status) } : frame;

      const refresh = async (): Promise<void> => {
        if (closed || broken) return;
        try {
          const status = overlayStatus(await readStatus());
          if (!closed && !broken) onEvent({ revision: lastRevision, type: 'status-changed', status });
        } catch (error) {
          fail(error);
        }
      };

      const fail = (error: unknown): void => {
        if (closed || broken) return;
        broken = true;
        teardown();
        failures += 1;
        onError(String(error));
        clearTimer();
        timer = clock.setTimeout(() => {
          timer = undefined;
          void start();
        }, cadEventBackoff(failures));
      };

      const report = (raw: unknown, initial: boolean): void => {
        if (closed) return;
        let parsed: ParsedCadEvent;
        try {
          parsed = readEvent(raw);
        } catch (error) {
          // A frame we cannot read is a transport failure, never a silent skip.
          fail(error);
          return;
        }
        if (initial) {
          // A live event may arrive while the initial snapshot is still in
          // flight (the Tauri transport attaches the listener before its one
          // `cad_status` call). Seed from the highest cursor seen: the snapshot
          // is delivered at that cursor and never resets it to a synthetic 0,
          // which would look like a gap and force an extra `cad_status` pull.
          lastRevision = Math.max(lastRevision, parsed.revision);
          if (parsed.frame !== null) onEvent({ ...lift(parsed.frame), revision: lastRevision });
          return;
        }
        if (parsed.revision !== lastRevision + 1 && !resyncing) {
          // One recovery request per gap; a burst of buffered events must not
          // fan out into a burst of `cad_status` calls.
          resyncing = true;
          void refresh().finally(() => { resyncing = false; });
        }
        // An unmodelled type still owns its revision, so the next known event
        // stays contiguous instead of looking like a second gap.
        lastRevision = parsed.revision;
        if (parsed.frame !== null) onEvent(lift(parsed.frame));
      };

      const start = async (): Promise<void> => {
        if (closed || starting) return;
        starting = true;
        broken = false;
        try {
          const active = await open(report);
          // A failure delivered while `open` was still running already scheduled
          // the retry; keeping this closer would silently cancel it.
          if (closed || broken) {
            active();
            return;
          }
          closer = active;
          failures = 0;
          clearTimer();
        } catch (error) {
          fail(error);
        } finally {
          starting = false;
        }
      };

      void start();

      return {
        get revision(): number {
          return lastRevision;
        },
        requestStatus: refresh,
        close(): void {
          closed = true;
          clearTimer();
          teardown();
        },
      };
    },
  };
}

/**
 * The native transport: Tauri `cad_event` pushes plus **one** `cad_status` call
 * for the initial snapshot. There is no timer after that snapshot.
 */
export function createTauriEventSource(
  invoke: Invoke,
  listenJson: CadEventListener,
  deps: { readonly clock?: CadEventClock } = {},
): CadEventSource {
  return createEventSource(async report => {
    let stopped = false;
    const unlisten = await listenJson(raw => {
      if (!stopped) report(raw, false);
    });
    try {
      const status = parseCadStatus(await invoke('cad_status'));
      if (!stopped) report({ revision: 0, type: 'status-changed', status }, true);
    } catch (error) {
      stopped = true;
      try { unlisten(); } catch { /* already unlistened */ }
      throw error;
    }
    return () => {
      stopped = true;
      try { unlisten(); } catch { /* already unlistened */ }
    };
  }, async () => parseCadStatus(await invoke('cad_status')), deps.clock ?? globalThis);
}

/**
 * The wasm transport: `cad_subscribe(cb)` returns the initial `status-changed`
 * frame and forwards every later frame to `cb`; `cad_unsubscribe()` stops it.
 *
 * Every status it produces - the initial frame, each live frame and the
 * `shell_status` recovery read - goes through
 * [`withTransportCapabilities`], because the page owns the DOM file picker the
 * session honestly says it cannot serve (`canOpen: false`). Nothing else is
 * lifted. The native transport above overlays nothing: a native host reports its
 * own real `canOpen`.
 */
export function createWasmEventSource(
  module: WasmEventModule | (() => Promise<WasmEventModule>),
  deps: { readonly clock?: CadEventClock } = {},
): CadEventSource {
  const load: () => Promise<WasmEventModule> = typeof module === 'function'
    ? module
    : async () => module;
  let current: WasmEventModule | null = null;
  return createEventSource(async report => {
    const loaded = await load();
    current = loaded;
    if (typeof loaded.cad_subscribe !== 'function') {
      throw new Error('cad-events: the canvas module has no cad_subscribe export');
    }
    let stopped = false;
    const initial = loaded.cad_subscribe(raw => {
      if (!stopped) report(raw, false);
    });
    if (typeof initial !== 'string') {
      stopped = true;
      try { loaded.cad_unsubscribe?.(); } catch { /* already unsubscribed */ }
      throw new Error('cad-events: cad_subscribe returned no initial status frame');
    }
    report(initial, true);
    return () => {
      stopped = true;
      try { loaded.cad_unsubscribe?.(); } catch { /* already unsubscribed */ }
    };
  }, async () => {
    const loaded = current ?? await load();
    if (typeof loaded.shell_status !== 'function') {
      throw new Error('cad-events: the canvas module has no shell_status export');
    }
    const raw: unknown = loaded.shell_status();
    // The wasm export answers the session's own status JSON string (the adapter
    // parses exactly the same string); an object is accepted for test doubles.
    return parseCadStatus(typeof raw === 'string' ? JSON.parse(raw) : raw);
  }, deps.clock ?? globalThis, withTransportCapabilities);
}
