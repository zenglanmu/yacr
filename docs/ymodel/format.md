> **English** | [中文](zh-CN/format.md)

# Container and encoding

A `.ymodel` file is a zip archive. zip only provides the "many entries in one file"
container role; format semantics come from the manifest and entry paths, and
compression semantics come from each entry's `codec`.

## Entry layout

```text
manifest.json                 Table of contents; always the last entry, and it does not list itself
document.json                 DocumentHeader (zstd frame)
schema/classes.json           Class registry (zstd frame)
tables/models.json            Model metadata (zstd frame)
tables/<table>.json           One entry per present table (zstd frame)
elements/<model>-<shard>.json One element shard of one Model (zstd frame)
textures/<key>                Document base-colour textures (raw)
resources/<kind>/<key>        Embedded fonts / xrefs / images / point clouds (raw)
raw/<anything>                Foreign / preserved entries (opaque, never parsed)
```

Paths are part of the format:

| Path | Rule |
|---|---|
| `elements/<model raw>-<shard>.json` | `model raw` must be a valid Model persistent id; `shard` is a non-negative decimal integer |
| `tables/<name>.json` | `<name>` must be a table this build registers; an unknown name is a refusal, not a foreign entry |
| `textures/<key>` | `key` is `<32 lowercase hex>.png` or `.jpg`; the hex is the first 32 characters of the image's SHA-256 |
| `resources/<kind>/<key>` | `kind ∈ {font,xref,image,pointcloud}`; `key` is `<32 lowercase hex>.<ext>` with an extension whitelist (`pointcloud`: `las`, `ply`, `xyz`, `asc`, `pts`, `ptx`, `pcd`, `csv`) |
| `raw/*` | Foreign entries; not modelled, only copied |
| `manifest.json` | Plain JSON; not in its own `entries` (a self-referential hash has no fixed point) |

The entry set is **decided by the current document data**, not "whatever was in the
previous archive and was not modified":

```text
new entry set = live element shards
              ∪ shards touched by this commit (including their previous locations)
              ∪ currently present tables
              ∪ currently present textures/resources
              ∪ foreign entries recorded in the manifest
```

Old shards of deleted layouts/blocks/models are not copied back, so they cannot
"come back" on reopen.

## zip rules

- Every entry this build writes is a **`Stored`** entry (uncompressed); the
  payload itself is one zstd frame. Thus the zip `compressed_size` is the
  manifest's `len_c`, and the CRC is the CRC of the stored bytes.
- Foreign entries are copied with their original compression method (possibly
  deflate); this build never decodes them, only preserves the bytes.
- Entries are written in lexicographic path order, with `manifest.json` last.
- Every zip entry uses the fixed default timestamp, so the same snapshot does not
  change bytes because of the wall clock.
- An archive may not contain two entries with the same name.

## `manifest.json`

```json
{
  "format": {"read": 2, "write": 2, "minor": 4},
  "generator": "yacr/0.1.16",
  "document_uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "open_revision": 0,
  "saved_revision": 7,
  "saved_at": "2026-11-18T00:00:00Z",
  "shard_map": {
    "351843720888320": ["elements/351843720888320-0.json"]
  },
  "entries": [
    {
      "path": "document.json",
      "codec": "zstd",
      "sha256": "<64 lowercase hex>",
      "sha256_c": "<64 lowercase hex>",
      "len": 1234,
      "len_c": 567,
      "crc": 22136,
      "foreign": false
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `format.read` | The container/entry codec generation the reader must support; currently `2` |
| `format.write` | The generation the writer emits; currently `2` |
| `format.minor` | The feature tier this document actually uses (per document; see [versioning.md](versioning.md)) |
| `generator` | Writer identifier for diagnostics |
| `document_uuid` | Document-level UUID; Save As creates a new one, element GUIDs are preserved |
| `open_revision` | Import baseline revision; **never advanced by saving** |
| `saved_revision` | The revision of the last successful save; seeds the in-memory revision on open |
| `saved_at` | A caller-formatted timestamp or `null`; the store does not read a clock |
| `shard_map` | `raw model id (decimal string) → that model's element shard paths (sorted)` |
| `entries` | One row per entry except `manifest.json`, sorted by `path` |

