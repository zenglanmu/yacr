#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn clear_user_preference_restores_host_values() {
    let mut store = store_with_user_paths();
    store
        .apply_user_preference(
            json!({"ui": {"components": {"layerPanel": {"initiallyOpen": false}}}}),
        )
        .unwrap();
    assert!(!store.effective().ui.components.layer_panel.initially_open);
    store.clear_user_preference();
    assert!(store.effective().ui.components.layer_panel.initially_open);
    assert_eq!(store.user_preference(), &json!({}));
}
#[test]
pub(crate) fn set_config_reapplies_preference_and_drops_revoked_paths() {
    let mut store = store_with_user_paths();
    store
        .apply_user_preference(
            json!({"ui": {"components": {"layerPanel": {"initiallyOpen": false}}}}),
        )
        .unwrap();
    assert!(!store.effective().ui.components.layer_panel.initially_open);
    // New host config no longer allows that path; the stale preference is
    // ignored rather than erroring.
    let mut host = ViewerConfig::default();
    host.ui.user_customization.allowed_paths.clear();
    store.set_config(host).unwrap();
    assert!(store.effective().ui.components.layer_panel.initially_open);
}
#[test]
pub(crate) fn per_command_visibility_combines_features_and_overrides() {
    let mut host = ViewerConfig::default();
    host.features.measure = false;
    host.ui
        .command_overrides
        .insert("view.pan".into(), CommandOverride { visible: false });
    host.validate().unwrap();
    let p = UiPresentationModel::resolve(&host, [1280.0, 800.0], [0.0; 4], false);
    assert!(!p.command_visibility["measure.distance"]);
    assert!(!p.command_visibility["measure.confirm"]);
    assert!(!p.command_visibility["view.pan"]);
    assert!(p.command_visibility["view.fit"]);
    assert!(p.command_visibility["file.open"]);
}
/// The resolved component flags every preset either permits or drops, in the
/// order the truth table in [`PresetComponents`] documents them, followed by
/// one derived aggregate: whether *every* command is visible. The aggregate
/// is `true` only for `Full`; `Minimal` narrows the command surface (see
/// [`MINIMAL_VISIBLE_COMMANDS`]) even though it keeps the panels.
pub(crate) fn component_flags(p: &UiPresentationModel) -> [bool; 8] {
    [
        p.ribbon,
        p.command_bar,
        p.status_bar,
        p.navigation,
        p.layout_tabs,
        p.layer_panel,
        p.properties_panel,
        p.command_visibility.values().all(|visible| *visible),
    ]
}
pub(crate) fn resolve_preset(preset: Preset) -> UiPresentationModel {
    let mut host = ViewerConfig::default();
    host.ui.preset = preset;
    host.validate().unwrap();
    // Full desktop surface so layout mode does not mask preset differences.
    UiPresentationModel::resolve(&host, [1280.0, 800.0], [0.0; 4], false)
}
#[test]
pub(crate) fn minimal_preset_has_explicit_component_semantics() {
    let p = resolve_preset(Preset::Minimal);
    // Minimal keeps the application frame: it is not canvas-only.
    assert!(p.application_ui);
    // Entry points dropped by minimal.
    assert!(!p.ribbon, "minimal hides the ribbon");
    assert!(!p.command_bar, "minimal hides the command bar");
    assert!(!p.status_bar, "minimal hides the status bar");
    // Canvas navigation, layout tabs and both dock panels are kept.
    assert!(p.navigation, "minimal keeps navigation");
    assert!(p.layout_tabs, "minimal keeps the layout tabs");
    assert!(p.layer_panel, "minimal keeps the layer panel");
    assert!(p.properties_panel, "minimal keeps the properties panel");
    // Minimal narrows the command surface explicitly: review/measure stay,
    // authoring/edit commands are hidden. See `MINIMAL_VISIBLE_COMMANDS`.
    assert!(
        p.command_visibility["measure.distance"] && p.command_visibility["view.fit"],
        "minimal keeps the review/measure and navigation surface"
    );
    assert!(
        !p.command_visibility["draw.line"] && !p.command_visibility["edit.undo"],
        "minimal hides authoring/edit commands"
    );
    // Minimal never auto-reserves a dock gutter; only full desktop docks.
    assert_eq!(
        p.dock_width, 0.0,
        "minimal never reserves a dock gutter; only full desktop docks"
    );
}
#[test]
pub(crate) fn minimal_preset_command_set_is_explicit() {
    let p = resolve_preset(Preset::Minimal);
    // Every known command is classified, and the classification matches the
    // documented whitelist/blacklist exactly (no implicit "rest").
    let visible: Vec<&str> = COMMAND_IDS
        .iter()
        .copied()
        .filter(|id| p.command_visibility[*id])
        .collect();
    let hidden: Vec<&str> = COMMAND_IDS
        .iter()
        .copied()
        .filter(|id| !p.command_visibility[*id])
        .collect();
    let mut expected_visible = MINIMAL_VISIBLE_COMMANDS.to_vec();
    expected_visible.sort_unstable();
    let mut actual_visible = visible.clone();
    actual_visible.sort_unstable();
    assert_eq!(
        actual_visible, expected_visible,
        "minimal-visible commands must equal the documented whitelist"
    );
    let mut expected_hidden = MINIMAL_HIDDEN_COMMANDS.to_vec();
    expected_hidden.sort_unstable();
    let mut actual_hidden = hidden.clone();
    actual_hidden.sort_unstable();
    assert_eq!(
        actual_hidden, expected_hidden,
        "minimal-hidden commands must equal the documented blacklist"
    );
    // The two lists partition COMMAND_IDS: no id is unclassified or double
    // classified, so a newly added command forces a policy decision.
    let mut partition: Vec<&str> = MINIMAL_VISIBLE_COMMANDS
        .iter()
        .chain(MINIMAL_HIDDEN_COMMANDS.iter())
        .copied()
        .collect();
    partition.sort_unstable();
    let mut catalog = COMMAND_IDS.to_vec();
    catalog.sort_unstable();
    assert_eq!(
        partition, catalog,
        "the minimal command policy must be total"
    );
    for id in MINIMAL_VISIBLE_COMMANDS {
        assert!(
            preset_command_visible(Preset::Minimal, id),
            "{id} is whitelisted but `preset_command_visible` hides it"
        );
    }
    for id in MINIMAL_HIDDEN_COMMANDS {
        assert!(
            !preset_command_visible(Preset::Minimal, id),
            "{id} is blacklisted but `preset_command_visible` shows it"
        );
    }
    // A feature gate still applies on top of the whitelist: a whitelisted
    // command disappears when its feature is off.
    let mut host = ViewerConfig::default();
    host.ui.preset = Preset::Minimal;
    host.features.measure = false;
    let gated = UiPresentationModel::resolve(&host, [1280.0, 800.0], [0.0; 4], false);
    assert!(
        !gated.command_visibility["measure.distance"],
        "features.measure=false must hide a whitelisted command under minimal"
    );
    assert!(
        gated.command_visibility["view.fit"],
        "an unrelated whitelisted command stays visible under minimal"
    );
    // An override still hides a whitelisted command, and may never re-enable
    // a blacklisted one.
    let mut host = ViewerConfig::default();
    host.ui.preset = Preset::Minimal;
    host.ui
        .command_overrides
        .insert("view.fit".into(), CommandOverride { visible: false });
    host.ui
        .command_overrides
        .insert("draw.line".into(), CommandOverride { visible: true });
    host.validate().unwrap();
    let overridden = UiPresentationModel::resolve(&host, [1280.0, 800.0], [0.0; 4], false);
    assert!(!overridden.command_visibility["view.fit"]);
    assert!(!overridden.command_visibility["draw.line"]);
}
#[test]
pub(crate) fn presets_are_monotonic_canvas_only_le_minimal_le_full() {
    let full = component_flags(&resolve_preset(Preset::Full));
    let minimal = component_flags(&resolve_preset(Preset::Minimal));
    let canvas_only = component_flags(&resolve_preset(Preset::CanvasOnly));
    for index in 0..full.len() {
        let (f, m, co) = (full[index], minimal[index], canvas_only[index]);
        assert!(
            !co || m,
            "canvasOnly shows component flag {index} that minimal hides"
        );
        assert!(
            !m || f,
            "minimal shows component flag {index} that full hides"
        );
    }
    // The presets are distinct, not aliases: each is strictly stronger than
    // the next on at least one field.
    assert!(full.iter().any(|&v| v) && minimal.iter().any(|&v| !v));
    assert!(minimal.iter().any(|&v| v) && canvas_only.iter().all(|&v| !v));
    // Command visibility is monotonic per id: canvasOnly ⊆ minimal ⊆ full.
    // Full is not merely "some commands": it keeps every catalog command.
    let full_vis = resolve_preset(Preset::Full).command_visibility;
    let minimal_vis = resolve_preset(Preset::Minimal).command_visibility;
    let canvas_only_vis = resolve_preset(Preset::CanvasOnly).command_visibility;
    assert!(
        full_vis.values().all(|visible| *visible),
        "the full preset must keep every command visible"
    );
    for id in COMMAND_IDS {
        assert!(
            !canvas_only_vis[*id] || minimal_vis[*id],
            "canvasOnly shows {id} that minimal hides"
        );
        assert!(
            !minimal_vis[*id] || full_vis[*id],
            "minimal shows {id} that full hides"
        );
    }
}
#[test]
pub(crate) fn preset_canvas_only_hides_every_command_and_overlay_state_is_reported() {
    let mut host = ViewerConfig::default();
    host.ui.preset = Preset::CanvasOnly;
    host.features.measure = false;
    host.view.overlays.grid = false;
    host.interaction.touch = false;
    let p = UiPresentationModel::resolve(&host, [1280.0, 800.0], [0.0; 4], false);
    assert!(!p.application_ui);
    assert!(!p.layer_panel && !p.properties_panel && !p.ribbon && !p.navigation);
    assert!(!p.overlays.grid && p.overlays.axes);
    assert!(!p.features.measure);
    assert!(!p.touch && p.pointer);
    assert!(p.command_visibility.values().all(|visible| !visible));
    // CanvasOnly is strictly stronger than Minimal: it hides every chrome
    // component minimal keeps.
    let minimal = resolve_preset(Preset::Minimal);
    assert!(!p.ribbon && !p.command_bar && !p.status_bar && !p.navigation);
    assert!(!p.layout_tabs && !p.layer_panel && !p.properties_panel);
    assert!(minimal.navigation && minimal.layout_tabs && minimal.layer_panel);
    assert_ne!(p.application_ui, minimal.application_ui);
}
#[test]
pub(crate) fn separate_panel_visibility_and_initially_open_are_resolved() {
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "components": {
            "layerPanel": { "visible": false, "initiallyOpen": true },
            "propertiesPanel": { "visible": true, "initiallyOpen": false }
        } }
    }))
    .unwrap();
    let p = UiPresentationModel::resolve(&config, [1280.0, 800.0], [0.0; 4], false);
    assert!(!p.layer_panel && p.properties_panel);
    assert!(!p.layer_panel_initially_open && !p.properties_panel_initially_open);
    assert_eq!(p.dock_width, 240.0);
    assert!(p.panels());
}
#[test]
pub(crate) fn revision_and_observer_fire_once_per_real_change() {
    let mut store = ViewerConfigStore::default();
    let seen: Rc<std::cell::RefCell<Vec<(u64, bool)>>> =
        Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = seen.clone();
    store.subscribe(Rc::new(move |config, revision| {
        sink.borrow_mut()
            .push((revision, config.ui.components.ribbon.visible));
    }));
    assert_eq!(store.revision, 0);
    store
        .update_config(json!({"ui":{"components":{"ribbon":{"visible":false}}}}))
        .unwrap();
    assert_eq!(store.revision, 1);
    // A no-op update does not bump the revision or notify.
    store
        .update_config(json!({"ui":{"components":{"ribbon":{"visible":false}}}}))
        .unwrap();
    assert_eq!(store.revision, 1);
    assert_eq!(&*seen.borrow(), &[(1, false)]);
    // A rejected update does not notify either.
    let _ = store.update_config(json!({"ui":{"script":"x"}}));
    assert_eq!(store.revision, 1);
}
#[test]
pub(crate) fn effective_config_json_query_round_trips() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({"ui":{"preset":"canvasOnly"}}))
        .unwrap();
    let json = serde_json::to_string(store.effective()).unwrap();
    let parsed: ViewerConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(&parsed, store.effective());
    assert_eq!(parsed.ui.preset, Preset::CanvasOnly);
}
pub(crate) fn ribbon_config_with_hidden_pan() -> (ViewerConfig, BTreeMap<String, bool>) {
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "components": { "ribbon": { "tabs": [
            { "id": "review", "label": "ribbon.review", "groups": [
                { "id": "measure", "label": "ribbon.measure",
                  "commands": ["measure.distance", "measure.area"] },
                { "id": "view", "label": "ribbon.view",
                  "commands": ["view.fit", "view.pan"] }
            ] },
            { "id": "manage", "label": "ribbon.manage", "groups": [] }
        ] } } }
    }))
    .unwrap();
    let visibility =
        UiPresentationModel::resolve(&config, [1280.0, 800.0], [0.0; 4], false).command_visibility;
    (config, visibility)
}
#[test]
pub(crate) fn resolve_ribbon_preserves_order_and_label_keys() {
    let (config, visibility) = ribbon_config_with_hidden_pan();
    let resolved = resolve_ribbon(&config, &visibility);
    assert_eq!(resolved.tabs.len(), 2);
    // Order is the config order; labels stay catalog keys, not literals.
    assert_eq!(resolved.tabs[0].id, "review");
    assert_eq!(resolved.tabs[0].label, "ribbon.review");
    assert_eq!(resolved.tabs[1].id, "manage");
    assert_eq!(
        resolved.tabs[0]
            .groups
            .iter()
            .map(|group| group.id.as_str())
            .collect::<Vec<_>>(),
        vec!["measure", "view"]
    );
    assert_eq!(resolved.tabs[0].groups[0].label, "ribbon.measure");
    assert_eq!(
        resolved.tabs[0].groups[0]
            .commands
            .iter()
            .map(|command| command.id.as_str())
            .collect::<Vec<_>>(),
        vec!["measure.distance", "measure.area"]
    );
    assert!(resolved.tabs[0].groups[0]
        .commands
        .iter()
        .all(|command| command.visible));
    // A tab with no groups is kept, not dropped.
    assert!(resolved.tabs[1].groups.is_empty());
}
#[test]
pub(crate) fn resolve_ribbon_filters_hidden_commands() {
    let (mut config, _) = ribbon_config_with_hidden_pan();
    config
        .ui
        .command_overrides
        .insert("view.pan".into(), CommandOverride { visible: false });
    let visibility =
        UiPresentationModel::resolve(&config, [1280.0, 800.0], [0.0; 4], false).command_visibility;
    let resolved = resolve_ribbon(&config, &visibility);
    let view_group = &resolved.tabs[0].groups[1];
    assert_eq!(
        view_group
            .commands
            .iter()
            .map(|command| command.id.as_str())
            .collect::<Vec<_>>(),
        vec!["view.fit"]
    );
}
#[test]
pub(crate) fn resolve_ribbon_empty_config_and_unknown_visibility_default_to_hidden() {
    let config = ViewerConfig::default();
    let visibility = BTreeMap::new();
    let resolved = resolve_ribbon(&config, &visibility);
    assert!(resolved.tabs.is_empty());
    assert_eq!(resolved, ResolvedRibbon::default());

    // A command absent from the map is treated as hidden, never visible.
    let (config, _) = ribbon_config_with_hidden_pan();
    let resolved = resolve_ribbon(&config, &BTreeMap::new());
    assert!(resolved
        .tabs
        .iter()
        .flat_map(|tab| &tab.groups)
        .all(|group| group.commands.is_empty()));
}
