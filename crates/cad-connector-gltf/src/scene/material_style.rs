#![allow(unused_imports, unused_macros)]
use super::*;

/// The primitive's material as stored units, plus the losses that material adds.
///
/// A primitive that names **no** material keeps `ByLayer` colour and opacity:
/// `primitive.material()` would otherwise answer with the glTF *default*
/// material, whose white factor is a format default rather than an authored
/// colour. Only a material with a JSON index is read.
///
/// glTF colours are **linear**. The RGB factor of a named material becomes sRGB
/// bytes (the exact IEC transfer function). Its alpha is honoured through
/// `alphaMode`:
///
/// * `OPAQUE` is imported opaque and the factor's alpha is ignored;
/// * `BLEND` stores an explicit opacity only below `1.0` (`1.0` stays opaque);
/// * `MASK` cutouts cannot be represented, so the primitive is imported opaque
///   and the loss is reported.
///
/// The linear RGB factor is also kept in [`MaterialStyle::factor`] so a
/// primitive with `COLOR_0` multiplies it into its vertex colours exactly once
/// (the glTF 2.0 rule) instead of discarding it. It is equally not baked into a
/// **textured** primitive with no `COLOR_0`: the renderer composes
/// `texture x vertex colour x entity colour`, so the factor stays the entity
/// colour there and is applied exactly once.
///
/// A factor outside the spec range is not clamped into a plausible colour: the
/// entity keeps `ByLayer` and the loss is reported.
pub(crate) fn material_style<'a>(primitive: &Primitive<'a>) -> MaterialStyle<'a> {
    let material = primitive.material();
    let Some(index) = material.index() else {
        return MaterialStyle::default();
    };
    let pbr = material.pbr_metallic_roughness();
    let factor = pbr.base_color_factor();
    let mut style = MaterialStyle {
        base_color_texture: pbr.base_color_texture(),
        material_index: Some(index),
        ..Default::default()
    };
    let valid = factor
        .iter()
        .all(|value| value.is_finite() && (0.0..=1.0).contains(value));
    if !valid {
        style.material_invalid = true;
        return style;
    }
    style.color = EntityColor::Explicit([
        linear_to_srgb_byte(factor[0]),
        linear_to_srgb_byte(factor[1]),
        linear_to_srgb_byte(factor[2]),
    ]);
    style.factor = Some([factor[0], factor[1], factor[2]]);
    style.transparency = match material.alpha_mode() {
        AlphaMode::Blend if factor[3] < 1.0 => EntityTransparency::Explicit(factor[3]),
        AlphaMode::Mask => {
            style.alpha_mask_not_imported = true;
            EntityTransparency::Explicit(1.0)
        }
        // `Opaque`, and `Blend` at full alpha, are explicitly opaque.
        AlphaMode::Opaque | AlphaMode::Blend => EntityTransparency::Explicit(1.0),
    };
    style
}
/// Linear glTF component -> the sRGB byte `cad-db` stores (IEC 61966-2-1).
pub(crate) fn linear_to_srgb_byte(linear: f32) -> u8 {
    let clamped = linear.clamp(0.0, 1.0) as f64;
    let encoded = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round().clamp(0.0, 255.0) as u8
}
