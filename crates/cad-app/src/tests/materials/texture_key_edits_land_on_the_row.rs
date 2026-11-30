#![allow(unused_imports, unused_macros)]
use super::*;

/// A canonical content-addressed key (`<32 lowercase hex>.png`).
const KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
/// A canonical key the fixture document does not carry.
const ABSENT: &str = "00000000000000000000000000000000.png";

fn painted_red() -> (Application, SessionState) {
    let (mut app, mut session) = app_with_textures(vec![line(7)], &[KEY]);
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "Red").expect("paint");
    (app, session)
}

fn set_texture(
    app: &mut Application,
    session: &mut SessionState,
    texture: Option<&str>,
) -> CadResult<CommandOutcome> {
    edit_material(
        app,
        session,
        MaterialCommand::Texture {
            name: "Red".into(),
            texture: texture.map(str::to_string),
        },
    )
}

#[test]
pub(crate) fn a_document_texture_sets_the_row_texture_in_one_revision() {
    let (mut app, mut session) = painted_red();
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let outcome = set_texture(&mut app, &mut session, Some(KEY)).expect("texture");
    let row = materials(&app).resolve("Red").cloned().expect("row");
    assert_eq!(row.texture.as_deref(), Some(KEY));
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth + 1);
    let edited = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "material.edited")
        .expect("the edit is named");
    assert!(
        edited
            .message
            .starts_with(&format!("MATERIAL TEXTURE Red {KEY}")),
        "{}",
        edited.message
    );

    let report = list(&mut app, &mut session).expect("the report runs");
    let listed = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "materials.listed")
        .expect("the report is named");
    assert!(listed.message.contains(KEY), "{}", listed.message);

    let before_clear = revision(&app);
    set_texture(&mut app, &mut session, None).expect("clear");
    assert_eq!(materials(&app).resolve("Red").unwrap().texture, None);
    assert_eq!(revision(&app), Revision(before_clear.0 + 1));
}

#[test]
pub(crate) fn an_unknown_texture_key_is_refused_without_writing() {
    let (mut app, mut session) = painted_red();
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let text = refusal_text(set_texture(&mut app, &mut session, Some(ABSENT)).unwrap_err());
    assert!(text.starts_with("material.texture_unknown:"), "{text}");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    assert_eq!(materials(&app).resolve("Red").unwrap().texture, None);
}

#[test]
pub(crate) fn setting_the_same_texture_twice_is_refused_as_no_change() {
    let (mut app, mut session) = painted_red();
    set_texture(&mut app, &mut session, Some(KEY)).expect("first texture");
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let text = refusal_text(set_texture(&mut app, &mut session, Some(KEY)).unwrap_err());
    assert!(text.starts_with("material.no_change:"), "{text}");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
}
