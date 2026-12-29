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

/// The static paper style of one `BALLOON` placement. The regular polygon
/// shapes are inscribed in the same 5 mm circumcircle and the flag and flag
/// triangle span the same 5 mm half-extent; `Circle` is the default and keeps
/// the original `AcDbCircle` row, the other outlined shapes are closed paper
/// `LINE` outlines; `CircularSplitLine` keeps the 5 mm circle and adds one
/// horizontal diameter `LINE` through its centre; `SquareSplitLine` keeps the
/// axis-aligned square outline and adds one horizontal `LINE` through its
/// centre. `None` draws only the centred item `TEXT` with no border and
/// `Underline` draws the same text plus one horizontal `LINE` under it.
/// `SquareCircleInspection` draws the axis-aligned square outline plus its
/// inscribed `AcDbCircle` and the centred item `TEXT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BalloonShape {
    /// The default 5 mm paper circle.
    #[default]
    Circle,
    /// An axis-aligned square (vertices at 45°, 135°, 225°, 315°).
    Square,
    /// An upward-pointing triangle (vertices at 90°, 210°, 330°).
    Triangle,
    /// A flat-topped hexagon (vertices at 0°, 60°, 120°, 180°, 240°, 300°).
    Hexagon,
    /// A diamond (vertices at 0°, 90°, 180°, 270°).
    Diamond,
    /// A swallowtail flag: a rectangle with a concave notch on the right
    /// midpoint.
    Flag,
    /// A regular pentagon point up, vertices at 90°, 162°, 234°, 306°, 18°.
    Pentagon,
    /// A right-pointing flag triangle: vertices at `(x−R, y−R)`,
    /// `(x+R, y)` and `(x−R, y+R)`.
    FlagTriangle,
    /// A 5 mm circle with one horizontal diameter `LINE` from `(x−R, y)` to
    /// `(x+R, y)`.
    CircularSplitLine,
    /// A rectangle centred at `(x, y)` with half-width `R` and half-height
    /// `R/2` (the official Box outline).
    Box,
    /// The axis-aligned square (same half-extent `R/√2` as `Square`) with one
    /// horizontal `LINE` through the centre from `(x−R/√2, y)` to
    /// `(x+R/√2, y)`.
    SquareSplitLine,
    /// No outline: only the centred item `TEXT` (height 3.0 mm) is written.
    /// The invisible text box around the digits is
    /// `half_w = max(1.0, digits·3.0·0.7/2 + 1.0)`, `half_h = 3.0/2 + 1.0`
    /// and is only used as the leader rim.
    None,
    /// The centred item `TEXT` plus one horizontal underline `LINE` along the
    /// bottom edge of the same text box, from `(x−half_w, y−half_h)` to
    /// `(x+half_w, y−half_h)`.
    Underline,
    /// The axis-aligned square outline (same half-extent `R/√2` as `Square`)
    /// plus its inscribed circle of radius `R/√2` centred at `(x, y)` and the
    /// centred item `TEXT`.
    SquareCircleInspection,
}

impl BalloonShape {
    /// The lowercase diagnostic token (`circle`, `square`, `triangle`,
    /// `hexagon`, `diamond`, `flag`, `pentagon`, `flag_triangle`,
    /// `circular_split_line`, `box`, `square_split_line`, `none`,
    /// `underline`, `square_circle_inspection`).
    pub fn as_token(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Square => "square",
            Self::Triangle => "triangle",
            Self::Hexagon => "hexagon",
            Self::Diamond => "diamond",
            Self::Flag => "flag",
            Self::Pentagon => "pentagon",
            Self::FlagTriangle => "flag_triangle",
            Self::CircularSplitLine => "circular_split_line",
            Self::Box => "box",
            Self::SquareSplitLine => "square_split_line",
            Self::None => "none",
            Self::Underline => "underline",
            Self::SquareCircleInspection => "square_circle_inspection",
        }
    }

    /// Parse one case-insensitive `SHAPE` word; anything else is not a shape.
    pub fn from_token(token: &str) -> Option<Self> {
        if token.eq_ignore_ascii_case("CIRCLE") {
            Some(Self::Circle)
        } else if token.eq_ignore_ascii_case("SQUARE") {
            Some(Self::Square)
        } else if token.eq_ignore_ascii_case("TRIANGLE") {
            Some(Self::Triangle)
        } else if token.eq_ignore_ascii_case("HEXAGON") {
            Some(Self::Hexagon)
        } else if token.eq_ignore_ascii_case("DIAMOND") {
            Some(Self::Diamond)
        } else if token.eq_ignore_ascii_case("FLAG") {
            Some(Self::Flag)
        } else if token.eq_ignore_ascii_case("PENTAGON") {
            Some(Self::Pentagon)
        } else if token.eq_ignore_ascii_case("FLAG_TRIANGLE") {
            Some(Self::FlagTriangle)
        } else if token.eq_ignore_ascii_case("CIRCULAR_SPLIT_LINE") {
            Some(Self::CircularSplitLine)
        } else if token.eq_ignore_ascii_case("BOX") {
            Some(Self::Box)
        } else if token.eq_ignore_ascii_case("SQUARE_SPLIT_LINE") {
            Some(Self::SquareSplitLine)
        } else if token.eq_ignore_ascii_case("NONE") {
            Some(Self::None)
        } else if token.eq_ignore_ascii_case("UNDERLINE") {
            Some(Self::Underline)
        } else if token.eq_ignore_ascii_case("SQUARE_CIRCLE_INSPECTION") {
            Some(Self::SquareCircleInspection)
        } else {
            None
        }
    }
}

