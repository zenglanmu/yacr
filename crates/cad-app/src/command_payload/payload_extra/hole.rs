//! `HOLE` typed payload.

/// `HOLE ... CBORE <diameter> <depth>`: the optional cylindrical counterbore
/// cut from the same top plane before the main hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleCounterbore {
    /// Counterbore cutter diameter; must be finite and larger than the main
    /// hole diameter.
    pub diameter: f64,
    /// Counterbore cutter depth along -Z; must be finite, positive and, when
    /// the main hole is blind, shallower than the main blind depth.
    pub depth: f64,
}

/// `HOLE ... CSINK <diameter> <angle>`: the optional tapered countersink cut
/// from the same top plane before the main hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleCountersink {
    /// Countersink mouth diameter at the top face; must be finite and larger
    /// than the main hole diameter.
    pub diameter: f64,
    /// Included cone angle in degrees; must be finite and strictly inside
    /// `(0, 180)`.
    pub angle: f64,
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]` or
/// `HOLE <x> <y> <diameter> <depth|THROUGH> CSINK <diameter> <angle>`, either
/// optionally followed by `THREAD <nominal>`: one vertical hole with an
/// optional cylindrical counterbore or a tapered countersink (never both) and
/// an optional cosmetic thread decoration. The `POINT` form
/// (`HOLE POINT <diameter> <depth|THROUGH> [...] [THREAD <nominal>]`) takes the
/// centre from one selected sketch point instead; its `x`/`y` are placeholders
/// and are not read by the host. The `FACE` form (`HOLE FACE <diameter>
/// <depth|THROUGH> [CBORE ... | CSINK ...] [THREAD <nominal>]`) takes both the
/// centre (the face centroid) and the cut direction (the inward face normal)
/// from one selected planar face of one exact body; `x`/`y` are placeholders
/// and the optional counterbore/countersink is cut from the same face centroid
/// along the inward normal first.
///
/// `(x, y)` is the world-space centre on the selected body's top display
/// bounding plane; `diameter` is the cutter diameter and `depth == None` is
/// `THROUGH` (cut through the whole body with margin). With neither
/// `counterbore` nor `countersink` the old single-cylinder cut is unchanged;
/// a counterbore cuts the wider, shallower cylinder first, a countersink cuts
/// a cone frustum (top radius `diameter/2`, bottom radius main hole radius)
/// first, and then the main hole, all from the same top plane. This is still
/// not a full Hole Wizard: a standard thread name only validates the
/// tap-drill diameter and nominal decoration (no standard hole body, no thread
/// depth or pitch geometry); the FACE form only carries the planar face
/// normal, not a standard hole size.
///
/// `thread_nominal` (`Some` only for `THREAD <nominal>`) is a **cosmetic**
/// thread callout: the cut is unchanged and the host appends one construction
/// `CIRCLE` (radius `nominal / 2`) on the hole's top plane; it never contributes
/// to a sketch profile. The nominal must be finite, positive, at most
/// `1_000_000` and strictly larger than the main hole `diameter` (the
/// counterbore/countersink mouth does not enter that check).
///
/// `thread_standard` is the additive standard-thread designation
/// (`Some("M6")` only for `THREAD M6`, `Some("1/4-20")` for `THREAD 1/4-20`,
/// `Some("M7x1")` for the custom metric `THREAD M7x1`, `Some("Tr10x2")` for
/// the custom trapezoidal `THREAD Tr10x2`, case-normalised by the grammar;
/// `None` for a numeric `THREAD <nominal>` or no thread). When
/// present, the host resolves the ISO metric coarse and fine
/// table (`M3`..`M36x3`, 26 names), the unified inch UNC/UNF table
/// (`#4-40`..`1-1/4-12`, 23 names), the BSPP parallel pipe table
/// (`G1/8`..`G2`, 9 names), the BSPT taper pipe table (`R1/8`..`R2`,
/// 9 names) or the NPT taper pipe table (`NPT1/8`..`NPT2`, 9 names) and
/// requires the main hole `diameter` to
/// equal that standard's tap-drill diameter within `1e-6`
/// (`hole.thread_standard` otherwise); `thread_nominal` carries the
/// standard's nominal diameter so the cosmetic circle radius stays
/// `nominal / 2`. The BSPP `G`, BSPT `R` and NPT tables stay separate
/// (`G1/2` needs `19.0`, `R1/2` needs `18.5`, `NPT1/2` needs `18.259`), and
/// none enters custom parsing.
/// A designation outside the standard tables may be a custom
/// metric `M<major>x<pitch>` or a custom trapezoidal `Tr<major>x<pitch>`: its
/// tap drill is `major - pitch` (same tolerance and refusal), and
/// `thread_nominal` must equal the designation's major diameter within `1e-6`
/// (`hole.thread` otherwise).
#[derive(Debug, Clone, PartialEq)]
pub struct HoleInput {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    pub depth: Option<f64>,
    pub counterbore: Option<HoleCounterbore>,
    pub countersink: Option<HoleCountersink>,
    /// `true` for `HOLE POINT ...`: the host resolves the centre from the one
    /// selected model-space sketch point and ignores `x`/`y` (which are `0.0`
    /// placeholders). `false` keeps the old explicit-centre form unchanged.
    pub center_from_point: bool,
    /// `true` for `HOLE FACE ...`: the host takes the hole centre (the selected
    /// planar face's centroid) and the cut direction (its inward normal) from
    /// one selected face of one exact model-space body, ignores `x`/`y` (which
    /// are `0.0` placeholders) and refuses `counterbore`/`countersink`.
    /// Mutually exclusive with `center_from_point` (the host refuses both).
    pub center_from_face: bool,
    /// `THREAD <nominal>`: the optional cosmetic thread nominal (major)
    /// diameter; `None` leaves the old cut untouched and creates no decoration.
    pub thread_nominal: Option<f64>,
    /// `THREAD <standard>`: the optional standard or custom thread designation — one of
    /// the 26 ISO metric coarse or fine names (`M3`..`M36x3`, canonical
    /// uppercase `M` and lowercase `x`), one of the 23 unified inch UNC/UNF
    /// names (`#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32`, `1/4-20`,
    /// `1/4-28`, `5/16-18`, `5/16-24`, `3/8-16`, `3/8-24`, `7/16-14`, `1/2-13`,
    /// `1/2-20`, `5/8-11`, `3/4-10`, `3/4-16`, `7/8-9`, `7/8-14`, `1-8`,
    /// `1-12`, `1-1/4-7`, `1-1/4-12`), one of the 9 BSPP parallel pipe names
    /// (`G1/8`, `G1/4`, `G3/8`, `G1/2`, `G3/4`, `G1`, `G1-1/4`, `G1-1/2`,
    /// `G2`, canonical uppercase `G`), one of the 9 BSPT taper pipe names
    /// (`R1/8`, `R1/4`, `R3/8`, `R1/2`, `R3/4`, `R1`, `R1-1/4`, `R1-1/2`,
    /// `R2`, canonical uppercase `R`) or one of the 9 NPT taper pipe names
    /// (`NPT1/8`, `NPT1/4`, `NPT3/8`, `NPT1/2`, `NPT3/4`, `NPT1`, `NPT1-1/4`,
    /// `NPT1-1/2`, `NPT2`, canonical uppercase `NPT`), a custom metric
    /// `M<major>x<pitch>` or a
    /// custom trapezoidal `Tr<major>x<pitch>` (canonical `M`/`Tr` prefix and
    /// lowercase `x`); `None` for a numeric `THREAD <nominal>` or no thread.
    pub thread_standard: Option<String>,
}
