//! The resident CPU base: one shared prefix plus the segments appended since it.
//!
//! A full build produces a prefix and no segments. An accepted incremental
//! append pushes one segment; the prefix is never re-materialised, which is
//! what makes the append O(changed) instead of O(scene).
//!
//! # Per-batch `Arc` payload and release
//!
//! Each prefix/segment owns a [`BatchSet`]: one `Arc<RenderBatch>` per batch
//! behind a shared lock. The granularity is what makes a single-entity in-place
//! update possible ([`ResidentScene::replace_batch`] swaps one `Arc` and never
//! copies the other batches), and the shared lock is what lets the engine
//! release the CPU geometry **once the GPU has committed it**. A released set
//! keeps metadata-only batches (origin, topology, style, texture/PBR keys,
//! draw order) and drops every geometry payload; [`ResidentScene::materialized`]
//! then fails with [`MissingCpuPayload`] instead of returning empty batches.
//! A payload release never changes scene identity: identity is the
//! `BatchSet` allocation plus its content generation, and only
//! [`ResidentScene::replace_batch`] bumps that generation.
//!
//! # Invariants
//!
//! * `appended` segments never carry `images`/`masks`. The append gate
//!   (`super::appendable_delta`) refuses such deltas, because the engine's append
//!   path deliberately keeps the resident textures/masks (it uploads them only
//!   for a non-append base change). [`ResidentScene::images`] /
//!   [`ResidentScene::masks`] therefore always come from the prefix.
//! * a segment is only ever appended; a full build replaces the whole resident
//!   scene (`from_prefix`), so a stale segment can never survive a rebuild.
//! * identity is pointer identity of the prefix, of every segment's
//!   `Arc<SceneDelta>`, and of every segment's `BatchSet`, plus the batch-set
//!   content generation ([`ResidentScene::same_as`]), never content equality.
//!   Releasing the payload does not change any of those; replacing a batch bumps
//!   exactly one generation, which is what the engine's append admission must
//!   observe.
#![allow(unused_imports, unused_macros)]
use std::fmt;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use cad_domain::TaskStamp;
use cad_scene::{ImageBatch, MaskBatch, RenderBatch, SceneDelta};

mod from_owned;
mod payload_state;
#[cfg(test)]
#[path = "resident_tests.rs"]
mod tests;
pub(crate) use payload_state::{BatchPayload, BatchSet, Segment};
pub use payload_state::{MissingCpuPayload, PayloadState, ResidentScene};
