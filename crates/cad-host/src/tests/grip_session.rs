//! The host-side **grip session** contracts: a click makes a handle hot, a drag
//! still commits, `Space`/`Enter` cycle the mode, the first `Esc` ends the
//! session only, `Move` is a real one-transaction translation and the
//! preview-less transform modes refuse by name.
//!
//! These are synthetic contracts over `HostCore` (no window, no GPU): they drive
//! the request sequence the session emits and then read the real database,
//! history and session state. Nothing here is render or pixel evidence.
use super::*;
include!("grip_session_chunks/click_grip.rs");
include!("grip_session_chunks/base_point.rs");
