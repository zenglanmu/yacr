//! Live ghost preview of the selected geometry during a hot-session grip drag.
//!
//! ## What this draws
//!
//! While a grip drag is armed in a hot session (`Stretch`/`Move`/`Rotate`/
//! `Scale`/`Mirror`), the host fills [`OverlayInputs::grip_ghost`]. This module
//! resolves the selected entities **read-only** against the drawing, reuses the
//! default representation provider and the ordinary display-representation to
//! [`RenderBatch`] converter to build one transient overlay batch per fragment,
//! applies the session transform (translation, rotation about the base, uniform
//! scale about the base, XY reflection, or `apply_grip` for `Stretch`), and
//! returns the result as a [`VisualOverlay`].
//!
//! Nothing here mutates the database: the transform applies to copies of the
//! display batches, never to `cad-db` rows, history or a transaction. The release
//! commit still runs its own command preflight and owns the transaction/undo
//! entry, so the ghost can never become a write path.
//!
//! ## Mirror winding
//!
//! A reflection has determinant `−1` and reverses triangle winding in world
//! space. [`transform_ghost_batch`] swaps the second and third index of every
//! triangle (`[i0, i2, i1]`) for a negative-determinant transform and leaves the
//! batch's `mirrored` back-face flag off, so the explicit winding correction is
//! the single statement about orientation. Normals, stored edge positions and
//! analytic conic records are transformed alongside the vertices.
//!
//! ## Budgets and refusals
//!
//! The preview is bounded by an explicit entity/batch/vertex budget
//! ([`GRIP_GHOST_ENTITY_LIMIT`], [`GRIP_GHOST_BATCH_LIMIT`],
//! [`GRIP_GHOST_VERTEX_LIMIT`]). Exceeding any cap, a missing/unshaped font, a
//! representation error, or a primitive that the overlay batch channel cannot
//! draw (image/mask/instance) **omits the whole ghost** and emits exactly **one**
//! `overlay.grip-ghost-*` diagnostic; it never draws a partial or fabricated
//! preview and never blocks the release commit. A `Stretch` drag that the model
//! refuses (for example a degenerate radius) also draws nothing; a normal
//! zero-displacement no-op is an explicit empty overlay with no diagnostic.
//!
//! ## Host gating
//!
//! Only `cad-host` decides *when* a ghost exists: a 2D hot-session drag of the
//! hot handle in a mode whose `Copy` form can commit. No session, no drag, a
//! dragged non-hot handle, a 3D view or a copy-refused grip mode leaves
//! [`OverlayInputs::grip_ghost`] `None`; this module then returns the default
//! empty overlay. `grip_marker_positions` keeps its existing `Rotate`/`Scale`/
//! `Mirror` stay-put gating — the ghost geometry and the grip markers are two
//! distinct overlay channels.

use super::*;

use cad_representation::DisplayPrimitive;
use cad_scene::{RenderConic, SceneBudget, SceneCache};

use crate::grips::{apply_grip, ghost_transform, GripMode, REASON_ZERO_DISPLACEMENT};
include!("grip_ghost_draw.rs");

#[cfg(test)]
mod tests {
    include!("move_ghost.rs");

    /// The scene preparation includes the ghost batch under the selection
    /// highlight gate, and a moved target republishes different vertices.
    #[test]
    fn the_scene_assembly_publishes_the_ghost_and_rebuilds_on_target_move() {
        use crate::layers::LayerOverrideSet;
        use crate::render_scene::CadSceneController;
        use cad_representation::SpaceSelection;
        use std::sync::Arc;

        let db = Arc::new(line_drawing());
        let selection = SelectionSet::from_refs([model_ref(1)]);
        let visibility = crate::viewer_config::OverlayVisibility {
            axes: false,
            grid: false,
            selection_highlight: true,
            ..crate::viewer_config::OverlayVisibility::default()
        };
        let mut overlays = OverlayInputs {
            selection,
            grip_ghost: Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(3.0, 0.0))),
            visibility,
            ..OverlayInputs::default()
        };
        let mut controller = CadSceneController::default();
        controller
            .prepare_shared_with_overlays(
                Some(db.clone()),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let first = controller.ready.as_ref().expect("prepared scene");
        let first_ghost: Vec<_> = first
            .highlight
            .added
            .iter()
            .filter(|batch| batch.draw_order == GRIP_GHOST_DRAW_ORDER)
            .collect();
        assert_eq!(first_ghost.len(), 1);
        let first_x = first_ghost[0].local_origin.x;
        assert!((first_x - 3.0).abs() <= 1e-6, "{first_x}");

        // Moving the drag target changes only the transient overlay: the same
        // base drawing is republished with the shifted ghost batch.
        overlays.grip_ghost = Some(ghost(GripMode::Move, p(0.0, 0.0), p(0.0, 0.0), p(9.0, 0.0)));
        controller
            .prepare_shared_with_overlays(
                Some(db.clone()),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let second = controller.ready.as_ref().expect("prepared scene");
        let second_ghost: Vec<_> = second
            .highlight
            .added
            .iter()
            .filter(|batch| batch.draw_order == GRIP_GHOST_DRAW_ORDER)
            .collect();
        assert_eq!(second_ghost.len(), 1);
        let second_x = second_ghost[0].local_origin.x;
        assert!((second_x - 9.0).abs() <= 1e-6 && second_x > first_x);

        // The selection-highlight gate also gates the ghost, exactly like the
        // grip markers.
        overlays.visibility.selection_highlight = false;
        controller
            .prepare_shared_with_overlays(
                Some(db),
                DocumentId(1),
                None,
                &LayerOverrideSet::new(),
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let off = controller.ready.as_ref().expect("prepared scene");
        assert!(
            off.highlight
                .added
                .iter()
                .all(|batch| batch.draw_order != GRIP_GHOST_DRAW_ORDER),
            "no ghost batch when the selection highlight is off"
        );
    }
}
