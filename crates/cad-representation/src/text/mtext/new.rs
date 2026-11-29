#![allow(unused_imports, unused_macros)]
use super::*;

impl MTextParser {
    pub(crate) fn new(raw: &str, base_height: f64) -> Self {
        let base = if base_height.is_finite() && base_height > 0.0 {
            base_height
        } else {
            1.0
        };
        let mut raw_offsets: Vec<usize> = raw.char_indices().map(|(offset, _)| offset).collect();
        raw_offsets.push(raw.len());
        MTextParser {
            chars: raw.chars().collect(),
            pos: 0,
            raw_offsets,
            token_start: 0,
            record: false,
            projected: Vec::new(),
            base_height: base,
            stack: Vec::new(),
            current: ParseState::new(),
            lines: Vec::new(),
            runs: Vec::new(),
            buf: String::new(),
            issues: Vec::new(),
        }
    }

    pub(crate) fn run(mut self) -> ParsedText {
        self.parse_all();
        ParsedText {
            lines: self.lines,
            issues: dedupe_issues(self.issues),
        }
    }

    /// Parse for the plain-text projection instead of for rendering.
    pub(crate) fn projection(mut self) -> MTextProjection {
        self.record = true;
        self.parse_all();
        MTextProjection {
            chars: self.projected,
        }
    }

    /// The raw byte range of the token being parsed, clamped to the input.
    fn token_span(&self) -> (usize, usize) {
        let last = self.raw_offsets.len() - 1;
        (
            self.raw_offsets[self.token_start.min(last)],
            self.raw_offsets[self.pos.min(last)],
        )
    }

    /// Record one drawn character against the token being parsed.
    fn record_char(&mut self, ch: char) {
        self.record_char_with(ch, ProjectedOrigin::Literal);
    }

    /// Record one drawn character and what produced it.
    pub(crate) fn record_char_with(&mut self, ch: char, origin: ProjectedOrigin) {
        if !self.record {
            return;
        }
        let (start, end) = self.token_span();
        self.projected.push(ProjectedChar {
            ch,
            start,
            end,
            origin,
        });
    }

    /// Draw one character.
    pub(crate) fn emit(&mut self, ch: char) {
        self.buf.push(ch);
        self.record_char(ch);
    }

    /// Draw one character that a structural token produced.
    pub(crate) fn emit_with(&mut self, ch: char, origin: ProjectedOrigin) {
        self.buf.push(ch);
        self.record_char_with(ch, origin);
    }

    /// Draw a literal string; every character shares the token's markup range.
    pub(crate) fn emit_str(&mut self, text: &str) {
        self.buf.push_str(text);
        for ch in text.chars() {
            self.record_char(ch);
        }
    }

    pub(crate) fn issue(&mut self, code: &'static str, message: impl Into<String>) {
        self.issues.push(TextFormatIssue::new(code, message));
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn parse_all(&mut self) {
        while self.pos < self.chars.len() {
            self.token_start = self.pos;
            let ch = self.chars[self.pos];
            match ch {
                '\\' => {
                    self.flush_run();
                    self.parse_code();
                }
                '{' => {
                    self.stack.push(self.current.clone());
                    self.pos += 1;
                }
                '}' => {
                    self.flush_run();
                    if let Some(previous) = self.stack.pop() {
                        self.current = previous;
                    }
                    self.pos += 1;
                }
                '\n' => {
                    self.pos += 1;
                    self.paragraph();
                }
                '%' => self.special_char(),
                '^' => self.caret(),
                c if (c as u32) < 0x20 => {
                    // Any other control character renders as a space.
                    self.pos += 1;
                    self.emit(' ');
                }
                _ => {
                    self.pos += 1;
                    self.emit(ch);
                }
            }
        }
        self.flush_run();
        // Always terminate the current paragraph, even when empty.
        self.lines.push(TextLine {
            runs: std::mem::take(&mut self.runs),
        });
    }

    pub(crate) fn paragraph(&mut self) {
        self.flush_run();
        // A paragraph break draws a line break; the projection keeps it as
        // `'\n'` and attributes it to the code that produced it.
        self.record_char('\n');
        self.lines.push(TextLine {
            runs: std::mem::take(&mut self.runs),
        });
    }

    fn flush_run(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.buf);
        let run = self.make_run(text, None);
        self.push_run(run);
    }

    fn push_run(&mut self, run: TextRun) {
        if run.fraction.is_none() {
            if let Some(last) = self.runs.last_mut() {
                if last.fraction.is_none() && last.same_style(&run) {
                    last.text.push_str(&run.text);
                    return;
                }
            }
        }
        self.runs.push(run);
    }

    pub(crate) fn make_run(&self, text: String, fraction: Option<StackedFraction>) -> TextRun {
        let height = self
            .current
            .height_abs
            .unwrap_or(self.base_height * self.current.height_mul);
        TextRun {
            text,
            fraction,
            font: self.current.font.clone(),
            height: if height.is_finite() && height > 0.0 {
                height
            } else {
                self.base_height
            },
            width_factor: self.current.width_factor,
            oblique_deg: self.current.oblique_deg,
            color: self.current.color,
            line_align: self.current.line_align,
            underline: self.current.underline,
            overline: self.current.overline,
            strike: self.current.strike,
        }
    }

    /// Read a `;`-terminated value from the current position. Returns the raw
    /// value and whether the terminating `;` was present.
    fn read_value(&mut self) -> (String, bool) {
        let start = self.pos;
        let mut end = start;
        while end < self.chars.len() && self.chars[end] != ';' {
            end += 1;
        }
        let value: String = self.chars[start..end].iter().collect();
        let terminated = end < self.chars.len();
        self.pos = if terminated { end + 1 } else { end };
        (value, terminated)
    }

