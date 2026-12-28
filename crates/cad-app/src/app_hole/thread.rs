//! `THREAD <nominal>`: the cosmetic thread decoration appended to a hole.
//!
//! The machining cut is unchanged. `THREAD <nominal>` appends one
//! **construction `CIRCLE`** in model space on the hole's top plane: the centre
//! is the hole centre at the hole's top `z` (the top display bound for the
//! explicit form, for `POINT` the point's `z` when strictly inside the body and
//! the body top otherwise, and the selected face centroid for the `FACE` form),
//! the radius is `nominal / 2` and the normal is world `+Z` (the circle lies
//! in the world XY plane). It is display/sketch metadata only: the existing feature
//! profile builders skip `render_attributes.construction` rows, so the circle
//! never contributes to a sketch profile, extrude, sweep or loft. The `.ymodel`
//! format already carries `render_attributes.construction` (minor 81), so no
//! schema or `FORMAT_MINOR` change is needed.
//!
//! Validation runs before selection or any kernel work. When `thread_standard`
//! names a standard thread — one of the 26 ISO metric coarse or fine
//! designations in [`METRIC_THREADS`] (`M3`..`M36x3`), one of the 23
//! unified inch UNC/UNF designations in [`INCH_THREADS`] (`#4-40`..`1-1/4-12`),
//! one of the 9 BSPP (ISO 228) parallel pipe designations in
//! [`PIPE_THREADS`] (`G1/8`..`G2`), one of the 9 BSPT (ISO 7-1 / BS 21)
//! taper pipe designations in [`BSPT_THREADS`] (`R1/8`..`R2`), or one of the
//! 9 NPT (ASME B1.20.1) taper pipe designations in [`NPT_THREADS`]
//! (`NPT1/8`..`NPT2`) — the name is resolved case-insensitively by
//! [`thread_standard`] (unknown or damaged strings are `hole.thread`) and the
//! main hole `diameter` must equal that standard's tap-drill diameter within
//! `1e-6` (`hole.thread_standard`). The BSPP `G`, BSPT `R` and NPT tables stay
//! separate: `G1/2` needs `19.0`, `R1/2` needs `18.5` and `NPT1/2` needs
//! `18.259`. Only the canonical slash/hyphen spelling is accepted, and
//! `R`/`r` and `NPT`/`npt` match case-insensitively.
//! Only then does the existing nominal validation run: a non-finite or
//! non-positive nominal (or one above [`HOLE_MAX_THREAD_NOMINAL`]) is
//! `hole.thread`; a nominal not larger than the main hole diameter is
//! `hole.thread_diameter`. The counterbore/countersink mouth diameter is not
//! the main hole diameter and does not enter that comparison: only
//! `thread_nominal > hole diameter` is required. A numeric `THREAD <nominal>`
//! has `thread_standard == None` and keeps the old checks (no tap-drill
//! validation).
//!
//! A designation absent from the standard tables is also resolved as a custom metric
//! thread `M<major>x<pitch>` (case-insensitive `M`/`m` and `x`/`X`) or a
//! custom metric trapezoidal thread `Tr<major>x<pitch>` (case-insensitive
//! `Tr`/`TR`/`tr` and `x`/`X`): both numbers are finite positive plain
//! decimals, the pitch is smaller than the major diameter and neither exceeds
//! [`HOLE_MAX_THREAD_NOMINAL`]. Its tap-drill diameter is `major - pitch`
//! (same `1e-6` tolerance and `hole.thread_standard` refusal), the main hole
//! must match it, and the payload's `thread_nominal` must be the
//! designation's major diameter within `1e-6` (`hole.thread` otherwise). The
//! canonical designation is `M<major>x<pitch>` / `Tr<major>x<pitch>` (prefix
//! `M` or `Tr`, separator `x` lowercase, trailing zeros dropped). The table
//! lookup runs first, so a listed standard keeps its own nominal and tap
//! drill.

