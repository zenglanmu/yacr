#![allow(unused_imports, unused_macros)]
use super::*;

impl MTextParser {
    pub(crate) fn caret(&mut self) {
        match self.chars.get(self.pos + 1).copied() {
            Some('I') => {
                self.pos += 2;
                for _ in 0..TAB_STEP {
                    self.emit_with(' ', ProjectedOrigin::Tab);
                }
            }
            Some('J') => {
                self.pos += 2;
                self.paragraph();
            }
            Some('M') => self.pos += 2,
            _ => {
                self.pos += 1;
                self.emit('^');
            }
        }
    }

    pub(crate) fn unicode_escape(&mut self) {
        // `self.pos` is at the '+' following `\U`.
        self.pos += 1;
        let start = self.pos;
        while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_hexdigit() {
            self.pos += 1;
        }
        let hex: String = self.chars[start..self.pos].iter().collect();
        match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
            Some(ch) => self.emit(ch),
            None => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\U+{hex} is not a valid code point"),
            ),
        }
    }

    pub(crate) fn apply_height(&mut self, value: &str, terminated: bool) {
        let (number, relative) = split_relative(value);
        match number.trim().parse::<f64>() {
            Ok(factor) if factor.is_finite() => {
                let factor = factor.abs();
                if relative {
                    if let Some(absolute) = self.current.height_abs {
                        self.current.height_abs = Some(absolute * factor);
                    } else {
                        self.current.height_mul *= factor;
                    }
                } else {
                    self.current.height_abs = Some(factor);
                }
            }
            _ => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\H value '{value}' is not a number"),
            ),
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\H code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_width(&mut self, value: &str, terminated: bool) {
        let (number, relative) = split_relative(value);
        match number.trim().parse::<f64>() {
            Ok(factor) if factor.is_finite() => {
                let factor = factor.abs();
                if relative {
                    self.current.width_factor *= factor;
                } else {
                    self.current.width_factor = factor;
                }
            }
            _ => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\W value '{value}' is not a number"),
            ),
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\W code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_oblique(&mut self, value: &str, terminated: bool) {
        match value.trim().parse::<f64>() {
            Ok(angle) if angle.is_finite() => self.current.oblique_deg = angle,
            _ => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\Q value '{value}' is not an angle"),
            ),
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\Q code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_align(&mut self, value: &str, terminated: bool) {
        match value.trim().parse::<u8>() {
            Ok(code) if code <= 2 => self.current.line_align = Some(code),
            _ => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\A value '{value}' is not 0, 1 or 2"),
            ),
        }
        self.issue(
            text_issue::LINE_ALIGNMENT,
            "\\A run alignment parsed but not applied",
        );
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\A code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_font(&mut self, value: &str, is_f: bool, terminated: bool) {
        let mut spec = value.trim();
        if is_f {
            // `\FN{name}.shx;` selects a compiled shape font.
            if let Some(rest) = spec.strip_prefix('N') {
                spec = rest;
            }
        }
        let name = spec.split(['|', ',']).next().unwrap_or("").trim();
        if !name.is_empty() {
            self.current.font = Some(name.to_string());
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "font code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_aci(&mut self, value: &str, terminated: bool) {
        match value.trim().parse::<i64>() {
            Ok(index) if (0..=256).contains(&index) => {
                self.current.color = Some(TextColor::Aci(index as u16));
            }
            Ok(index) => self.issue(
                text_issue::MALFORMED_CODE,
                format!("ACI color {index} is out of range 0..=256"),
            ),
            Err(_) => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\C value '{value}' is not an ACI index"),
            ),
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\C code is missing its terminating ';'",
            );
        }
    }

    /// Consume an optional second (`;`-terminated) ACI value from `\C1;2;`,
    /// which this build does not use (no gradient rendering).
    pub(crate) fn consume_optional_aci_end(&mut self) {
        let start = self.pos;
        let mut end = start;
        while end < self.chars.len() && (self.chars[end].is_ascii_digit() || self.chars[end] == '-')
        {
            end += 1;
        }
        if end > start && self.chars.get(end) == Some(&';') {
            self.pos = end + 1;
        }
    }

    pub(crate) fn apply_rgb(&mut self, value: &str, terminated: bool) {
        match value.trim().parse::<u32>() {
            Ok(packed) => {
                // MTEXT true color is byte-reversed: low byte is red.
                let red = (packed & 0xFF) as u8;
                let green = ((packed >> 8) & 0xFF) as u8;
                let blue = ((packed >> 16) & 0xFF) as u8;
                self.current.color = Some(TextColor::Rgb([red, green, blue]));
            }
            Err(_) => self.issue(
                text_issue::MALFORMED_CODE,
                format!("\\c value '{value}' is not packed RGB"),
            ),
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\c code is missing its terminating ';'",
            );
        }
    }

    pub(crate) fn apply_fraction(&mut self, value: &str, terminated: bool) {
        match split_fraction(value) {
            Some((numerator, denominator, separator)) => {
                // The built-in layout draws `num<sep>den` inline, so that is
                // what the projection must contain; both of those characters
                // and the ones between them map back to the whole `\S…;` code.
                let recorded = self
                    .record
                    .then(|| format!("{numerator}{separator}{denominator}"));
                let run = self.make_run(
                    String::new(),
                    Some(StackedFraction {
                        numerator,
                        denominator,
                        separator,
                    }),
                );
                self.runs.push(run);
                if let Some(text) = recorded {
                    for ch in text.chars() {
                        self.record_char_with(ch, ProjectedOrigin::Fraction);
                    }
                }
                self.issue(
                    text_issue::STACKED_FRACTION_FLAT,
                    "stacked fraction drawn inline as 'num<sep>den' (no bar/stacking)",
                );
            }
            None => {
                self.issue(
                    text_issue::MALFORMED_CODE,
                    format!("\\S value '{value}' has no '/', '#' or '^' separator"),
                );
                self.emit_str(value);
            }
        }
        if !terminated {
            self.issue(
                text_issue::MALFORMED_CODE,
                "\\S code is missing its terminating ';'",
            );
        }
    }
}
/// Split a `\H`/`\W` value into its number and whether it was relative (`x`).
pub(crate) fn split_relative(value: &str) -> (&str, bool) {
    if value.ends_with('x') || value.ends_with('X') {
        (&value[..value.len() - 1], true)
    } else {
        (value, false)
    }
}
/// Split a `\S` payload at its first `/`, `#` or `^` separator.
pub(crate) fn split_fraction(value: &str) -> Option<(String, String, char)> {
    for (index, ch) in value.char_indices() {
        if matches!(ch, '/' | '#' | '^') {
            let numerator = value[..index].to_string();
            let mut denominator = &value[index + ch.len_utf8()..];
            if ch == '^' {
                denominator = denominator.strip_prefix(' ').unwrap_or(denominator);
            }
            return Some((numerator, denominator.to_string(), ch));
        }
    }
    None
}
