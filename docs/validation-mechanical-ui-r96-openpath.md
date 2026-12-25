# Validation: mechanical UI round 96 — Task Pane File Explorer real file open (lane `openpath`)

Branch: `solidworks/r96-openpath`
Worktree: `/home/zenglanmu/sources/rust/yacr-worktrees/r96-openpath`
Base: main `f1c60c76e` (contains all round 95 work).

## Scope and honesty boundary

This lane turns the mechanical Task Pane File Explorer's **file rows** from
static read-only display rows into real open buttons. A file click joins the
listed folder and the entry name with the existing `joinDesignCenterPath`
helper and sends the explicit path through one new desktop host command,
`cad_open_path`. The command enters the existing explicit-path funnel
(`CadSession::open_path` → `HostCore::open_path`), the same one used by an OS
"open with" gesture. It is **not** a recent-row reopen: there is no opaque
handle and no recent-list validation.

The frontend does **not** guess supported formats. The host decides what it can
open and returns its own refusal text (for example `unsupported-runtime: …`,
`open.busy: …`, or an importer/platform error); the panel shows that text
verbatim in a `role="alert"` element and does not translate it. A successful
admission (`{accepted:true}`) means the platform open was **started**; the
document outcome still arrives through `cad_status`, and the panel never fakes
a document/folder transition or success message.

No new dependencies, patches, `.ymodel` format changes, storage keys, UI
command channels, or i18n keys were added. The file-row label reuses the
existing `start.recent_open` key and `file.open` remains untouched. Folder rows
keep their previous navigation behavior.

## Command contract

Wire name: `cad_open_path` (Tauri-only desktop row; absent from
`dom-canvas`/wasm command sets). Argument object: `{ path: string }`.
Success reply: `CadCommandAck` (`{ accepted: true }`), meaning the open was
started, not completed.

| Condition | Reply |
|---|---|
| Host installs no `ShellRecentHost` seam | `Err("unsupported-runtime: cad_open_path")` |
| Path is empty or only whitespace | `Err("openpath.invalid_payload: the file explorer row has no path to open")` (checked before the seam call; the original path is passed unchanged when non-blank, spaces included) |
| `HostCore::open_path` returns `PathOpenOutcome::Started` | `Ok(())` from the seam → `{accepted:true}` ack |
| `HostCore::open_path` returns `PathOpenOutcome::Busy` | `Err("open.busy: another save or open owns the file slot; retry once it finishes")` |
| Platform / importer error | Returned unchanged |

`ShellRecentHost` gained
`fn open_path(&self, path: &str) -> Result<(), String>;`. Each host marshals
the call onto its session/owner thread exactly like `open_recent` and calls
`session.open_path(std::path::Path::new(path))`, mapping the outcome through
the shared `cad_ui_core::session::open_path_seam_result` helper so the
`Started`/`Busy`/error semantics cannot drift between carriers.

### Frontend behavior

- File rows render as `<button>` elements with `data-kind="file"`; folder rows
  remain `<button>` navigation rows.
- Clicking a file calls `invoke('cad_open_path', { path })` exactly once with
  the joined path. While a folder read is loading, while `shell.loading` is
  true, or while one open request is in flight, file rows are disabled, so a
  double click cannot start two opens.
- A host refusal is stored verbatim and rendered as
  `<p className="sw-taskpane__file-explorer-open-error" role="alert">…</p>`;
  a later request start or success clears it. No success copy is fabricated.
- The stale-request guards for folder reads remain; a separate sequence guard
  invalidates an in-flight open on unmount, and a new folder read clears the
  previous open error.
- Web (`dom-canvas`) explicitly refuses `cad_open_path` with
  `unsupported-runtime: cad_open_path`; it is never forwarded to the wasm
  session and never answered with an ack.

## Files changed

Rust (`cad-ui-core`):

- `crates/cad-ui-core/src/session/recent.rs` — `OPEN_PATH_COMMAND`
  (`"cad_open_path"`), public `open_path_seam_result` mapping
  `PathOpenOutcome::Started` → `Ok(())`, `Busy` → stable `open.busy: …`,
  platform/import errors unchanged; module docs updated; tests for the command
  name and outcome mapping.
- `crates/cad-ui-core/src/session/mod.rs` — re-export `OPEN_PATH_COMMAND` and
  `open_path_seam_result`.
- `crates/cad-ui-core/src/session/registry.rs` — new `tauri_only` row
  `@row(tauri_only, host, OpenPathArgs, cad_open_path, { arg(req, path, ::std::string::String) }, $crate::session::wire::CadCommandAck, { })`
  next to `cad_open_recent`; docs list updated.

Rust (`cad-desktop-shell`):

