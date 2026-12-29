//! Storage Access Framework (SAF) bridge — **Android only**.
//!
//! The Kotlin lane (`io.github.zenglanmu.yacr.MainActivity`) owns the `ACTION_OPEN_DOCUMENT`
//! / `ACTION_CREATE_DOCUMENT` pickers and the `ContentResolver` transfer, and
//! exposes the interaction through these **instance** methods (the picker/read
//! slot is the first five; the synchronous read, write and sibling `.bak` create
//! are the Rust-initiated helpers the save path needs):
//!
//! ```text
//! documentLaunchOpen(String?): void
//! documentLaunchSave(String): void
//! documentReadUri(String): void   // starts a worker read; poll the snapshot
//! documentStagingPath(): String   // app-cache file Rust fills for one save
//! documentWriteUriFromPath(String, String): void
//! documentReadUriSyncToPath(String): String?   // null = absent
//! documentWriteSiblingBackupFromPath(String, String): boolean
//! documentSnapshot(): Object[]
//! ```
//!
//! `documentSnapshot()` returns
//! `[Integer state, String? uri, String? name, String? error, byte[]? bytes, String? stagedPath]`
//! with state codes `NONE = 0`, `LOADING = 1`, `OK = 2`, `CANCELLED = 3`,
//! `FAILED = 4`. It **consumes** the terminal states (`OK`/`CANCELLED`/`FAILED`):
//! the next call answers `NONE` unless a new interaction is in flight. `LOADING`
//! is not consumed.
//!
//! `documentReadUri` only *starts* a read (the Kotlin worker thread owns the
//! `ContentResolver` call); the outcome arrives later as an `OK` snapshot. An open
//! is either the already-read `bytes` (small documents, legacy shape) or a
//! `stagedPath` in the app cache (large documents): Kotlin streams the provider
//! into that file instead of growing the Java heap, and Rust reads and deletes it.
//! A save target has neither (`bytes == null && stagedPath == null`); that
//! nullness is the only open/save discriminator available to this side. The Rust
//! caller additionally arms the expected [`cad_platform::FilePurpose`] and
//! cross-wires nothing (see `platform::saf_event`).
//!
//! # Threading
//!
//! The Activity object arrives as the implicit `this` of the frozen JNI
//! callbacks (`nativeSurfaceCreated`/`nativeAssetsReady`); there is no separate
//! Java helper class and no `FindClass`. [`capture`] stores the `JavaVM` and the
//! Activity's global reference once. Every later call attaches the current thread
//! when needed, pushes one bounded local frame, clears a pending Java exception on
//! error, and pops the frame. All failures become explicit `Err(String)` or
//! [`SafState::Failed`] — never a fabricated success.

use std::sync::OnceLock;

use jni::objects::{GlobalRef, JByteArray, JObject, JObjectArray, JString, JValue};
use jni::{JNIEnv, JavaVM};

use crate::platform::SafState;
include!("activity_class.rs");
