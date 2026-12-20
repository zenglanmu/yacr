//! The persisted `HPASSOC` hatch-associativity switch (root `hatchAssoc`
//! preference, default `1`): the session mirror seeding, the durable round trip,
//! survival across an unrelated preference write, and the real clear.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

#[test]
fn hpassoc_defaults_to_one_and_seeds_the_session_mirror() {
    let core = core();
    assert!(core.hatch_assoc(), "the root hatchAssoc default is 1");
    assert!(
        core.controller.borrow().session.hatch_assoc(),
        "the session mirror starts at the documented default"
    );
}

#[test]
fn hpassoc_write_persists_as_a_root_leaf_and_reloads_into_the_session_mirror() {
    let (core, config) = settings_core();
    core.apply_hatch_assoc(false).expect("HPASSOC 0 persists");
    assert!(!core.hatch_assoc());
    assert!(!core.controller.borrow().session.hatch_assoc());
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(document["hatchAssoc"], serde_json::json!(false));

    // An unrelated preference write keeps the root leaf (it is merged into
    // every projected preference document).
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["hatchAssoc"], serde_json::json!(false));

    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert!(!reloaded.hatch_assoc());
    assert!(
        !reloaded.controller.borrow().session.hatch_assoc(),
        "the reloaded session mirror is seeded from the preference"
    );

    // Turning it back on persists `true` and reloads the same way.
    reloaded
        .apply_hatch_assoc(true)
        .expect("HPASSOC 1 persists");
    assert!(reloaded.hatch_assoc());
    assert!(reloaded.controller.borrow().session.hatch_assoc());
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["hatchAssoc"], serde_json::json!(true));
}

#[test]
fn clearing_preferences_drops_the_root_leaf_and_returns_to_the_default() {
    let (core, config) = settings_core();
    core.apply_hatch_assoc(false).expect("HPASSOC 0 persists");
    core.clear_user_preference().expect("a real clear");
    assert!(core.hatch_assoc(), "the default 1 applies after a clear");
    assert!(
        core.controller.borrow().session.hatch_assoc(),
        "the session mirror follows the cleared preference"
    );
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("hatchAssoc").is_none(),
        "a real clear removes the chosen leaf"
    );
}