- `crates/cad-desktop-shell/src/state/native_pinch_cap.rs` — `ShellRecentHost`
  gains `open_path` with the semantic contract documented on the trait.
- `crates/cad-desktop-shell/src/commands.rs` — handwritten
  `#[tauri::command] pub fn cad_open_path(shared, path: String)`, re-export of
  `cad_open_path_impl`.
- `crates/cad-desktop-shell/src/commands/impls.rs` — `cad_open_path_impl`:
  clone `recent_host` out of the `Shared` lock (same lock-order contract as
  `cad_open_recent_impl`), refuse missing seam by name, refuse blank paths,
  call `open_path`, return `CadCommandAck::accepted()`.
- `crates/cad-desktop-shell/src/commands/tests.rs` — `RecordingRecent` gains
  `open_path` recording plus a configurable error; new test covers accepted
  ack + exact path, blank refusal before the seam, busy passthrough, platform
  error passthrough; existing no-seam test covers `cad_open_path`.
- `crates/cad-desktop-shell/tests/fixtures/registered_commands.txt` — adds
  `cad_open_path`.

Host `ShellRecentHost` implementations (all five, mirroring each host's existing
`open_recent` owner-thread marshalling and calling
`CadSession::open_path`):

- `apps/app-linux/src/host/recent.rs`
- `apps/app-windows/src/host/recent.rs`
- `apps/app-macos/src/host/recent.rs`
- `apps/app-ios/src-tauri/src/host/recent.rs`
- `apps/app-android/src-tauri/src/recent.rs`
- `crates/cad-desktop-shell/src/commands/tests.rs` (`RecordingRecent` fake)

Web / shared Rust test list:

- `apps/app-web/src/direct/tests/the_plugin_api_descriptor_is_served_with_and_wit.rs` —
  `TAURI_ONLY_WIRE_COMMAND_NAMES` exact list gains `cad_open_path` in registry
  order; comment updated.

TypeScript / TSX (`apps/desktop-ui`):

- `src/host/web-adapter-contract.ts` — `WEB_OPEN_PATH_COMMAND = 'cad_open_path'`
  with comment; recent-command contract comment updated.
- `src/host/web-adapter.ts` — imports the constant and refuses
  `cad_open_path` with `unsupported-runtime: cad_open_path` next to the other
  recent-command refusals.
- `src/domains/mechanical/FileExplorerBody.tsx` — file rows are real open
  buttons calling `invoke('cad_open_path', { path })` with the joined path;
  in-flight/loading disable; verbatim `role="alert"` error; all existing folder
  states, path input, Up/Refresh, stale guards, unmount guard, history and
  read-only folder behavior preserved.
- `src/domains/mechanical/mechanical-taskpane-file-explorer.css` — file rows
  are real 44px buttons with hover/active/focus/disabled styling; new
  mechanical-scoped `.sw-taskpane__file-explorer-open-error` rule.
- `test/host-adapter.test.ts` — web refusal covered for `cad_open_path`, and
  added to the not-shell-only / routing loop.
- `test/mechanical-taskpane-file-explorer.test.ts` — old read-only-file test
  replaced by the real-open contract (exact joined path and IPC payload,
  disable conditions, verbatim refusal alert, folder navigation unchanged, no
  fake success/history); no-extra-command test adjusted to allow exactly the
  one `cad_open_path` call and `shell.loading`; CSS token coverage updated.

No files were changed in the main repository
`/home/zenglanmu/sources/rust/yacr`.

## Cross-carrier matrix

| Carrier | Implementation | Evidence in this lane |
|---|---|---|
| Linux (`app-linux`) | `AppRecentHost::open_path` marshals to the CAD main thread and calls `CadSession::open_path` through `open_path_seam_result` | Source + contract tests written; **NOT RUN / NOT VERIFIED** in this lane (lead can run on Linux) |
| Windows (`app-windows`) | Same seam on the Tauri/tao main thread via `crate::main_thread` | Implementation only; **compile/contract NOT RUN / NOT VERIFIED** |
| macOS (`app-macos`) | Same seam on the Tauri/tao main thread via `crate::main_thread` | Implementation only; **compile/contract NOT RUN / NOT VERIFIED** |
| iOS (`app-ios`) | Same seam on the Tauri/tao main thread via `crate::main_thread` | Implementation only; **compile/contract NOT RUN / NOT VERIFIED** |
| Android (`app-android`) | `AndroidRecentHost::open_path` marshals with the bounded `on_loop_thread` wait and calls `CadSession::open_path` | Implementation only; **compile/contract NOT RUN / NOT VERIFIED** |
| Web (`dom-canvas`) | Explicit TS refusal `unsupported-runtime: cad_open_path`; not forwarded to the wasm session | Contract test written; **NOT RUN** |

