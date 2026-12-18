# IPC command reference

The typed read commands shared by every carrier. Names, argument shapes and reply
types come from the single registry
(`crates/cad-ui-core/src/session/registry.rs`); this file documents the **JSON
payloads** a UI codes against. A command that is not in the registry does not
exist, and a refusal is always an explicit `Err(String)` — never an empty
success.

Both carriers serve the reads from their own authority:

| carrier | `settings` / `layers` / `fonts` |
| --- | --- |
| desktop (`native-below`: Linux Wayland, Windows, macOS, Android) | the owner tick mirrors the main-thread `CadSession` into `Shared`; the IPC thread never touches the `!Send` session |
| `dom-canvas` (Linux X11/XWayland, Web) | the wasm `CadSession` answers directly in the same thread |

Before the first snapshot a mirror-backed read answers the stable reason string
`cad_waiting` (a loading state, not an error and not an empty registry).

## `cad_layers`

The layer-panel projection: the drawing's own layer table plus the session-scoped
temporary overrides. No document is an explicit empty answer
(`{"layers":[],"active":null,"overridden":0}`), never a synthetic `0` row.

```json
{
  "layers": [
    {
      "name": "0",
      "visible": true,
      "databaseVisible": true,
      "overridden": false,
      "current": true,
      "color": { "aci": 7, "rgb": "#ffffff" },
      "linetype": "Continuous",
      "lineweight": "ByLayer",
      "transparency": "0",
      "locked": false,
      "frozen": false,
      "off": false,
      "plottable": true
    }
  ],
  "active": "0",
  "overridden": 0
}
```

- `color.aci` is `null` for a true-colour layer; `rgb` is always a lowercase
  `#rrggbb` display value.
- `lineweight` is the write grammar's own unit: `"ByLayer"`, `"Default"` or the
  DXF `370` integer in 1/100 mm (`"35"` = 0.35 mm).
- `transparency` is **percent transparent** (`"0"` = opaque).
- Only `off`/`frozen` feed `visible`; the other stored attributes are display
  values (see `docs/panels.md`).

Mutations travel on typed write commands (`cad_set_layer_visible`,
`cad_restore_layers`, `cad_set_active_layer`, `cad_create_layer`,
`cad_rename_layer`, `cad_delete_layer`, `cad_set_layer_property`); their ack
means **queued**, and the panel re-reads `cad_layers` after the owner tick.

## `cad_fonts`

The read-only font report: every face the host's last shaping-font load touched,
projected one-to-one from the real `cad_platform::fonts::FontLoadReport`. The
host never registers, retries or invents a face. A drawing that needed no fonts
answers `available: true` with `faces: []`; a host that cannot report the
registry at all answers `available: false` with a named machine `reason`.

```json
{
  "available": true,
  "reason": null,
  "fontsDir": "/opt/yacr/fonts",
  "catalogEntries": 4,
  "locale": "zh-Hans",
  "defaultFace": "NotoSansCJKsc-Regular.otf",
  "localeMissing": "zh-Hans (simsun, gbcbig)",
  "requested": ["romans"],
  "textNeeded": true,
  "faces": [
    {
      "key": "romans",
      "file": "romans.shx",
      "kind": "shx",
      "source": "package",
      "status": "loaded",
      "detail": null
    },
    {
      "key": "HZTXT",
      "file": null,
      "kind": "system",
      "source": "system",
      "status": "unresolved",
      "detail": "missing glyph"
    }
  ]
}
```

| field | meaning |
| --- | --- |
| `available` | `false` only when this host has no font registry to report |
| `reason` | named machine key when `available` is `false` (e.g. `host.fonts_unavailable`), else `null` |
| `fontsDir` | the effective `--fonts-dir`, or `null` when unset |
| `catalogEntries` | entries in the fetched font catalog |
| `locale` | the text locale the fallback chain was built for: `latin`, `zh-Hans`, `zh-Hant`, `ja` or `ko` |
| `defaultFace` | the last-resort outline face actually registered, if any |
| `localeMissing` | machine detail (locale + candidates tried) when the locale's preferred face is unavailable; `null` when satisfied or the drawing needs no text |
| `requested` | font keys the current drawing references, read from the drawing even before any package is installed (the Web lazy loader uses this to decide what to fetch) |
| `textNeeded` | whether the current drawing has text even when `requested` is empty (the lazy loader must fetch the default face in this case) |
| `faces` | every touched face, in the load's discovery order |

