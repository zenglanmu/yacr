//! The `view.grip` schema leaves: `objLimit` (`GRIPOBJLIMIT`) and `size`
//! (`GRIPSIZE`, the marker/hit square in logical pixels).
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
    assert_eq!(value, json!({ "objLimit": 100, "size": 5 }));
    let decoded: ViewGrip = serde_json::from_value(json!({ "objLimit": 7 })).expect("decodes");
    assert_eq!(decoded.obj_limit, 7);
    // An older document's `{"objLimit": 7}` carries no `size`, so the leaf falls
    // back to the initial value instead of refusing or reading as `0`.
    assert_eq!(decoded.size, 5);
    // An absent leaf is the default, never "0".
    let absent: ViewGrip = serde_json::from_value(json!({})).expect("defaults");
    assert_eq!(absent, ViewGrip::default());
}

#[test]
fn the_grip_size_defaults_to_five_and_round_trips_the_leaf() {
    let config = ViewerConfig::default();
    assert_eq!(config.view.grip.size, 5);
    let decoded: ViewGrip = serde_json::from_value(json!({ "size": 12 })).expect("decodes");
    assert_eq!(decoded.size, 12);
    // Both leaves in one document, and the serialized spelling is camelCase.
    let decoded: ViewGrip =
        serde_json::from_value(json!({ "objLimit": 40, "size": 255 })).expect("decodes");
    assert_eq!((decoded.obj_limit, decoded.size), (40, 255));
    assert_eq!(
        serde_json::to_value(decoded).expect("serializes"),
        json!({ "objLimit": 40, "size": 255 })
    );
}

#[test]
fn the_grip_size_accepts_one_to_two_hundred_and_fifty_five_and_refuses_more() {
    for size in [1, 5, 128, 255] {
        let mut config = ViewerConfig::default();
        config.view.grip.size = size;
        assert!(config.validate().is_ok(), "{size} is inside 1..=255");
    }
    for size in [0, 256, u32::MAX] {
        let mut config = ViewerConfig::default();
        config.view.grip.size = size;
        let error = config.validate().expect_err("out of range");
        assert_eq!(
            error.path, "view.grip.size",
            "{size} must be refused by name"
        );
        assert_eq!(
            config.view.grip.size, size,
            "the stored value is never clamped"
        );
    }
}

#[test]
fn a_grip_size_preference_write_is_live_and_an_out_of_range_one_is_atomic() {
    let mut store = ViewerConfigStore::default();
    store
        .update_config(json!({
            "ui": { "userCustomization": {
                "allowedPaths": ["view.grip.objLimit", "view.grip.size"]
            } }
        }))
        .unwrap();
    assert_eq!(store.effective().view.grip.size, 5);
    store
        .apply_user_preference_json(r#"{"view":{"grip":{"size":18}}}"#)
        .expect("18 is a legal preference");
    assert_eq!(store.effective().view.grip.size, 18);
    let revision = store.revision;
    let error = store
        .apply_user_preference_json(r#"{"view":{"grip":{"size":0}}}"#)
        .expect_err("0 is not a size");
    assert_eq!(error.path, "view.grip.size");
    assert_eq!(store.revision, revision, "the refusal changed nothing");
    assert_eq!(store.effective().view.grip.size, 18);
    let error = store
        .apply_user_preference_json(r#"{"view":{"grip":{"size":256}}}"#)
        .expect_err("256 is out of range");
    assert_eq!(error.path, "view.grip.size");
    assert_eq!(store.effective().view.grip.size, 18);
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

    // `GRIPSIZE` is the same kind of leaf: it is user-writable only when the
    // host lists it individually, never by inheriting `view.grip`.
    let error = store
        .apply_user_preference_json(r#"{"view":{"grip":{"size":18}}}"#)
        .expect_err("not an allowed leaf on the default policy");
    assert!(
        error.path.contains("view.grip.size"),
        "the refusal names the leaf: {error:?}"
    );
    assert_eq!(
        store.effective().view.grip.size,
        5,
        "the refused write never changed the effective size"
    );
}
