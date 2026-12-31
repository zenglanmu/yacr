//! DXF GDT-font (`gdt.shx`) notation inside `TOLERANCE` cell text.
//!
//! AutoCAD's feature-control-frame text switches to the `gdt` font and writes
//! each geometric-tolerance symbol as a lowercase letter (`{\Fgdt;j}`). The
//! letter -> symbol table below mirrors acadrust 0.7.0
//! (`entities::tolerance::gdt_symbols`), whose values were corrected in 0.7.0
//! (`a` angularity, `b` perpendicularity, `c` flatness, `d` surface profile,
//! `e` circularity, `f` parallelism, `g` cylindricity, `h` circular runout,
//! `i` symmetry, `j` position, `k` line profile, `l` LMC, `m` MMC, `n`
//! diameter, `p` projected tolerance zone, `r` concentricity, `s` RFS,
//! `t` total runout, `u` straightness).
//!
//! This build has no `gdt.shx` font, so the command does not rely on font
//! resolution: each symbol becomes a small, deterministic vector glyph (lines,
//! arcs and circles) in the cell's character slot. An unknown character inside
//! the GDT font is refused by name (`tolerance.gdt_symbol`) instead of being
//! dropped or drawn as a letter.
//!
//! The parser follows the DXF MTEXT control rules that matter here: `{...}`
//! groups, `\F`/`\f` font switches (font names `gdt` / `gdt.shx`,
//! case-insensitive), `\\`/`\{`/`\}` literal escapes, and `%%d`/`%%c`/`%%p`
//! special codes. Non-GDT text is passed through as raw markup for the existing
//! text renderer, so its escape codes keep their existing meaning. A GDT font
//! switch stays in force until the enclosing group closes (or the compartment
//! ends, for a bare `\Fgdt;`).

use cad_domain::{
    CadError, CadResult, Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR, TOLERANCE_CHAR_WIDTH_FACTOR,
};
use cad_representation::sanitize_text;

/// One geometric-tolerance symbol defined by AutoCAD's `gdt.shx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GdtSymbol {
    /// Angularity (`a`).
    Angularity,
    /// Perpendicularity (`b`).
    Perpendicularity,
    /// Flatness (`c`).
    Flatness,
    /// Profile of a surface (`d`).
    SurfaceProfile,
    /// Circularity (`e`).
    Circularity,
    /// Parallelism (`f`).
    Parallelism,
    /// Cylindricity (`g`).
    Cylindricity,
    /// Circular runout (`h`).
    CircularRunout,
    /// Symmetry (`i`).
    Symmetry,
    /// Position (`j`).
    Position,
    /// Profile of a line (`k`).
    LineProfile,
    /// Least material condition (`l`).
    Lmc,
    /// Maximum material condition (`m`).
    Mmc,
    /// Diameter (`n`).
    Diameter,
    /// Projected tolerance zone (`p`).
    ProjectedToleranceZone,
    /// Concentricity (`r`).
    Concentricity,
    /// Regardless of feature size (`s`).
    Rfs,
    /// Total runout (`t`).
    TotalRunout,
    /// Straightness (`u`).
    Straightness,
}

impl GdtSymbol {
    /// The acadrust 0.7.0 `gdt_symbols` letter for this symbol.
    fn from_code(ch: char) -> Option<Self> {
        Some(match ch {
            'a' => Self::Angularity,
            'b' => Self::Perpendicularity,
            'c' => Self::Flatness,
            'd' => Self::SurfaceProfile,
            'e' => Self::Circularity,
            'f' => Self::Parallelism,
            'g' => Self::Cylindricity,
            'h' => Self::CircularRunout,
            'i' => Self::Symmetry,
            'j' => Self::Position,
            'k' => Self::LineProfile,
            'l' => Self::Lmc,
            'm' => Self::Mmc,
            'n' => Self::Diameter,
            'p' => Self::ProjectedToleranceZone,
            'r' => Self::Concentricity,
            's' => Self::Rfs,
            't' => Self::TotalRunout,
            'u' => Self::Straightness,
            _ => return None,
        })
    }
}

/// One run of a parsed compartment: raw non-GDT markup or a GDT symbol.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum CellToken {
    /// Raw MTEXT/TEXT markup handed to the ordinary text renderer unchanged.
    Text(String),
    /// A mapped GDT symbol drawn as vector geometry.
    Symbol(GdtSymbol),
}