    fn parse_code(&mut self) {
        let next = self.pos + 1;
        if next >= self.chars.len() {
            self.issue(text_issue::MALFORMED_CODE, "trailing '\\' with no code");
            self.pos += 1;
            self.emit('\\');
            return;
        }
        let code = self.chars[next];
        self.pos = next + 1;
        match code {
            '\\' => self.emit('\\'),
            '{' => self.emit('{'),
            '}' => self.emit('}'),
            ';' => self.emit(';'),
            '~' => self.emit('\u{00A0}'),
            'P' => self.paragraph(),
            'p' => self.paragraph_code(),
            'N' => {
                self.issue(
                    text_issue::COLUMN_BREAK,
                    "column break '\\N' treated as a plain line break",
                );
                self.paragraph();
            }
            'X' => {}
            'L' => self.current.underline = true,
            'l' => self.current.underline = false,
            'O' => self.current.overline = true,
            'o' => self.current.overline = false,
            'K' => self.current.strike = true,
            'k' => self.current.strike = false,
            'C' => {
                let (value, terminated) = self.read_value();
                self.apply_aci(&value, terminated);
                self.consume_optional_aci_end();
            }
            'c' => {
                let (value, terminated) = self.read_value();
                self.apply_rgb(&value, terminated);
            }
            'f' => {
                let (value, terminated) = self.read_value();
                self.apply_font(&value, false, terminated);
            }
            'F' => {
                let (value, terminated) = self.read_value();
                self.apply_font(&value, true, terminated);
            }
            'H' => {
                let (value, terminated) = self.read_value();
                self.apply_height(&value, terminated);
            }
            'W' | 'w' => {
                let (value, terminated) = self.read_value();
                self.apply_width(&value, terminated);
            }
            'Q' => {
                let (value, terminated) = self.read_value();
                self.apply_oblique(&value, terminated);
            }
            'A' => {
                let (value, terminated) = self.read_value();
                self.apply_align(&value, terminated);
            }
            'S' | 's' => {
                let (value, terminated) = self.read_value();
                self.apply_fraction(&value, terminated);
            }
            'T' => {
                let (_, terminated) = self.read_value();
                self.issue(
                    text_issue::TRACKING_NOT_APPLIED,
                    "character tracking '\\T' parsed but not applied",
                );
                if !terminated {
                    self.issue(
                        text_issue::MALFORMED_CODE,
                        "\\T code is missing its terminating ';'",
                    );
                }
            }
            'B' => {
                let _ = self.read_value();
                self.issue(
                    text_issue::BACKGROUND_MASK,
                    "background mask '\\B' parsed but not drawn",
                );
            }
            'b' => {
                let (value, terminated) = self.read_value();
                match value.trim() {
                    "1" => self.current.strike = true,
                    "0" => self.current.strike = false,
                    _ => self.issue(
                        text_issue::MALFORMED_CODE,
                        format!("\\b value '{value}' is not 0 or 1"),
                    ),
                }
                if !terminated {
                    self.issue(
                        text_issue::MALFORMED_CODE,
                        "\\b code is missing its terminating ';'",
                    );
                }
            }
            'U' if self.peek() == Some('+') => self.unicode_escape(),
            _ => {
                self.emit('\\');
                self.emit(code);
                self.issue(
                    text_issue::UNKNOWN_CODE,
                    format!("unrecognised MTEXT code '\\{code}' rendered literally"),
                );
            }
        }
    }

    /// `\p`: a bare `\p`/`\p;` is a paragraph break; `\p...;` holds paragraph
    /// properties this build does not lay out.
    fn paragraph_code(&mut self) {
        match self.peek() {
            None | Some(';') => {
                if self.peek() == Some(';') {
                    self.pos += 1;
                }
                self.paragraph();
            }
            Some(_) => {
                let (_, terminated) = self.read_value();
                self.issue(
                    text_issue::PARAGRAPH_PROPERTIES,
                    "\\p paragraph properties (indent/alignment/tabs) ignored",
                );
                if !terminated {
                    self.issue(
                        text_issue::MALFORMED_CODE,
                        "\\p code is missing its terminating ';'",
                    );
                }
            }
        }
    }

    fn special_char(&mut self) {
        let first = self.pos;
        if self.chars.get(first + 1) != Some(&'%') {
            self.pos = first + 1;
            self.emit('%');
            return;
        }
        let code_index = first + 2;
        if self.chars.get(code_index) == Some(&'%') && self.chars.get(code_index + 1) == Some(&'%')
        {
            self.pos = code_index + 2;
            self.emit('%');
            return;
        }
        if let Some(&code) = self.chars.get(code_index) {
            match code.to_ascii_lowercase() {
                'd' => {
                    self.pos = code_index + 1;
                    self.emit('°');
                    return;
                }
                'p' => {
                    self.pos = code_index + 1;
                    self.emit('±');
                    return;
                }
                'c' => {
                    self.pos = code_index + 1;
                    self.emit('⌀');
                    return;
                }
                _ => {}
            }
            if code.is_ascii_digit() {
                let mut end = code_index;
                while end < self.chars.len() && self.chars[end].is_ascii_digit() {
                    end += 1;
                }
                let digits: String = self.chars[code_index..end].iter().collect();
                if let Ok(value) = digits.parse::<u32>() {
                    if let Some(ch) = char::from_u32(value) {
                        self.pos = end;
                        self.emit(ch);
                        return;
                    }
                }
            }
        }
        // Unknown `%%x` — emit both percent signs literally and let the code
        // character fall through as normal text.
        self.pos = first + 2;
        self.emit('%');
        self.emit('%');
    }
}
