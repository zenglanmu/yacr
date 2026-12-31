//! The persisted `DIMASSOC` dimension-associativity switch (root `dimAssoc`
//! preference, default `2`): the session mirror seeding, the durable round
//! trip, survival across an unrelated preference write, and the real clear.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

#[test]
fn dimassoc_defaults_to_two_and_seeds_the_session_mirror() {
    let core = core();
    assert_eq!(core.dim_assoc(), 2, "the root dimAssoc default is 2");
    assert_eq!(
        core.controller.borrow().session.dim_assoc(),
        2,
        "the session mirror starts at the documented default"
    );
}

#[test]
fn dimassoc_write_persists_as_a_root_leaf_and_reloads_into_the_session_mirror() {
    let (core, config) = settings_core();
    core.apply_dim_assoc(0).expect("DIMASSOC 0 persists");
    assert_eq!(core.dim_assoc(), 0);
    assert_eq!(core.controller.borrow().session.dim_assoc(), 0);
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(document["dimAssoc"], serde_json::json!(0));

    // An unrelated preference write keeps the root leaf (it is merged into
    // every projected preference document).
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["dimAssoc"], serde_json::json!(0));

    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.dim_assoc(), 0);
    assert_eq!(
        reloaded.controller.borrow().session.dim_assoc(),
        0,
        "the reloaded session mirror is seeded from the preference"
    );

    // Raising it to 2 persists the number and reloads the same way.
    reloaded.apply_dim_assoc(2).expect("DIMASSOC 2 persists");
    assert_eq!(reloaded.dim_assoc(), 2);
    assert_eq!(reloaded.controller.borrow().session.dim_assoc(), 2);
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["dimAssoc"], serde_json::json!(2));
}

#[test]
fn clearing_preferences_drops_the_root_leaf_and_returns_to_the_default() {
    let (core, config) = settings_core();
    core.apply_dim_assoc(1).expect("DIMASSOC 1 persists");
    core.clear_user_preference().expect("a real clear");
    assert_eq!(core.dim_assoc(), 2, "the default 2 applies after a clear");
    assert_eq!(
        core.controller.borrow().session.dim_assoc(),
        2,
        "the session mirror follows the cleared preference"
    );
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("dimAssoc").is_none(),
        "a real clear removes the chosen leaf"
    );
}