use super::*;
use cad_db::{DbEntity, DbObject, EntityRenderAttributes};
use cad_domain::Revision;

/// Largest accepted thread nominal diameter; matches the `HOLE_MAX_DEPTH`
/// bound the grammar seam uses for lengths.
pub(super) const HOLE_MAX_THREAD_NOMINAL: f64 = 1_000_000.0;

/// One ISO metric thread: the designation, nominal (major) diameter, pitch
/// (coarse for the bare `M<d>` names, fine for the `M<d>x<pitch>` names) and
/// tap-drill diameter, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MetricThread {
    /// Canonical designation: `M` uppercase and the pitch separator `x`
    /// lowercase (`M6`, `M8x1`).
    pub(super) name: &'static str,
    /// Nominal (major) diameter: also the cosmetic circle diameter.
    /// Documented for the table; the grammar already stores the nominal in
    /// `thread_nominal` and the host only reads `name`/`tap_drill`.
    #[allow(dead_code)]
    pub(super) nominal: f64,
    /// ISO metric pitch (documented; never enters the validation).
    #[allow(dead_code)]
    pub(super) pitch: f64,
    /// Tap-drill hole diameter required for this standard.
    pub(super) tap_drill: f64,
}

/// The supported ISO metric coarse and fine thread table (the single Rust
/// source; the front-end `METRIC_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel and
/// the grammar resolves only the nominal). The bare `M<d>` entries are the
/// coarse threads, the `M<d>x<pitch>` entries the common fine threads; each
/// `tap_drill` is the common metric tap-drill diameter for that designation.
pub(super) const METRIC_THREADS: [MetricThread; 26] = [
    MetricThread {
        name: "M3",
        nominal: 3.0,
        pitch: 0.5,
        tap_drill: 2.5,
    },
    MetricThread {
        name: "M3x0.35",
        nominal: 3.0,
        pitch: 0.35,
        tap_drill: 2.7,
    },
    MetricThread {
        name: "M4",
        nominal: 4.0,
        pitch: 0.7,
        tap_drill: 3.3,
    },
    MetricThread {
        name: "M4x0.5",
        nominal: 4.0,
        pitch: 0.5,
        tap_drill: 3.5,
    },
    MetricThread {
        name: "M5",
        nominal: 5.0,
        pitch: 0.8,
        tap_drill: 4.2,
    },
    MetricThread {
        name: "M5x0.5",
        nominal: 5.0,
        pitch: 0.5,
        tap_drill: 4.5,
    },
    MetricThread {
        name: "M6",
        nominal: 6.0,
        pitch: 1.0,
        tap_drill: 5.0,
    },
    MetricThread {
        name: "M6x0.75",
        nominal: 6.0,
        pitch: 0.75,
        tap_drill: 5.2,
    },
    MetricThread {
        name: "M8",
        nominal: 8.0,
        pitch: 1.25,
        tap_drill: 6.8,
    },
    MetricThread {
        name: "M8x1",
        nominal: 8.0,
        pitch: 1.0,
        tap_drill: 7.0,
    },
    MetricThread {
        name: "M10",
        nominal: 10.0,
        pitch: 1.5,
        tap_drill: 8.5,
    },
    MetricThread {
        name: "M10x1.25",
        nominal: 10.0,
        pitch: 1.25,
        tap_drill: 8.8,
    },
    MetricThread {
        name: "M12",
        nominal: 12.0,
        pitch: 1.75,
        tap_drill: 10.2,
    },
    MetricThread {
        name: "M12x1.25",
        nominal: 12.0,
        pitch: 1.25,
        tap_drill: 10.8,
    },
    MetricThread {
        name: "M14x1.5",
        nominal: 14.0,
        pitch: 1.5,
        tap_drill: 12.5,
    },
    MetricThread {
        name: "M16",
        nominal: 16.0,
        pitch: 2.0,
        tap_drill: 14.0,
    },
    MetricThread {
        name: "M16x1.5",
        nominal: 16.0,
        pitch: 1.5,
        tap_drill: 14.5,
    },
    MetricThread {
        name: "M18x1.5",
        nominal: 18.0,
        pitch: 1.5,
        tap_drill: 16.5,
    },
    MetricThread {
        name: "M20",
        nominal: 20.0,
        pitch: 2.5,
        tap_drill: 17.5,
    },
    MetricThread {
        name: "M20x1.5",
        nominal: 20.0,
        pitch: 1.5,
        tap_drill: 18.5,
    },
    MetricThread {
        name: "M24",
        nominal: 24.0,
        pitch: 3.0,
        tap_drill: 21.0,
    },
    MetricThread {
        name: "M24x2",
        nominal: 24.0,
        pitch: 2.0,
        tap_drill: 22.0,
    },
    MetricThread {
        name: "M30",
        nominal: 30.0,
        pitch: 3.5,
        tap_drill: 26.5,
    },
    MetricThread {
        name: "M30x2",
        nominal: 30.0,
        pitch: 2.0,
        tap_drill: 28.0,
    },
    MetricThread {
        name: "M36",
        nominal: 36.0,
        pitch: 4.0,
        tap_drill: 32.0,
    },
    MetricThread {
        name: "M36x3",
        nominal: 36.0,
        pitch: 3.0,
        tap_drill: 33.0,
    },
];

