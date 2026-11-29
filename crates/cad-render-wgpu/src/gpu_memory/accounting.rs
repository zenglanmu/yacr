//! The accounting ledger, the drop guard that keeps it honest, and the public
//! report/refusal types.
//!
//! # How the counters stay correct without a per-frame scan
//!
//! Every GPU resource cluster the renderer owns ([`crate::GpuBatch`], an
//! instance/arc stream, a merged mesh chunk, a pulled segment, a mask, an image
//! quad, a texture, a uniform page, an offscreen target, …) holds one or two
//! [`GpuCharge`] values. A charge
//!
//! * adds its bytes to its category (and to the total, and to the peak) when it
//!   is constructed, next to the `create_buffer`/`create_texture` call, and
//! * **subtracts them again when it is dropped**, which happens at exactly the
//!   same moment the `wgpu::Buffer`/`wgpu::Texture` handle it charged is dropped.
//!
//! That symmetry is the whole point: the release cannot be forgotten at one of
//! the many destruction paths (`clear_batches`, a suffix commit's truncation, the
//! garbage collectors, a discarded [`PreparedUpload`](crate::PreparedUpload), a
//! device loss teardown), because Rust runs it for every one of them. Nothing
//! walks the resident scene at report time or per frame — a report is a handful
//! of atomic loads.

#![allow(unused_imports, unused_macros)]
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use super::budget::{BudgetSource, GpuBudget, ResolvedBudget};
use super::vram::VramSummary;

mod gpu_memory_category;
pub(crate) mod new;
pub(crate) use gpu_memory_category::{AllocatorFacts, GpuMemoryLedger};
pub use gpu_memory_category::{
    GpuMemoryCategory, GpuMemoryRefusal, GpuMemoryRefusalOrigin, GpuMemoryReport, GpuMemorySource,
};
pub use new::texture_bytes;
pub(crate) use new::{saturating_sub, texture_alloc_bytes, GpuCharge};
