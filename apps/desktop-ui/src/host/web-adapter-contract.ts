// The browser transport's contract: the session module's call surface, the
// command names this carrier serves, and the stable refusal strings.

/** The session exports this transport calls, after validation. */
export interface WebShellModule {
  /** The wasm session's init promise (published by the bootstrap). */
  readonly ready?: unknown;
  /** JSON `cad_status` snapshot (already `camelCase`, carrier fields included). */
  shell_status(): string;
  /** JSON array of command names this carrier can execute. */
  shell_commands(): string;
  /** JSON array of `{alias, command}` rows this carrier resolves. */
  shell_aliases(): string;
  /**
   * The one wire entry: serve a Tauri command name in-process.
   *
   * Answers the `{"ok":true,"value":…}` / `{"ok":false,"error":…}` envelope as a
   * JSON string (`apps/app-web/src/direct.rs`). The name set is the desktop's, so
   * this transport needs no table of its own.
   */
  invoke(name: string, argsJson: string): unknown;
  /**
   * Feed one wire pointer input (the desktop `probe_input` body: the `ProbeInput`
   * object itself, not an envelope).
   *
   * Answers a JSON ack; a *refusal* is an answer (`accepted: false` with a stable
   * reason), and only a malformed argument object throws.
   */
  probe_input(argsJson: string): unknown;
  /**
   * Open caller-supplied DWG bytes, replacing the session's document.
   *
   * Not part of the wire command set: this is the canvas transport's own open
   * (the `OPEN` command is served here, on top of it). Absent on a module that
   * never got that far, which is why it is optional and checked per call.
   */
  open_bytes?(canvasId: string, label: string, cssW: number, cssH: number, dpr: number, bytes: Uint8Array): unknown;
  /**
   * Push-status event bridge (P3). `cad_subscribe(cb)` returns the initial
   * `status-changed` frame as JSON and forwards every later frame to `cb`;
   * `cad_unsubscribe()` stops it. Optional because an older artifact has none -
   * the event source then reports the missing export instead of faking events.
   */
  cad_subscribe?(callback: (json: string) => void): unknown;
  cad_unsubscribe?(): unknown;

  // -- the vendor pass (see `vendor/vendor-pass.ts`) -------------------------
  //
  // `token`/`generation` are `u64` on the session side, and wasm-bindgen maps a
  // `u64` parameter to a JS `bigint` (the WebAssembly `i64` rule). The wire
  // events carry plain numbers, so the transport converts at this boundary
  // (`passNumber`); a module that never got that far simply has no export and
  // is refused by name.

  /** The ABI v1 records frame (`Uint8Array`/`ArrayBuffer`), or a `vendor.*` rejection. */
  vendor_records?(token: number | bigint): unknown;
  /** Settle one pass; answers the JSON `VendorAck`, or a `vendor.*` rejection. */
  vendor_apply?(
    token: number | bigint,
    generation: number | bigint,
    payload: string,
    semantics?: string,
    spatial?: string,
  ): unknown;
  /** The active pass descriptor as JSON (`{token, generation, entities}`, nulls allowed). */
  vendor_status?(): unknown;
}

/** The page global the bootstrap publishes the module on. */
export interface WebModuleEnv {
  readonly __YACR_CANVAS_MODULE__?: unknown;
}

/** The export names, in the order a missing one is reported. */
export const WEB_SHELL_EXPORTS: readonly string[] = [
  'shell_status', 'shell_commands', 'shell_aliases', 'invoke', 'probe_input',
];

/** The command names this transport serves, spelled as the chrome sends them. */
export const WEB_STATUS_COMMAND = 'cad_status';
export const WEB_COMMANDS_COMMAND = 'cad_commands';
export const WEB_ALIASES_COMMAND = 'cad_command_aliases';
export const WEB_COMMAND_COMMAND = 'cad_command';
/** One wire pointer input; the session's own `probe_input` export answers it. */
export const WEB_INPUT_COMMAND = 'probe_input';
/** A report the chrome sends; this carrier has nobody to relay it to. */
export const WEB_SESSION_COMMAND = 'canvas_session_status';
/** A failure report the chrome sends; printed and remembered, never answered. */
export const WEB_FAILURE_COMMAND = 'canvas_runtime_failed';

/**
 * Open the download page: an action the **transport** performs.
 *
 * A page has no shell to hand the URL to, so the browser transport opens a new
 * tab itself (`window.open`). Like `OPEN`, this is not a fabricated CAD answer:
 * the command asks the carrier to perform an action, and a blocked popup is a
 * named refusal (`update.popup_blocked: …`), never a silent success.
 */
export const WEB_OPEN_RELEASE_COMMAND = 'cad_open_release_page';

