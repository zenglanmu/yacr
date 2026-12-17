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