`faces[].source` is one of `package`, `explicit`, `system`; `faces[].status` is
one of `loaded`, `failed`, `unresolved`, `unsupported`. Both are **stable
lowercase machine labels**, never localized prose (the UI localizes by label).
`file` is the resolved file name and `detail` is the host's verbatim failure
reason when the status is `failed`.

`cad_fonts` is a report, not an action: there is no font-write command. A face
that failed stays visible in `faces` with its real status; nothing is silently
dropped, and nothing is retried on read.

## `cad_api_call`

Performs **one** plugin-API operation against the host's reflected snapshot. It is
the *doing* half of the surface; `cad_api_status` (below) is the *advertising*
half, and the operation must appear there as `supported` before a client sends it.

```json
{ "namespace": "ApplicationServices", "operation": "documentManager.documents", "parameters": null }
```

The reply envelope carries `ok` plus **exactly one** of `value` / `error` (the
absent half is omitted, never `null`):

```json
{ "ok": true, "value": { "documents": [] } }
{ "ok": false, "error": "unsupported-runtime: cad_api.EditorInput.editor.getPoint" }
```

The `cad_api_call` lane performs the **reflected reads**; mutating and
interactive operations go through `cad_api_submit` / `cad_api_poll` (below).
The reads this build serves are exactly these five `supported` rows:

| namespace.operation | `value` |
| --- | --- |
| `ApplicationServices.documentManager.mdiActiveDocument` | `{ "document": <descriptor> }` or `{ "document": null }` |
| `ApplicationServices.documentManager.documents` | `{ "documents": [ <descriptor> ] }` — 0 or 1 |
| `DatabaseServices.database.revision` (`parameters: { "database": "<id>" }`) | `{ "revision": <number> }` |
| `DatabaseServices.database.symbolTables` (`parameters: { "database": "<id>" }`) | `{ "blockTable": …, "layerTable": …, "clayer": … }` |
| `EditorInput.editor.currentSelection` | `{ "objectIds": [ "<EntityId>", … ] }` |

`<descriptor>` is `{ "id", "name", "isReadOnly", "database": { "id", "version" } }`.
`currentSelection` has no parameters: the ids are the current selection's distinct
entity ids in selection order (instance paths and sub-element ids are not
representable in this read yet, so repeated ids are deduplicated rather than
dropped).

Refusals are explicit and checked in this order:

- any operation this lane does not perform → `unsupported-runtime: cad_api.<namespace>.<operation>`
  (checked first, before the snapshot and the arguments);
- no reflected snapshot yet (the desktop owner-tick mirror has not been populated)
  → `cad_waiting`, the shared "ask again after a tick" word;
- a document-scoped read (`revision`, `symbolTables`, `currentSelection`) while the
  snapshot exists but holds no document → `cad_api.no_document`;
- a database read whose `parameters.database` is missing, not a string, or not the
  snapshot's database id → `api.invalid_argument: database`;
- a `symbolTables` request whose projection is missing from the snapshot →
  `cad_api.incomplete_snapshot: symbolTables` (relayed, never replaced by empty
  tables).

`{ "document": null }` and `{ "documents": [] }` are real answers (no document is
open), not waits and not failures. Every answer is a **derived** projection of the
host controller's snapshot: `cad-db` remains the only authority, no transaction is
opened, and the mirror is never written back. On `native-below` the snapshot lags
the owner tick by at most one tick; `dom-canvas` reads the live session.

## `cad_api_submit`

The mutating side of the plugin API: acknowledge a session-bound request. On
`native-below` the request is queued for the owner tick (`accepted: true` means
queued, never completed); on `dom-canvas` it is applied in the same call. The
answer is never returned here - the caller polls `cad_api_poll` for its
`requestId`.

```json
{ "requestId": "apir-1-8f3a", "namespace": "DatabaseServices",
  "operation": "transaction.commit",
  "parameters": { "document": "12", "transactionId": "tx-1",
                  "expectedRevision": 15,
                  "edits": [ { "kind": "insert", "typeName": "Line", "layer": "0",
                               "space": "model",
                               "parameters": { "start": [0,0,0], "end": [10,0,0] } } ] } }
```

