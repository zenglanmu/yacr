#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn ribbon_command_display_round_trips_and_reaches_the_resolved_model() {
    // `/display` is camelCase in JSON; the default must be `iconAndLabel`.
    for (json_display, expected) in [
        (serde_json::Value::Null, RibbonCommandDisplay::IconAndLabel),
        (json!("iconAndLabel"), RibbonCommandDisplay::IconAndLabel),
        (json!("iconOnly"), RibbonCommandDisplay::IconOnly),
        (json!("labelOnly"), RibbonCommandDisplay::LabelOnly),
    ] {
        let mut group = json!({
            "id": "measure", "label": "ribbon.measure",
            "commands": ["measure.distance", "measure.area"]
        });
        if !json_display.is_null() {
            group["display"] = json_display.clone();
        }
        let config: ViewerConfig = serde_json::from_value(json!({
            "ui": { "components": { "ribbon": { "tabs": [
                { "id": "review", "label": "ribbon.review", "groups": [group] }
            ] } } }
        }))
        .unwrap();
        config.validate().unwrap();
        // The value survives a serialize/deserialize round trip.
        let roundtrip: ViewerConfig =
            serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(roundtrip, config);
        let resolved = resolve_ribbon(
            &config,
            &BTreeMap::from([
                ("measure.distance".to_string(), true),
                ("measure.area".to_string(), true),
            ]),
        );
        let commands = &resolved.tabs[0].groups[0].commands;
        assert_eq!(commands.len(), 2);
        assert!(
            commands.iter().all(|command| command.display == expected),
            "display {json_display} should resolve to {expected:?}"
        );
    }
    // An unknown display value is rejected by serde, never defaulted.
    assert!(serde_json::from_value::<ViewerConfig>(json!({
        "ui": { "components": { "ribbon": { "tabs": [
            { "id": "review", "label": "ribbon.review", "groups": [
                { "id": "measure", "label": "ribbon.measure",
                  "commands": ["measure.distance"], "display": "big" }
            ] }
        ] } } }
    }))
    .is_err());
}
/// The nullable interaction leaves (`Option<bool>`) serialize as `null` when
/// the host set no value; an allowed user preference may fill that slot. This
/// is what lets `interaction.snapEnabled=false` persist and survive a reload.
#[test]
pub(crate) fn allowed_preference_fills_a_nullable_interaction_leaf() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "interaction.snapEnabled",
                "interaction.hoverPreview"
            ] } }
        }))
        .unwrap();
    assert_eq!(store.effective().interaction.snap_enabled, None);
    assert_eq!(store.effective().interaction.hover_preview, None);

    store
        .apply_user_preference(json!({
            "interaction": { "snapEnabled": false, "hoverPreview": true }
        }))
        .unwrap();
    assert_eq!(store.effective().interaction.snap_enabled, Some(false));
    assert_eq!(store.effective().interaction.hover_preview, Some(true));

    // The accumulated preference still projects the two leaves for persistence.
    let projected: serde_json::Value =
        serde_json::from_str(&store.projected_user_preference_json()).unwrap();
    assert_eq!(projected["interaction"]["snapEnabled"], json!(false));
    assert_eq!(projected["interaction"]["hoverPreview"], json!(true));
}