/// One unified inch thread (UNC coarse or UNF fine): the designation, nominal
/// (major) diameter, pitch and tap-drill diameter, in millimetres. The
/// designation keeps its slash, hyphen and leading number sign (`#4-40`,
/// `1/4-20`, `5/8-11`); the pitch is `25.4 / TPI` and the tap drill is the
/// standard inch drill size converted to millimetres (`inch * 25.4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct InchThread {
    /// Canonical designation such as `#4-40` (UNC), `1/4-20` (UNC) or
    /// `1/4-28` (UNF).
    pub(super) name: &'static str,
    /// Nominal (major) diameter: also the cosmetic circle diameter.
    /// Documented for the table; the grammar already stores the nominal in
    /// `thread_nominal` and the host only reads `name`/`tap_drill`.
    #[allow(dead_code)]
    pub(super) nominal: f64,
    /// Unified pitch in millimetres (`25.4 / TPI`; documented, never enters
    /// the validation).
    #[allow(dead_code)]
    pub(super) pitch: f64,
    /// Tap-drill hole diameter required for this standard.
    pub(super) tap_drill: f64,
}

/// The supported unified inch UNC/UNF thread table (the single Rust source;
/// the front-end `INCH_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel
/// and the grammar resolves only the nominal). Every `tap_drill` is the
/// standard inch drill diameter times 25.4: `#4-40` uses #43 (0.089 in =
/// 2.2606 mm), `#6-32` #36 (0.1065 in = 2.7051 mm), `#8-32` #29 (0.136 in =
/// 3.4544 mm), `#10-24` #25 (0.1495 in = 3.7973 mm), `#10-32` #21 (0.159 in =
/// 4.0386 mm), `1/4-20` #7 (0.201 in = 5.1054 mm), `1/4-28` #3 (0.213 in =
/// 5.4102 mm), `5/16-18` F (0.257 in = 6.5278 mm), `5/16-24` I (0.272 in =
/// 6.9088 mm), `3/8-16` 5/16 in = 7.9375 mm, `3/8-24` Q (0.332 in =
/// 8.4328 mm), `7/16-14` 25/64 in = 9.921875 mm, `1/2-13` 27/64 in =
/// 10.715625 mm, `1/2-20` 29/64 in = 11.509375 mm, `5/8-11` 17/32 in =
/// 13.49375 mm, `3/4-10` 21/32 in = 16.66875 mm, `3/4-16` 45/64 in =
/// 17.859375 mm, `7/8-9` 49/64 in = 19.446875 mm, `7/8-14` 13/16 in =
/// 20.6375 mm, `1-8` 7/8 in = 22.225 mm, `1-12` 59/64 in = 23.415625 mm,
/// `1-1/4-7` 1-7/64 in = 28.178125 mm and `1-1/4-12` 1-11/64 in =
/// 29.765625 mm.
pub(super) const INCH_THREADS: [InchThread; 23] = [
    InchThread {
        name: "#4-40",
        nominal: 2.8448,
        pitch: 0.635,
        tap_drill: 2.2606,
    },
    InchThread {
        name: "#6-32",
        nominal: 3.5052,
        pitch: 25.4 / 32.0,
        tap_drill: 2.7051,
    },
    InchThread {
        name: "#8-32",
        nominal: 4.1656,
        pitch: 25.4 / 32.0,
        tap_drill: 3.4544,
    },
    InchThread {
        name: "#10-24",
        nominal: 4.826,
        pitch: 25.4 / 24.0,
        tap_drill: 3.7973,
    },
    InchThread {
        name: "#10-32",
        nominal: 4.826,
        pitch: 25.4 / 32.0,
        tap_drill: 4.0386,
    },
    InchThread {
        name: "1/4-20",
        nominal: 6.35,
        pitch: 1.27,
        tap_drill: 5.1054,
    },
    InchThread {
        name: "1/4-28",
        nominal: 6.35,
        pitch: 25.4 / 28.0,
        tap_drill: 5.4102,
    },
    InchThread {
        name: "5/16-18",
        nominal: 7.9375,
        pitch: 25.4 / 18.0,
        tap_drill: 6.5278,
    },
    InchThread {
        name: "5/16-24",
        nominal: 7.9375,
        pitch: 25.4 / 24.0,
        tap_drill: 6.9088,
    },
    InchThread {
        name: "3/8-16",
        nominal: 9.525,
        pitch: 1.5875,
        tap_drill: 7.9375,
    },
    InchThread {
        name: "3/8-24",
        nominal: 9.525,
        pitch: 25.4 / 24.0,
        tap_drill: 8.4328,
    },
    InchThread {
        name: "7/16-14",
        nominal: 11.1125,
        pitch: 25.4 / 14.0,
        tap_drill: 9.921875,
    },
    InchThread {
        name: "1/2-13",
        nominal: 12.7,
        pitch: 25.4 / 13.0,
        tap_drill: 10.715625,
    },
    InchThread {
        name: "1/2-20",
        nominal: 12.7,
        pitch: 1.27,
        tap_drill: 11.509375,
    },
    InchThread {
        name: "5/8-11",
        nominal: 15.875,
        pitch: 25.4 / 11.0,
        tap_drill: 13.49375,
    },
    InchThread {
        name: "3/4-10",
        nominal: 19.05,
        pitch: 25.4 / 10.0,
        tap_drill: 16.66875,
    },
    InchThread {
        name: "3/4-16",
        nominal: 19.05,
        pitch: 25.4 / 16.0,
        tap_drill: 17.859375,
    },
    InchThread {
        name: "7/8-9",
        nominal: 22.225,
        pitch: 25.4 / 9.0,
        tap_drill: 19.446875,
    },
    InchThread {
        name: "7/8-14",
        nominal: 22.225,
        pitch: 25.4 / 14.0,
        tap_drill: 20.6375,
    },
    InchThread {
        name: "1-8",
        nominal: 25.4,
        pitch: 25.4 / 8.0,
        tap_drill: 22.225,
    },
    InchThread {
        name: "1-12",
        nominal: 25.4,
        pitch: 25.4 / 12.0,
        tap_drill: 23.415625,
    },
    InchThread {
        name: "1-1/4-7",
        nominal: 31.75,
        pitch: 25.4 / 7.0,
        tap_drill: 28.178125,
    },
    InchThread {
        name: "1-1/4-12",
        nominal: 31.75,
        pitch: 25.4 / 12.0,
        tap_drill: 29.765625,
    },
];

