//! The writable property surface of the properties panel: one accepted grammar
//! per key, plus the canonical projection a reader sees.
//!
//! Every value the write path accepts is a **string with a documented grammar**
//! (never a loosely parsed number), and every value it writes has a **canonical
//! form** this module also produces. A caller can therefore read a value,
//! present it, and write it back unchanged: the same write applied twice is the
//! same state (idempotent), and no input is silently clamped or rounded.
//!
//! ## Accepted grammar (case-sensitive canonical form; symbols and the `aci:`
//! ## / hex prefixes are matched case-insensitively on input)
//!
//! | key | accepted value | stored |
//! |---|---|---|
//! | `layer` | an existing layer **name** (exact first, then a unique ASCII case-insensitive match) | [`DbEntity::layer`] |
//! | `color` | `ByLayer`, `ByBlock`, `aci:N` (`N` in `0..=256`), `#RRGGBB` | [`EntityColor`] |
//! | `linetype` | `ByLayer`, `ByBlock`, or an existing linetype **name** | [`EntityLineType`] |
//! | `lineweight` | `ByLayer`, `ByBlock`, `Default`, or a canonical millimetre value (below) | [`EntityLineWeight`] |
//! | `transparency` | `ByLayer`, `ByBlock`, or a decimal integer `0..=90` (transparency **percent**) | [`EntityTransparency`] |
//!
//! `text` is deliberately **not** accepted here: it has its own command
//! (`TEXTEDIT` / `set_selected_text`) with its own newline policy.
//!
//! Names are canonicalised to the drawing table's own spelling: an exact match
//! wins, a case-insensitive fallback is accepted only when it is unambiguous, and
//! the stored/printed name is the table entry's. `ByLayer` / `ByBlock` stay
//! symbolic for every attribute — a linetype the importer resolved to a pattern
//! while its source said `ByLayer` reads as `ByLayer` and writes back as the
//! symbolic value.
//!
//! ## Storage conversions (done exactly once, in one place)
//!
//! * **color** — ACI `0` is ByBlock and ACI `256` is ByLayer (both symbolic).
//!   ACI `1..=255` maps to the canonical sRGB triple in [`aci`]; `#RRGGBB` is
//!   stored verbatim. The canonical projection prints an ACI index only when the
//!   stored sRGB triple is an exact palette entry, using the **lowest** such
//!   index (the palette repeats some colours, so `aci:10` canonicalises to
//!   `aci:1`); every other true colour prints as `#RRGGBB`.
//! * **lineweight** — the database stores millimetres in `f32` (the importer
//!   divides the source's 1/100 mm integer by 100). Input is matched against the
//!   canonical AutoCAD list (`0.00, 0.05, 0.09, 0.13, 0.15, 0.18, 0.20, 0.25,
//!   0.30, 0.35, 0.40, 0.50, 0.53, 0.60, 0.70, 0.80, 0.90, 1.00, 1.06, 1.20,
//!   1.40, 1.58, 2.00, 2.11` mm); the stored value is that constant, not a
//!   re-parse of the string. Anything else is refused, never snapped.
//! * **transparency** — the input is the AutoCAD **percent transparent**
//!   (`0` = opaque, `90` = most transparent), or the symbolic `ByLayer` /
//!   `ByBlock` (the stored value is symbolic in both cases and resolves at draw
//!   time). The database stores **opacity** (`1.0` = opaque), so the numeric
//!   conversion is `opacity = 1.0 − percent / 100`; the
//!   canonical projection is `round((1.0 − opacity) · 100)`. The no-op rule
//!   compares the projected **percentage**, so re-writing the value the panel
//!   displays never creates an undo entry even when the stored float was
//!   quantised from an imported transparency byte.
//!
//! ## Why `layer` prints a name but the row prints `name (id)`
//!
//! [`PropertyRow`](crate::PropertyRow) is display text (`"WALLS (3)"`); a write
//! target must be the **name**. [`property_value`] returns the round-trippable
//! name, so a consumer reads it from here and never from the display row.
//!
//! ## How the panel reads these values
//!
//! The `color`, `linetype`, `lineweight` and `transparency` rows emitted by
//! `crate::selection` carry **this module's projection verbatim**, so the string
//! a row shows can be sent straight back to `SETENTITYPROPERTY` unchanged
//! (a re-write of the same value is a no-op). `layer` is the documented
//! exception above: its row keeps the display text and a writer takes the bare
//! name from [`property_value`].

mod aci;
include!("canonical_aci.rs");
use cad_domain::{CadError, CadResult, LayerId};
include!("supported_keys.rs");
