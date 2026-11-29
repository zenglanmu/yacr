#![allow(unused_imports, unused_macros)]
use super::*;

/// The complete protocol from `docs/ui-spec/ui-desc.md` (labels are catalog
/// keys in this codebase; the ui-desc example's literal strings are host data).
pub(crate) const FULL_JSON: &str = r#"{
      "schemaVersion": 1,
      "ui": {
        "preset": "full",
        "layout": { "mode": "auto", "breakpoints": { "compactBelow": 1200, "mobileBelow": 720 } },
        "components": {
          "ribbon": {
            "visible": true,
            "tabs": [
              { "id": "review", "label": "ribbon.review", "groups": [
                { "id": "measure", "label": "ribbon.measure", "commands": ["measure.distance", "measure.angle", "measure.area"] }
              ] }
            ]
          },
          "layerPanel": { "visible": true, "placement": "auto", "initiallyOpen": false },
          "propertiesPanel": { "visible": true, "placement": "auto", "initiallyOpen": false },
          "navigationToolbar": { "visible": true, "placement": "right", "commands": ["view.fit", "view.pan", "view.orbit"] },
          "commandBar": { "visible": false },
          "layoutTabs": { "visible": true },
          "statusBar": { "visible": true }
        },
        "commandOverrides": { "view.pan": { "visible": false } },
        "userCustomization": { "allowedPaths": [
          "ui.components.layerPanel.initiallyOpen",
          "ui.components.propertiesPanel.initiallyOpen"
        ] }
      },
      "features": {
        "measure": true
      },
      "view": { "overlays": { "axes": true, "grid": false, "selectionHighlight": true, "snapHints": true } },
      "interaction": { "pointer": true, "touch": true, "keyboardShortcuts": true }
    }"#;
