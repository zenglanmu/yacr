//! The persisted interaction leaves (`SNAP`, `ORTHO`, `SNAPUNIT`).
//!
//! These three follow the exact nullable-preference machinery the older
//! `interaction.snapEnabled`/`hoverPreview` leaves use: `None`/`null` means "the
//! user never chose", a real value round-trips through the effective config and
//! the durable projection, and an unusable value is refused by name.

use super::*;
use serde_json::json;

fn store_with_drafting_paths() -> ViewerConfigStore {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "interaction.gridSnapEnabled",
                "interaction.orthoEnabled",
                "interaction.snapSpacing"
            ] } }
        }))
        .unwrap();
    store
}

/// `interaction.leftDragPans` is a plain (non-nullable) switch, the same
/// allowed-preference machinery `interaction.snapEnabled` uses: absent keeps the
/// documented `false` default, an allowed preference fills the leaf, it
/// serializes under the camelCase wire spelling and the projection carries it.
#[test]
fn left_drag_pans_defaults_to_false_and_projects_the_camel_case_leaf() {
    let defaults = ViewerConfig::default().interaction;
    assert!(
        !defaults.left_drag_pans,
        "the default scheme is left drag = box select"
    );
    let default_json = serde_json::to_value(ViewerConfig::default()).unwrap();
    assert_eq!(default_json["interaction"]["leftDragPans"], json!(false));

    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "interaction.leftDragPans"
            ] } }
        }))
        .unwrap();
    assert!(!store.effective().interaction.left_drag_pans);
    store
        .apply_user_preference(json!({ "interaction": { "leftDragPans": true } }))
        .unwrap();
    assert!(store.effective().interaction.left_drag_pans);

    // Parsing and serializing keep the value under the same wire key.
    let parsed: ViewerConfig =
        serde_json::from_str(r#"{"interaction":{"leftDragPans":true}}"#).unwrap();
    parsed.validate().unwrap();
    assert!(parsed.interaction.left_drag_pans);
    assert_eq!(&parsed.interaction, &store.effective().interaction);
    let roundtrip: ViewerConfig =
        serde_json::from_str(&serde_json::to_string(store.effective()).unwrap()).unwrap();
    assert!(roundtrip.interaction.left_drag_pans);
    // A host config that names the leaf reproduces it.
    let mut host = ViewerConfigStore::default();
    host.set_config_json(r#"{"interaction":{"leftDragPans":true}}"#)
        .unwrap();
    assert!(host.effective().interaction.left_drag_pans);
    // The projection a host may persist carries exactly this leaf.
    let projected: serde_json::Value =
        serde_json::from_str(&store.projected_user_preference_json()).unwrap();
    assert_eq!(projected["interaction"]["leftDragPans"], json!(true));

    // A non-boolean value is a type error naming the field, and the store keeps
    // the previous value (atomic refusal).
    for bad in [json!(1), json!("true"), json!(null)] {
        let mut store = ViewerConfigStore::default();
        store
            .update_config(json!({
                "ui": { "userCustomization": { "allowedPaths": [
                    "interaction.leftDragPans"
                ] } }
            }))
            .unwrap();
        let error = store
            .apply_user_preference(json!({ "interaction": { "leftDragPans": bad } }))
            .unwrap_err();
        assert_eq!(
            error.path, "interaction.leftDragPans",
            "{bad} must be refused by name"
        );
        assert!(!store.effective().interaction.left_drag_pans);
    }
}

/// The three drafting leaves use the same nullable preference machinery as
/// `snapEnabled`: absent is `None`, a value round-trips through the effective
/// config and the projection, and a non-finite or non-positive spacing is refused
/// by name, never clamped to the default.
#[test]
fn drafting_interaction_leaves_round_trip_and_reject_invalid_spacing() {
    let defaults = ViewerConfig::default().interaction;
    assert_eq!(defaults.grid_snap_enabled, None);
    assert_eq!(defaults.ortho_enabled, None);
    assert_eq!(defaults.snap_spacing, None);
    let default_json = serde_json::to_value(ViewerConfig::default()).unwrap();
    assert_eq!(default_json["interaction"]["gridSnapEnabled"], json!(null));
    assert_eq!(default_json["interaction"]["orthoEnabled"], json!(null));
    assert_eq!(default_json["interaction"]["snapSpacing"], json!(null));

    let mut store = store_with_drafting_paths();
    store
        .apply_user_preference(json!({
            "interaction": { "gridSnapEnabled": true, "orthoEnabled": true, "snapSpacing": 2.5 }
        }))
        .unwrap();
    let effective = store.effective();
    assert_eq!(effective.interaction.grid_snap_enabled, Some(true));
    assert_eq!(effective.interaction.ortho_enabled, Some(true));
    assert_eq!(effective.interaction.snap_spacing, Some(2.5));
    // Parsing and serializing keep the real value (never a rounded integer).
    let parsed: ViewerConfig = serde_json::from_str(
        r#"{"interaction":{"gridSnapEnabled":true,"orthoEnabled":true,"snapSpacing":2.5}}"#,
    )
    .unwrap();
    parsed.validate().unwrap();
    assert_eq!(&parsed.interaction, &effective.interaction);
    let roundtrip: ViewerConfig =
        serde_json::from_str(&serde_json::to_string(effective).unwrap()).unwrap();
    assert_eq!(&roundtrip, effective);
    // A host config that names the leaves reproduces them in the effective
    // config (the same `set_config_json` path `config.json` loads through).
    let mut host = ViewerConfigStore::default();
    host.set_config_json(
        r#"{"interaction":{"gridSnapEnabled":false,"orthoEnabled":false,"snapSpacing":5}}"#,
    )
    .unwrap();
    assert_eq!(host.effective().interaction.grid_snap_enabled, Some(false));
    assert_eq!(host.effective().interaction.ortho_enabled, Some(false));
    assert_eq!(host.effective().interaction.snap_spacing, Some(5.0));
    // The projection a host may persist carries exactly these leaves.
    let projected: serde_json::Value =
        serde_json::from_str(&store.projected_user_preference_json()).unwrap();
    assert_eq!(projected["interaction"]["gridSnapEnabled"], json!(true));
    assert_eq!(projected["interaction"]["orthoEnabled"], json!(true));
    assert_eq!(projected["interaction"]["snapSpacing"], json!(2.5));

    // An invalid spacing is an explicit error naming the field, and the store
    // stays unchanged (atomic refusal).
    for bad in [json!(0), json!(0.0), json!(-1.5), json!(-2)] {
        let mut store = store_with_drafting_paths();
        let error = store
            .apply_user_preference(json!({ "interaction": { "snapSpacing": bad } }))
            .unwrap_err();
        assert_eq!(
            error.path, "interaction.snapSpacing",
            "{bad} must be refused"
        );
        assert_eq!(store.effective().interaction.snap_spacing, None);
    }
    // A non-finite value cannot appear in JSON, so the validator is the authority
    // a programmatic config hits.
    for spacing in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -3.0] {
        let mut config = ViewerConfig::default();
        config.interaction.snap_spacing = Some(spacing);
        let error = config.validate().unwrap_err();
        assert_eq!(
            error.path, "interaction.snapSpacing",
            "{spacing:?} must be refused by name"
        );
    }
    // A valid programmatic spacing validates like the parsed one.
    let mut config = ViewerConfig::default();
    config.interaction.snap_spacing = Some(0.5);
    config.validate().unwrap();
}