A selection replacement uses the same lane and the same poll:

```json
{ "requestId": "apir-2-1c9d", "namespace": "EditorInput",
  "operation": "editor.setSelection",
  "parameters": { "objectIds": ["42", "43"] } }
```

An empty list clears the selection; the answer is `{ "selected": <count> }`. An
unknown id is `cad_api.unknown_object: <id>`, a foreign-space id is
`api.invalid_argument: objectIds.space: <id>`, and neither applies a partial
selection.

Refusals are stable: `cad_api.invalid_request: requestId`, `cad_api.queue_full`,
`cad_api.duplicate_request`, and the shared `unsupported-runtime` markers. The
request id grammar is `[A-Za-z0-9._-]{1,64}`; the queue holds 16 open requests.

## `cad_api_poll`

Drains completed outcomes, in completion order. An empty list is the honest answer
when nothing finished yet.

```json
{ "results": [ { "requestId": "apir-1-8f3a", "ok": true,
                 "value": { "revision": 16, "created": ["42"] } } ] }
```

A failed operation is `ok: false` with a stable `error` code (for example
`api.revision-conflict`); a malformed request is refused before it reaches the
queue, so it never appears here. Results are bounded at 32 (oldest dropped).
Both commands are `sink`-lane shared rows: queued on `native-below`, applied
inline on `dom-canvas`, with one semantics layer in `cad-ui-core`.

## `cad_status.pendingPrompt`

The plugin prompt currently waiting for the user, or `null`. While it is set, the
typed command line is **answer data** for that prompt (it goes to
`cad_set_tool_text`, never `cad_command`); the session also consumes the next
click, Enter (`CONFIRM`) and Escape (`CANCEL`).

```json
{ "kind": "point", "message": "Specify point:", "keywords": [], "error": null }
```

`kind` is one of the seven prompt kinds; `keywords` is empty when the prompt takes
free input; `error` carries the last invalid-input sentence and the prompt stays
pending (a re-prompt, not a failure). The chrome renders this inline in the command
line; the answer arrives through `cad_api_poll` as the correlated `requestId`
outcome.

## `cad_api_status`

The plugin / secondary-development API **capability descriptor**: which
**host-served** operations this build offers, and which it merely reserves. It
answers one pure value and touches no document, no session state and no host
resource.

```json
{
  "apiVersion": 1,
  "namespaces": ["ApplicationServices", "DatabaseServices", "EditorInput", "Runtime", "Geometry", "Colors"],
  "operations": [
    {
      "namespace": "ApplicationServices",
      "operation": "documentManager.mdiActiveDocument",
      "status": "supported"
    },
    {
      "namespace": "ApplicationServices",
      "operation": "document.lock",
      "status": "pending",
      "reason": "api.pending: ApplicationServices.document.lock"
    }
  ]
}
```

The full row list is `crates/cad-ui-core/api/plugin-api.json` — the one authority
this command parses; do not transcribe it into a client. It has **18 rows: 17
`supported` + 1 `pending`** (`ApplicationServices.document.lock`). A row exists
only for an operation the host answers over the wire; the pure value helpers
(`Geometry`, `Colors`) and the manifest parser are package features in
`apps/cad-plugin-api`, not host capabilities, so they have no row and are
available regardless of the table.

`status` is one of three stable lowercase labels:

| status | meaning | `reason` |
| --- | --- | --- |
| `supported` | implemented in this build | omitted entirely |
| `pending` | reserved by the contract, not implemented in this build | required, always `api.pending: <Namespace>.<operation>` |
| `unsupported` | deliberately not offered | required, a named marker |

A `supported` row has no `reason` key at all (not `null`), and a `pending` or
`unsupported` row always carries one — a capability is never advertised as an
empty success.

**In this build 17 of the 18 rows are `supported`** — the reads are served by
`cad_api_call`, the writes and interactive prompts by `cad_api_submit` /
`cad_api_poll` (above). The single remaining `pending` row is
`ApplicationServices.document.lock`: a client refuses it by name (`api.pending:
ApplicationServices.document.lock`) without touching the host. Pure package
features (Geometry, Colors, manifest parsing) never consult this table at all. The
command advertises the contract; it does not itself read or write the document.