impl CellToken {
    /// How many character slots the compartment width estimate gives this run.
    ///
    /// The text count uses the representation layer's own sanitizer, so
    /// `\H`, `%%d`, `\P` and friends count as the characters they actually
    /// draw rather than as their raw markup length.
    fn display_width(&self) -> usize {
        match self {
            Self::Text(raw) => sanitize_text(raw).chars().filter(|ch| *ch != '\n').count(),
            Self::Symbol(_) => 1,
        }
    }
}

/// One compartment after parsing the GDT font notation.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ParsedCell {
    /// Parsed runs in reading order.
    pub(super) tokens: Vec<CellToken>,
    /// Whether a GDT font switch occurred anywhere in the compartment.
    pub(super) has_gdt: bool,
    /// Estimated character slots for the frame width.
    pub(super) width: usize,
}

impl ParsedCell {
    /// A same-width placeholder the shared frame rule can size.
    pub(super) fn placeholder(&self) -> String {
        "X".repeat(self.width.max(1))
    }
}

/// Parse one `|`-separated compartment.
///
/// Only characters reached while the `gdt` font is active are mapped to
/// symbols. Everything else is preserved as raw MTEXT/TEXT markup (including
/// the escapes `\\`, `\{`, `\}` and the `%%` special codes). An unmapped
/// character inside the GDT font returns `tolerance.gdt_symbol` with the
/// character and its code point; it is never silently dropped.
pub(super) fn parse_cell(cell: &str) -> CadResult<ParsedCell> {
    CellParser::new(cell).parse()
}

/// A group opened by `{`. `had_gdt` records that a GDT font switch happened
/// inside it, so its braces are not written back into the surrounding raw text
/// runs (the symbol runs split the group into separate entities anyway).
struct Group {
    was_gdt: bool,
    opener_pos: Option<usize>,
    had_gdt: bool,
}

struct CellParser {
    chars: Vec<char>,
    pos: usize,
    in_gdt: bool,
    groups: Vec<Group>,
    text: String,
    tokens: Vec<CellToken>,
    has_gdt: bool,
}

impl CellParser {
    fn new(cell: &str) -> Self {
        Self {
            chars: cell.chars().collect(),
            pos: 0,
            in_gdt: false,
            groups: Vec::new(),
            text: String::new(),
            tokens: Vec::new(),
            has_gdt: false,
        }
    }

    fn parse(mut self) -> CadResult<ParsedCell> {
        while self.pos < self.chars.len() {
            let ch = self.chars[self.pos];
            match ch {
                '{' => self.open_group(),
                '}' => self.close_group(),
                '\\' => self.backslash()?,
                '%' if self.chars.get(self.pos + 1) == Some(&'%') => self.percent_code(),
                _ => self.plain_char(ch)?,
            }
        }
        self.flush_text();
        let width = self.tokens.iter().map(CellToken::display_width).sum();
        Ok(ParsedCell {
            tokens: self.tokens,
            has_gdt: self.has_gdt,
            width,
        })
    }

    fn open_group(&mut self) {
        let opener_pos = if self.in_gdt {
            None
        } else {
            let pos = self.text.len();
            self.text.push('{');
            Some(pos)
        };
        self.groups.push(Group {
            was_gdt: self.in_gdt,
            opener_pos,
            had_gdt: false,
        });
        self.pos += 1;
    }

    fn close_group(&mut self) {
        let was_in_gdt = self.in_gdt;
        if let Some(group) = self.groups.pop() {
            if self.in_gdt && !group.was_gdt {
                self.in_gdt = false;
            }
            if !was_in_gdt && !group.was_gdt && !group.had_gdt {
                self.text.push('}');
            }
        } else if !self.in_gdt {
            self.text.push('}');
        }
        self.pos += 1;
    }

    fn plain_char(&mut self, ch: char) -> CadResult<()> {
        if self.in_gdt {
            let symbol = GdtSymbol::from_code(ch).ok_or_else(|| gdt_unknown(ch))?;
            self.tokens.push(CellToken::Symbol(symbol));
        } else {
            self.text.push(ch);
        }
        self.pos += 1;
        Ok(())
    }