/// One pipe thread (BSPP parallel `G`, BSPT taper `R` or NPT taper `NPT`): the
/// designation, nominal (major outside) diameter and tap-drill diameter, in
/// millimetres. The designation keeps the `G`, `R` or `NPT` prefix, slash and
/// hyphen (`G1/8`, `G1/2`, `G1-1/4`, `R1/8`, `R1/2`, `R1-1/4`, `NPT1/8`,
/// `NPT1/2`, `NPT1-1/4`); only the canonical spelling (case-insensitive
/// `G`/`g`, `R`/`r` or `NPT`/`npt`) is accepted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PipeThread {
    /// Canonical designation such as `G1/8`, `G1/2` or `G1-1/4`.
    pub(super) name: &'static str,
    /// Nominal (major outside) diameter: also the cosmetic circle diameter.
    #[allow(dead_code)]
    pub(super) nominal: f64,
    /// Tap-drill hole diameter required for this standard.
    pub(super) tap_drill: f64,
}

/// The supported BSPP (ISO 228) parallel pipe thread table (the single Rust
/// source; the front-end `PIPE_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel
/// and the grammar resolves only the nominal). Every `tap_drill` is the common
/// BSPP tap-drill diameter in millimetres.
pub(super) const PIPE_THREADS: [PipeThread; 9] = [
    PipeThread {
        name: "G1/8",
        nominal: 9.728,
        tap_drill: 8.8,
    },
    PipeThread {
        name: "G1/4",
        nominal: 13.157,
        tap_drill: 11.8,
    },
    PipeThread {
        name: "G3/8",
        nominal: 16.662,
        tap_drill: 15.25,
    },
    PipeThread {
        name: "G1/2",
        nominal: 20.955,
        tap_drill: 19.0,
    },
    PipeThread {
        name: "G3/4",
        nominal: 26.441,
        tap_drill: 24.5,
    },
    PipeThread {
        name: "G1",
        nominal: 33.249,
        tap_drill: 30.75,
    },
    PipeThread {
        name: "G1-1/4",
        nominal: 41.910,
        tap_drill: 39.0,
    },
    PipeThread {
        name: "G1-1/2",
        nominal: 47.803,
        tap_drill: 44.0,
    },
    PipeThread {
        name: "G2",
        nominal: 59.614,
        tap_drill: 56.0,
    },
];

