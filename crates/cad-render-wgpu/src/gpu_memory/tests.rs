//! Host-run contracts for the GPU memory ledger, budget and report.
//!
//! Nothing here needs a GPU: the ledger, the budget arithmetic and the refusal
//! contents are plain data, which is exactly why they are testable in the
//! ordinary `cargo test -p cad-render-wgpu` instead of only being observable as a
//! dead session on a machine with a card.

use super::vram::VramSummary;
use super::*;
use std::sync::Arc;
include!("mip_chain.rs");