    fn backslash(&mut self) -> CadResult<()> {
        if self.pos + 1 >= self.chars.len() {
            if self.in_gdt {
                return Err(gdt_unknown('\\'));
            }
            self.text.push('\\');
            self.pos += 1;
            return Ok(());
        }
        let next = self.chars[self.pos + 1];
        match next {
            '\\' => {
                if self.in_gdt {
                    return Err(gdt_unknown('\\'));
                }
                self.text.push_str("\\\\");
                self.pos += 2;
            }
            '{' | '}' => {
                if self.in_gdt {
                    return Err(gdt_unknown(next));
                }
                self.text.push('\\');
                self.text.push(next);
                self.pos += 2;
            }
            'F' | 'f' => self.font_switch(next == 'F'),
            _ => {
                let end = escape_end(&self.chars, self.pos);
                let code: String = self.chars[self.pos..end].iter().collect();
                if self.in_gdt {
                    self.flush_text();
                    self.tokens.push(CellToken::Text(code));
                } else {
                    self.text.push_str(&code);
                }
                self.pos = end;
            }
        }
        Ok(())
    }

    fn font_switch(&mut self, capital_f: bool) {
        let start = self.pos;
        let mut end = start + 2;
        while end < self.chars.len() && self.chars[end] != ';' {
            end += 1;
        }
        let value: String = self.chars[start + 2..end].iter().collect();
        let after = if end < self.chars.len() { end + 1 } else { end };
        if is_gdt_font(&value, capital_f) {
            if !self.in_gdt {
                self.remove_group_openers();
                self.flush_text();
                self.in_gdt = true;
            }
            self.has_gdt = true;
        } else {
            self.in_gdt = false;
            let code: String = self.chars[start..after].iter().collect();
            self.text.push_str(&code);
        }
        self.pos = after;
    }

    /// Entering the GDT font inside a `{...}` group: the group braces are not
    /// part of the plain text. Remove the openers still pending in the text
    /// buffer and suppress their closers.
    fn remove_group_openers(&mut self) {
        let mut positions = Vec::new();
        for group in &mut self.groups {
            if !group.was_gdt {
                group.had_gdt = true;
                if let Some(pos) = group.opener_pos.take() {
                    positions.push(pos);
                }
            }
        }
        if positions.is_empty() {
            return;
        }
        positions.sort_unstable();
        let mut next = 0;
        let mut cleaned = String::with_capacity(self.text.len());
        for (index, ch) in self.text.char_indices() {
            if next < positions.len() && positions[next] == index {
                next += 1;
                continue;
            }
            cleaned.push(ch);
        }
        self.text = cleaned;
    }

    fn percent_code(&mut self) {
        let end = percent_code_end(&self.chars, self.pos);
        let code: String = self.chars[self.pos..end].iter().collect();
        if self.in_gdt {
            self.flush_text();
            self.tokens.push(CellToken::Text(code));
        } else {
            self.text.push_str(&code);
        }
        self.pos = end;
    }

    fn flush_text(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.tokens.push(CellToken::Text(text));
        }
    }
}

/// `\F`/`\f` value: the `gdt` font family (`gdt` or `gdt.shx`).
fn is_gdt_font(value: &str, capital_f: bool) -> bool {
    let mut name = value.trim();
    if capital_f {
        name = name.strip_prefix('N').unwrap_or(name);
    }
    let name = name
        .split(['|', ','])
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('"');
    name.eq_ignore_ascii_case("gdt") || name.eq_ignore_ascii_case("gdt.shx")
}

/// Length of one non-font escape sequence starting at the backslash.
fn escape_end(chars: &[char], start: usize) -> usize {
    let code = chars[start + 1];
    match code {
        'C' | 'c' | 'f' | 'F' | 'H' | 'W' | 'w' | 'Q' | 'A' | 'S' | 's' | 'T' | 'B' | 'b' => {
            scan_to_semicolon(chars, start + 2)
        }
        'p' => match chars.get(start + 2) {
            None => start + 2,
            Some(';') => start + 3,
            Some(_) => scan_to_semicolon(chars, start + 2),
        },
        'U' if chars.get(start + 2) == Some(&'+') => {
            let mut end = start + 3;
            let mut digits = 0;
            while end < chars.len() && digits < 4 && chars[end].is_ascii_hexdigit() {
                end += 1;
                digits += 1;
            }
            end
        }
        _ => (start + 2).min(chars.len()),
    }
}

fn scan_to_semicolon(chars: &[char], start: usize) -> usize {
    let mut end = start;
    while end < chars.len() && chars[end] != ';' {
        end += 1;
    }
    if end < chars.len() {
        end + 1
    } else {
        end
    }
}

