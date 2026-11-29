#![allow(unused_imports, unused_macros)]
use super::*;

impl FontEngine {
    /// Outline `text` into world-space polylines at `origin`.
    ///
    /// A thin wrapper over [`shape`](Self::shape) that drops fills, runs and
    /// diagnostics. One polyline per glyph contour; paragraphs in `text` (via
    /// `\P`, a literal `\n` or `^J`) become consecutive lines. `height` is the
    /// base em height in world units and `rotation` is radians about `origin`.
    /// When the requested font is missing, the fallback chain is used, resolved
    /// **per glyph**: each character is drawn with the first face in the chain
    /// (primary, then fallbacks in order) that actually contains it, and the pen
    /// advances by that face's advance. When the primary face has every glyph,
    /// the result is byte-for-byte the same as single-face rendering.
    ///
    /// This wrapper never wraps: use [`shape`](Self::shape) with a width
    /// boundary for MTEXT/MLEADER text that must reflow.
    #[allow(clippy::too_many_arguments)]
    pub fn outline(
        &self,
        font_key: &str,
        text: &str,
        origin: Point3,
        height: f64,
        rotation: f64,
        h_align: TextAlignH,
        v_align: TextAlignV,
    ) -> CadResult<Vec<Vec<Point3>>> {
        Ok(self
            .shape(
                font_key,
                text,
                origin,
                height,
                rotation,
                h_align,
                v_align,
                None,
                1.0,
                TextLineSpacing::default(),
            )?
            .outlines)
    }

    /// Whether `font_key` or the fallback chain holds any decodable face.
    pub(crate) fn has_usable_face(&self, font_key: Option<&str>) -> bool {
        self.chain(font_key)
            .iter()
            .any(|face| matches!(&**face, FaceData::Sfnt(_) | FaceData::Shx(_)))
    }

    fn chain(&self, font_key: Option<&str>) -> Vec<Arc<FaceData>> {
        let mut chain: Vec<Arc<FaceData>> = Vec::new();
        if let Some(key) = font_key {
            if let Some(face) = self.lookup(key) {
                chain.push(face);
            }
        }
        for key in &self.fallback {
            if let Some(face) = self.lookup(key) {
                chain.push(face);
            }
        }
        chain
    }

    /// The error to report when [`has_usable_face`](Self::has_usable_face) is
    /// `false`: an explicit `Unsupported` reason if one was recognised, else
    /// `ResourceMissing`. Preserves the pre-MTEXT behaviour.
    pub(crate) fn chain_error(&self, font_key: Option<&str>) -> CadError {
        for face in self.chain(font_key) {
            if let FaceData::Unsupported(reason) = &*face {
                return CadError::Unsupported(reason.clone());
            }
        }
        let label = match font_key {
            Some(key) => format!("font '{key}'"),
            None => "the text style's font".into(),
        };
        CadError::ResourceMissing(format!(
            "{label} is not registered and no fallback is available"
        ))
    }

