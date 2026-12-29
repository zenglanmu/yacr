//! Grip **modes** and the mode-session state — the pure, zero-write half of the
//! multi-mode grip interaction.
//!
//! ## The documented cycle
//!
//! A selected grip starts in [`GripMode::Stretch`]. Each `Space`/`Enter` advances
//! to the next mode of [`GRIP_MODE_ORDER`], and the cycle never ends:
//!
//! `Stretch → Move → Rotate → Scale → Mirror → Stretch → …`
//!
//! The order is the one recorded by the reference help ("the grip mode order
//! is: Stretch / Move / Rotate / Scale / Mirror", captured in `NOTES-ROUND15`
//! §1.3). It lives here, once, so a later host key path, status projection and
//! grip menu cannot drift from each other: [`GripMode::next`],
//! [`GripMode::previous`] and [`GRIP_MODE_ORDER`] are the same sequence in two
//! directions.
//!
//! ## Copy and the base point are **not** modes
//!
//! * **`Copy`** is an option *within* every mode, not a sixth mode: the reference
//!   help is explicit that "Copy is not a grip mode". [`GripMode`] therefore has
//!   no `Copy` variant, and [`GripModeState`] carries the copy flag beside the
//!   mode instead — entering another mode never turns copying on or off.
//! * **The base point** is the point a non-stretch mode is computed around. It
//!   defaults to the grip that was selected (the behaviour the current single
//!   drag already has: `GripDrag::from`), and the "Base point" option lets the
//!   user replace it with a picked point during any mode. That is
//!   [`GripBasePoint`] / [`GripModeState::set_base_point`], again a value beside
//!   the mode. `Copy` and the base point survive mode cycling.
//!
//! ## What this module deliberately does not do
//!
//! It is state only: no drawing, no transaction, no history, no marker, no host
//! event and no command. Cycling a mode here returns a value and writes nothing
//! (a contract test pins that only the in-memory state changes). The decisions
//! that need a host are recorded here and implemented there:
//!
//! * `Space`/`Enter` are what a host calls [`GripModeState::next_mode`] for. The
//!   host's routing lives in `cad-host` (`input/grip_session.rs`), where the
//!   session value beside this mode state is held.
//! * `Esc` discards the uncommitted session state and **keeps** edits already
//!   committed by a click (one commit = one transaction = one undo step, as the
//!   existing `GRIPSTRETCH` contract states). The two-level rule is implemented
//!   by the host, which owns the session; `grips/session.rs` holds the state
//!   half.
//! * A multi-selection whose objects share a coincident grip offers modes only,
//!   with no object- or grip-specific options. That rule is applied by
//!   `grips/menu.rs` to object-specific rows; the mode list itself is always the
//!   same five entries.
//!
//! [`GripModeState`] is `Copy`, so a caller can snapshot it before a pure step
//! (a key press, a preview) and keep the previous state for free. Nothing in this
//! module allocates, reads a clock, or depends on a session.

use cad_domain::Point3;

use super::REASON_NON_FINITE_TARGET;
include!("mode_order.rs");