/// End of a `%%` code, mirroring the representation layer's `special_char`.
fn percent_code_end(chars: &[char], start: usize) -> usize {
    let code_index = start + 2;
    if chars.get(code_index) == Some(&'%') && chars.get(code_index + 1) == Some(&'%') {
        return start + 4;
    }
    if let Some(&code) = chars.get(code_index) {
        if matches!(code.to_ascii_lowercase(), 'd' | 'p' | 'c') {
            return code_index + 1;
        }
        if code.is_ascii_digit() {
            let mut end = code_index;
            while end < chars.len() && chars[end].is_ascii_digit() {
                end += 1;
            }
            return end;
        }
    }
    // Unknown `%%x`: the two percent signs are text; `x` is processed on its
    // own (so inside the GDT font it is still a GDT character).
    start + 2
}

/// The named refusal for a character the GDT font does not define.
fn gdt_unknown(ch: char) -> CadError {
    let shown: String = ch.escape_default().collect();
    CadError::InvalidInput(format!(
        "tolerance.gdt_symbol: GDT font character '{shown}' (U+{:04X}) has no gdt.shx symbol \
         in this build; supported codes are a b c d e f g h i j k l m n p r s t u (no silent \
         drop or fallback glyph)",
        ch as u32
    ))
}

/// One primitive of a normalised `[0, 1] x [0, 1]` glyph box.
#[derive(Clone, Copy)]
enum GlyphPrim {
    /// `x1, y1, x2, y2`.
    Line(f64, f64, f64, f64),
    /// `cx, cy, r`.
    Circle(f64, f64, f64),
    /// `cx, cy, r, start` (radians), `sweep` (radians).
    Arc(f64, f64, f64, f64, f64),
    /// Vertex list and closed flag.
    Polyline(&'static [(f64, f64)], bool),
}

const ANGULARITY: &[GlyphPrim] = &[GlyphPrim::Polyline(
    &[(0.85, 0.9), (0.15, 0.1), (0.9, 0.1)],
    false,
)];
const PERPENDICULARITY: &[GlyphPrim] = &[
    GlyphPrim::Line(0.5, 0.1, 0.5, 0.9),
    GlyphPrim::Line(0.1, 0.1, 0.9, 0.1),
];
const FLATNESS: &[GlyphPrim] = &[GlyphPrim::Polyline(
    &[(0.3, 0.15), (0.9, 0.15), (0.7, 0.85), (0.1, 0.85)],
    true,
)];
const SURFACE_PROFILE: &[GlyphPrim] = &[
    GlyphPrim::Arc(0.5, 0.3, 0.38, 0.0, std::f64::consts::PI),
    GlyphPrim::Line(0.12, 0.3, 0.88, 0.3),
];
const CIRCULARITY: &[GlyphPrim] = &[GlyphPrim::Circle(0.5, 0.5, 0.38)];
const PARALLELISM: &[GlyphPrim] = &[
    GlyphPrim::Line(0.28, 0.1, 0.45, 0.9),
    GlyphPrim::Line(0.55, 0.1, 0.72, 0.9),
];
const CYLINDRICITY: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.24),
    GlyphPrim::Line(0.15, 0.1, 0.3, 0.9),
    GlyphPrim::Line(0.7, 0.1, 0.85, 0.9),
];
const CIRCULAR_RUNOUT: &[GlyphPrim] = &[
    GlyphPrim::Line(0.2, 0.15, 0.8, 0.8),
    GlyphPrim::Line(0.8, 0.8, 0.55, 0.74),
    GlyphPrim::Line(0.8, 0.8, 0.74, 0.55),
];
const SYMMETRY: &[GlyphPrim] = &[
    GlyphPrim::Line(0.1, 0.5, 0.9, 0.5),
    GlyphPrim::Line(0.25, 0.75, 0.75, 0.75),
    GlyphPrim::Line(0.25, 0.25, 0.75, 0.25),
];
const POSITION: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.26),
    GlyphPrim::Line(0.05, 0.5, 0.95, 0.5),
    GlyphPrim::Line(0.5, 0.05, 0.5, 0.95),
];
const LINE_PROFILE: &[GlyphPrim] = &[GlyphPrim::Arc(0.5, 0.3, 0.38, 0.0, std::f64::consts::PI)];
const LMC: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.38),
    GlyphPrim::Polyline(&[(0.38, 0.72), (0.38, 0.3), (0.64, 0.3)], false),
];
const MMC: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.38),
    GlyphPrim::Polyline(
        &[
            (0.32, 0.3),
            (0.32, 0.72),
            (0.5, 0.44),
            (0.68, 0.72),
            (0.68, 0.3),
        ],
        false,
    ),
];
const DIAMETER: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.38),
    GlyphPrim::Line(0.18, 0.18, 0.82, 0.82),
];
const PROJECTED_TOLERANCE_ZONE: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.38),
    GlyphPrim::Polyline(
        &[
            (0.38, 0.3),
            (0.38, 0.72),
            (0.64, 0.72),
            (0.64, 0.52),
            (0.38, 0.52),
        ],
        false,
    ),
];
const CONCENTRICITY: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.4),
    GlyphPrim::Circle(0.5, 0.5, 0.2),
];
const RFS: &[GlyphPrim] = &[
    GlyphPrim::Circle(0.5, 0.5, 0.38),
    GlyphPrim::Polyline(
        &[
            (0.38, 0.3),
            (0.38, 0.72),
            (0.64, 0.72),
            (0.64, 0.52),
            (0.38, 0.52),
        ],
        false,
    ),
    GlyphPrim::Line(0.52, 0.52, 0.66, 0.3),
];
const TOTAL_RUNOUT: &[GlyphPrim] = &[
    GlyphPrim::Line(0.08, 0.2, 0.48, 0.8),
    GlyphPrim::Line(0.48, 0.8, 0.24, 0.74),
    GlyphPrim::Line(0.48, 0.8, 0.42, 0.56),
    GlyphPrim::Line(0.45, 0.2, 0.85, 0.8),
    GlyphPrim::Line(0.85, 0.8, 0.61, 0.74),
    GlyphPrim::Line(0.85, 0.8, 0.79, 0.56),
];
const STRAIGHTNESS: &[GlyphPrim] = &[GlyphPrim::Line(0.1, 0.5, 0.9, 0.5)];

