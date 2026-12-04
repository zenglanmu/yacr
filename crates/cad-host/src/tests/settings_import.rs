//! Import edge-segment budget setting (`import.maxMeshEdges`).
//!
//! The budget is the connector's file-level edge-segment limit (ADR-0049 D5).
//! These contracts cover the closed key table, the range refusal, the durable
//! leaf and the wiring into `HostController::import_limits`; they never open a
//! file or allocate a GPU resource.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

/// A persisted preference is loaded at startup and is the value the next open
/// will use (the controller field is installed by the open funnel).
#[test]
fn a_persisted_import_budget_seeds_the_controller_policy() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"import":{"maxMeshEdges":2500000}}"#,
    ));
    let core = core_with_settings(config);
    core.load_startup();
    assert!(
        core.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        core.startup_diagnostics.borrow()
    );
    assert_eq!(core.settings().import_max_mesh_edges, 2_500_000);
    assert_eq!(
        core.import_limits().max_mesh_edges,
        Some(2_500_000),
        "the effective config is the one policy source"
    );
    core.install_import_limits();
    assert_eq!(
        core.controller.borrow().import_limits.max_mesh_edges,
        Some(2_500_000),
        "the controller is seeded from the same effective config"
    );
}

/// The schema default, the snapshot and the controller policy are one number.
#[test]
fn the_import_edge_budget_defaults_to_sixteen_million() {
    let core = core();
    assert_eq!(core.settings().import_max_mesh_edges, 16_000_000);
    assert_eq!(
        core.config_snapshot().effective.import.max_mesh_edges,
        16_000_000
    );
    assert_eq!(
        core.import_limits().max_mesh_edges,
        Some(16_000_000),
        "the controller policy is derived from the effective config"
    );
}

/// The key is in the closed table exactly once, parses from its camelCase wire
/// spelling and names the config leaf it persists under.
#[test]
fn the_import_edge_budget_key_is_in_the_closed_table() {
    let key = CadSettingKey::ImportMaxMeshEdges;
    assert_eq!(key.key(), "importMaxMeshEdges");
    assert_eq!(
        CadSettingKey::parse("importMaxMeshEdges"),
        Some(key),
        "the wire key is the camelCase spelling"
    );
    assert_eq!(CadSettingKey::parse("import.maxMeshEdges"), None);
    assert_eq!(
        CadSettingKey::ALL
            .into_iter()
            .filter(|candidate| *candidate == key)
            .count(),
        1
    );
    assert_eq!(
        cad_app::viewer_config::ImportConfig::default().max_mesh_edges,
        16_000_000,
        "the schema default and the snapshot default are the same number"
    );
}

/// Both bounds are accepted as written, persisted under the real leaf and
/// installed on the controller.
#[test]
fn the_import_edge_budget_accepts_its_whole_range_and_persists_it() {
    let (core, config) = settings_core();
    for segments in [
        *cad_app::viewer_config::ImportConfig::RANGE.start(),
        2_525_302,
        *cad_app::viewer_config::ImportConfig::RANGE.end(),
    ] {
        core.apply_setting(
            CadSettingKey::ImportMaxMeshEdges,
            CadSettingValue::Number(segments),
        )
        .unwrap();
        assert_eq!(core.settings().import_max_mesh_edges, segments);
        assert_eq!(
            core.controller.borrow().import_limits.max_mesh_edges,
            Some(segments as usize),
            "the next open reads the new value"
        );
        let written = persisted(&config).expect("each write persists");
        let document: serde_json::Value =
            serde_json::from_str(&written).expect("the persisted preference is JSON");
        assert_eq!(
            document["import"]["maxMeshEdges"],
            serde_json::Value::from(segments),
            "the budget is persisted under import.maxMeshEdges: {written}"
        );
    }
}

/// Out-of-range values and wrong shapes are refused with the stable code and
/// change neither the snapshot nor the durable preference.
#[test]
fn invalid_import_edge_budgets_are_refused_without_writing() {
    let (core, config) = settings_core();
    let before = persisted(&config);
    for segments in [0, 1, 99_999, 100_000_001, u32::MAX] {
        let error = core
            .apply_setting(
                CadSettingKey::ImportMaxMeshEdges,
                CadSettingValue::Number(segments),
            )
            .expect_err("the range is 100000..=100000000");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{segments} must be refused with the stable code: {error:?}"
        );
    }
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Text("16000000".to_string()),
        CadSettingValue::Real(16_000_000.5),
    ] {
        let error = core
            .apply_setting(CadSettingKey::ImportMaxMeshEdges, value)
            .expect_err("only an integer segment count is a value");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "a wrong shape is refused with the stable code: {error:?}"
        );
    }
    assert_eq!(core.settings().import_max_mesh_edges, 16_000_000);
    assert_eq!(persisted(&config), before, "a refusal writes nothing");
}
