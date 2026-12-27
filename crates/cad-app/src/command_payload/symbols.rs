//! The paper-space annotation payloads of `BALLOON`, `DATUMFEATURE`,
//! `GEOMTOL`, `SURFACEFINISH` and `HOLECALLOUT`.
//!
//! Each is one small, ordinary drawing-annotation placement in paper
//! millimetres. The host validates the values (finite coordinates, a positive
//! item, a 1..=2 ASCII uppercase/digit datum letter, a non-empty feature-control
//! text, a bounded non-empty surface-finish / hole-callout text) before it
//! writes any entity. All five carry an optional static paper leader target;
//! otherwise there is no associative link, compound frame or symbol-library
//! entry behind these structs.

/// The payload of one `BALLOON <item> <x> <y> [LEADER <tx> <ty>]` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct BalloonInput {
    /// The BOM item number; the paper TEXT is its decimal spelling.
    pub item: u32,
    /// The circle centre, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the
    /// circle and item text.
    pub leader: Option<[f64; 2]>,
}

/// The payload of one `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`
/// placement.
#[derive(Debug, Clone, PartialEq)]
pub struct DatumFeatureInput {
    /// One or two ASCII uppercase letters/digits.
    pub letter: String,
    /// The frame centre, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the
    /// square frame and letter.
    pub leader: Option<[f64; 2]>,
}

/// The payload of one `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct GeomTolInput {
    /// The frame centre, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// The feature-control text; trimmed and validated by the host.
    pub text: String,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the
    /// frame and text.
    pub leader: Option<[f64; 2]>,
}

/// The payload of one `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`
/// placement.
///
/// One paper TEXT plus a short underline tick at `(x, y)`; the text is trimmed
/// and validated by the host (non-empty, at most 64 bytes, no control
/// characters). With `LEADER`, a paper LINE runs from the underline anchor
/// `(x, y - 1.2)` to the target with a two-leg V arrowhead. There is no
/// surface-texture symbol library behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceFinishInput {
    /// The text origin, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// The surface-finish text; trimmed and validated by the host.
    pub text: String,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the
    /// text and underline.
    pub leader: Option<[f64; 2]>,
}

/// The payload of one `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`
/// placement.
///
/// One paper TEXT at `(x, y)` plus a short leader line to `(x+12, y+8)`; the
/// text is trimmed and validated by the host (non-empty, at most 128 bytes, no
/// control characters). With `LEADER`, a paper LINE runs from the text origin
/// `(x, y)` to the target with a two-leg V arrowhead; the fixed short leader
/// then stands down. There is no associative hole link or hole chart.
#[derive(Debug, Clone, PartialEq)]
pub struct HoleCalloutInput {
    /// The text origin and (with a leader) leader start, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// The hole-callout text; trimmed and validated by the host.
    pub text: String,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the text
    /// and the fixed short leader line.
    pub leader: Option<[f64; 2]>,
}
