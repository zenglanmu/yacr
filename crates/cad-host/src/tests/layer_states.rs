//! The layer-state list host read: the session-only named layer-state store.

use super::*;
use cad_app::LayerStateCommand;

#[test]
fn layer_states_lists_saved_snapshots_and_the_store_cap() {
    let core = core();
    run_controller_command(
        &core,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Save("Plan A".into())),
    );
    let list = core.layer_states();
    assert_eq!(list.cap, 32);
    assert_eq!(list.states.len(), 1);
    assert_eq!(list.states[0].name, "Plan A");
    assert!(
        list.states[0].layer_count >= 1,
        "the demo drawing has at least the default layer"
    );
    assert_eq!(list.states[0].description, "");
    assert_eq!(list.states[0].restore_mask, 2047);
    assert_eq!(list.states[0].space_raw, 0);
    assert_eq!(
        list.states[0].layers.len(),
        list.states[0].layer_count as usize
    );
    assert!(
        list.states[0]
            .layers
            .iter()
            .any(|layer| layer.name.is_some()),
        "the captured layer ids are resolved to the open drawing's names"
    );
}

#[test]
fn layer_states_projects_stored_description_mask_and_layer_attributes() {
    let core = core();
    run_controller_command(
        &core,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::SaveWithMetadata {
            name: "Detailed".into(),
            description: Some("note one".into()),
            restore_mask: Some(5),
        }),
    );
    let list = core.layer_states();
    let row = &list.states[0];
    assert_eq!(row.name, "Detailed");
    assert_eq!(row.description, "note one");
    assert_eq!(row.restore_mask, 5);
    assert_eq!(row.space_raw, 0);
    let layer = &row.layers[0];
    assert!(layer.name.is_some(), "the captured layer name is resolved");
    assert_eq!(layer.color_rgb.len(), 3);
    assert!(layer.plottable, "default layer attributes are projected");
}

#[test]
fn no_document_answers_an_empty_list_with_the_real_cap() {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    let core = HostCore::new(
        options,
        HostPlatform {
            files: Rc::new(FakeFiles::default()),
            config_store: Rc::new(FakeConfig),
            surface: Rc::new(FakeSurface),
            resources: Rc::new(UnsupportedResources),
            capabilities: capabilities(false),
        },
        RenderSessionHandle::default(),
    )
    .expect("empty host core");
    assert!(core.controller.borrow().drawing().is_none());
    let list = core.layer_states();
    assert!(list.states.is_empty());
    assert_eq!(list.cap, 32);
}
