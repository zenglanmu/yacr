//! `MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW|COPY` grammar
//! and dispatch.
//!
//! The command layer resolves the row and validates values; this module only
//! pins the typed grammar and the dispatch path.

use super::super::*;
use super::test_support::*;
use crate::session::commands::parse_material_argument;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_material_grammar_covers_rename_color_transparency_and_delete() {
    assert_eq!(
        parse_material_argument("Red RENAME \"Dark Red\""),
        Some(cad_app::MaterialCommand::Rename {
            name: "Red".into(),
            new_name: "Dark Red".into(),
        })
    );
    assert_eq!(
        parse_material_argument("Red COLOR 10 20 30"),
        Some(cad_app::MaterialCommand::Color {
            name: "Red".into(),
            color: [10, 20, 30],
        })
    );
    assert_eq!(
        parse_material_argument("Red TRANSPARENCY 0.4"),
        Some(cad_app::MaterialCommand::Transparency {
            name: "Red".into(),
            transparency: 0.4,
        })
    );
    assert_eq!(
        parse_material_argument("Red DELETE"),
        Some(cad_app::MaterialCommand::Delete { name: "Red".into() })
    );
    assert_eq!(
        parse_material_argument("Red TEXTURE 4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png"),
        Some(cad_app::MaterialCommand::Texture {
            name: "Red".into(),
            texture: Some("4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png".into()),
        })
    );
    assert_eq!(
        parse_material_argument("Red TEXTURE none"),
        Some(cad_app::MaterialCommand::Texture {
            name: "Red".into(),
            texture: None,
        })
    );
    assert_eq!(
        parse_material_argument("Red NEW 10 20 30"),
        Some(cad_app::MaterialCommand::New {
            name: "Red".into(),
            color: [10, 20, 30],
            transparency: 0.0,
        })
    );
    assert_eq!(
        parse_material_argument("Glass NEW 10 20 30 0.5"),
        Some(cad_app::MaterialCommand::New {
            name: "Glass".into(),
            color: [10, 20, 30],
            transparency: 0.5,
        })
    );
    assert_eq!(
        parse_material_argument("\"Dark Wood\" NEW 1 2 3 1"),
        Some(cad_app::MaterialCommand::New {
            name: "Dark Wood".into(),
            color: [1, 2, 3],
            transparency: 1.0,
        })
    );
    assert_eq!(
        parse_material_argument("Red COPY Blue"),
        Some(cad_app::MaterialCommand::Copy {
            name: "Red".into(),
            new_name: "Blue".into(),
        })
    );
    assert_eq!(
        parse_material_argument("\"Dark Red\" COPY \"Dark Blue\""),
        Some(cad_app::MaterialCommand::Copy {
            name: "Dark Red".into(),
            new_name: "Dark Blue".into(),
        })
    );
    for refused in [
        "Red",
        "Red RENAME",
        "Red COLOR 1 2",
        "Red COLOR 1 2 999",
        "Red TRANSPARENCY 2",
        "Red TEXTURE",
        "Red TEXTURE a b",
        "Red TEXTURE \"quoted\"",
        "Red DELETE NOW",
        "Red NEW",
        "Red NEW 1 2",
        "Red NEW 1 2 300",
        "Red NEW 1 2 3 2",
        "Red NEW 1 2 3 0.5 1",
        "Red NEW 1 2 3 NaN",
        "Red NEW 1 2 3 inf",
        "Red COPY",
        "Red COPY a b",
        "Red COPY \"quoted\" extra",
        "Red COPY Blue extra",
    ] {
        assert_eq!(parse_material_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn material_edits_reach_the_command_layer_and_are_work_only() {
    let session = fresh_session();
    let text = match session.command("MATERIAL Red COLOR 1 2 3") {
        Err(text) => text,
        Ok(()) => panic!("the synthetic session has no document material"),
    };
    assert!(
        text.contains("document not open") || text.contains("material.unknown"),
        "{text}"
    );
    assert_eq!(normalize_command("MATERIAL"), Some(CommandId::Material));
    assert_eq!(canonical_command_name("MATERIAL"), Some("MATERIAL"));
}
