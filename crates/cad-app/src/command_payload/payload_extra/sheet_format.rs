//! Paper formats accepted by `MAKEDRAWING`/`NEWSHEET` (Work-only drawing sheet
//! creation) and the required format of `SHEETFORMAT` (moving the active
//! sheet's frame, title block and anchored title texts). The format only
//! selects the paper frame and title-block position; it does not scale existing
//! views or viewports. `view_region` for views created afterwards follows the
//! format.

/// One paper format of the ISO A series (dimensions in millimetres).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetFormat {
    A4,
    A3,
    A2,
    A1,
    A0,
}

impl SheetFormat {
    pub const ALL: [Self; 5] = [Self::A4, Self::A3, Self::A2, Self::A1, Self::A0];

    /// The persisted/command token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::A2 => "A2",
            Self::A1 => "A1",
            Self::A0 => "A0",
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
        }
    }
}