pub(crate) fn store_with_user_paths() -> ViewerConfigStore {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "ui.components.layerPanel.initiallyOpen",
                "ui.components.propertiesPanel.initiallyOpen",
                "features.measure",
                "ui.components.ribbon.visible",
                "view.overlays.grid"
            ] } }
        }))
        .unwrap();
    store
}
#[test]
pub(crate) fn defaults_roundtrip_and_breakpoints_use_available_surface() {
    let c = ViewerConfig::default();
    assert_eq!(
        serde_json::from_str::<ViewerConfig>(&serde_json::to_string(&c).unwrap()).unwrap(),
        c
    );
    for (size, expected) in [
        ([1280.0, 800.0], LayoutMode::Desktop),
        ([1000.0, 800.0], LayoutMode::Compact),
        ([390.0, 844.0], LayoutMode::Mobile),
        ([1280.0, 360.0], LayoutMode::Compact),
    ] {
        assert_eq!(
            UiPresentationModel::resolve(&c, size, [0.0; 4], false).layout,
            expected
        );
    }
    assert_eq!(
        UiPresentationModel::resolve(&c, [740.0, 800.0], [0.0, 20.0, 0.0, 20.0], true).layout,
        LayoutMode::Mobile
    );
}
#[test]
pub(crate) fn full_protocol_json_roundtrips_and_validates() {
    let config: ViewerConfig = serde_json::from_str(FULL_JSON).unwrap();
    config.validate().unwrap();
    let roundtrip: ViewerConfig =
        serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(roundtrip, config);
    assert_eq!(config.ui.components.ribbon.tabs.len(), 1);
    assert_eq!(config.ui.components.ribbon.tabs[0].groups[0].id, "measure");
    assert!(config.features.measure);
    assert_eq!(
        config.ui.user_customization.allowed_paths[0],
        "ui.components.layerPanel.initiallyOpen"
    );
}
#[test]
pub(crate) fn export_plot_format_defaults_to_svg_and_rejects_unknown_values() {
    // Absent inherits the default; the protocol example never names it.
    let config: ViewerConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(
        config.ui.export.plot_format,
        PlotExportFormat::Svg,
        "an absent plotFormat must inherit the svg default"
    );
    assert_eq!(PlotExportFormat::Svg.as_str(), "svg");
    assert_eq!(PlotExportFormat::Pdf.as_str(), "pdf");
    // A named value parses and round-trips.
    let config: ViewerConfig =
        serde_json::from_str(r#"{"ui":{"export":{"plotFormat":"pdf"}}}"#).unwrap();
    assert_eq!(config.ui.export.plot_format, PlotExportFormat::Pdf);
    config.validate().unwrap();
    // An unknown value is rejected (no silent fallback to svg).
    let error = serde_json::from_str::<ViewerConfig>(r#"{"ui":{"export":{"plotFormat":"png"}}}"#)
        .unwrap_err();
    assert!(
        error.to_string().contains("plotFormat") || error.to_string().contains("png"),
        "unknown plotFormat must be rejected with a precise message: {error}"
    );
    // The merge API reaches the existing leaf and rejects an unknown value.
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({"ui":{"export":{"plotFormat":"pdf"}}}))
        .unwrap();
    assert_eq!(
        store.effective().ui.export.plot_format,
        PlotExportFormat::Pdf
    );
    // The merge reaches the existing leaf; an unknown value fails the
    // schema deserialize (no silent fallback to the svg default).
    let rejected = store
        .update_config(json!({"ui":{"export":{"plotFormat":"png"}}}))
        .unwrap_err();
    assert!(
        rejected.reason.contains("unknown variant") || rejected.reason.contains("png"),
        "unknown plotFormat must be rejected: {rejected}"
    );
    assert_eq!(
        store.effective().ui.export.plot_format,
        PlotExportFormat::Pdf
    );
}
#[test]
pub(crate) fn unknown_fields_are_rejected_with_a_precise_path() {
    let error =
        serde_json::from_str::<ViewerConfig>(r#"{"ui":{"script":"alert(1)"}}"#).unwrap_err();
    assert!(error.to_string().contains("script"));
    let mut store = ViewerConfigStore::default();
    assert_eq!(
        store
            .update_config(json!({"ui":{"script":"alert(1)"}}))
            .unwrap_err()
            .path,
        "ui.script"
    );
}
#[test]
pub(crate) fn unknown_command_override_key_is_rejected_by_validation_and_merge() {
    let error = serde_json::from_str::<ViewerConfig>(
        r#"{"ui":{"commandOverrides":{"mystery.command":{"visible":false}}}}"#,
    );
    // `commandOverrides` itself parses; validation is what rejects the key.
    let config = error.unwrap();
    assert_eq!(
        config.validate().unwrap_err().path,
        "ui.commandOverrides.mystery.command"
    );
    // Merge can add a new override entry, then validation rejects it.
    let mut store = ViewerConfigStore::default();
    assert_eq!(
        store
            .update_config(json!({"ui":{"commandOverrides":{"mystery.command":{"visible":false}}}}))
            .unwrap_err()
            .path,
        "ui.commandOverrides.mystery.command"
    );
    // A whitelisted id round-trips through merge.
    store
        .update_config(json!({"ui":{"commandOverrides":{"view.fit":{"visible":false}}}}))
        .unwrap();
    assert!(!store.effective().ui.command_overrides["view.fit"].visible);
}
#[test]
pub(crate) fn unknown_ribbon_command_and_navigation_command_are_rejected() {
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "components": { "ribbon": { "tabs": [
            { "id": "t", "label": "ribbon.review", "groups": [
                { "id": "g", "label": "ribbon.measure", "commands": ["measure.distance", "nope"] }
            ] }
        ] } } }
    }))
    .unwrap();
    assert_eq!(
        config.validate().unwrap_err().path,
        "ui.components.ribbon.tabs[0].groups[0].commands[1]"
    );
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "components": { "navigationToolbar": { "commands": ["view.fit", "bogus"] } } }
    }))
    .unwrap();
    assert_eq!(
        config.validate().unwrap_err().path,
        "ui.components.navigationToolbar.commands[1]"
    );
}
#[test]
pub(crate) fn duplicate_tab_and_group_ids_are_rejected() {
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "components": { "ribbon": { "tabs": [
            { "id": "a", "label": "ribbon.review", "groups": [] },
            { "id": "a", "label": "ribbon.measure", "groups": [] }
        ] } } }
    }))
    .unwrap();
    assert_eq!(
        config.validate().unwrap_err().path,
        "ui.components.ribbon.tabs[1].id"
    );
}
#[test]
pub(crate) fn unknown_allowed_path_is_rejected() {
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": { "userCustomization": { "allowedPaths": ["ui.components.ribbon.bogus"] } }
    }))
    .unwrap();
    assert_eq!(
        config.validate().unwrap_err().path,
        "ui.userCustomization.allowedPaths[0]"
    );
    // A command-override path is accepted for a whitelisted command id.
    let config: ViewerConfig = serde_json::from_value(json!({
        "ui": {
            "commandOverrides": { "view.fit": { "visible": true } },
            "userCustomization": { "allowedPaths": ["ui.commandOverrides.view.fit.visible"] }
        }
    }))
    .unwrap();
    config.validate().unwrap();
}
/// A user preference may hide a command but must never re-enable one that a
/// preset or feature capability disabled (spec: user preference cannot turn
/// a forbidden capability back on). `ui.commandOverrides.<id>.visible` is a
/// clamped path exactly like `features.*` and `ui.components.*.visible`.
#[test]
pub(crate) fn user_preference_cannot_re_enable_a_disabled_command_override() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": {
                "preset": "canvasOnly",
                "userCustomization": { "allowedPaths": [
                    "ui.commandOverrides.view.fit.visible"
                ] }
            }
        }))
        .unwrap();
    // A preference asking to show the command is clamped to the host's
    // disabled value, never switched on.
    store
        .apply_user_preference(json!({
            "ui": { "commandOverrides": { "view.fit": { "visible": true } } }
        }))
        .unwrap();
    assert!(
        !store.effective().ui.command_overrides["view.fit"].visible,
        "a user preference must not re-enable a preset-disabled command; got {:?}",
        store.effective().ui.command_overrides
    );
    assert!(
        !UiPresentationModel::resolve(store.effective(), [1280.0, 800.0], [0.0; 4], false)
            .command_visibility["view.fit"],
        "the resolved command visibility must stay disabled"
    );
    // Hiding is still honoured when the capability is otherwise on.
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "ui.commandOverrides.view.fit.visible"
            ] } }
        }))
        .unwrap();
    store
        .apply_user_preference(json!({
            "ui": { "commandOverrides": { "view.fit": { "visible": false } } }
        }))
        .unwrap();
    assert!(!store.effective().ui.command_overrides["view.fit"].visible);
}
#[test]
pub(crate) fn false_survives_merge_and_failure_is_atomic_with_field_path() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({"ui":{"components":{"ribbon":{"visible":false}}}}))
        .unwrap();
    assert!(!store.effective().ui.components.ribbon.visible);
    let old = store.effective().clone();
    let rev = store.revision;
    let error = store
        .update_config(json!({"ui":{"layout":{"breakpoints":{"mobileBelow":2000}}}}))
        .unwrap_err();
    assert_eq!(error.path, "ui.layout.breakpoints.compactBelow");
    assert_eq!(store.effective(), &old);
    assert_eq!(store.revision, rev);
    assert_eq!(
        store
            .update_config(json!({"ui":{"script":"alert(1)"}}))
            .unwrap_err()
            .path,
        "ui.script"
    );
    // Null is never a configuration value.
    assert_eq!(
        store
            .update_config(json!({"ui":{"preset": null}}))
            .unwrap_err()
            .path,
        "ui.preset"
    );
}
#[test]
pub(crate) fn arrays_are_replaced_wholesale_by_merge() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({"ui":{"userCustomization":{"allowedPaths":["view.overlays.grid"]}}}))
        .unwrap();
    assert_eq!(
        store.effective().ui.user_customization.allowed_paths,
        vec!["view.overlays.grid".to_string()]
    );
    store
            .update_config(json!({"ui":{"userCustomization":{"allowedPaths":["view.overlays.axes","view.overlays.snapHints"]}}}))
            .unwrap();
    assert_eq!(
        store.effective().ui.user_customization.allowed_paths.len(),
        2
    );
}
#[test]
pub(crate) fn parse_order_host_then_allowed_user_preference_with_clamping() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "features.measure",
                "ui.components.ribbon.visible",
                "ui.components.layerPanel.initiallyOpen",
                "view.overlays.grid"
            ] },
            "components": { "ribbon": { "visible": false } } },
            "features": { "measure": false }
        }))
        .unwrap();
    // The host disabled measure and the ribbon; a user preference may not
    // switch them back on (clamp), but may disable or customize freely.
    store
        .apply_user_preference(json!({
            "features": { "measure": true },
            "ui": { "components": { "ribbon": { "visible": true },
                "layerPanel": { "initiallyOpen": false } } },
            "view": { "overlays": { "grid": false } }
        }))
        .unwrap();
    let effective = store.effective();
    assert!(
        !effective.features.measure,
        "capability must stay clamped off"
    );
    assert!(
        !effective.ui.components.ribbon.visible,
        "component must stay clamped off"
    );
    assert!(!effective.ui.components.layer_panel.initially_open);
    assert!(!effective.view.overlays.grid);
}
#[test]
pub(crate) fn user_preference_outside_allowed_paths_is_rejected_atomically() {
    let mut store = store_with_user_paths();
    let before = store.effective().clone();
    let rev = store.revision;
    let error = store
        .apply_user_preference(json!({"ui": {"preset": "canvasOnly"}}))
        .unwrap_err();
    assert_eq!(error.path, "ui.preset");
    assert_eq!(store.effective(), &before);
    assert_eq!(store.revision, rev);
    assert_eq!(store.user_preference(), &json!({}));
}
#[test]
pub(crate) fn null_or_non_object_user_preference_is_rejected() {
    let mut store = store_with_user_paths();
    assert_eq!(
        store
            .apply_user_preference(json!({"view": {"overlays": {"grid": null}}}))
            .unwrap_err()
            .path,
        "view.overlays.grid"
    );
    assert_eq!(
        store.apply_user_preference(json!([1, 2])).unwrap_err().path,
        "preference"
    );
}
