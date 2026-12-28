//! Paper formats accepted by `MAKEDRAWING`/`NEWSHEET` (Work-only drawing sheet
//! creation) and the required format of `SHEETFORMAT` (moving the active
//! sheet's frame, title block and anchored title texts). The format only
//! selects the paper frame and title-block position; it does not scale existing
//! views or viewports. `view_region` for views created afterwards follows the
//! format.

/// One paper format of the ISO A series or the ANSI A series (dimensions in
/// millimetres). The ANSI entries use the exact inch-to-millimetre values of
/// the drawing-sheet standard: ANSI A 11 x 8.5 in, ANSI B 17 x 11 in, ANSI C
/// 22 x 17 in, ANSI D 34 x 22 in and ANSI E 44 x 34 in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetFormat {
    A4,
    A3,
    A2,
    A1,
    A0,
    AnsiA,
    AnsiB,
    AnsiC,
    AnsiD,
    AnsiE,
}

impl SheetFormat {
    pub const ALL: [Self; 10] = [
        Self::A4,
        Self::A3,
        Self::A2,
        Self::A1,
        Self::A0,
        Self::AnsiA,
        Self::AnsiB,
        Self::AnsiC,
        Self::AnsiD,
        Self::AnsiE,
    ];

    /// The persisted/command token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::A2 => "A2",
            Self::A1 => "A1",
            Self::A0 => "A0",
            Self::AnsiA => "ANSI_A",
            Self::AnsiB => "ANSI_B",
            Self::AnsiC => "ANSI_C",
            Self::AnsiD => "ANSI_D",
            Self::AnsiE => "ANSI_E",
        }
    }

    /// Parse one command token (case-insensitive).
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim().to_ascii_uppercase().as_str() {
            "A4" => Some(Self::A4),
            "A3" => Some(Self::A3),
            "A2" => Some(Self::A2),
            "A1" => Some(Self::A1),
            "A0" => Some(Self::A0),
            "ANSI_A" => Some(Self::AnsiA),
            "ANSI_B" => Some(Self::AnsiB),
            "ANSI_C" => Some(Self::AnsiC),
            "ANSI_D" => Some(Self::AnsiD),
            "ANSI_E" => Some(Self::AnsiE),
            _ => None,
        }
    }

    /// The paper width in millimetres.
    pub const fn width(self) -> f64 {
        match self {
            Self::A4 => 297.0,
            Self::A3 => 420.0,
            Self::A2 => 594.0,
            Self::A1 => 841.0,
            Self::A0 => 1189.0,
            Self::AnsiA => 279.4,
            Self::AnsiB => 431.8,
            Self::AnsiC => 558.8,
            Self::AnsiD => 863.6,
            Self::AnsiE => 1117.6,
        }
    }

    /// The paper height in millimetres.
    pub const fn height(self) -> f64 {
        match self {
            Self::A4 => 210.0,
            Self::A3 => 297.0,
            Self::A2 => 420.0,
            Self::A1 => 594.0,
            Self::A0 => 841.0,
            Self::AnsiA => 215.9,
            Self::AnsiB => 279.4,
            Self::AnsiC => 431.8,
            Self::AnsiD => 558.8,
            Self::AnsiE => 863.6,
        }
    }
}
