#![allow(unused_imports, unused_macros)]
use super::*;

/// A parsed SHX font face.
pub struct ShxFont {
    pub(crate) font_type: ShxType,
    /// Character/shape code -> bytecode.
    pub(crate) data: std::collections::HashMap<u32, Vec<u8>>,
    pub(crate) height: f64,
    /// Declared code page for Unicode -> code mapping.
    encoding: Option<&'static encoding_rs::Encoding>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShxType {
    Shapes,
    Unifont,
    Bigfont,
}
/// One glyph: polylines in font units plus horizontal advance.
pub struct ShxGlyph {
    pub polylines: Vec<Vec<[f64; 2]>>,
    pub advance: f64,
}
impl ShxFont {
    /// Parse SHX bytes. `encoding` names the source code page (for example
    /// `gbk` or `shift-jis`) used to map Unicode back to the font's codes.
    pub fn parse(bytes: &[u8], encoding: Option<&str>) -> CadResult<ShxFont> {
        let (header, content_start) = parse_header(bytes)?;
        let parts: Vec<&str> = header.split(' ').collect();
        if parts.len() < 2 {
            return Err(CadError::CorruptData("SHX header is malformed".into()));
        }
        let font_type = match parts[1].to_ascii_lowercase().as_str() {
            "shapes" => ShxType::Shapes,
            "unifont" => ShxType::Unifont,
            "bigfont" => ShxType::Bigfont,
            other => {
                return Err(CadError::Unsupported(format!(
                    "unsupported SHX font type '{other}'"
                )))
            }
        };
        let mut font = ShxFont {
            font_type,
            data: std::collections::HashMap::new(),
            height: 10.0,
            encoding: encoding.and_then(|e| encoding_rs::Encoding::for_label(e.as_bytes())),
        };
        match font_type {
            ShxType::Shapes => font.parse_shapes(bytes, content_start)?,
            ShxType::Unifont => font.parse_unifont(bytes, content_start)?,
            ShxType::Bigfont => font.parse_bigfont(bytes, content_start)?,
        }
        Ok(font)
    }

    /// Glyph for `ch`, scaled so the font cell is `size` world units tall.
    pub fn glyph(&self, ch: char, size: f64) -> Option<ShxGlyph> {
        let code = self.char_code(ch)?;
        self.glyph_by_code(code, size)
    }

    pub(crate) fn glyph_by_code(&self, code: u32, size: f64) -> Option<ShxGlyph> {
        if code == 0 {
            return None;
        }
        let bytecode = self.data.get(&code)?;
        let shape = self.parse_shape(bytecode, true, true);
        // SHAPES without a shape #0 uses `size` directly; the other formats are
        // normalised by the declared cell height.
        let factor = if self.font_type == ShxType::Shapes && !self.data.contains_key(&0) {
            size
        } else if self.height > 0.0 {
            size / self.height
        } else {
            size
        };
        let scaled: Vec<Vec<[f64; 2]>> = shape
            .polylines
            .iter()
            .map(|poly| {
                poly.iter()
                    .map(|p| [p[0] * factor, p[1] * factor])
                    .collect()
            })
            .collect();
        let cell_width = factor * self.cell_width();
        let advance = resolve_advance(&scaled, shape.last[0] * factor, shape.explicit, cell_width);
        Some(ShxGlyph {
            polylines: scaled,
            advance,
        })
    }

    fn cell_width(&self) -> f64 {
        // `width` defaults to `height`; if absent, use a square cell.
        if self.height > 0.0 {
            self.height
        } else {
            10.0
        }
    }

    fn char_code(&self, ch: char) -> Option<u32> {
        if let Some(encoding) = self.encoding {
            let text = ch.to_string();
            let (bytes, _, _) = encoding.encode(&text);
            let b = bytes.as_ref();
            return match b.len() {
                0 => None,
                1 => Some(b[0] as u32),
                _ => Some(((b[0] as u32) << 8) | b[1] as u32),
            };
        }
        let code = ch as u32;
        (code <= 0xFFFF).then_some(code)
    }

    // ---- content parsers ----

    fn parse_shapes(&mut self, bytes: &[u8], mut pos: usize) -> CadResult<()> {
        pos += 4;
        let count = read_i16(bytes, &mut pos)?;
        if count <= 0 {
            return Err(CadError::CorruptData("SHX shape count is invalid".into()));
        }
        let mut entries = Vec::new();
        for _ in 0..count {
            let code = read_u16(bytes, &mut pos)? as u32;
            let len = read_u16(bytes, &mut pos)? as usize;
            if len > 0 {
                entries.push((code, len));
            }
        }
        for (code, len) in entries {
            let raw = take(bytes, &mut pos, len)?;
            self.data.insert(code, strip_name(raw));
        }
        self.read_shapes_metrics();
        Ok(())
    }