`cad_api_status` is a `shared` command: `native-below` and `dom-canvas` carriers
serve the identical answer from the same registry row. It is **not** a CAD
command — it is absent from `cad_commands` and cannot be typed as a selector.

## `cad_layer_states`

The session-only named-layer-state listing used by the Layer States Manager
dialog in the Layer Properties Manager (`cad_layer_states`, request-carrying
host read `kind: "layerStates"`). The store is the existing `LAYERSTATE`
snapshot table (bounded to 32 states, each storing every layer attribute, the
active layer and temporary overrides). No document is an empty list with the
host cap; a carrier without the host-read seam answers
`unsupported-runtime: layerStates`.

```json
{
  "states": [
    { "name": "Plan A", "layerCount": 5 }
  ],
  "cap": 32
}
```

- `states` is in save order (oldest first); names are the host's stored names
  and a duplicate row is dropped by the UI normaliser.
- Writes stay on the typed `LAYERSTATE SAVE|RESTORE|DELETE <name>` command path
  through the shared command funnel; the manager does not add a second write
  IPC. `RESTORE` remains one transaction / one undo step for the layer rows;
  the active-layer/override choice is session state.
- Named states remain session-only (no DWG named-state table, no `.las` file).

## `cad_capture`

The current CAD-layer frame as a **lossless PNG**. This is the viewport image
(base scene + transient overlay; the pointer cursor transient is cleared for the
capture), not the paper-space vector plot; it is the same one-shot readback the
`CAPTURE` command writes, exposed to tests and plugins so they never need a
system screenshot tool.

```json
{
  "width": 1600,
  "height": 900,
  "pngBase64": "iVBORw0KGgoAAAANSUhEUg..."
}
```

- `width`/`height` are **physical pixels** (the rendered target size; CSS size ×
  `devicePixelRatio`).
- `pngBase64` is standard padded base64; decode it with any standard decoder.
- The command renders/publishes the current view on the owner thread, so it is
  an explicit action, never a per-frame cost. A missing document or frame is an
  explicit refusal (`capture.no_document` / `capture.no_frame: …`), never an
  empty image.
- Carriers without the host-read lane answer `unsupported-runtime: capture`.

`CAPTURE` (the typed command/menu action) opens the one save dialog with a
`.png` name and writes the same bytes atomically. `PLOT` with a `.png` target
captures too; `PLOT` with `.svg`/`.pdf` stays the vector paper-space export.

## `cad_capture_full`

The **full window** image: the CAD layer plus the carrier's own UI layer,
composited into one lossless PNG. The UI half is rendered by the WebView itself
(Linux `native-below` uses WebKitGTK `WebView::snapshot`), so this never reads
the desktop framebuffer and does not need a system screenshot tool.

```json
{
  "width": 1600,
  "height": 900,
  "pngBase64": "iVBORw0KGgoAAAANSUhEUg..."
}
```

- Same `CaptureResponse` shape and physical-pixel units as `cad_capture`.
- Linux `native-below` composites the native CAD readback with the transparent
  WebView snapshot (pointer cursor excluded from the CAD half). With no drawing
  open (the start page) there is no CAD layer to composite: the visible WebView
  snapshot alone is returned as the full app-content image, never an invented or
  empty CAD frame. `capture.no_document` remains the refusal of the CAD-only
  `cad_capture`/`CAPTURE` lane.
- Frontend/test call: `await invoke('cad_capture_full')` returns the object above;
  decode `pngBase64` to bytes. This is the intended headless/test path: no system
  screenshot tool and no desktop framebuffer read.
- `dom-canvas` (Web, X11/XWayland) has no native session behind the page and
  answers `unsupported-runtime: fullCapture`; Windows/macOS/Android currently
  keep the same shared refusal until their WebView snapshot APIs are wired.
- A missing WebView/snapshot/format is a stable `fullCapture.*` refusal, never a
  CAD-only image labelled as the full window.

## `cad_plugin_*` (plugin registry + plugin config, native shell only)

