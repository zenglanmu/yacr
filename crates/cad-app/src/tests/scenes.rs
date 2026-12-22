//! `SCENE SAVE|RESTORE|LIST|DELETE` command contracts.
//!
//! A scene is presentation state: saving/deleting writes one `tables/scenes.json`
//! revision and one undo step; restoring applies camera/mode/space/style without
//! writing the document (it records a `ZOOM PREVIOUS` snapshot, like
//! `VIEW RESTORE`).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::scene::{markers, SceneVisualStyle};

mod a_viewer_restore_with_a_different_soften_value_i;
mod rename;
mod scene;
pub(crate) use a_viewer_restore_with_a_different_soften_value_i::{
    a_scene_captures_and_restores_hidden_top_level_entities,
    a_scene_without_an_explicit_soften_clears_the_later_value,
    a_viewer_restore_with_a_different_soften_value_is_refused,
    an_empty_hidden_capture_clears_the_session_hidden_set_on_restore,
};
pub(crate) use rename::{
    rename_coexists_with_save_delete_and_viewer_refusal,
    rename_keeps_every_field_moves_nothing_and_undoes_as_one_step,
    rename_refuses_bad_names_and_conflicts_without_a_write,
};
pub(crate) use scene::{
    a_document_store_round_trip_keeps_the_scene_table,
    a_restore_applies_the_camera_and_style_without_a_document_write,
    a_save_captures_explicit_soften_and_restore_reapplies_it,
    a_save_captures_the_camera_space_and_style_and_writes_one_step,
    a_save_captures_the_document_shadows_and_fog_record,
    a_scene_captures_each_layers_effective_visibility,
    a_scene_saved_without_a_session_override_still_captures_the_database_flag,
    a_viewer_restore_with_a_differing_display_record_changes_nothing,
    an_identical_save_writes_nothing, camera_eye, delete_and_undo_round_trip_the_scene_table,
    display_settings, list_and_unknown_names_are_named, move_camera, refusal_text,
    restoring_a_scene_reapplies_a_changed_display_record_as_one_step,
    restoring_a_scene_reapplies_the_saved_tag_visibility_without_writing, revision, scene, scenes,
    set_display, soften, soften_of,
    viewer_mode_refuses_save_and_delete_but_allows_restore_and_list,
};
