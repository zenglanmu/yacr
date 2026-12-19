//! The `view.grip.objLimit` schema leaf (`GRIPOBJLIMIT`).
//!
//! Split out of `viewer_config/tests.rs` so both files stay under the code-file
//! line limit, exactly like the display/interaction/units option tests.

use super::*;
use serde_json::json;

fn store_allowing_grip() -> ViewerConfigStore {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": { "allowedPaths": ["view.grip.objLimit"] } }
        }))
        .unwrap();
    store
}

#[test]
fn the_grip_limit_defaults_to_one_hundred_and_round_trips_the_leaf() {
    let config = ViewerConfig::default();
    assert_eq!(config.view.grip.obj_limit, 100);
    let value = serde_json::to_value(&config.view.grip).expect("serializes");
    assert_eq!(value, json!({ "objLimit": 100 }));
    let decoded: ViewGrip = serde_json::from_value(json!({ "objLimit": 7 })).expect("decodes");
    assert_eq!(decoded.obj_limit, 7);
    // An absent leaf is the default, never "0".
    let absent: ViewGrip = serde_json::from_value(json!({})).expect("defaults");
    assert_eq!(absent, ViewGrip::default());
}

#[test]
fn zero_is_a_real_value_and_the_upper_bound_is_accepted() {
    for limit in [0, 1, 100, 32_767] {
        let mut config = ViewerConfig::default();
        config.view.grip.obj_limit = limit;
        assert!(
            config.validate().is_ok(),
            "{limit} is inside the documented range"
        );
    }
}

#[test]
fn an_out_of_range_limit_is_refused_by_name_never_clamped() {
    let mut config = ViewerConfig::default();
    config.view.grip.obj_limit = 32_768;
    let error = config.validate().expect_err("out of range");
    assert_eq!(error.path, "view.grip.objLimit");
    assert_eq!(
        config.view.grip.obj_limit, 32_768,
        "the stored value is unchanged"
    );
    config.view.grip.obj_limit = u32::MAX;
    assert_eq!(
        config.validate().expect_err("out of range").path,
        "view.grip.objLimit"
    );
}

#[test]
fn a_preference_write_changes_the_effective_limit_and_a_bad_one_is_atomic() {
    let mut store = store_allowing_grip();
    assert_eq!(store.effective().view.grip.obj_limit, 100);
    store
        .apply_user_preference_json(r#"{"view":{"grip":{"objLimit":0}}}"#)
        .expect("0 is a legal preference");
    assert_eq!(
        store.effective().view.grip.obj_limit,
        0,
        "a stored 0 survives resolution as the no-limit value"
    );
    let revision = store.revision;
    let error = store
        .apply_user_preference_json(r#"{"view":{"grip":{"objLimit":40000}}}"#)
        .expect_err("out of range is refused");
    assert_eq!(error.path, "view.grip.objLimit");
    assert_eq!(store.revision, revision, "the refusal changed nothing");
    assert_eq!(store.effective().view.grip.obj_limit, 0);
}

#[test]
fn a_leaf_outside_the_allowed_paths_is_refused() {
    let mut store = ViewerConfigStore::default();
    let error = store
        .apply_user_preference_json(r#"{"view":{"grip":{"objLimit":50}}}"#)
        .expect_err("not an allowed leaf on the default policy");
    assert!(
        error.path.contains("view.grip.objLimit"),
        "the refusal names the leaf: {error:?}"
    );
    assert_eq!(store.effective().view.grip.obj_limit, 100);
}