fn glyph_primitives(symbol: GdtSymbol) -> &'static [GlyphPrim] {
    match symbol {
        GdtSymbol::Angularity => ANGULARITY,
        GdtSymbol::Perpendicularity => PERPENDICULARITY,
        GdtSymbol::Flatness => FLATNESS,
        GdtSymbol::SurfaceProfile => SURFACE_PROFILE,
        GdtSymbol::Circularity => CIRCULARITY,
        GdtSymbol::Parallelism => PARALLELISM,
        GdtSymbol::Cylindricity => CYLINDRICITY,
        GdtSymbol::CircularRunout => CIRCULAR_RUNOUT,
        GdtSymbol::Symmetry => SYMMETRY,
        GdtSymbol::Position => POSITION,
        GdtSymbol::LineProfile => LINE_PROFILE,
        GdtSymbol::Lmc => LMC,
        GdtSymbol::Mmc => MMC,
        GdtSymbol::Diameter => DIAMETER,
        GdtSymbol::ProjectedToleranceZone => PROJECTED_TOLERANCE_ZONE,
        GdtSymbol::Concentricity => CONCENTRICITY,
        GdtSymbol::Rfs => RFS,
        GdtSymbol::TotalRunout => TOTAL_RUNOUT,
        GdtSymbol::Straightness => STRAIGHTNESS,
    }
}

/// Build one cell's replacement runs at `anchor` (the content start after the
/// cell padding and the row's vertical centre).
///
/// Each symbol occupies one character slot (`height * TOLERANCE_CHAR_WIDTH_FACTOR`)
/// and is drawn inside a square of the same side. Plain text runs keep their
/// raw markup and are placed after the slots of the runs before them.
pub(super) fn cell_geometries(
    cell: &ParsedCell,
    anchor: Point3,
    height: f64,
    style: StyleId,
    font: &Option<String>,
) -> Vec<SemanticGeometry> {
    let advance = height * TOLERANCE_CHAR_WIDTH_FACTOR;
    let mut out = Vec::new();
    let mut x = anchor.x;
    for token in &cell.tokens {
        match token {
            CellToken::Text(raw) => {
                let drawn = sanitize_text(raw);
                let slots = drawn.chars().filter(|ch| *ch != '\n').count();
                if slots == 0 {
                    continue;
                }
                out.push(SemanticGeometry::Text {
                    text: raw.clone(),
                    position: Point3 {
                        x,
                        y: anchor.y,
                        z: anchor.z,
                    },
                    style,
                    height,
                    rotation: 0.0,
                    font: font.clone(),
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Middle,
                    wrap_width: None,
                    width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
                    line_spacing: TextLineSpacing::default(),
                    mirrored: false,
                });
                x += slots as f64 * advance;
            }
            CellToken::Symbol(symbol) => {
                glyph_geometries(*symbol, x, anchor.y, height, anchor.z, &mut out);
                x += advance;
            }
        }
    }
    out
}

