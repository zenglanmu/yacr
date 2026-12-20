//! One effective-visibility predicate shared by display and plot.
//!
//! The drawing database is the single authority for layer visibility: a layer
//! row is drawn when [`cad_db::Layer::visible`] is `true` (`!(off || frozen)`).
//! A top-level entity is also hidden when the source baked it `invisible`
//! ([`DrawingDatabase::entity_hidden`]). A block member is judged on its
//! **effective** layer: a member stored on layer `0` follows the containing
//! `INSERT`'s layer through [`cad_db::LayerScope`], exactly like the `ByLayer`
//! style resolution and the display pick/selection walk.
//!
//! Keeping the walk and the layer predicate here gives display (`cad-app`) and
//! every plot path (host `PLOT`/`EXPORTPDF`, CLI raster/vector, the vector
//! `render_plot_svg`/`render_plot_pdf` entry points) one answer instead of
//! copies that can drift apart.

use cad_db::{DbEntity, DrawingDatabase, LayerScope};
use cad_domain::{LayerId, SelectionRef};

/// Global visibility of one layer row (`visible == !(off || frozen)`).
///
/// A layer id with no row is visible, matching the display predicate's existing
/// fallback.
pub fn layer_is_visible(database: &DrawingDatabase, layer: LayerId) -> bool {
    database
        .layer(layer)
        .map(|layer| layer.visible)
        .unwrap_or(true)
}

/// Walk one reference's `INSERT` chain from `root` and hand each step's
/// effective layer to `visit`.
///
/// Each step is judged on its effective layer: its own layer, except that a
/// block member which is itself on layer `0` follows the containing `INSERT`'s
/// layer, chained through nested blocks. `None` when a step's entity does not
/// resolve — never an invented answer.
pub fn walk_reference_effective_layers(
    database: &DrawingDatabase,
    root: LayerScope,
    reference: &SelectionRef,
    mut visit: impl FnMut(LayerId),
) -> Option<()> {
    let mut scope = root;
    for id in reference
        .instance
        .0
        .iter()
        .chain(std::iter::once(&reference.entity))
    {
        let effective = scope.effective_layer(database.entity(*id)?.layer);
        visit(effective);
        scope = scope.child_scope(effective);
    }
    Some(())
}

/// Whether a top-level entity is effectively visible from the drawing's own
/// layer state: not baked `invisible`, on a globally visible layer.
///
/// A block member must be judged through [`reference_effectively_visible`]
/// instead, because its effective layer depends on the `INSERT` chain.
pub fn entity_effectively_visible(database: &DrawingDatabase, entity: &DbEntity) -> bool {
    !database.entity_hidden(entity.id) && layer_is_visible(database, entity.layer)
}

/// Whether one reference (a top-level entity or a block member reached through
/// its `INSERT` path) is effectively visible.
///
/// Only a top-level reference consults `entity_hidden`: block members are
/// filtered by [`DrawingDatabase::block_entities`] (a resolved dynamic-block
/// visibility state may legitimately override a baked `invisible` flag), so a
/// second hidden check here would fight that rule. Every step's effective layer
/// must be globally visible; an unresolved step is `false` (never fabricated).
pub fn reference_effectively_visible(
    database: &DrawingDatabase,
    root: LayerScope,
    reference: &SelectionRef,
) -> bool {
    if reference.instance.0.is_empty() && database.entity_hidden(reference.entity) {
        return false;
    }
    let mut visible = true;
    walk_reference_effective_layers(database, root, reference, |layer| {
        visible &= layer_is_visible(database, layer);
    })
    .is_some()
        && visible
}
