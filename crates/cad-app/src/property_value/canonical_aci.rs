
/// The ACI palette's sRGB triple for an index (`0`/`256` are symbolic and answer
/// `None`).
///
/// Shared **inside the crate** with the layer-property grammar
/// ([`crate::layer_property`]), because a layer colour carries an ACI identity and
/// a resolved sRGB value and the two must come from the one palette table: a
/// second copy would let the entity and layer grammars disagree about what
/// `aci:30` looks like.
pub(crate) use aci::{aci_for_rgb, rgb_for_aci};

/// The canonical (lowest) ACI index whose sRGB triple equals `rgb`, from the
/// crate's one palette table; `None` for a true colour no index names.
///
/// Public so the shared status projections (`cad-ui-core`) report the same
/// index the typed table colour fields (`TABLESTYLE … COLOR/FILL/BORDERCOLOR`)
/// accept, never a second palette copy.
pub fn canonical_aci_index(rgb: [u8; 3]) -> Option<u16> {
    aci::aci_for_rgb(rgb)
}

use cad_db::{
    DbEntity, DrawingDatabase, EntityColor, EntityLineType, EntityLineWeight, EntityTransparency,
    LinetypePattern,
};