`entries[]` fields:

| Field | Meaning |
|---|---|
| `path` | zip entry path; non-empty and unique |
| `codec` | `zstd` / `raw` / `opaque` |
| `sha256` | SHA-256 of the **logical bytes** (after decoding), lowercase hex |
| `sha256_c` | SHA-256 of the **stored bytes** (zstd frame or raw bytes); exactly `null` for `opaque` |
| `len` | Logical byte length |
| `len_c` | Stored byte length, i.e. the zip `compressed_size` |
| `crc` | CRC-32 recorded in the zip central directory; for this build's `Stored` entries it is the stored payload's CRC |
| `foreign` | Whether this build only copies the entry and never parses it |

Strict manifest rules:

- `manifest.json` must not list itself;
- `entries` is sorted by `path`; duplicate paths are refused;
- `shard_map` keys must be decimal model ids, values must be sorted string arrays;
- every hash must be 64 lowercase hex digits; uppercase or a wrong length is
  refused;
- unknown manifest fields are refused — a newer writer's field would be dropped by
  the next save, so the reader must not pretend to understand it.

### Hash constraints for `opaque` / `raw` / `zstd`

| codec | `sha256_c` | Other constraints |
|---|---|---|
| `zstd` | Required | zip entry must be `Stored`; `len_c == zip.compressed_size == zip.size` |
| `raw` | Required, and `sha256_c == sha256` | zip entry must be `Stored`; `len == len_c` |
| `opaque` | Must be `null` | Copied only; zip `size == len` is still checked |

## Codecs

### `zstd`

A modelled JSON entry is one standard RFC 8878 zstd frame. The implementation uses
pure-Rust `structured-zstd =0.4.3`, a fixed level **6**, and pledges the content
size in the frame header.

- Writer: the JSON is materialised as bytes, then compressed into one frame, so
  `sha256_c` is computable before the zip entry starts.
- Reader: verify the frame bytes against `sha256_c` and `len_c`, read the declared
  frame length, require it to equal the manifest's `len`, allocate exactly `len`,
  then decode; verify the decoded `sha256` and length again.
- A lying frame header cannot drive the allocation: the declared size is compared
  with the manifest before any block is decoded.
- The level and implementation version are format constants, not tuning knobs.
  Changing either changes every archive's bytes and is a format change.

### `raw`

`textures/<key>` and `resources/<kind>/<key>` carry the bytes themselves. They
still go through the same `len`/`sha256`/CRC checks, just without a frame.

### `opaque`

A foreign entry. This build does not read, decode or re-compress it; the next save
copies it with `raw_copy_file`. The manifest inherits its record from the source
archive (including the source CRC) and checks that it still agrees with the zip
central directory.

- An entry **not listed** in the manifest automatically becomes foreign.
- An entry **listed with `foreign: false`** that this build does not model is not
  "foreign": the reader refuses it with `ymodel.unsupported_minor`, because the
  next save would drop it.
- A foreign path colliding with a modelled path, or a foreign entry that cannot
  be read back, fails explicitly (`ymodel.foreign_entries_unreadable`) instead of
  overwriting or dropping it.

## Integrity

The read order is fixed:

1. Read `manifest.json`; probe only `format` and run the version gate immediately,
   **before** parsing the rest of the manifest. This way a previous-generation
   archive gets `ymodel.unsupported_version` rather than a missing-field
   `ymodel.invalid_document`.
2. For every listed entry, perform O(1) checks: it exists, the zip CRC matches,
   `compressed_size == len_c`; a modelled entry must be `Stored`; a foreign entry
   must also satisfy `size == len`.