These seven commands belong to the **shell**, not to a CAD document. They are not
`COMMAND_TABLE` selectors, so `scripts/check-command-docs.py` does not admit
them as CAD command names; the contract below and
`plugins/tch/docs/vendor-plugin.md` §8 are their documentation. `host/invoke.ts` lists them
as shell-only. A carrier without the registry refuses them by name
(`unsupported-runtime: cad_plugin_<name>`, Web) or answers a `supported: false`
frame with `plugin.unsupported_carrier: dom-canvas` (Linux X11/XWayland).

All seven serve the same `native-below` store. One decoder is active at a
time; changes persist immediately but take effect on the next launch
(`restartRequired = activeDecoder != sessionActiveDecoder`).

| command | arguments | reply |
| --- | --- | --- |
| `cad_plugin_status` | — | `PluginStatusFrame` |
| `cad_plugin_install` | `{ filename: string, payload: string (base64), meta?: { id?, name?, version? } }` | `PluginMutationResult` |
| `cad_plugin_enable` | `{ id: string, enabled: boolean }` | `PluginMutationResult` |
| `cad_plugin_uninstall` | `{ id: string }` | `PluginMutationResult` |
| `cad_plugin_read_entry` | `{ id: string }` | `{ payload: string (base64), entry: "plugin.js" }`; the built-in id is refused |
| `cad_plugin_config_read` | `{ id: string }` | `{ id: string, content: string \| null }` |
| `cad_plugin_config_write` | `{ id: string, content: string }` | `{ id: string, bytes: number }` |

`PluginStatusFrame`:

```json
{
  "supported": true,
  "carrier": "native-below",
  "plugins": [
    {
      "id": "tch",
      "name": "Tianzheng TCH",
      "version": "0.1.0",
      "abi": 1,
      "source": "builtin",
      "enabled": true,
      "sessionActive": true,
      "status": "ok"
    }
  ],
  "activeDecoder": "tch",
  "sessionActiveDecoder": "tch",
  "restartRequired": false,
  "diagnostics": []
}
```

`PluginMutationResult` carries the registry snapshot after the attempt, so a
refusal is never an empty success:

```json
{
  "accepted": false,
  "reason": "plugin.unsupported_carrier: dom-canvas",
  "restartRequired": false,
  "status": {
    "supported": false,
    "carrier": "dom-canvas",
    "plugins": [
      {
        "id": "tch",
        "name": "Tianzheng TCH",
        "version": "0.1.0",
        "abi": 1,
        "source": "builtin",
        "enabled": true,
        "sessionActive": true,
        "status": "ok"
      }
    ],
    "activeDecoder": "tch",
    "sessionActiveDecoder": "tch",
    "restartRequired": false,
    "diagnostics": ["plugin.unsupported_carrier: dom-canvas"]
  }
}
```

- `payload`/`filename` install path: the id is the module-provided `id` when it
  is valid, otherwise the basename derived slug (`.js`/`.mjs`). The reserved ids
  `tch`/`ai-agent` and an already-installed id are refused (`plugin.reserved_id` /
  `plugin.already_installed`), and the entry is capped at 4 MiB. `name`/`version`
  default to the id and `0.0.0`.
- `cad_plugin_enable` is radio semantics: `enabled: true` makes `id` the active
  decoder; `enabled: false` clears it only when it is active (disabling a
  non-active row is an accepted no-op).
- `cad_plugin_uninstall` deletes the plugin directory; uninstalling the active
  decoder also writes `activeDecoder: null`. The built-in `tch` cannot be
  uninstalled.
- `cad_plugin_read_entry` returns the installed bundle bytes for the vendor
  loader; the built-in refuses because its bundle comes from the application's
  own URL.
- `cad_plugin_status` 的内置插件行来自 `plugins/*/plugin.json` 经
  `scripts/sync-bundled-plugins.py` 生成的 `crates/cad-ui-core/src/session/plugins/bundled.json`
  （不硬编码）：`plugins` 列出 `kind:"decoder"` 的内置/已安装解码器，受 `activeDecoder` 单选控制；
  受支持 native 载体还带 `uiPlugins` 数组列出 `kind:"ui"` 的内置插件（如 `ai-agent`：
  `{id,name,version,abi,source:"builtin",enabled:true,sessionActive:true,status:"ok"}`），与解码器
  分开、不参与单选；`supported:false` 帧省略该字段。设置 > 插件页用独立“界面插件”分组只读展示。