/// The supported BSPT (ISO 7-1 / BS 21) taper pipe thread table (the single
/// Rust source; the front-end `BSPT_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel
/// and the grammar resolves only the nominal). Every `tap_drill` is the common
/// BSPT tap-drill diameter in millimetres. These rows keep their own table
/// separate from [`PIPE_THREADS`] because BSPP and BSPT share nominal
/// diameters but need different tap drills (`G1/2` 19.0 vs `R1/2` 18.5).
pub(super) const BSPT_THREADS: [PipeThread; 9] = [
    PipeThread {
        name: "R1/8",
        nominal: 9.728,
        tap_drill: 8.6,
    },
    PipeThread {
        name: "R1/4",
        nominal: 13.157,
        tap_drill: 11.5,
    },
    PipeThread {
        name: "R3/8",
        nominal: 16.662,
        tap_drill: 15.0,
    },
    PipeThread {
        name: "R1/2",
        nominal: 20.955,
        tap_drill: 18.5,
    },
    PipeThread {
        name: "R3/4",
        nominal: 26.441,
        tap_drill: 24.0,
    },
    PipeThread {
        name: "R1",
        nominal: 33.249,
        tap_drill: 30.25,
    },
    PipeThread {
        name: "R1-1/4",
        nominal: 41.910,
        tap_drill: 39.0,
    },
    PipeThread {
        name: "R1-1/2",
        nominal: 47.803,
        tap_drill: 45.0,
    },
    PipeThread {
        name: "R2",
        nominal: 59.614,
        tap_drill: 56.5,
    },
];

