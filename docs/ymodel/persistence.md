> **English** | [中文](zh-CN/persistence.md)

# Saving, recovery and fidelity

`.ymodel` uses **explicit save + atomic replace + recovery snapshot**. There is no
write-behind, no in-library transaction and no WAL. Crash recovery granularity is
"the last successful save or the last recovery snapshot".

## Two revisions

A document has two revisions that must never be confused:

| Field | Meaning | When it changes |
|---|---|---|
| `manifest.open_revision` | The import baseline | **Never advanced by saving** |
| `manifest.saved_revision` | The state of the last successful save | Advanced after every successful save |

On open:

```text
DrawingDatabase.revision := manifest.saved_revision
PersistenceState.saved_revision := manifest.saved_revision
PersistenceState.open_revision := manifest.open_revision
```

The mechanical definition of dirty is:

```text
dirty = database.revision != persistence.saved_revision
```

With only one revision, editing, saving and reopening would satisfy the "unmodified"
predicate again and pass modified content off as original bytes. Two revisions are
a prerequisite for L0, not an optional optimization.

## `ChangeScope`

The dirty **range** is not derived from `ChangeSet`. `ObjectChange` carries only an
id and a 5-bit mask, not values or tables; layer/layout/style/linetype/header writes
even publish an empty `changes` list.

Therefore every write path must fill `ChangeScope`:

```rust
ChangeScope {
    shards: BTreeSet<(ModelKey, Shard)>,      // new locations
    prev_shards: BTreeSet<(ModelKey, Shard)>, // old locations (moves/deletes)
    tables: BTreeSet<TableKind>,              // informational: the store rewrites every present table from the snapshot
    header: bool,                             // document.json must be rewritten
}
```

- `ChangeScope` is an in-memory object; it is never written to disk.
- It is not part of `DrawingDatabase` (which is `Clone` + `Arc`-shared +
  `Arc::make_mut`; a batch would diverge when cloned).
- The host accumulates it across command / interaction / plugin commit / engine
  funnel; open, New, Close and a successful save clear it.
- A new write path must fill it, or the save copies stale shards. Library-level
  tests will not catch this; only a host contract test covering that path will.

`tables` is informational today: the store rewrites every table present in
`DocumentSnapshot`. Marking it is the command layer's and diagnostics' "dirty table
answer", not a raw-copy switch.

## Save algorithm

```text
1. Take dirty shards/tables/header from ChangeScope; compute the live entry set
2. Write a unique temp file foo.ymodel.<pid>-<nonce>.tmp in the same directory
   - untouched entries that still exist: raw-copy from the previous archive
   - dirty entries: re-encode
   - manifest.json: write last
3. fsync; reopen and verify the manifest and every entry's sha256 + len + CRC
4. Atomic replace:
   - link(target → target.bak) first (copy when hard links are unavailable)
   - then rename(tmp → target)
   - Linux/macOS also fsync the directory; Windows uses ReplaceFileW
   - never rename(target → bak) first (that leaves a window with no target)
5. saved_revision := revision; clear dirty; discard or replace the recovery snapshot
6. Clean up orphan .tmp files (scan this directory on open)
```

### Incremental raw-copy

Untouched shards, unchanged resources and foreign entries are copied byte-for-byte
with `ZipWriter::raw_copy_file`. The copied entry's manifest record is inherited
field by field from the previous archive (including the real `sha256_c`), and the
next open verifies the frame hash before decompression.

A first save has no previous archive, so every entry is re-encoded. Old shards of
deleted layouts/blocks/models are not copied back, so they cannot come back on
reopen.

### Conflict detection

On open, record the target file's `(sha256, mtime)`; recompute before saving. If
they differ, refuse explicitly (`ymodel.conflict`) and suggest Save As. There is no
lockfile: Web/SAF do not allow side-channel files anyway.

## Atomic replace and carrier differences

| Carrier | Document owner | Open | Save |
|---|---|---|---|
| Linux Wayland / Windows / macOS | native | host file | temp file + atomic replace + `.bak` |
| Android | native | SAF stream into app-private cache (zip reading needs Seek) | temp document + `DocumentsContract` replace + private `.bak` (**non-atomic**) |
| Linux X11/XWayland | wasm | Tauri dialog; host reads bytes | host writes temp + replace + ACK |
| Web (FSA available) | wasm | file picker; read the whole file | FSA in-place write; clear dirty only after `close()` |
| Web (no FSA) | wasm | same | download a copy; UI says so, never pretends "saved" |