3. Before decoding, verify the stored bytes: `sha256_c` and `len_c`; for zstd,
   also verify the frame length and the logical hash.
4. Unlisted entries, or entries with `foreign: true`, are never opened as document
   content. They are reported as `foreign_entries` and preserved on the next save.

Limits:

| Limit | Value | Notes |
|---|---:|---|
| Logical/stored length of one entry | 1 GiB | Refuse an astronomical manifest claim before allocating |
| One embedded resource | 32 MiB | `resource.budget.entry` |
| Web serialization budget | 256 MiB | Passed by the carrier to the sink; checked per chunk, aborted when exceeded (`web.persistence_too_large`) |

## Determinism

Two saves of the same snapshot produce byte-identical archives:

- entries are sorted by path;
- every zip entry is `Stored` with the fixed default timestamp;
- every frame is produced by the pinned codec version at the fixed level;
- foreign entries are copied byte-for-byte;
- `saved_at` is passed by the caller, not read from a clock; two saves are
  byte-identical only when the caller passes the same value. The host save path
  does pass a real time, so saves at different times are not promised to be
  byte-identical.

**Bytes are not promised across builds**: `serde_json` key order depends on the
features enabled in that build; JSON objects are unordered and every reader here
matches by name. Tests must not pin key order or treat cross-build byte
differences as a compatibility problem.

## Read/write algorithms

### Open

```text
open zip
  → read manifest (probe format first, then parse fully)
  → version gate
  → entry existence / CRC / length / Stored checks
  → check shard_map matches the elements/ entries
  → document.json → schema/classes.json → tables/models.json
  → tables/* → resources/* → textures/* → elements/*
  → seed the in-memory revision from saved_revision
```

### Save

```text
take dirty shards/tables/header from ChangeScope
  → compute the live entry set
  → unique temp file foo.ymodel.<pid>-<nonce>.tmp in the same directory
  → raw-copy untouched entries that still exist; re-encode dirty entries
  → write manifest.json last
  → fsync
  → reopen and verify the manifest and every entry's hash/length/CRC
  → atomic replace (write .bak first, then rename / ReplaceFileW)
  → saved_revision := revision; clear dirty; discard the recovery snapshot
  → clean up orphan .tmp files
```

Carrier differences and recovery snapshots are in [persistence.md](persistence.md).

## Inspection tools

```bash
# The manifest is plain text
unzip -p doc.ymodel manifest.json | jq .

# Modelled JSON entries are zstd frames
unzip -p doc.ymodel document.json | zstd -d | jq .
unzip -p doc.ymodel tables/layers.json | zstd -d | jq '.[0]'
unzip -p doc.ymodel elements/351843720888320-0.json | zstd -d | jq '.[0]'

# List every entry
unzip -l doc.ymodel

# Foreign entries are usually readable directly (compression is the original writer's)
unzip -p doc.ymodel raw/whatever.bin | file -
```

## Failure markers

Container-level stable markers (the complete list is in [reference.md](reference.md)):

| Marker | Meaning |
|---|---|
| `ymodel.unsupported_version` | `format.read` is not the generation this build supports |
| `ymodel.unsupported_minor` | `format.minor` is newer, or a listed modelled entry is unknown to this build |
| `ymodel.invalid_document` | Malformed archive: missing entry, bad hash/length/CRC, invalid JSON, invalid key |
| `ymodel.foreign_entries_unreadable` | A foreign entry could not be preserved |
| `ymodel.unrepresentable_model` | The writer met a Model key it could not read back; refuses to produce an archive its own reader rejects |
| `ymodel.conflict` | The file on disk changed after it was opened |
| `web.persistence_too_large` | The carrier's serialization budget was exceeded |

Native hosts currently have **no** mapping from these version refusals to a process
exit code: the **8** in ADR-0037 D13 is still a plan. Other hosts are marker-based
too; wasm/browsers have no process exit code.
