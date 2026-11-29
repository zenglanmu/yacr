#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_pickbox_and_aperture_settings_survive_a_restart() {
    let (core, config) = settings_core();
    core.apply_setting(CadSettingKey::PickboxSize, CadSettingValue::Number(50))
        .unwrap();
    core.apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(50))
        .unwrap();
    let persisted = persisted(&config).expect("each write persists");

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&persisted)));
    reloaded.load_startup();
    reloaded.sync_render().unwrap();
    assert_eq!(reloaded.settings(), core.settings());
    assert_eq!(reloaded.settings().pickbox_size, 50);
    assert_eq!(reloaded.settings().aperture_size, 50);
    // The reloaded values reach the renderer transient on the first sync, and
    // startup seeding installed them on the session as well.
    let segments = place_cursor(&reloaded);
    let expected = 50.0 * view_scale_of(&reloaded) * 2.0;
    assert!(
        (pickbox_side(&segments) - expected).abs() < 1e-9,
        "the reloaded 50 px pickbox must size the transient: {} vs {expected}",
        pickbox_side(&segments)
    );
    assert_eq!(
        reloaded
            .controller
            .borrow()
            .tolerance()
            .interaction_logical_pixels,
        50.0
    );
}
#[test]
pub(crate) fn the_pickbox_and_aperture_survive_a_document_replacement() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"view":{"pickbox":{"sizePixels":6},"aperture":{"sizePixels":24}}}"#,
    ));
    let core = core_with_settings(config);
    core.load_startup();
    assert_eq!(core.settings().pickbox_size, 6);
    assert_eq!(
        core.controller.borrow().tolerance().pickbox_logical_pixels,
        6.0
    );

    // A replacement rebuilds the session state; the configured policy is
    // re-derived from the effective config, never reset to the constant.
    core.controller.borrow_mut().new_blank_document().unwrap();
    core.note_document_replaced();
    assert_eq!(core.settings().pickbox_size, 6);
    assert_eq!(core.settings().aperture_size, 24);
    assert_eq!(
        core.controller.borrow().tolerance().pickbox_logical_pixels,
        6.0
    );
    assert_eq!(
        core.controller
            .borrow()
            .tolerance()
            .interaction_logical_pixels,
        24.0
    );
}
#[test]
pub(crate) fn the_configured_pickbox_drives_the_pick_tolerance_live() {
    let core = core();
    let (camera, size, world_per_px) = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        (
            viewport.camera,
            viewport.logical_size,
            viewport.world_per_px(),
        )
    };
    // The policy the click path uses is the configured one (`select_at_mode` and
    // `resolve_hover` both read `HostCore::tolerance_policy`).
    let before = cad_app::picking::pick_tolerance(&core.tolerance_policy(), &camera, size).unwrap();
    assert!(
        (before - 3.0 * world_per_px).abs() < 1e-12,
        "the default 3 px pickbox is the pre-existing pick tolerance: {before}"
    );

    core.apply_setting(CadSettingKey::PickboxSize, CadSettingValue::Number(6))
        .unwrap();
    let after = cad_app::picking::pick_tolerance(&core.tolerance_policy(), &camera, size).unwrap();
    assert!(
        (after - before * 2.0).abs() < 1e-12,
        "doubling the pickbox doubles the pick tolerance: {before} vs {after}"
    );
    // The renderer transient reads the same doubled value on the next sync.
    let segments = place_cursor(&core);
    let expected = 6.0 * view_scale_of(&core) * 2.0;
    assert!(
        (pickbox_side(&segments) - expected).abs() < 1e-9,
        "the doubled pickbox must size the transient: {} vs {expected}",
        pickbox_side(&segments)
    );
}
#[test]
pub(crate) fn the_configured_aperture_drives_the_snap_tolerance_live() {
    let core = core();
    let policy = core.tolerance_policy();
    assert_eq!(policy.interaction_logical_pixels, 12.0);
    core.apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(24))
        .unwrap();
    // The session policy the snap engine is constructed with carries the new
    // aperture; doubling it doubles the world-space snap radius at a fixed scale.
    assert_eq!(
        core.controller
            .borrow()
            .tolerance()
            .interaction_logical_pixels,
        24.0
    );
    assert_eq!(
        core.tolerance_policy().interaction_logical_pixels,
        24.0,
        "the live policy is the effective config's"
    );
    assert_eq!(
        core.tolerance_policy().pickbox_logical_pixels,
        3.0,
        "the pickbox is independent of the aperture"
    );
}