## Tests added / updated

Rust test names for the lead:

- `cad-ui-core`:
  - `session::recent::tests::the_pinned_command_name_is_stable`
  - `session::recent::tests::the_open_path_seam_maps_started_busy_and_platform_errors`
- `cad-desktop-shell`:
  - `commands::tests::the_recent_commands_refuse_by_name_without_a_seam`
  - `commands::tests::a_configured_recent_seam_opens_an_explicit_path_and_refuses_blank_or_busy_requests`
  - `wire_goldens::the_registered_command_set_equals_the_pre_migration_set`
- `app-web`:
  - `direct::tests::the_plugin_api_descriptor_is_served_with_and_wit::…` (the exact
    `TAURI_ONLY_WIRE_COMMAND_NAMES` assertion)

TypeScript tests:

- `test/host-adapter.test.ts` — web refusal and routing for `cad_open_path`.
- `test/mechanical-taskpane-file-explorer.test.ts` — real open contract and
  updated no-extra-command/CSS assertions.

## Suggested verification commands (run by the lead)

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r96-openpath

cargo test -p cad-ui-core the_open_path_seam_maps_started_busy_and_platform_errors --locked
cargo test -p cad-ui-core the_pinned_command_name_is_stable --locked
cargo test -p cad-desktop-shell commands::tests --locked
cargo test -p cad-desktop-shell --test wire_goldens the_registered_command_set_equals_the_pre_migration_set --locked
cargo check -p app-linux --all-targets --locked
cargo check -p app-windows --all-targets --locked
cargo check -p app-macos --all-targets --locked
cargo check -p app-ios --all-targets --locked
cargo test -p app-web --locked
cargo test -p app-web --no-default-features --features viewer --locked
cargo clippy -p cad-ui-core -p cad-desktop-shell --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/host-adapter.test.ts test/mechanical-taskpane-file-explorer.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
```

Note for Android/iOS: `cargo check -p app-android --target aarch64-linux-android --locked`
and the iOS target check need their platform toolchains/UI bundles in place; they
were not attempted here. `cargo check -p app-ios` as a host-target check may
not reflect the device target.

## Validation status

**All validation in this lane is NOT RUN.** No `cargo test`, `cargo build`,
`cargo check`, `cargo fmt`, `cargo clippy`, `npm test`, `npm run build`,
`npx tsc`, or screenshot/capture command was executed. Only source, test and
this document were edited. The validation results above are expectations and
must be confirmed by the lead.

## Risk register for the integrator

1. **Uncompiled host trait implementations (highest risk).** All five
   `ShellRecentHost` implementations were modified without compiling. Each
   follows the file's existing `open_recent` marshalling shape, but the Linux
   host must be checked with `cargo check -p app-linux --all-targets`; Windows,
   macOS, iOS and Android need their cross-target checks by the lead. A missed
   implementation or signature mismatch will fail at compile time because
   `open_path` is a required trait method (no default body).
2. **Registry macro row.** `OpenPathArgs` is intentionally an undefined
   placeholder type like the existing `OpenRecentArgs`/`SetRecentPinnedArgs`:
   tauri-only rows are skipped by the wasm emitter and only their name is
   consumed by the desktop command-name/handler macros. If any other emitter
   starts matching all rows, it will need an `OpenPathArgs` definition.
   `TAURI_ONLY_WIRE_COMMAND_NAMES` in `app-web`'s exact-list test was updated
   in registry order; adding another row elsewhere in the same block will
   require resynchronising that list.
3. **Tauri argument name.** The wrapper argument is `path: String`, so the
   frontend payload is `{ path }`; if a future Tauri rename policy changes
   command argument camelCasing, verify this single-word argument still
   deserialises. The frontend test pins the exact payload
   `{ path }`.
4. **No runtime validation of the open itself.** The new code only verifies
   the command/seam contract; whether a real `.dwg`/`.dxf`/`.ymodel` clicked in
   the Task Pane opens through the host funnel, and how the host renders a
   platform/import refusal for an unknown extension, is **NOT VERIFIED** on
   Linux or any other carrier. The UI explicitly does not restrict formats.
5. **Busy semantics in UI.** `open.busy: …` is passed through verbatim as an
   alert (not auto-retried). Repeated retries are a user action; do not
   describe this as a queued open.
6. **Source-contract-only TS tests.** `mechanical-taskpane-file-explorer.test.ts`
   scans the component source rather than rendering React; the lead should run
   `npm test` (tsc + Node tests) to confirm type/syntax correctness.
7. **No new i18n keys.** The file-row label reuses `start.recent_open`; if the
   lead prefers dedicated wording, add paired `zh-CN`/`en` keys and update the
   source-string test accordingly.