/// The default edge-to-edge gap between stacked balloons (paper millimetres).
pub const BALLOON_STACK_DEFAULT_SPACING: f64 = 2.0;
/// The largest accepted stack gap (paper millimetres).
pub const BALLOON_STACK_MAX_SPACING: f64 = 1000.0;
/// The largest accepted number of balloons in one stack.
pub const BALLOON_STACK_MAX_ITEMS: usize = 64;

/// The stacking direction of one `BALLOONSTACK` placement. `Up` is the
/// default and lays the balloons along `+Y`; `Down`/`Left`/`Right` use `-Y` /
/// `-X` / `+X`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BalloonStackDirection {
    /// Default: balloons stack towards `+Y`.
    #[default]
    Up,
    /// Balloons stack towards `-Y`.
    Down,
    /// Balloons stack towards `-X`.
    Left,
    /// Balloons stack towards `+X`.
    Right,
}

impl BalloonStackDirection {
    /// The uppercase diagnostic token (`UP`, `DOWN`, `LEFT`, `RIGHT`).
    pub fn as_token(self) -> &'static str {
        match self {
            Self::Up => "UP",
            Self::Down => "DOWN",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
        }
    }

    /// Parse one case-insensitive `DIRECTION` word; anything else is refused.
    pub fn from_token(token: &str) -> Option<Self> {
        if token.eq_ignore_ascii_case("UP") {
            Some(Self::Up)
        } else if token.eq_ignore_ascii_case("DOWN") {
            Some(Self::Down)
        } else if token.eq_ignore_ascii_case("LEFT") {
            Some(Self::Left)
        } else if token.eq_ignore_ascii_case("RIGHT") {
            Some(Self::Right)
        } else {
            None
        }
    }

    /// The unit direction vector of the stack.
    pub fn unit_vector(self) -> (f64, f64) {
        match self {
            Self::Up => (0.0, 1.0),
            Self::Down => (0.0, -1.0),
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
        }
    }
}

/// The payload of one
/// `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`
/// placement.
///
/// The first balloon is centred at `(x, y)`; every following balloon is moved
/// along `direction` by the previous radius + its own radius + `spacing`
/// (`balloon_radius` follows the same `SIZE` rules as `BALLOON`). `leaders`,
/// when present, carries exactly one paper target pair per item in item order;
/// every item writes its own shape rows and optional leader in one transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct BalloonStackInput {
    /// The first balloon centre, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// One to 64 positive BOM items in stack order (duplicates allowed).
    pub items: Vec<u32>,
    /// The stacking direction; omitted `DIRECTION` keeps `Up`.
    pub direction: BalloonStackDirection,
    /// The edge-to-edge gap between neighbouring balloons (paper
    /// millimetres, `0 <= spacing <= 1000`, default 2.0).
    pub spacing: f64,
    /// The static paper style of every balloon; omitted `SHAPE` keeps circle.
    pub shape: BalloonShape,
    /// The optional `SIZE` tail applied to every balloon.
    pub size: Option<BalloonSize>,
    /// Optional leader target per item, in item order; `None` writes no
    /// leader rows.
    pub leaders: Option<Vec<[f64; 2]>>,
}

/// The payload of one
/// `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION] [SIZE TIGHT|<mm>]`
/// placement.
///
/// `SIZE TIGHT` fits the outline radius to the item digits
/// (`max(2.5, digits · 3.0 · 0.7 / 2 + 1.0)` mm, so 1 digit keeps 2.5 mm,
/// 2 digits 3.1 mm and 3 digits 4.15 mm); `SIZE <mm>` sets the outline outer
/// diameter in paper millimetres (`0 < mm <= 1000`, radius `mm / 2`). The
/// borderless `None`/`Underline` shapes accept and validate `SIZE` but keep
/// their existing text box and underline geometry. Omitting `SIZE` keeps the
/// 5 mm radius and every legacy row/diagnostic verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct BalloonInput {
    /// The BOM item number; the paper TEXT is its decimal spelling.
    pub item: u32,
    /// The outline centre, paper millimetres.
    pub x: f64,
    pub y: f64,
    /// Optional leader target `[tx, ty]` on paper; `None` writes only the
    /// outline and item text.
    pub leader: Option<[f64; 2]>,
    /// The static paper style; omitted `SHAPE` keeps the default circle.
    pub shape: BalloonShape,
    /// The optional `SIZE` tail; omitted keeps the legacy 5 mm radius.
    pub size: Option<BalloonSize>,
}

/// The optional `SIZE` of one `BALLOON` placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BalloonSize {
    /// `SIZE TIGHT`: size the outline to the item digits.
    Tight,
    /// `SIZE <mm>`: the paper outline diameter in millimetres,
    /// `0 < mm <= 1000`; the radius is `mm / 2`.
    Fixed(f64),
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
