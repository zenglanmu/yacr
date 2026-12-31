//! Round-38 BIM: title-block sync undo/redo, refusals and manual edits.
//!
//! `PROJECTINFO SET|CLEAR` keeps the project-information table write on its
//! historical non-undoable path and records the title-block sync as one entity
//! transaction (one revision, one undo step). `UNDO` therefore restores the
//! title text on every sheet while the project-information table stays at the
//! new value, and `REDO` rewrites the title text again. Refusals write
//! nothing (no revision, no table/entity change, no undo step), and a
//! `DRAWTITLE` manual edit is overwritten by the next `SET` that syncs the
//! field (even when the project value is already stored).

#![allow(unused_imports, unused_macros)]
use super::bim_r38_project_title_sync::*;
use super::*;
use crate::drawing_title::DrawingTitleField;
use cad_domain::SpaceId;

#[test]
fn undo_restores_title_text_but_keeps_project_info_and_redo_resyncs() {
    let (mut app, mut session) = app_with_two_sheets();
    let sheets = layout_ids(&app);
    let base_revision = drawing(&app).revision();
    let base_undo = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET name");
    assert_eq!(drawing(&app).revision().0, base_revision.0 + 2);
    assert_eq!(undo_depth(&app), base_undo + 1);
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("Tower")
        );
    }

    let before_undo = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO SET");
    assert_eq!(drawing(&app).revision().0, before_undo.0 + 1);
    assert_eq!(undo_depth(&app), base_undo);
    assert_eq!(redo_depth(&app), 1);
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("PROJECT"),
            "UNDO restores every sheet's title text in one step"
        );
        assert_eq!(
            anchor_text(&app, *layout, DrawingTitleField::Project).as_deref(),
            Some("PROJECT")
        );
    }
    assert_eq!(
        drawing(&app).project_info().and_then(|info| info.name),
        Some("Tower".into()),
        "the project-information table write is not undoable (historical semantics)"
    );

    let before_redo = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO SET");
    assert_eq!(drawing(&app).revision().0, before_redo.0 + 1);
    assert_eq!(undo_depth(&app), base_undo + 1);
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("Tower")
        );
    }

    // CLEAR: the default text is restored; UNDO brings the value back while
    // the project-information table stays cleared; REDO resets it again.
    let before_clear = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        clear_payload("name"),
    )
    .expect("CLEAR name");
    assert_eq!(drawing(&app).revision().0, before_clear.0 + 2);
    assert_eq!(drawing(&app).project_info(), None);
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("PROJECT")
        );
    }

    let before_undo_clear = drawing(&app).revision();
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO CLEAR");
    assert_eq!(drawing(&app).revision().0, before_undo_clear.0 + 1);
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("Tower"),
            "UNDO CLEAR restores the previous title text on every sheet"
        );
    }
    assert_eq!(
        drawing(&app).project_info(),
        None,
        "the project-information table stays cleared"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO CLEAR");
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("PROJECT")
        );
    }
    assert_eq!(drawing(&app).project_info(), None);
}

#[test]
fn refusals_leave_project_info_and_title_text_untouched() {
    let (mut app, mut session) = app_with_two_sheets();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("baseline SET");
    let long_value = "V".repeat(257);
    let cases: Vec<(CommandPayload, &str)> = vec![
        (set_payload("name", ""), "projectinfo.value"),
        (set_payload("name", "   "), "projectinfo.value"),
        (set_payload("name", &long_value), "projectinfo.value"),
        (set_payload("name", "Tower\nTwo"), "projectinfo.value"),
        (
            set_payload("client", "Acme\u{0007}Corp"),
            "projectinfo.value",
        ),
        (
            set_payload("author", "Jane\u{007f}Doe"),
            "projectinfo.value",
        ),
        (set_payload("title", "X"), "projectinfo.field"),
        (set_payload("name extra", "X"), "projectinfo.field"),
        (clear_payload("title"), "projectinfo.field"),
        (payload("SET", Some("name"), None), "projectinfo.payload"),
        (
            payload("CLEAR", Some("name"), Some("Tower")),
            "projectinfo.payload",
        ),
        (
            payload("RENAME", Some("name"), Some("Tower")),
            "projectinfo.action",
        ),
    ];
    for (request, marker) in cases {
        let before_revision = drawing(&app).revision();
        let before_info = drawing(&app).project_info();
        let before_undo = undo_depth(&app);
        let before_redo = redo_depth(&app);
        let before_entities = entity_count(&app);
        let before_titles = all_title_values(&app);
        let error = run(&mut app, &mut session, CommandId::ProjectInfo, request)
            .expect_err("PROJECTINFO must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(
            drawing(&app).revision(),
            before_revision,
            "refusal raises no revision ({marker})"
        );
        assert_eq!(
            drawing(&app).project_info(),
            before_info,
            "refusal writes no project information ({marker})"
        );
        assert_eq!(
            undo_depth(&app),
            before_undo,
            "refusal records no undo step"
        );
        assert_eq!(
            redo_depth(&app),
            before_redo,
            "refusal records no redo step"
        );
        assert_eq!(entity_count(&app), before_entities);
        assert_eq!(
            all_title_values(&app),
            before_titles,
            "refusal leaves every title field untouched ({marker})"
        );
    }
    assert_eq!(
        drawing(&app).project_info().and_then(|info| info.name),
        Some("Tower".into())
    );
    for layout in layout_ids(&app) {
        assert_eq!(
            field_value(&app, layout, "project").as_deref(),
            Some("Tower")
        );
    }
}

