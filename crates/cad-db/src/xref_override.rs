//! `XREFOVERRIDE` display semantics for imported xref member entities.
//!
//! The drawing-saved `XREFOVERRIDE` variable controls display/plot of objects
//! on xref layers. With `1`, visual properties of entities in referenced
//! drawings that are not ByLayer are treated as ByLayer, so each xref layer's
//! own overrides win. This build models the four visual properties carried on
//! [`EntityRenderAttributes`]: colour, linetype, lineweight and transparency.
//! Plot style is not part of the entity display model, so there is nothing to
//! rewrite for it.
//!
//! The conversion is applied when referenced content is merged into the host
//! (open-time splice and runtime attach/reload/path). It deliberately touches
//! only those four fields: the entity's layer ownership (and therefore the
//! layer attributes that then take effect), geometry, IDs, draw order,
//! linetype scale, clipping, annotative state, softening and all other
//! non-visual fields stay untouched. Non-xref host entities are never passed
//! here, and xref layer rows are independent of this conversion.

use crate::EntityRenderAttributes;
use cad_domain::{EntityColor, EntityLineType, EntityLineWeight, EntityTransparency};

/// Rewrite one imported xref entity's visual attributes according to
/// `XREFOVERRIDE`.
///
/// `enabled == false` (the default/legacy behaviour) leaves the attributes
/// exactly as imported, including explicit colours, linetypes, lineweights and
/// transparency. `enabled == true` makes those four properties `ByLayer` while
/// preserving the owning layer, geometry and the remaining display fields
/// (`linetype_scale`, `clip`, `annotative`, `geometry_source`, `soften`).
pub fn apply_xref_override(attributes: &mut EntityRenderAttributes, enabled: bool) {
    if !enabled {
        return;
    }
    attributes.color = EntityColor::ByLayer;
    attributes.linetype = EntityLineType::ByLayer;
    attributes.lineweight = EntityLineWeight::ByLayer;
    attributes.transparency = EntityTransparency::ByLayer;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AnnotativeAttributes;
    use cad_domain::{GeometrySource, LinetypePattern};

    fn explicit_attributes() -> EntityRenderAttributes {
        EntityRenderAttributes {
            transparency: EntityTransparency::Explicit(0.35),
            color: EntityColor::Explicit([12, 34, 56]),
            lineweight: EntityLineWeight::Explicit(0.5),
            linetype: EntityLineType::Explicit {
                name: "DASHED".into(),
                pattern: LinetypePattern::from_elements([0.5, -0.25]),
                scale: 2.5,
            },
            linetype_scale: 2.5,
            geometry_source: GeometrySource::ProxyCache,
            annotative: AnnotativeAttributes::default(),
            clip: None,
            soften: Some(30.0),
            construction: false,
        }
    }

    #[test]
    fn xref_override_disabled_keeps_every_explicit_property() {
        let original = explicit_attributes();
        let mut attributes = original.clone();
        apply_xref_override(&mut attributes, false);
        assert_eq!(attributes, original);
    }

    #[test]
    fn xref_override_enabled_forces_the_four_visual_properties_to_by_layer() {
        let mut attributes = explicit_attributes();
        apply_xref_override(&mut attributes, true);
        assert_eq!(attributes.color, EntityColor::ByLayer);
        assert_eq!(attributes.linetype, EntityLineType::ByLayer);
        assert_eq!(attributes.lineweight, EntityLineWeight::ByLayer);
        assert_eq!(attributes.transparency, EntityTransparency::ByLayer);
    }

    #[test]
    fn xref_override_enabled_keeps_non_target_display_fields() {
        let mut attributes = explicit_attributes();
        apply_xref_override(&mut attributes, true);
        assert_eq!(attributes.linetype_scale, 2.5);
        assert_eq!(attributes.geometry_source, GeometrySource::ProxyCache);
        assert_eq!(attributes.soften, Some(30.0));
        assert_eq!(attributes.clip, None);
        assert_eq!(attributes.annotative, AnnotativeAttributes::default());
    }
}
