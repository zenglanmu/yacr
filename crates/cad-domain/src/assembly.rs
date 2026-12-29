//! Persisted assembly mates (`tables/mates.json`, format minor 37).
//!
//! One row names **whole component entities** (the `INSERT` block references),
//! the mate kind and, for a distance mate, its value. The solved placement is
//! ordinary `INSERT` transform data; this table only records the relationship,
//! so a later move can re-apply it. Absent table = no mates.

use serde::{Deserialize, Serialize};
use serde_json::Value;
include!("mate_cap.rs");
include!("kind_tokens.rs");
