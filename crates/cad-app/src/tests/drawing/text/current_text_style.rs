//! The session `TEXTSTYLE` token is the creation funnel's text-style source:
//! new TEXT/MTEXT/TOLERANCE/ATTDEF/SHAPE entities resolve their style row and
//! font through it, the default stays `Standard`, and an unresolved name keeps
//! the documented `StyleId(0)` fallback.

#![allow(unused_imports, unused_macros)]
use super::*;

fn styles() -> Vec<cad_db::Style> {
    vec![
        style(0, "0style", Some("other.shx")),
        style(3, "Standard", Some("arial.ttf")),
        style(5, "Title", Some("title.shx")),
    ]
}

fn stored_texts(app: &Application) -> Vec<(StyleId, Option<String>)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { style, font, .. } => Some((*style, font.clone())),
            _ => None,
        })
        .collect()
}

fn create_text(app: &mut Application, session: &mut SessionState) {
    execute(
        app,
        session,
        CommandId::CreateText,
        CommandPayload::Text {
            position: p3(0.0, 0.0, 0.0),
            text: "AB".into(),
            height: 2.5,
        },
    )
    .expect("TEXT creation");
}

fn create_mtext(app: &mut Application, session: &mut SessionState) {
    execute(
        app,
        session,
        CommandId::CreateMText,
        CommandPayload::MText {
            position: p3(1.0, 2.0, 0.0),
            width: Some(5.0),
            text: "MT".into(),
            height: 2.5,
            rotation: 0.0,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Top,
        },
    )
    .expect("MTEXT creation");
}

#[test]
pub(crate) fn created_text_and_mtext_follow_the_session_textstyle_token() {
    // Default: the documented `Standard` style and its face.
    let (mut app, mut session) = text_app(styles());
    assert_eq!(session.drafting_extras.current_text_style(), "Standard");
    create_text(&mut app, &mut session);
    create_mtext(&mut app, &mut session);
    assert_eq!(
        stored_texts(&app),
        vec![
            (StyleId(3), Some("arial.ttf".to_string())),
            (StyleId(3), Some("arial.ttf".to_string())),
        ],
        "default creation resolves Standard for both TEXT and MTEXT"
    );

    // After selecting an existing style, both creation commands follow it.
    let (mut app, mut session) = text_app(styles());
    session
        .drafting_extras
        .set_current_text_style("Title".to_string());
    create_text(&mut app, &mut session);
    create_mtext(&mut app, &mut session);
    assert_eq!(
        stored_texts(&app),
        vec![
            (StyleId(5), Some("title.shx".to_string())),
            (StyleId(5), Some("title.shx".to_string())),
        ],
        "TEXT and MTEXT resolve the session Textstyle's row and font"
    );
}

#[test]
pub(crate) fn unresolved_textstyle_keeps_the_documented_style_id_zero_fallback() {
    let (mut app, mut session) = text_app(styles());
    session
        .drafting_extras
        .set_current_text_style("Missing".to_string());
    create_text(&mut app, &mut session);
    assert_eq!(
        stored_texts(&app),
        vec![(StyleId(0), Some("other.shx".to_string()))],
        "an unresolvable name falls back to the StyleId(0) row, not Standard"
    );
}

#[test]
pub(crate) fn tolerance_and_shape_follow_the_session_textstyle_token() {
    let (mut app, mut session) = text_app(styles());
    session
        .drafting_extras
        .set_current_text_style("Title".to_string());
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Tolerance),
        CommandPayload::Tolerance(Box::new(ToleranceCommand {
            origin: p3(0.0, 0.0, 0.0),
            text: "0.05|A".into(),
        })),
    )
    .expect("TOLERANCE");
    assert_eq!(
        stored_texts(&app),
        vec![
            (StyleId(5), Some("title.shx".to_string())),
            (StyleId(5), Some("title.shx".to_string())),
        ],
        "both TOLERANCE cell texts use the current style"
    );

    let (mut app, mut session) = text_app(styles());
    session
        .drafting_extras
        .set_current_text_style("Title".to_string());
    execute(
        &mut app,
        &mut session,
        CommandId::CreateShape,
        CommandPayload::Shape(Box::new(ShapeCommand {
            name: "BOX".into(),
            code: 1,
            position: p3(0.0, 0.0, 0.0),
            size: 1.0,
            rotation: 0.0,
            font: None,
        })),
    )
    .expect("SHAPE");
    let font = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Shape { font, .. } => font.clone(),
            _ => None,
        })
        .expect("stored SHAPE font");
    assert_eq!(
        font, "title.shx",
        "SHAPE resolves the current style's SHX font"
    );
}

#[test]
pub(crate) fn attdef_follows_the_session_textstyle_token() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entry in styles() {
        builder.insert_style(entry).unwrap();
    }
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(cad_domain::BlockId(1), "TITLE", p3(0.0, 0.0, 0.0))
        .unwrap();
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([19u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    session
        .drafting_extras
        .set_current_text_style("Title".to_string());
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(AttributeDefinitionCommand {
            block: "TITLE".into(),
            tag: "ROOM".into(),
            prompt: "ROOM?".into(),
            default_value: "A-101".into(),
            flags: AttributeFlags::default(),
            order: None,
            position: p3(3.0, 4.0, 0.0),
            height: 2.5,
            rotation: 0.0,
            width_factor: 1.0,
            wrap_width: None,
            oblique: 0.0,
            backwards: false,
            upside_down: false,
            style: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Baseline,
        })),
    )
    .expect("ATTDEF");
    let definition = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.clone()),
            _ => None,
        })
        .or_else(|| {
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .block_entities(cad_domain::BlockId(1))
                .into_iter()
                .find_map(|entity| match &entity.geometry {
                    SemanticGeometry::AttributeDefinition(definition) => Some(definition.clone()),
                    _ => None,
                })
        })
        .expect("stored ATTDEF");
    assert_eq!(definition.text.style, StyleId(5));
    assert_eq!(definition.text.font.as_deref(), Some("title.shx"));
}