- Android SAF writes are not atomic: a previous-version copy exists only when the
  provider supports creating a same-named `.bak` document; otherwise a successful
  overwrite is reported as `save.no_backup`.
- Web saves are always new browser downloads (`download://<seq>/<name>` handles),
  never in-place overwrite, and there is no `.bak` or recovery snapshot. A
  successful download does not mean the original file was written back.
- An X11/XWayland wasm document clears dirty only after the host ACKs
  `{saved_revision, target_sha256, target_len}`; no fire-and-forget.

## Recovery snapshots

A recovery snapshot is an **ordinary carrier-private `.ymodel`**:

```text
<config>/recovery/<key>.ymodel
<config>/recovery/<key>.json      # revision and related records
```

- The host derives the key: `sha256(source opaque handle)` when there is a source
  file, otherwise `sha256("uuid:" + document_uuid)`. Only `[0-9a-f]` is allowed,
  so a key cannot escape the recovery directory.
- **Write bytes first, then the record**: a torn pair never claims a revision newer
  than the actual bytes.
- A dirty document writes at most once every 60 s (configurable; `0` disables);
  the owner tick checks the deadline and there is no timer thread.
- A successful save discards the old snapshot.
- On document installation, `record.revision <= saved_revision` is considered
  stale and discarded; only a strictly newer snapshot is offered for recovery.
- Recovery means opening that `.ymodel` with the existing `OPEN`; it is not a
  reverse undo stack and not a rollback command.
- If recovery is unavailable (the carrier has no archive or no private directory),
  say so explicitly; never pretend a snapshot exists.
- v1 implements recovery snapshots only on native carriers; Web has none.

The crash window is everything edited since the last save/recovery snapshot. This
is the known cost of explicit save and must be documented for users.

## Undo and Revert

- Undo/redo is session-local; undo/redo still advances the revision. Returning to
  the save point is still dirty (the safe direction).
- `File > Revert` reloads from disk; it does not reverse-apply the undo stack
  (which cannot cleanly clear the dirty state).

## Fidelity contract: L0 / L1 / L3

| Level | Meaning | Promise |
|---|---|---|
| **L0** | Source objects are retained: `raw/source-*.bin` + `object_ref` | With `revision == manifest.open_revision && source_retained`, exporting to the same format equals the original bytes |
| **L1** | Modelled semantics round-trip equal | Fixed point: `ymodel → format → ymodel` is semantically equal |
| **L3** | Visual/pixel equality | **Never promised** |

L0's "unmodified" is a mechanical predicate, not a feeling:

- any commit (renaming a layer, changing a style, changing a header variable)
  invalidates passthrough;
- with `--no-retain-source`, `tables/sources.json` records `retained: false`, and
  passthrough degrades to "path + sha256 readable"; if unavailable, the result is
  `export.l0_unavailable`;
- the source bytes must really be in the archive (`raw/source-*.bin`, `Stored`).

Current evidence boundary:

- L0 source-byte passthrough **has no evidence** yet;
- the DXF L1 fixed point **has no evidence** yet;
- other exports are L1 plus a per-object loss report, not pixel equality;
- the report dialog UI and L0 incremental splicing are not implemented.

Do not describe "the exporter exists" as "the round trip is accepted".

## Budgets

| Budget | Value | Level |
|---|---:|---|
| Logical/stored length of one entry | 1 GiB | Reader, refused before decoding |
| Web serialization peak | 256 MiB | Passed by the carrier to the sink; aborted per chunk |
| One resource entry | 32 MiB | Resource collection/read |
| Save peak disk | roughly 2× file size | Excludes recovery snapshots; a hard-linked `.bak` can lower it |

The Web sink must be chunked and abortable (`begin/write_chunk/abort/commit`); it
may not allocate the whole buffer first. Exceeding the budget aborts mid-write with
`web.persistence_too_large`, never producing half an archive.

## Differences from iModel

iModel uses SQLite + changesets to provide a linear, immutable change history and a
briefcase/lock concurrency model. ymodel is not that:

- saving is an explicit snapshot of the whole archive, not a changeset chain;
- there is no iModelHub, briefcase, lock or fork;
- concurrency uses `(sha256, mtime)` conflict detection on open/save plus Save As,
  not locks;
- recovery granularity is "the last save or the last recovery snapshot".

This is a product-model choice, not a missing implementation. If "persist every
command" is ever required, it needs a change-log/database design and a new ADR, not
an implicit transaction layer bolted onto this container.
