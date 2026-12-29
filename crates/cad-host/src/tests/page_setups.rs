//! The named page-setup library: the host read and the save → reopen round trip.
//!
//! The store is session state that the `.ymodel` header carries
//! (`document.json` → `variables.page_setups`), so these contracts run through
//! the real command funnel, the real archive encode/decode and the real read
//! seam — never through a stubbed store.

use super::*;
use cad_app::{ExtendedCommandId, LayoutPayload};
use cad_platform::LoadedArchive;

use super::ymodel as ymodel_tests;
include!("page_setups_chunks/page_setups.rs");
include!("page_setups_chunks/psetupin_import.rs");
