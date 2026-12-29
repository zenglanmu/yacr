//! Pure model of a table cell's stored format triple (moved down from
//! `cad-app` so `TableCellGeometry` can carry it: the format triple is document
//! data, not a command-layer view).
//!
//! A cell's format is the three source fields **verbatim**:
//! `data_type` / `unit_type` / `format_string`. Nothing here normalises or
//! rewrites the stored strings; parsing happens on a copy and only decides
//! whether the triple is one this model can render.
//!
//! # What `render` covers (and what it refuses)
//!
//! The only numeric subset this model renders is the one whose format codes
//! have a documented meaning:
//!
//! * `%lu2` — decimal linear-unit format (the other `%lu` values: scientific
//!   `1`, engineering `3`, architectural `4`, fractional `5`, current `6` are
//!   refused rather than guessed);
//! * `%pr0`..`%pr8` — precision in decimal places;
//! * `%zs4` / `%zs8` / `%zs12` — suppress leading zeros / trailing zeros /
//!   both (the architectural-only `1` / `2` / `3` are refused);
//! * `%ds<code>` — decimal separator, a printable ASCII code;
//! * `%th<code>` — thousands separator, a printable ASCII code;
//! * `%ps[<prefix>,<suffix>]` — prefix and suffix (`%ps[,<suffix>]` is suffix
//!   only and `%ps[<prefix>]` is prefix only);
//! * `%ct8[<factor>]` — a finite, non-zero conversion multiplier.
//!
//! A literal character outside a `%` code, an unknown code, a duplicate code,
//! a missing `%lu2` / required `%pr`, or a code that does not belong to the
//! selected data type is a conflict and is refused with the stable code
//! [`FORMAT_CONFLICT_CODE`] (`tabledit.format_conflict`).
//!
//! `Decimal Number` renders with `%lu2`, a required `%pr`, and any of the
//! remaining codes above. `Whole Number` renders with `%lu2` plus `%th` and
//! `%ps` only: precision, decimal separation, zero suppression and conversion
//! are not applicable to whole numbers and are refused. `General` renders
//! unformatted text/numbers with an empty format string, and `Text` renders
//! text only. `Percentage`, `Currency`, `Date`, `Angle` and `Point` are
//! recognised data types and are stored verbatim, but this model renders them
//! explicitly unsupported (same `tabledit.format_conflict` code) rather than
//! inventing their formatting rules.
//!
//! The supported unit types are the value unit kinds (`Unitless`, `Distance`,
//! `Angle`, `Area`, `Volume`, `Currency`, `Percentage`); a data type only
//! accepts the unit kinds listed in [`TableCellDataType::allows_unit`].
//!
//! Rounding for `%pr` uses Rust's standard fixed-point formatting. Prefixes and
//! suffixes wrap the formatted number; the conversion factor multiplies the
//! value before precision formatting; trailing-zero suppression runs before
//! leading-zero suppression (so `0.0000` with both stays `0`).

use std::fmt;
include!("format_conflict.rs");
include!("parse_render.rs");