#[test]
fn drawtitle_manual_edit_is_overwritten_by_set_even_for_the_stored_value() {
    let (mut app, mut session) = app_with_two_sheets();
    let sheets = layout_ids(&app);
    let first = sheets[0];
    let second = sheets[1];
    run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "project".into(),
            value: "MANUAL".into(),
        }),
    )
    .expect("DRAWTITLE project");
    assert_eq!(
        field_value(&app, second, "project").as_deref(),
        Some("MANUAL")
    );
    assert_eq!(
        field_value(&app, first, "project").as_deref(),
        Some("PROJECT")
    );

    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET name");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("synced 2 title block field(s)"),
        "{:?}",
        outcome.diagnostics[0].message
    );
    assert_eq!(drawing(&app).revision().0, before_revision.0 + 2);
    assert_eq!(undo_depth(&app), before_undo + 1);
    for layout in [first, second] {
        assert_eq!(
            field_value(&app, layout, "project").as_deref(),
            Some("Tower")
        );
    }

    // A second manual edit, then SET with the already-stored value: only the
    // title entity transaction runs (one revision, one undo step) and
    // overwrites the manual text; the table write is skipped as a no-op.
    run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "project".into(),
            value: "MANUAL 2".into(),
        }),
    )
    .expect("DRAWTITLE project again");
    assert_eq!(
        field_value(&app, second, "project").as_deref(),
        Some("MANUAL 2")
    );
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET same value");
    assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("already"), "{message}");
    assert!(
        message.contains("synced 1 title block field(s)"),
        "{message}"
    );
    assert!(!message.contains("nothing was written"), "{message}");
    assert_eq!(
        drawing(&app).revision().0,
        before_revision.0 + 1,
        "the stored value skips the table revision; only the title sync writes"
    );
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        field_value(&app, second, "project").as_deref(),
        Some("Tower")
    );

    // UNDO restores the manual edit; the stored project name stays.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        field_value(&app, second, "project").as_deref(),
        Some("MANUAL 2")
    );
    assert_eq!(
        field_value(&app, first, "project").as_deref(),
        Some("Tower")
    );
    assert_eq!(
        drawing(&app).project_info().and_then(|info| info.name),
        Some("Tower".into())
    );
}

#[test]
fn consistent_titles_update_only_the_table_without_an_empty_entity_transaction() {
    let (mut app, mut session) = app_with_two_sheets();
    let sheets = layout_ids(&app);
    let base_undo = undo_depth(&app);
    for layout in &sheets {
        session.active_space = SpaceId::Paper(*layout);
        run(
            &mut app,
            &mut session,
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "project".into(),
                value: "Tower".into(),
            }),
        )
        .expect("DRAWTITLE project");
    }
    assert_eq!(
        undo_depth(&app),
        base_undo + 2,
        "two manual DRAWTITLE steps"
    );
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("Tower")
        );
    }

    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectInfo,
        set_payload("name", "Tower"),
    )
    .expect("SET name");
    assert_eq!(outcome.diagnostics[0].code, "projectinfo.updated");
    assert!(
        !outcome.diagnostics[0].message.contains("synced"),
        "{:?}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        drawing(&app).revision().0,
        before_revision.0 + 1,
        "only the project-information table write runs"
    );
    assert_eq!(
        undo_depth(&app),
        before_undo,
        "no empty entity transaction / undo step is recorded"
    );
    assert_eq!(
        drawing(&app).project_info().and_then(|info| info.name),
        Some("Tower".into())
    );
    for layout in &sheets {
        assert_eq!(
            field_value(&app, *layout, "project").as_deref(),
            Some("Tower")
        );
    }
}
