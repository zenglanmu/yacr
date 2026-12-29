
#[test]
fn pinning_persists_without_reordering_or_restamping() {
    let preference = r#"{"recentFiles":[
        {"displayName":"newest.dwg","opaque":"/tmp/newest.dwg","location":"/tmp","openedAtMs":20},
        {"displayName":"older.dwg","opaque":"/tmp/older.dwg","location":"/tmp","openedAtMs":10}
    ]}"#;
    let files = Rc::new(FakeFiles::default());
    let config = SeededConfig::new(preference);
    let core = core_with(files, config.clone());
    core.load_startup();
    let before = core.recent_entries();

    // Pin the older row: the marker changes, the array order and timestamp do
    // not (the UI is what sorts pinned rows first).
    let updated = core
        .set_recent_pinned("/tmp/older.dwg", "older.dwg", true)
        .expect("a known row can be pinned");
    assert_eq!(
        updated
            .iter()
            .map(|entry| entry.opaque.as_str())
            .collect::<Vec<_>>(),
        vec!["/tmp/newest.dwg", "/tmp/older.dwg"],
        "pinning never reorders the durable list"
    );
    assert_eq!(updated[1].opened_at_ms, before[1].opened_at_ms);
    assert!(updated[1].pinned);
    assert!(!updated[0].pinned);
    assert_eq!(updated.len(), before.len(), "pinning never changes the cap");

    let text = persisted_text(&config);
    let rows = persisted_recent_rows(&text);
    assert_eq!(
        rows[0].get("pinned").and_then(serde_json::Value::as_bool),
        Some(false)
    );
    assert_eq!(
        rows[1].get("pinned").and_then(serde_json::Value::as_bool),
        Some(true)
    );
    assert_eq!(
        rows[1]
            .get("openedAtMs")
            .and_then(serde_json::Value::as_u64),
        Some(10)
    );

    // Reloading the persisted text keeps the pin: the round-trip is real.
    let reloaded_files = Rc::new(FakeFiles::default());
    let reloaded_config = SeededConfig::new(text);
    let reloaded = core_with(reloaded_files, reloaded_config.clone());
    reloaded.load_startup();
    let reloaded_entries = reloaded.recent_entries();
    assert_eq!(reloaded_entries.len(), 2);
    assert!(!reloaded_entries[0].pinned);
    assert!(
        reloaded_entries[1].pinned,
        "the pinned marker survives a restart"
    );

    // Unpinning writes explicit false again.
    reloaded
        .set_recent_pinned("/tmp/older.dwg", "older.dwg", false)
        .expect("unpinning a known row succeeds");
    let rows = persisted_recent_rows(&persisted_text(&reloaded_config));
    assert!(
        rows.iter()
            .all(|row| row.get("pinned").and_then(serde_json::Value::as_bool) == Some(false)),
        "{rows:?}"
    );
}

#[test]
fn pinning_an_unknown_or_blank_target_is_refused_with_zero_writes() {
    let preference = r#"{"recentFiles":[
        {"displayName":"plan.dwg","opaque":"/tmp/plan.dwg","location":"/tmp","openedAtMs":20}
    ]}"#;
    let files = Rc::new(FakeFiles::default());
    let config = SeededConfig::new(preference);
    let core = core_with(files, config.clone());
    core.load_startup();
    let writes = config.persisted.borrow().len();

    let error = core
        .set_recent_pinned("/tmp/other.dwg", "crafted.dwg", true)
        .expect_err("a handle outside the list is refused");
    assert!(error.to_string().contains("recent.unknown"), "{error:?}");
    let error = core
        .set_recent_pinned("   ", "blank.dwg", true)
        .expect_err("a blank handle is refused");
    assert!(
        error.to_string().contains("recent.invalid_payload"),
        "{error:?}"
    );

    assert_eq!(
        config.persisted.borrow().len(),
        writes,
        "a refused pin writes nothing"
    );
    let unchanged = core.recent_entries();
    assert_eq!(unchanged.len(), 1);
    assert_eq!(unchanged[0].opaque, "/tmp/plan.dwg");
    assert!(!unchanged[0].pinned, "nothing changed in memory");
}