/// `interaction.orbitPoleMode` is a plain token preference: absent keeps the
/// `clamp` default, a known token round-trips under the camelCase wire spelling,
/// and an unknown token is a config error — never a silent default.
#[test]
fn orbit_pole_mode_defaults_to_clamp_round_trips_and_rejects_unknown_tokens() {
    assert_eq!(
        ViewerConfig::default().interaction.orbit_pole_mode,
        crate::OrbitPoleMode::Clamp,
        "the documented default is clamp"
    );
    let default_json = serde_json::to_value(ViewerConfig::default()).unwrap();
    assert_eq!(default_json["interaction"]["orbitPoleMode"], json!("clamp"));

    let parsed: ViewerConfig =
        serde_json::from_str(r#"{"interaction":{"orbitPoleMode":"roll"}}"#).unwrap();
    parsed.validate().unwrap();
    assert_eq!(
        parsed.interaction.orbit_pole_mode,
        crate::OrbitPoleMode::Roll
    );
    let roundtrip: ViewerConfig =
        serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
    assert_eq!(
        roundtrip.interaction.orbit_pole_mode,
        crate::OrbitPoleMode::Roll
    );
    assert_eq!(
        serde_json::to_value(&parsed).unwrap()["interaction"]["orbitPoleMode"],
        json!("roll"),
        "the token round-trips under the camelCase leaf"
    );

    // An unknown token is a parse error naming the token, never the default.
    let error = serde_json::from_str::<ViewerConfig>(r#"{"interaction":{"orbitPoleMode":"nope"}}"#)
        .unwrap_err();
    assert!(
        error.to_string().contains("nope"),
        "the refusal names the unknown token: {error}"
    );
}

/// The two-finger gesture policy: two bounded CSS-pixel deadzones and a plain
/// boolean switch. Out-of-range or wrong-typed values are refused by name, never
/// clamped, and the defaults are the schema's own `8`/`8`/`false`.
#[test]
fn pinch_gesture_policy_is_bounded_and_refused_by_name() {
    let defaults = ViewerConfig::default().interaction;
    assert_eq!(defaults.pinch_pan_deadzone_px, 8);
    assert_eq!(defaults.pinch_zoom_deadzone_px, 8);
    assert!(!defaults.pinch_switch_channel);
    let default_json = serde_json::to_value(ViewerConfig::default()).unwrap();
    assert_eq!(default_json["interaction"]["pinchPanDeadzonePx"], json!(8));
    assert_eq!(default_json["interaction"]["pinchZoomDeadzonePx"], json!(8));
    assert_eq!(
        default_json["interaction"]["pinchSwitchChannel"],
        json!(false)
    );

    // Both bounds are accepted as written.
    let mut config = ViewerConfig::default();
    config.interaction.pinch_pan_deadzone_px = 2;
    config.interaction.pinch_zoom_deadzone_px = 48;
    config.interaction.pinch_switch_channel = true;
    config.validate().unwrap();

    for deadzone in [0u32, 1, 49, 1000] {
        let mut config = ViewerConfig::default();
        config.interaction.pinch_pan_deadzone_px = deadzone;
        let error = config.validate().unwrap_err();
        assert_eq!(
            error.path, "interaction.pinchPanDeadzonePx",
            "{deadzone} must be refused by name"
        );
        let mut config = ViewerConfig::default();
        config.interaction.pinch_zoom_deadzone_px = deadzone;
        let error = config.validate().unwrap_err();
        assert_eq!(
            error.path, "interaction.pinchZoomDeadzonePx",
            "{deadzone} must be refused by name"
        );
    }

    // A non-boolean switch is a type error at parse time.
    assert!(
        serde_json::from_str::<ViewerConfig>(r#"{"interaction":{"pinchSwitchChannel":1}}"#)
            .is_err(),
        "a numeric switch is not a boolean"
    );
}

/// `interaction.dynMode` is the closed 0..=3 `DYNMODE`; `dynamicPrompt` is a
/// nullable boolean. Both use the same allowed-preference machinery as the
/// sibling interaction leaves and are refused by name when out of shape.
#[test]
fn dynamic_input_mode_is_bounded_and_projects_its_camel_case_leaves() {
    let defaults = ViewerConfig::default().interaction;
    assert_eq!(defaults.dyn_mode, None);
    assert_eq!(defaults.dynamic_prompt, None);
    let default_json = serde_json::to_value(ViewerConfig::default()).unwrap();
    assert_eq!(default_json["interaction"]["dynMode"], json!(null));
    assert_eq!(default_json["interaction"]["dynamicPrompt"], json!(null));

    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": [
                "interaction.dynMode",
                "interaction.dynamicPrompt"
            ] } }
        }))
        .unwrap();
    store
        .apply_user_preference(json!({
            "interaction": { "dynMode": 2, "dynamicPrompt": false }
        }))
        .unwrap();
    assert_eq!(store.effective().interaction.dyn_mode, Some(2));
    assert_eq!(store.effective().interaction.dynamic_prompt, Some(false));
    let projected: serde_json::Value =
        serde_json::from_str(&store.projected_user_preference_json()).unwrap();
    assert_eq!(projected["interaction"]["dynMode"], json!(2));
    assert_eq!(projected["interaction"]["dynamicPrompt"], json!(false));

    // The parsed schema round-trips every accepted mode; 4 is a refusal by name
    // from `validate`, never a clamp.
    for mode in 0..=3 {
        let parsed: ViewerConfig =
            serde_json::from_value(json!({ "interaction": { "dynMode": mode } })).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.interaction.dyn_mode, Some(mode));
    }
    let mut invalid = ViewerConfig::default();
    invalid.interaction.dyn_mode = Some(4);
    assert_eq!(invalid.validate().unwrap_err().path, "interaction.dynMode",);

    // A non-boolean prompt is a type error at parse time.
    assert!(
        serde_json::from_str::<ViewerConfig>(r#"{"interaction":{"dynamicPrompt":1}}"#).is_err(),
        "a numeric prompt switch is not a boolean"
    );
}