fn glyph_geometries(
    symbol: GdtSymbol,
    left: f64,
    center_y: f64,
    height: f64,
    z: f64,
    out: &mut Vec<SemanticGeometry>,
) {
    let side = height * TOLERANCE_CHAR_WIDTH_FACTOR;
    let y0 = center_y - side * 0.5;
    let point = |nx: f64, ny: f64| Point3 {
        x: left + nx * side,
        y: y0 + ny * side,
        z,
    };
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    for primitive in glyph_primitives(symbol) {
        match primitive {
            GlyphPrim::Line(x1, y1, x2, y2) => out.push(SemanticGeometry::Line {
                start: point(*x1, *y1),
                end: point(*x2, *y2),
            }),
            GlyphPrim::Circle(cx, cy, r) => out.push(SemanticGeometry::Circle {
                center: point(*cx, *cy),
                normal,
                radius: *r * side,
            }),
            GlyphPrim::Arc(cx, cy, r, start, sweep) => out.push(SemanticGeometry::Arc {
                center: point(*cx, *cy),
                normal,
                radius: *r * side,
                start: *start,
                sweep: *sweep,
            }),
            GlyphPrim::Polyline(points, closed) => out.push(SemanticGeometry::Polyline {
                points: points.iter().map(|(nx, ny)| point(*nx, *ny)).collect(),
                bulges: vec![0.0; points.len()],
                closed: *closed,
                width: 0.0,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdt_symbol_table_matches_acadrust_0_7_codes() {
        for (code, symbol) in [
            ('a', GdtSymbol::Angularity),
            ('b', GdtSymbol::Perpendicularity),
            ('c', GdtSymbol::Flatness),
            ('d', GdtSymbol::SurfaceProfile),
            ('e', GdtSymbol::Circularity),
            ('f', GdtSymbol::Parallelism),
            ('g', GdtSymbol::Cylindricity),
            ('h', GdtSymbol::CircularRunout),
            ('i', GdtSymbol::Symmetry),
            ('j', GdtSymbol::Position),
            ('k', GdtSymbol::LineProfile),
            ('l', GdtSymbol::Lmc),
            ('m', GdtSymbol::Mmc),
            ('n', GdtSymbol::Diameter),
            ('p', GdtSymbol::ProjectedToleranceZone),
            ('r', GdtSymbol::Concentricity),
            ('s', GdtSymbol::Rfs),
            ('t', GdtSymbol::TotalRunout),
            ('u', GdtSymbol::Straightness),
        ] {
            assert_eq!(GdtSymbol::from_code(code), Some(symbol), "code {code}");
        }
        for code in ['o', 'q', 'v', 'w', 'x', 'y', 'z', 'A', '0', ' '] {
            assert_eq!(GdtSymbol::from_code(code), None, "code {code}");
        }
    }

    #[test]
    fn parser_maps_grouped_and_bare_font_switches_and_preserves_escapes() {
        let grouped = parse_cell("{\\Fgdt;j}0.05").expect("grouped symbol");
        assert_eq!(
            grouped.tokens,
            vec![
                CellToken::Symbol(GdtSymbol::Position),
                CellToken::Text("0.05".into()),
            ]
        );
        assert_eq!(grouped.width, 5);
        assert!(grouped.has_gdt);

        let bare = parse_cell("\\Fgdt;ab").expect("bare switch");
        assert_eq!(
            bare.tokens,
            vec![
                CellToken::Symbol(GdtSymbol::Angularity),
                CellToken::Symbol(GdtSymbol::Perpendicularity),
            ]
        );

        let escaped = parse_cell("{\\\\Fgdt;q}").expect("escaped notation is plain text");
        assert!(!escaped.has_gdt);
        assert_eq!(escaped.tokens, vec![CellToken::Text("{\\\\Fgdt;q}".into())]);

        let mixed = parse_cell("{\\Fgdt;j}45%%d").expect("special code after symbol");
        assert_eq!(
            mixed.tokens,
            vec![
                CellToken::Symbol(GdtSymbol::Position),
                CellToken::Text("45%%d".into()),
            ]
        );
        assert_eq!(mixed.width, 1 + 3);
    }

    #[test]
    fn parser_refuses_an_unknown_gdt_character_by_name() {
        let error = parse_cell("{\\Fgdt;q}").expect_err("q is not a gdt.shx symbol");
        let message = error.to_string();
        assert!(message.contains("tolerance.gdt_symbol"), "{message}");
        assert!(message.contains("'q'"), "{message}");
        assert!(message.contains("U+0071"), "{message}");
    }
}