/// The supported NPT (ASME B1.20.1) taper pipe thread table (the single Rust
/// source; the front-end `NPT_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel
/// and the grammar resolves only the nominal). Every `tap_drill` is the common
/// NPT tap-drill diameter in millimetres. These rows keep their own table
/// separate from [`PIPE_THREADS`] and [`BSPT_THREADS`] because the NPT nominal
/// sizes and tap drills differ (`NPT1/2` needs 18.259 while `G1/2` needs 19.0
/// and `R1/2` needs 18.5).
pub(super) const NPT_THREADS: [PipeThread; 9] = [
    PipeThread {
        name: "NPT1/8",
        nominal: 10.287,
        tap_drill: 8.334,
    },
    PipeThread {
        name: "NPT1/4",
        nominal: 13.716,
        tap_drill: 11.113,
    },
    PipeThread {
        name: "NPT3/8",
        nominal: 17.145,
        tap_drill: 14.684,
    },
    PipeThread {
        name: "NPT1/2",
        nominal: 21.336,
        tap_drill: 18.259,
    },
    PipeThread {
        name: "NPT3/4",
        nominal: 26.670,
        tap_drill: 23.416,
    },
    PipeThread {
        name: "NPT1",
        nominal: 33.401,
        tap_drill: 29.369,
    },
    PipeThread {
        name: "NPT1-1/4",
        nominal: 42.164,
        tap_drill: 38.1,
    },
    PipeThread {
        name: "NPT1-1/2",
        nominal: 48.260,
        tap_drill: 44.45,
    },
    PipeThread {
        name: "NPT2",
        nominal: 60.325,
        tap_drill: 56.356,
    },
];

/// Largest accepted tap-drill diameter difference: `5` vs `5.0` and parsed
/// decimals such as `6.8` compare within this tolerance.
const TAP_DRILL_TOLERANCE: f64 = 1e-6;

