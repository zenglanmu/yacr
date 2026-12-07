# Validation — header-only render publish + recovery worker (2026-12-07)

Status label: **Linux host/library contracts only.** No GUI timing, GPU, pixel, or
real Windows/macOS/Android/Web acceptance was run.

## Scope

1. A document-header-only write (`application_domain`, `embed_resources`) publishes
   its new `DrawingDatabase` `Arc` to the render session **without** advancing the
   scene identity or re-preparing the resident base. `RenderSessionHandle` now keeps
   `incoming` (newest document, used by flags/space validation) separate from
   `scene_drawing` (the allocation the published base was built from).
2. The recovery snapshot writer captures an immutable `SnapshotInput` on the owner
   tick and performs `snapshot_at` + `archive.write` + `save_recovery` on a
   `LatestTask` worker. The owner tick polls the terminal state; a document edit
   during the encode does not invalidate the snapshot, while a save or a document/
   store/key change does. Live progress is exposed as additive
   `cad_status.recoveryProgress` (`snapshot`/`encode`/`write`; `0/0` while
   unmeasured).

## Measurements captured during the investigation

The probes were temporary and are not committed. Same local Linux machine,
release profile, `fixtures/unpublic/rmeadvancedsampleproject.rvt` (6,932 elements,
~3.5M triangles):

| Operation | Time |
|---|---:|
| `DrawingDatabase::snapshot` | 1.80 s |
| `DrawingDatabase::from_snapshot` | 5.39 s |
| whole-document domain rewrite before the fix | ≈ 7.2 s |
| `DrawingDatabase::clone` (the residual `Arc::make_mut` cost) | 67 ms |
| CPU scene assembly after the header-only write | ≈ 40 ms |
| recovery archive encode (previous zstd bench, same sample) | ≈ 2.33 s |

A3 (2026-12-07) moved `application_domain`/`embed_resources` to the document slot
(`PersistenceState::header`); a domain/embed/units switch now only advances
`revision_offset` and `ChangeScope::header`. It no longer snapshots, hydrates,
copies or replaces the drawing `Arc`. The 67 ms `DrawingDatabase::clone` number
above is retained as the residual cost of the intermediate `Arc::make_mut` version,
not the final state.

## Contracts run

| Command | Result |
|---|---|
| `cargo test -p cad-host --lib` | **550 passed** |
| `cargo test -p cad-app --lib` | **3836 passed**, 3 ignored |
| `cargo test -p cad-engine --lib` | **137 passed**, 16 ignored |
| `cargo test -p cad-db --lib` | **537 passed** |
| `cargo test -p cad-ui-core --lib` | **1055 passed**, 1 ignored |
| `cargo test -p cad-store-zip --locked` | passed (all suites) |
| `cargo test -p app-web --locked` | passed |
| `(cd apps/desktop-ui && npm test)` | **2292 passed** |
| `cargo check --workspace --all-targets --locked` | passed |
| `cargo check --workspace --lib --target wasm32-unknown-unknown --locked` | passed (2 pre-existing dead-code warnings) |
| `cargo clippy -p cad-platform -p cad-db -p cad-app -p cad-engine -p cad-host -p cad-ui-core -p cad-desktop-shell -p cad-store-zip --all-targets --locked -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `python3 scripts/check-i18n.py` | passed (4290 keys) |

New contracts cover: a blocked encoder returns from the tick and exposes progress;
release commits; an edit during encode keeps the snapshot; a save cancels before
the store write; a header-only domain write keeps the drawing `Arc` and
`input_revision` unchanged while a real edit still advances them; the document
slot overrides the database header seed in a snapshot; `snapshot_input` is `Send`
and `capture -> build` equals the one-shot snapshot.

## Wire goldens (cleaned this round)

`cargo test -p cad-desktop-shell --test wire_goldens` now passes **4/4**. The
fixtures were refreshed for the already-shipped additive status blocks
(`drawingBom`, `sceneLoad`, `sourceSurfaces`, `views`) and the registered command
set (`cad_display`/`cad_match_photo`/`cad_materials`/`cad_overlays`/
`cad_scenes`/`cad_textures`). This is a fixture catch-up, not a wire-format change.

## NOT RUN / boundaries

- Real GUI interaction timing; the post-fix switch was not re-timed in the running
  window.
- Windows/macOS/Android real workers and filesystems; only workspace compilation
  and contracts.
- GPU upload/pixel/performance acceptance; no GPU was used.
- Full `cargo test --workspace --locked -- --test-threads=1` (focused suites only).
- Recovery snapshots remain native-only; a wasm carrier with a recovery store is
  refused by name (`recovery.worker_unavailable: wasm32`) rather than falling back
  to a synchronous browser-thread encode.
