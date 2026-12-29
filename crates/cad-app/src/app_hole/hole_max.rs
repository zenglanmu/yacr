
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