    fn parse_unifont(&mut self, bytes: &[u8], mut pos: usize) -> CadResult<()> {
        let count = read_i32(bytes, &mut pos)?;
        let info_len = read_u16(bytes, &mut pos)? as usize;
        let info = take(bytes, &mut pos, info_len)?;
        self.read_info_metrics(info);
        if count <= 0 {
            return Err(CadError::CorruptData("SHX unifont count is invalid".into()));
        }
        for _ in 0..count.saturating_sub(1) {
            let code = read_u16(bytes, &mut pos)? as u32;
            let len = read_u16(bytes, &mut pos)? as usize;
            if len > 0 {
                let raw = take(bytes, &mut pos, len)?;
                self.data.insert(code, strip_name(raw));
            }
        }
        Ok(())
    }

    fn parse_bigfont(&mut self, bytes: &[u8], mut pos: usize) -> CadResult<()> {
        let _skip = read_i16(bytes, &mut pos)?;
        let count = read_i16(bytes, &mut pos)?;
        let skip = read_i16(bytes, &mut pos)?;
        if count <= 0 {
            return Err(CadError::CorruptData("SHX bigfont count is invalid".into()));
        }
        pos += (skip.max(0) as usize) * 4;
        let mut entries = Vec::new();
        for _ in 0..count {
            let code = read_u16(bytes, &mut pos)? as u32;
            let len = read_u16(bytes, &mut pos)? as usize;
            let offset = read_u32(bytes, &mut pos)? as usize;
            if len > 0 {
                entries.push((code, len, offset));
            }
        }
        for (code, len, offset) in entries {
            if offset + len > bytes.len() {
                continue;
            }
            self.data
                .insert(code, strip_name(&bytes[offset..offset + len]).to_vec());
        }
        if let Some(info) = self.data.get(&0).cloned() {
            self.read_bigfont_metrics(&info);
        }
        Ok(())
    }

    fn read_shapes_metrics(&mut self) {
        let Some(info) = self.data.get(&0).cloned() else {
            return;
        };
        // parse_shapes already stripped the NUL-terminated name. The first two
        // bytes are above/below-baseline metrics, not another string header.
        // Searching for CR/LF/NUL here confused metrics with bytecode and left
        // most legacy fonts at the arbitrary default height of ten units.
        if info.len() >= 2 {
            self.height = (info[0] as f64 + info[1] as f64).max(1.0);
        }
    }

    fn read_info_metrics(&mut self, info: &[u8]) {
        if let Some(idx) = info.iter().position(|&b| b == 0) {
            if idx + 2 < info.len() {
                let base_up = info[idx + 1] as f64;
                let base_down = info[idx + 2] as f64;
                self.height = (base_up + base_down).max(1.0);
            }
        }
    }

    fn read_bigfont_metrics(&mut self, info: &[u8]) {
        // `parse_bigfont` already ran `strip_name`, so `info` is the post-name
        // block: `above, below` in the glyphs' own units, then the mode word.
        // Some files carry a second NUL after the name (a padding byte), so
        // skip leading zeros. Reading from the start is required: the previous
        // implementation searched for another NUL and then demanded four bytes
        // after it, which failed for every real bigfont and left `height` at
        // the 10-unit default — CJK glyphs (a ~100-127 unit cell) were then
        // emitted ~10x too large.
        let mut i = 0;
        while i < info.len() && info[i] == 0 {
            i += 1;
        }
        let Some(above) = info.get(i).copied() else {
            return;
        };
        let below = info.get(i + 1).copied().unwrap_or(0);
        let height = f64::from(above) + f64::from(below);
        if height >= 1.0 {
            self.height = height;
        }
    }

    // ---- bytecode interpreter ----

    pub(crate) fn parse_shape(
        &self,
        data: &[u8],
        initial_pen_down: bool,
        flush_on_end: bool,
    ) -> Shape {
        let mut state = State::new(initial_pen_down, flush_on_end);
        let mut i = 0usize;
        while i < data.len() {
            let cmd = data[i];
            if cmd <= 15 {
                i = self.special(cmd, data, i, &mut state);
            } else {
                state.clear_pending();
                state.vector(cmd);
            }
            i += 1;
        }
        state.finalize();
        Shape {
            polylines: state.finish_polylines(),
            last: state.current,
            explicit: state.explicit,
        }
    }
}
