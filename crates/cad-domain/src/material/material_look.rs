#![allow(unused_imports, unused_macros)]
use super::*;

/// The renderer-facing look of a material: sRGB bytes and opacity.
///
/// Kept as a tiny value type so `cad-representation` does not depend on the
/// material table itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialLook {
    /// sRGB colour, one byte per channel.
    pub color: [u8; 3],
    /// `1.0` opaque … `0.0` fully transparent (the renderer's alpha).
    pub alpha: f64,
}
impl Material {
    /// The look this material paints.
    pub fn look(&self) -> MaterialLook {
        MaterialLook {
            color: self.color,
            alpha: (1.0 - self.transparency).clamp(0.0, 1.0),
        }
    }
}
