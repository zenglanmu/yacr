// The typed push-event contract shared by the parser and the transports.
import type { CadPopup, CadStatus, CadViewOrientation } from './cad-status.ts';

/** The first retry delay of a broken transport (`500 ms * 2^n`). */
export const CAD_EVENT_BACKOFF_BASE_MS = 500;

/** The retry-delay ceiling; a broken transport never backs off beyond this. */
export const CAD_EVENT_BACKOFF_CAP_MS = 4000;

/** The Tauri event name carrying one frame (`host/invoke.ts` listens on it). */
export const CAD_EVENT_NAME = 'cad_event';

/**
 * One normalised host event.
 *
 * `revision` is the host's own cursor, not a local counter: it is what the gap
 * check compares against.
 */
export type CadEventFrame =
  | { readonly revision: number; readonly type: 'status-changed'; readonly status: CadStatus }
  | { readonly revision: number; readonly type: 'cursor-changed'; readonly cursorWorld: [number, number, number] | null; readonly frameCount: number; readonly view: CadViewOrientation | null }
  | { readonly revision: number; readonly type: 'command-admitted'; readonly command: string }
  | { readonly revision: number; readonly type: 'command-rejected'; readonly command: string; readonly code: string }
  | { readonly revision: number; readonly type: 'selection-changed'; readonly count: number; readonly empty: boolean }
  | { readonly revision: number; readonly type: 'tool-step'; readonly tool: string; readonly step: number }
  | { readonly revision: number; readonly type: 'document-opened'; readonly label: string }
  | { readonly revision: number; readonly type: 'document-closed' }
  | { readonly revision: number; readonly type: 'error-raised'; readonly error: string }
  | { readonly revision: number; readonly type: 'popup-changed'; readonly popup: CadPopup | null }
  | { readonly revision: number; readonly type: 'vendor-pending'; readonly token: number; readonly generation: number; readonly entities: number }
  | { readonly revision: number; readonly type: 'vendor-settled'; readonly token: number; readonly applied: number; readonly diagnostics: readonly string[] }
  | { readonly revision: number; readonly type: 'events-dropped'; readonly count: number };

/**
 * One live subscription.
 *
 * `revision` is the last host revision the source accepted (also advanced by an
 * unmodelled event type). `requestStatus()` resolves the host's current snapshot
 * **once** - the gap recovery path - and `close()` cancels the transport and any
 * pending retry timer.
 */
export interface CadSubscription {
  readonly revision: number;
  requestStatus(): Promise<void>;
  close(): void;
}

/** A transport-neutral event source (Tauri or wasm, chosen at the invoke seam). */
export interface CadEventSource {
  /**
   * Start listening and deliver the initial snapshot through `onEvent`.
   *
   * The returned subscription is live immediately; the first snapshot arrives
   * asynchronously. `onError` receives a transport failure (the source then
   * resubscribes on its own with backoff until `close()`).
   */
  subscribe(onEvent: (frame: CadEventFrame) => void, onError: (error: string) => void): CadSubscription;
}

/** The clock a recovery backoff schedules on (global, or a test double). */
export interface CadEventClock {
  setTimeout(callback: () => void, delay: number): ReturnType<typeof setTimeout>;
  clearTimeout(handle?: ReturnType<typeof setTimeout>): void;
}

/** The Tauri listener seam: one JSON string per event; resolves to its unlisten. */
export type CadEventListener = (handler: (json: string) => void) => Promise<() => void>;

/** The one module export pair the wasm source calls (all optional for older artifacts). */
export interface WasmEventModule {
  cad_subscribe?(callback: (json: string) => void): unknown;
  cad_unsubscribe?(): unknown;
  shell_status?(): string;
}

/** The current snapshot reader both transports implement. */
export type StatusReader = () => Promise<CadStatus>;

/**
 * How one transport presents the host's status.
 *
 * A native host answers for itself and overlays nothing; the page carrier adds
 * the capability only it serves (`host/transport-capabilities.ts`). Applied to
 * the initial frame, every live frame and the recovery read alike, so a pushed
 * frame can never undo the overlay.
 */
export type StatusOverlay = (status: CadStatus) => CadStatus;

/** The native (or any honest) transport: the status is the host's own answer. */
export const NO_STATUS_OVERLAY: StatusOverlay = status => status;