/**
 * The recent-drawings commands.
 *
 * They are **host file capabilities**: a page cannot reopen a past file without
 * a new user gesture (no persistent handle, no grant), so this carrier tracks no
 * recents. `cad_recent_files` therefore answers the contract's explicit
 * unsupported shape (never an empty *supported* list, which would read as
 * "nothing was ever opened") while `cad_open_recent`, `cad_open_path` and
 * `cad_set_recent_pinned` refuse by name — there is no durable list to open
 * from or mark, and no local path a page could hand to the host opener. None is
 * forwarded to the wasm session, which owns no filesystem either.
 */
export const WEB_RECENT_FILES_COMMAND = 'cad_recent_files';
export const WEB_OPEN_RECENT_COMMAND = 'cad_open_recent';
export const WEB_OPEN_PATH_COMMAND = 'cad_open_path';
export const WEB_SET_RECENT_PINNED_COMMAND = 'cad_set_recent_pinned';

/**
 * The three vendor-pass commands (`vendor/vendor-pass.ts`).
 *
 * The carrier-neutral state machine is `cad_ui_core::session::vendor`; on this
 * carrier the wasm session owns it (`apps/app-web/src/vendor.rs`), so the adapter
 * forwards to the session's exports instead of a Tauri command. The names are
 * identical to the native hosts' `#[tauri::command]`s, which is what lets one
 * chrome run the same pass on every carrier.
 */
export const WEB_VENDOR_RECORDS_COMMAND = 'cad_vendor_records';
export const WEB_VENDOR_APPLY_COMMAND = 'cad_vendor_apply';
export const WEB_VENDOR_STATUS_COMMAND = 'cad_vendor_status';

/**
 * The shell plugin-registry commands.
 *
 * The registry belongs to the **native shell** (it owns the config directory
 * and the installed files), so a page carrier has nothing to forward them to.
 * They are refused by name below, never answered with an empty plugin list that
 * would look like "no plugins installed".
 */
export const WEB_PLUGIN_COMMANDS: readonly string[] = [
  'cad_plugin_status',
  'cad_plugin_install',
  'cad_plugin_enable',
  'cad_plugin_uninstall',
  'cad_plugin_read_entry',
  'cad_plugin_config_read',
  'cad_plugin_config_write',
  // The local MCP bridge is also native-shell state (loopback listener).
  'cad_mcp_status',
  'cad_mcp_start',
  'cad_mcp_stop',
  'cad_mcp_poll',
  'cad_mcp_respond',
];

/**
 * The command the **transport** implements, on top of the wasm session's own
 * vocabulary.
 *
 * Opening needs a DOM file picker and the file's bytes, neither of which a wasm
 * session can produce; the session's `open_bytes` then does the import. So `OPEN`
 * is advertised by this adapter (and `cad_status.canOpen` is lifted here) while
 * the session keeps reporting `canOpen: false`, which is the truth about the
 * session.
 */
export const WEB_OPEN_COMMAND = 'OPEN';

/** The host-implemented commands added to the session's vocabulary, in order. */
export const WEB_HOST_COMMANDS: readonly string[] = [WEB_OPEN_COMMAND];

/**
 * The file extensions this carrier's picker advertises, and the gate it applies
 * to the selected file.
 *
 * The browser bundle is compiled with **only** the DWG/DXF connector tail: the
 * `app-web` → `cad-app` edge is `default-features = false` and names no
 * `formats-*` feature, so the wasm session cannot read the formats a native
 * carrier still imports. This list therefore tracks the compiled connector set,
 * not the importer's full set; `packaging/mime/formats.json` records it as
 * `webOpenExtensions` and the file-association gate compares the two.
 *
 * `.ymodel` is kept deliberately. It is Yacr's native zip+JSON document, not a
 * connector format, and the wasm session decodes it through its own archive
 * adapter (`apps/app-web/src/ymodel_archive.rs`) — the same `cad-store-zip`
 * container every native carrier links. Filtering it out here would make the
 * page claim it cannot even attempt Yacr's own document.
 *
 * Every other format (STEP, IFC, RVT, SKP, glTF, the mesh formats, DGN, …) is
 * refused here before a byte is read — the picker must not advertise a format
 * this bundle cannot import, and the registry's answer for an uncompiled
 * connector is `unsupported-runtime: import.<id>`.
 *
 * Used **after** the picker returns, never as an `accept` filter (see
 * [`pickDrawingFile`]).
 */
export const WEB_OPEN_EXTENSIONS: readonly string[] = Object.freeze([
  '.ymodel',
  '.dwg', '.dxf',
]);

/** The stable prefix of every module-unavailable failure. */
export const WEB_UNAVAILABLE_PREFIX = 'web-adapter: canvas module unavailable';

/** The stable marker line a failed session prints (`yacr: unsupported-runtime: <step>`). */
export const WEB_MARKER_PREFIX = 'yacr: unsupported-runtime: ';

/** The stable refusal when the browser will not open a new tab. */
export const WEB_POPUP_BLOCKED = 'update.popup_blocked: the browser blocked the download page';
