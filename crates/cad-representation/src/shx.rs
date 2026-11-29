//! Compiled AutoCAD shape fonts (`SHX`).
//!
//! Ported from the MIT-licensed `@mlightcad/shx-parser` reference
//! (<https://github.com/mlightcad/cad-viewer>, package `@mlightcad/shx-parser`),
//! restricted to the formats we can verify. The three content layouts are
//! `shapes`, `unifont` and `bigfont`; the bytecode interpreter is shared.
//!
//! The parser is pure: it turns bytes into polylines in font units. World-space
//! placement and the text pen are handled by [`crate::FontEngine`].

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_shx_bytes() {
        assert!(ShxFont::parse(b"not a font", None).is_err());
        assert!(ShxFont::parse(&[0u8; 64], None).is_err());
    }

    #[test]
    fn legacy_named_font_metrics_normalize_text_instead_of_using_default_ten() {
        // An original synthetic SHAPES font: no third-party bytes are embedded.
        let info = b"Synthetic\0\x78\x14\x02\0";
        let glyph = b"H\0\x01\x08\0\x78\0";
        let mut bytes = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
        for value in [0u16, 72, 2, 0, info.len() as u16, 72, glyph.len() as u16] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(info);
        bytes.extend(glyph);
        let font = ShxFont::parse(&bytes, None).unwrap();
        assert_eq!(font.height, 140.0);
        let h = font.glyph('H', 14.0).unwrap();
        let ymax = h
            .polylines
            .iter()
            .flatten()
            .map(|p| p[1])
            .fold(0.0, f64::max);
        assert!(
            (ymax - 12.0).abs() < 1e-9,
            "legacy font must not render at 168 world units: {ymax}"
        );
    }

    #[test]
    fn bigfont_metrics_normalize_cjk_glyphs_to_the_requested_height() {
        // An original synthetic BIGFONT (no third-party bytes): the info block
        // is `Big\0` + above/below; the glyph is one 120-unit vertical stroke
        // for `中` (U+4E2D, GBK 0xD6D0). The requested height must scale that
        // stroke to ~the requested size, not 10x it via the default cell.
        let info = b"Big\0\x7f\x00\x02\0";
        let glyph = b"G\0\x01\x08\0\x78\0";
        let table_len = 6 + 2 * 8;
        let mut bytes = b"AutoCAD-86 bigfont 1.0\r\n\x1a".to_vec();
        let info_offset = bytes.len() + table_len;
        let glyph_offset = info_offset + info.len();
        bytes.extend(0u16.to_le_bytes());
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(0u16.to_le_bytes());
        bytes.extend(0u16.to_le_bytes());
        bytes.extend((info.len() as u16).to_le_bytes());
        bytes.extend((info_offset as u32).to_le_bytes());
        bytes.extend(0xD6D0u16.to_le_bytes());
        bytes.extend((glyph.len() as u16).to_le_bytes());
        bytes.extend((glyph_offset as u32).to_le_bytes());
        bytes.extend(info);
        bytes.extend(glyph);

        let font = ShxFont::parse(&bytes, Some("gbk")).unwrap();
        assert_eq!(font.height, 127.0);
        let g = font.glyph('中', 100.0).unwrap();
        let ymax = g
            .polylines
            .iter()
            .flatten()
            .map(|p| p[1])
            .fold(0.0, f64::max);
        assert!(
            (ymax - 94.49).abs() < 0.01,
            "a 120-unit glyph in a 127-unit cell must render near the requested \
             height, not ~10x it: {ymax}"
        );
    }

    #[test]
    fn a_padded_bigfont_info_block_still_reads_its_metrics() {
        // `gcbig`-style block: the name is followed by a padding NUL.
        let info = b"Pad\0\0\x40\x02\0";
        let glyph = b"G\0\x01\x08\0\x78\0";
        let table_len = 6 + 2 * 8;
        let mut bytes = b"AutoCAD-86 bigfont 1.0\r\n\x1a".to_vec();
        let info_offset = bytes.len() + table_len;
        let glyph_offset = info_offset + info.len();
        bytes.extend(0u16.to_le_bytes());
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(0u16.to_le_bytes());
        bytes.extend(0u16.to_le_bytes());
        bytes.extend((info.len() as u16).to_le_bytes());
        bytes.extend((info_offset as u32).to_le_bytes());
        bytes.extend(0xD6D0u16.to_le_bytes());
        bytes.extend((glyph.len() as u16).to_le_bytes());
        bytes.extend((glyph_offset as u32).to_le_bytes());
        bytes.extend(info);
        bytes.extend(glyph);
        let font = ShxFont::parse(&bytes, Some("gbk")).unwrap();
        assert_eq!(font.height, 66.0);
    }

    #[test]
    fn direction_table_is_unit_octant() {
        let d = direction(0);
        assert_eq!(d, [1.0, 0.0]);
        let d = direction(12);
        assert_eq!(d, [0.0, -1.0]);
        let d = direction(2);
        assert_eq!(d, [1.0, 1.0]);
    }

    #[test]
    fn advance_falls_back_to_cell_width_without_ink() {
        assert_eq!(resolve_advance(&[], 0.0, false, 10.0), 2.0);
    }

    #[test]
    fn advance_uses_ink_width_with_padding() {
        let poly = vec![vec![[0.0, 0.0], [4.0, 0.0]]];
        // maxX 4 + 0.2 * cellWidth 10 = 6
        assert_eq!(resolve_advance(&poly, 0.0, false, 10.0), 6.0);
        // explicit advance wins
        assert_eq!(resolve_advance(&poly, 7.0, true, 10.0), 7.0);
    }
}
mod shx_font;
mod special;
mod tessellate_octant;
pub(crate) use shx_font::ShxType;
pub use shx_font::{ShxFont, ShxGlyph};
pub(crate) use special::{direction, resolve_advance, Shape, State};
pub(crate) use tessellate_octant::{
    parse_header, read_i16, read_i32, read_u16, read_u32, sbyte, skip_code, strip_name, take,
    tessellate_arc, tessellate_bulge, tessellate_octant,
};