/// Resolve a standard designation case-insensitively (`M`/`m` and the `x`
/// separator both match either case; the canonical name is returned).
pub(super) fn metric_thread(name: &str) -> Option<&'static MetricThread> {
    METRIC_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one unified inch UNC/UNF designation case-insensitively (the digits,
/// `#`, `/` and `-` of the canonical names carry no case; the canonical name is
/// returned).
fn inch_thread(name: &str) -> Option<&'static InchThread> {
    INCH_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one BSPP parallel pipe designation case-insensitively (`G`/`g`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn pipe_thread(name: &str) -> Option<&'static PipeThread> {
    PIPE_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one BSPT taper pipe designation case-insensitively (`R`/`r`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn bspt_thread(name: &str) -> Option<&'static PipeThread> {
    BSPT_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one NPT taper pipe designation case-insensitively (`NPT`/`npt`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn npt_thread(name: &str) -> Option<&'static PipeThread> {
    NPT_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve a standard designation (ISO metric coarse/fine, unified inch
/// UNC/UNF, BSPP parallel pipe, BSPT taper pipe or NPT taper pipe)
/// case-insensitively to its canonical name, nominal (major) diameter and
/// tap-drill diameter, in millimetres. The host validates the main hole
/// diameter against the tap drill; the grammar mirrors only the name and
/// nominal.
pub(super) fn thread_standard(name: &str) -> Option<(&'static str, f64, f64)> {
    if let Some(thread) = metric_thread(name) {
        return Some((thread.name, thread.nominal, thread.tap_drill));
    }
    if let Some(thread) = inch_thread(name) {
        return Some((thread.name, thread.nominal, thread.tap_drill));
    }
    pipe_thread(name)
        .or_else(|| bspt_thread(name))
        .or_else(|| npt_thread(name))
        .map(|thread| (thread.name, thread.nominal, thread.tap_drill))
}

/// Parse one plain decimal (`[+-]digits[.digits]`) the same narrow way the
/// grammar's `parse_signed_decimal` does: no exponent, no bare `.`/`5.`, and a
/// magnitude that overflows to a non-finite `f64` is refused.
fn parse_decimal(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let digits_only = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match digits.split_once('.') {
        Some((whole, fraction)) => {
            if !digits_only(whole) || !digits_only(fraction) {
                return None;
            }
        }
        None => {
            if !digits_only(digits) {
                return None;
            }
        }
    }
    let value: f64 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

/// Parse the `<major>x<pitch>` tail shared by the custom metric and custom
/// trapezoidal designations. Both numbers are finite positive plain decimals,
/// the pitch is smaller than the major diameter and neither exceeds
/// [`HOLE_MAX_THREAD_NOMINAL`]; the tap drill is `major - pitch`.
fn custom_pair(rest: &str) -> Option<(f64, f64)> {
    let (major_text, pitch_text) = rest.split_once(['x', 'X'])?;
    let major = parse_decimal(major_text)?;
    let pitch = parse_decimal(pitch_text)?;
    if !(major.is_finite() && major > 0.0 && pitch.is_finite() && pitch > 0.0) {
        return None;
    }
    if pitch >= major || major > HOLE_MAX_THREAD_NOMINAL || pitch > HOLE_MAX_THREAD_NOMINAL {
        return None;
    }
    let tap_drill = major - pitch;
    if !(tap_drill.is_finite() && tap_drill > 0.0) {
        return None;
    }
    Some((major, pitch))
}

/// Resolve a custom metric designation `M<major>x<pitch>` to its canonical
/// name, major diameter, pitch and tap-drill diameter (`major - pitch`).
/// Both numbers are finite positive plain decimals, the pitch is smaller than
/// the major diameter and neither exceeds [`HOLE_MAX_THREAD_NOMINAL`].
pub(super) fn custom_metric(name: &str) -> Option<(String, f64, f64, f64)> {
    let rest = name.trim().strip_prefix(['M', 'm'])?;
    let (major, pitch) = custom_pair(rest)?;
    Some((format!("M{major}x{pitch}"), major, pitch, major - pitch))
}

/// Resolve a custom metric trapezoidal designation `Tr<major>x<pitch>`
/// (case-insensitive `Tr`/`TR`/`tr` and `x`/`X`) to its canonical name, major
/// diameter, pitch and tap-drill diameter (`major - pitch`). The digits follow
/// the same rules as [`custom_metric`], and the canonical name is
/// `Tr<major>x<pitch>` (uppercase `T`, lowercase `r` and `x`).
pub(super) fn custom_trapezoidal(name: &str) -> Option<(String, f64, f64, f64)> {
    let text = name.trim();
    let mut chars = text.chars();
    let t = chars.next()?;
    let r = chars.next()?;
    if !matches!(t, 'T' | 't') || !matches!(r, 'r' | 'R') {
        return None;
    }
    let (major, pitch) = custom_pair(chars.as_str())?;
    Some((format!("Tr{major}x{pitch}"), major, pitch, major - pitch))
}

/// The cosmetic thread circle appended to the hole transaction.
#[derive(Debug, Clone, Copy)]
pub(super) struct CosmeticThread {
    /// Hole centre on the hole's top plane.
    pub(super) center: Point3,
    /// Thread nominal (major) diameter: finite, positive, at most
    /// [`HOLE_MAX_THREAD_NOMINAL`] and larger than the main hole diameter.
    pub(super) nominal: f64,
}

/// Validate the optional `thread_standard` and `thread_nominal` before
/// selection or kernel work.
///
/// Returns the nominal when present so the caller can build the circle on the
/// resolved hole top plane.
pub(super) fn validate_thread(input: &HoleInput) -> CadResult<Option<f64>> {
    let mut custom_designation: Option<(String, f64, &'static str)> = None;
    if let Some(name) = input.thread_standard.as_deref() {
        let (canonical, tap_drill) = match thread_standard(name) {
            Some((canonical, _, tap_drill)) => (canonical.to_string(), tap_drill),
            None => {
                let (canonical, major, _pitch, tap_drill, family) = custom_metric(name)
                    .map(|(canonical, major, pitch, tap_drill)| {
                        (canonical, major, pitch, tap_drill, "metric")
                    })
                    .or_else(|| {
                        custom_trapezoidal(name).map(|(canonical, major, pitch, tap_drill)| {
                            (canonical, major, pitch, tap_drill, "trapezoidal")
                        })
                    })
                    .ok_or_else(|| {
                        invalid(
                            "hole.thread",
                            format!(
                                "unknown thread designation `{name}`; expected an ISO metric \
                                 coarse or fine thread M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, \
                                 M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, \
                                 M16x1.5, M18x1.5, M20, M20x1.5, M24, M24x2, M30, M30x2, M36, \
                                 M36x3, a unified inch UNC/UNF thread #4-40, #6-32, #8-32, \
                                 #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, 5/16-24, 3/8-16, \
                                 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, \
                                 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel \
                                 pipe thread G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, \
                                 G1-1/2, G2, a BSPT taper pipe thread R1/8, R1/4, R3/8, \
                                 R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an NPT taper pipe \
                                 thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, \
                                 NPT1-1/4, NPT1-1/2, NPT2, or a custom metric \
                                 thread M<major>x<pitch> (positive finite major and pitch, \
                                 pitch < major), or a custom trapezoidal thread \
                                 Tr<major>x<pitch> (positive finite major and pitch, pitch < \
                                 major)"
                            ),
                        )
                    })?;
                custom_designation = Some((canonical.clone(), major, family));
                (canonical, tap_drill)
            }
        };
        if (input.diameter - tap_drill).abs() > TAP_DRILL_TOLERANCE {
            return Err(invalid(
                "hole.thread_standard",
                format!(
                    "{} needs the {:.2} tap-drill hole diameter, got {:.2}",
                    canonical, tap_drill, input.diameter
                ),
            ));
        }
    }
    let Some(nominal) = input.thread_nominal else {
        if let Some((canonical, _major, family)) = &custom_designation {
            return Err(invalid(
                "hole.thread",
                format!(
                    "the custom {family} designation {canonical} needs its major diameter as \
                     the thread nominal"
                ),
            ));
        }
        return Ok(None);
    };
    if !(nominal.is_finite() && nominal > 0.0) {
        return Err(invalid(
            "hole.thread",
            format!("the thread nominal diameter must be finite and positive, got {nominal}"),
        ));
    }
    if nominal > HOLE_MAX_THREAD_NOMINAL {
        return Err(invalid(
            "hole.thread",
            format!(
                "the thread nominal diameter must be at most {HOLE_MAX_THREAD_NOMINAL}, \
                 got {nominal}"
            ),
        ));
    }
    if let Some((canonical, major, family)) = &custom_designation {
        if (nominal - *major).abs() > TAP_DRILL_TOLERANCE {
            return Err(invalid(
                "hole.thread",
                format!(
                    "thread nominal {nominal} does not match the custom {family} designation \
                     {canonical} (nominal {major})"
                ),
            ));
        }
    }
    if nominal <= input.diameter {
        return Err(invalid(
            "hole.thread_diameter",
            format!(
                "the thread nominal diameter must be larger than the hole diameter {}, \
                 got {nominal}",
                input.diameter
            ),
        ));
    }
    Ok(Some(nominal))
}

/// The render attributes of the cosmetic circle: sketch construction geometry.
pub(super) fn construction_attributes() -> EntityRenderAttributes {
    let mut attributes = EntityRenderAttributes::default();
    attributes.construction = true;
    attributes
}

/// The next free draw order above every model-space entity.
fn next_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}

/// Build the model-space construction `CIRCLE` entity for `thread`: a fresh
/// entity id, the next model-space draw order, layer 0 and world `+Z` normal.
pub(super) fn build_circle(drawing: &mut DrawingDatabase, thread: CosmeticThread) -> DbEntity {
    let id = drawing.allocate_entity_id();
    let draw_order = next_draw_order(drawing);
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: thread.center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: thread.nominal * 0.5,
        },
        draw_order,
    }
}