- `cad_plugin_config_read` / `cad_plugin_config_write` address
  `<config-dir>/plugins/<id>/config.json` (absent is `content: null`; write is
  atomic and owner-only `0600`, capped at 16 MiB). The AI agent plugin stores
  its multi-provider model routes and chat sessions there; the config file is
  outside the code and package payload. Config-only directories are not listed
  as installed decoders.
- A malformed policy is reported (`plugin.policy_invalid`) and status falls back
  to the built-in default, but mutations refuse rather than overwrite it.

### MCP bridge commands (shell-only, `native-below`)

The AI Agent plugin exposes its tools to external MCP agents over a local
Streamable HTTP endpoint. These five shell commands are not CAD selectors and
are not in `COMMAND_TABLE`; they use camelCase wire fields like the plugin
commands above and are refused by name (`unsupported-runtime: cad_mcp_*`) on
the Web adapter.

The listener is **explicitly started/stopped at runtime** from the plugin UI:
Linux native startup only marks the capability supported
(`mcp::configure_supported`) and never auto-starts the listener. Non-Linux /
unconfigured carriers stay `supported:false` with `unsupported-runtime: mcp`.

Status wire shape (`cad_mcp_status` and the start/stop answers):
`{ supported: bool, running: bool, url: string | null, bindAddr: string | null,
port: number | null, diagnostics: string[] }`. Before start on Linux:
`{ supported:true, running:false, url:null, bindAddr:null, port:null,
diagnostics:[] }`. Default unconfigured: same with `supported:false` and
`diagnostics:["unsupported-runtime: mcp"]`.

| Command | Arguments | Returns |
|---|---|---|
| `cad_mcp_status` | — | status frame (shape above) |
| `cad_mcp_start` | `{ bindAddr?: string, port?: number }` | status frame with `running:true`, `url`, `bindAddr`, `port`; `bindAddr` defaults to `127.0.0.1`, `port` to `YACR_MCP_PORT` if set else `47653` (`0` picks an ephemeral port). Any valid IP is accepted (including `0.0.0.0` / `::`; UI warns, no backend auth). Rejects bad bind with `mcp.invalid_bind: ...`, already running with `mcp.already_running`, and unsupported carriers with `unsupported-runtime: mcp` |
| `cad_mcp_stop` | — | status frame with `running:false`, `url:null`, `bindAddr:null`, `port:null`, `diagnostics:[]`; closes/joins the listener before returning so an immediate restart on the same port works |
| `cad_mcp_poll` | `{ waitMs?: number }` (default 20000, capped 30000) | `{ id: number, request: string }` or `null`; long-polls one JSON-RPC request; async + `spawn_blocking`; returns `mcp.stopped` while the listener is stopped and the unsupported reason on unsupported carriers |
| `cad_mcp_respond` | `{ id: number, response: string }` | `{}`; rejects `mcp.invalid_response` / `mcp.unknown_request` |

No token and no discovery file. URLs bracket IPv6 hosts, e.g.
`http://[::1]:47653/mcp`; a wildcard bind reports that IP string
(`http://0.0.0.0:<port>/mcp`). A busy non-zero port falls back to an ephemeral
port with `mcp.port_fallback` in `diagnostics` (the status `url`/`port` report
the actual endpoint). Browser `Origin` headers are refused `403`. Stop wakes
long-polls (`mcp.stopped`) and interrupts in-flight HTTP bridge calls promptly.
Host-side protocol/transport tests live in
`crates/cad-desktop-shell/src/mcp/tests.rs`; plugin MCP JSON-RPC contract tests
are `apps/desktop-ui/test/agent-mcp.test.ts`; **NOT RUN**: real
OpenCode/Codex connections and Windows/macOS/Android runtime.

**Evidence scope**: this is the implemented `native-below` contract
(Linux contract tests plus shared-layer static wiring). Windows/macOS/Android
runtime, device, real GUI/browser, GPU and pixel behaviour are
**NOT VERIFIED**.