    /// Shape one run's `text` at `size`, returning run-local glyph polylines
    /// (baseline at y=0, pen starting at x=0) and the unscaled advance.
    ///
    /// Width factor and oblique are applied by [`layout_parsed`], not here, so
    /// the per-glyph fallback/kerning logic stays independent of the MTEXT
    /// style overrides. `None` means no usable face was available.
    pub(crate) fn measure_run(
        &self,
        font_key: Option<&str>,
        text: &str,
        size: f64,
    ) -> Option<MeasuredRun> {
        let chain = self.chain(font_key);
        if chain.is_empty() {
            return None;
        }

        // Keep every sfnt `Arc<[u8]>` alive for the whole call so the parsed
        // faces (which borrow the bytes) stay valid.
        let keepalive: Vec<Arc<[u8]>> = chain
            .iter()
            .filter_map(|face| match &**face {
                FaceData::Sfnt(data) => Some(data.clone()),
                _ => None,
            })
            .collect();

        let mut resolved: Vec<ResolvedFace<'_>> = Vec::new();
        let mut sfnt_index = 0usize;
        for face in &chain {
            match &**face {
                FaceData::Unsupported(_) => {}
                FaceData::Sfnt(_) => {
                    let data: &[u8] = &keepalive[sfnt_index];
                    sfnt_index += 1;
                    // Registration already proved parseability; skip defensively
                    // so a bad fallback does not abort a usable chain.
                    if let Ok(parsed) = ttf_parser::Face::parse(data, 0) {
                        let upem = parsed.units_per_em().max(1) as f64;
                        let scale = size / upem;
                        if scale.is_finite() && scale > 0.0 {
                            let kern = parsed.tables().kern;
                            resolved.push(ResolvedFace::Sfnt {
                                face: Box::new(parsed),
                                kern,
                                scale,
                            });
                        }
                    }
                }
                FaceData::Shx(font) => resolved.push(ResolvedFace::Shx(font)),
            }
        }
        if resolved.is_empty() {
            return None;
        }

        // `previous` remembers which face supplied the preceding glyph so that
        // kerning is only applied within a single face (cross-face pairs are
        // meaningless).
        let mut previous: Option<(usize, ttf_parser::GlyphId)> = None;
        let mut missing_glyphs = Vec::new();
        let lines = layout_glyphs(text, |ch, pen, first| {
            if first {
                previous = None;
            }
            for (index, candidate) in resolved.iter().enumerate() {
                match candidate {
                    ResolvedFace::Sfnt { face, kern, scale } => {
                        let Some(glyph) = face.glyph_index(ch) else {
                            continue;
                        };
                        let mut kerning = 0.0;
                        if let (Some(table), Some((prev_index, prev))) = (kern.as_ref(), previous) {
                            if prev_index == index {
                                for subtable in table.subtables {
                                    if subtable.horizontal {
                                        if let Some(value) = subtable.glyphs_kerning(prev, glyph) {
                                            kerning = value as f64;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        previous = Some((index, glyph));
                        let advance = face.glyph_hor_advance(glyph).unwrap_or(0) as f64 * scale;
                        let shift = kerning * scale;
                        let mut builder = OutlineToPolylines::new(*scale, [pen[0] + shift, pen[1]]);
                        if face.outline_glyph(glyph, &mut builder).is_some() {
                            builder.flush();
                        }
                        let polys = std::mem::take(&mut builder.polys);
                        let mut marked = Vec::with_capacity(polys.len() + 2);
                        if !polys.is_empty() {
                            marked.push(Vec::new());
                            marked.extend(polys);
                            marked.push(Vec::new());
                        }
                        return Some((marked, advance + shift));
                    }
                    ResolvedFace::Shx(font) => {
                        if let Some(glyph) = font.glyph(ch, size) {
                            previous = None;
                            let polys: Vec<Vec<[f64; 2]>> = glyph
                                .polylines
                                .iter()
                                .map(|poly| {
                                    poly.iter()
                                        .map(|p| [p[0] + pen[0], p[1] + pen[1]])
                                        .collect()
                                })
                                .collect();
                            return Some((polys, glyph.advance));
                        }
                    }
                }
            }
            missing_glyphs.push(ch);
            None
        });

        let mut polys = Vec::new();
        let mut advance = 0.0;
        for (line_polys, width) in lines {
            polys.extend(line_polys);
            advance += width;
        }
        Some(MeasuredRun {
            geometry: (polys, advance),
            missing_glyphs,
        })
    }
}
/// Flatten a glyph outline into polylines in glyph-local, scaled coordinates.
pub(crate) struct OutlineToPolylines {
    scale: f64,
    pen: [f64; 2],
    polys: Vec<Vec<[f64; 2]>>,
    current: Vec<[f64; 2]>,
    last: [f64; 2],
}
impl OutlineToPolylines {
    pub(crate) fn new(scale: f64, pen: [f64; 2]) -> Self {
        OutlineToPolylines {
            scale,
            pen,
            polys: Vec::new(),
            current: Vec::new(),
            last: [0.0, 0.0],
        }
    }

    pub(crate) fn emit(&mut self, x: f64, y: f64) {
        self.current
            .push([x * self.scale + self.pen[0], y * self.scale + self.pen[1]]);
        self.last = [x, y];
    }

    fn flush(&mut self) {
        if self.current.len() >= 2 {
            self.polys.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
    }

    fn quad(&mut self, c: (f64, f64), end: (f64, f64)) {
        let start = self.last;
        const STEPS: usize = 6;
        for step in 1..=STEPS {
            let t = step as f64 / STEPS as f64;
            let mt = 1.0 - t;
            let x = mt * mt * start[0] + 2.0 * mt * t * c.0 + t * t * end.0;
            let y = mt * mt * start[1] + 2.0 * mt * t * c.1 + t * t * end.1;
            self.emit(x, y);
        }
    }

    fn cubic(&mut self, c1: (f64, f64), c2: (f64, f64), end: (f64, f64)) {
        let start = self.last;
        const STEPS: usize = 10;
        for step in 1..=STEPS {
            let t = step as f64 / STEPS as f64;
            let mt = 1.0 - t;
            let a = mt * mt * mt;
            let b = 3.0 * mt * mt * t;
            let c = 3.0 * mt * t * t;
            let d = t * t * t;
            let x = a * start[0] + b * c1.0 + c * c2.0 + d * end.0;
            let y = a * start[1] + b * c1.1 + c * c2.1 + d * end.1;
            self.emit(x, y);
        }
    }
}
impl OutlineBuilder for OutlineToPolylines {
    fn move_to(&mut self, x: f32, y: f32) {
        self.flush();
        self.emit(x as f64, y as f64);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.emit(x as f64, y as f64);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.quad((x1 as f64, y1 as f64), (x as f64, y as f64));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.cubic(
            (x1 as f64, y1 as f64),
            (x2 as f64, y2 as f64),
            (x as f64, y as f64),
        );
    }
    fn close(&mut self) {
        if let Some(first) = self.current.first().copied() {
            if self.current.last().copied() != Some(first) {
                self.current.push(first);
            }
        }
        self.flush();
    }
}
/// Lay out each `\n`-separated line: place glyphs at the pen and record the
/// line's advance width. The glyph callback receives the pen position and
/// returns glyph-local polylines plus its advance.
pub(crate) fn layout_glyphs<F>(text: &str, mut glyph: F) -> Vec<(Vec<Vec<[f64; 2]>>, f64)>
where
    F: FnMut(char, [f64; 2], bool) -> Option<(Vec<Vec<[f64; 2]>>, f64)>,
{
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let mut pen = [0.0f64, 0.0];
        let mut polys = Vec::new();
        let mut first = true;
        for ch in line.chars() {
            if let Some((glyph_polys, advance)) = glyph(ch, pen, first) {
                polys.extend(glyph_polys);
                pen[0] += advance;
            }
            first = false;
        }
        lines.push((polys, pen[0]));
    }
    lines
}