#[test]
fn pinning_keeps_the_cap_and_dedupe_rules() {
    let rows: Vec<serde_json::Value> = (0..(RECENT_FILES_CAP + 2))
        .map(|index| {
            serde_json::json!({
                "displayName": format!("draw-{index}.dwg"),
                "opaque": format!("/tmp/drawings/draw-{index}.dwg"),
                "location": null,
                "openedAtMs": 100 - index as u64,
            })
        })
        .collect();
    let preference = serde_json::json!({ "recentFiles": rows }).to_string();
    let files = Rc::new(FakeFiles::default());
    let config = SeededConfig::new(preference);
    let core = core_with(files, config.clone());
    core.load_startup();

    let before: Vec<String> = core
        .recent_entries()
        .iter()
        .map(|entry| entry.opaque.clone())
        .collect();
    assert_eq!(before.len(), RECENT_FILES_CAP, "the cap is unchanged");

    let oldest = before[RECENT_FILES_CAP - 1].clone();
    let updated = core
        .set_recent_pinned(&oldest, "oldest.dwg", true)
        .expect("the oldest kept row can be pinned");
    let after: Vec<String> = updated.iter().map(|entry| entry.opaque.clone()).collect();
    assert_eq!(
        after, before,
        "pinning never reorders, drops or duplicates rows"
    );
    assert_eq!(updated.len(), RECENT_FILES_CAP);
    assert!(updated[RECENT_FILES_CAP - 1].pinned);
    assert!(updated[..RECENT_FILES_CAP - 1]
        .iter()
        .all(|entry| !entry.pinned));
    let persisted = persisted_recent_rows(&persisted_text(&config));
    assert_eq!(
        persisted.len(),
        RECENT_FILES_CAP,
        "the durable array stays capped"
    );
}

#[test]
fn a_failed_pin_write_rolls_back_the_marker() {
    let preference = r#"{"recentFiles":[
        {"displayName":"plan.dwg","opaque":"/tmp/plan.dwg","location":"/tmp","openedAtMs":20}
    ]}"#;
    let files = Rc::new(FakeFiles::default());
    let config = SeededConfig::new(preference);
    let core = core_with(files, config.clone());
    core.load_startup();

    config.fail.set(true);
    let error = core
        .set_recent_pinned("/tmp/plan.dwg", "plan.dwg", true)
        .expect_err("the disk is full");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error:?}"
    );
    assert!(
        !core.recent_entries()[0].pinned,
        "a pin that could not persist is not kept in memory"
    );

    // Idempotent pin (currently false -> false) is a no-op even while writes
    // fail, and a real change still rolls back.
    config.fail.set(false);
    core.set_recent_pinned("/tmp/plan.dwg", "plan.dwg", true)
        .unwrap();
    let writes = config.persisted.borrow().len();
    config.fail.set(true);
    core.set_recent_pinned("/tmp/plan.dwg", "plan.dwg", true)
        .unwrap();
    assert_eq!(
        config.persisted.borrow().len(),
        writes,
        "no write for a no-op"
    );
    assert!(core
        .set_recent_pinned("/tmp/plan.dwg", "plan.dwg", false)
        .is_err());
    assert!(
        core.recent_entries()[0].pinned,
        "the failed unpin rolls back"
    );
}

#[test]
fn reopening_a_pinned_row_keeps_its_pin_when_it_moves_to_the_front() {
    let preference = r#"{"recentFiles":[
        {"displayName":"other.dwg","opaque":"/tmp/drawings/other.dwg","location":null,"openedAtMs":30},
        {"displayName":"plan.dwg","opaque":"/tmp/drawings/plan.dwg","location":null,"openedAtMs":20,"pinned":true}
    ]}"#;
    let files = Rc::new(FakeFiles::default());
    let config = SeededConfig::new(preference);
    let core = core_with(files.clone(), config.clone());
    core.load_startup();

    deliver_success(&core, &files, target("plan.dwg"));
    let entries = core.recent_entries();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].opaque, "/tmp/drawings/plan.dwg");
    assert!(entries[0].pinned, "the pin follows the handle on reopen");
    assert!(
        entries[0].opened_at_ms > 20,
        "the row got a fresh timestamp"
    );
    assert!(!entries[1].pinned);

    let rows = persisted_recent_rows(&persisted_text(&config));
    assert_eq!(
        rows[0].get("pinned").and_then(serde_json::Value::as_bool),
        Some(true)
    );
    assert_eq!(
        rows[1].get("pinned").and_then(serde_json::Value::as_bool),
        Some(false)
    );
}

#[test]
fn a_present_non_boolean_pinned_untrusts_the_whole_list() {
    for pinned in ["\"yes\"", "null", "1", "{}", "[]"] {
        let preference = format!(
            r#"{{"recentFiles":[{{"displayName":"plan.dwg","opaque":"/tmp/plan.dwg","location":null,"openedAtMs":1,"pinned":{pinned}}}]}}"#
        );
        let files = Rc::new(FakeFiles::default());
        let core = core_with(files, SeededConfig::new(preference));
        core.load_startup();
        assert!(
            core.recent_entries().is_empty(),
            "pinned={pinned} must untrust the list"
        );
    }
}
