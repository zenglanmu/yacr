//! `MATLIST <x> <y>`: the static paper material list carries a fourth `TEXTURE`
//! column after `MATERIAL`/`COLOR`/`TRANSPARENCY`.
//!
//! The cell is the material's document texture key verbatim (`<32 hex>.png|jpg`,
//! the `textures/<key>` form), or one empty TEXT cell when the row has no
//! texture (never a synthesised placeholder). The first three columns and their
//! values are unchanged. The `TEXTURE` column widens with the longest key (the
//! table never truncates a cell), so the full 36-character canonical key sits
//! inside the table's right border. The table keeps `MAT_LIST_ORDER = 920`: a
//! re-run replaces only its own band and one undo removes it.

use super::*;
use crate::tests::inquiry::app_from_builder;

/// A canonical content-addressed key (`<32 lowercase hex>.png`).
const KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";

/// One paper sheet whose document texture library carries [`KEY`].
fn material_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_texture(KEY, std::sync::Arc::from(vec![0x89u8, 0x50, 0x4e, 0x47]))
        .expect("fixture texture");
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn apply_materials(app: &mut Application, materials: cad_domain::material::MaterialDocument) {
    let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
    std::sync::Arc::make_mut(&mut document.drawing)
        .apply_material_document(materials, cad_domain::TransactionId(99), "fixture")
        .expect("apply materials");
}

fn plain_material(
    name: &str,
    color: [u8; 3],
    transparency: f64,
) -> cad_domain::material::MaterialDocument {
    let mut materials = cad_domain::material::MaterialDocument::new();
    materials
        .ensure(name, color, transparency)
        .expect("material");
    materials
}

fn textured_material(
    name: &str,
    color: [u8; 3],
    transparency: f64,
) -> cad_domain::material::MaterialDocument {
    let mut materials = cad_domain::material::MaterialDocument::new();
    let seq = materials
        .ensure(name, color, transparency)
        .expect("material");
    materials
        .set_texture(seq, Some(KEY.to_string()))
        .expect("texture");
    materials
}

fn exec_matlist(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MatList,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::PaperTable(crate::PaperTablePayload::MatList(
                crate::PaperTableInput { x, y },
            )),
        },
    )
}

fn table(app: &Application) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout_entities(LayoutId(1))
        .into_iter()
        .filter(|entity| entity.draw_order == crate::app_drawing_paper_tables::MAT_LIST_ORDER)
        .cloned()
        .collect()
}

/// The table's TEXT cells grouped into rows: header first, then the data rows
/// in row order, each row sorted left to right by the cell's paper X. Every cell
/// of one row shares the exact `render_table` Y, so equality groups them.
fn rows(app: &Application) -> Vec<Vec<String>> {
    let texts: Vec<(f64, f64, String)> = table(app)
        .into_iter()
        .filter_map(|entity| match entity.geometry {
            SemanticGeometry::Text { text, position, .. } => Some((position.y, position.x, text)),
            _ => None,
        })
        .collect();
    let mut ys: Vec<f64> = texts.iter().map(|(y, _, _)| *y).collect();
    ys.sort_by(|a, b| b.total_cmp(a));
    ys.dedup();
    ys.into_iter()
        .map(|y| {
            let mut cells: Vec<(f64, String)> = texts
                .iter()
                .filter(|(row_y, _, _)| *row_y == y)
                .map(|(_, x, text)| (*x, text.clone()))
                .collect();
            cells.sort_by(|a, b| a.0.total_cmp(&b.0));
            cells.into_iter().map(|(_, text)| text).collect()
        })
        .collect()
}

fn right_edge(app: &Application) -> f64 {
    table(app)
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(start.x.max(end.x)),
            _ => None,
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

fn count_empty_texts(app: &Application) -> usize {
    table(app)
        .iter()
        .filter(|entity| {
            matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text.is_empty()
            )
        })
        .count()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}

#[test]
fn matlist_appends_an_empty_texture_column_to_the_old_three_and_undo_removes_it() {
    let (mut app, mut session) = material_app();
    apply_materials(&mut app, plain_material("Red", [1, 2, 3], 0.25));
    let outcome = exec_matlist(&mut app, &mut session, 10.0, 10.0).expect("MATLIST");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.tables.written"),
        "{:?}",
        outcome.diagnostics
    );
    let cells = rows(&app);
    assert_eq!(
        cells,
        vec![
            vec!["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"],
            vec!["Red", "#010203", "25%", ""],
        ]
    );
    let entities = table(&app);
    assert_eq!(
        entities
            .iter()
            .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Line { .. }))
            .count(),
        8,
        "three horizontal rules and five column dividers"
    );
    assert_eq!(
        count_empty_texts(&app),
        1,
        "a textureless material writes one empty TEXTURE TEXT cell"
    );
    // With no texture the column keeps its 24 mm floor: 10 + 55 + 20 + 25 + 24.
    assert!(
        (right_edge(&app) - 134.0).abs() < 1e-6,
        "right border at {}",
        right_edge(&app)
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(table(&app).is_empty(), "one undo removes the material list");
}

#[test]
fn matlist_writes_the_full_texture_key_in_a_column_wide_enough_for_it() {
    let (mut app, mut session) = material_app();
    apply_materials(&mut app, textured_material("Wood", [7, 8, 9], 0.5));
    exec_matlist(&mut app, &mut session, 10.0, 10.0).expect("MATLIST");
    let cells = rows(&app);
    assert_eq!(
        cells,
        vec![
            vec!["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"],
            vec!["Wood", "#070809", "50%", KEY],
        ]
    );
    assert_eq!(
        count_empty_texts(&app),
        0,
        "the textured row writes its key"
    );
    // 36 ASCII glyphs are estimated at 36 × 0.6 × 3.5 = 75.6 mm; the column
    // adds the 2.0 mm cell padding and widens to 77.6 mm (within the 80 mm
    // cap), so the whole key sits inside the table's right border:
    // 10 + 55 + 20 + 25 + 77.6 = 187.6 mm.
    assert!(
        (right_edge(&app) - 187.6).abs() < 1e-6,
        "right border at {}",
        right_edge(&app)
    );
}

#[test]
fn matlist_writes_textured_and_plain_rows_side_by_side_in_order() {
    let (mut app, mut session) = material_app();
    let mut materials = cad_domain::material::MaterialDocument::new();
    let wood = materials
        .ensure("Wood", [1, 2, 3], 0.25)
        .expect("wood material");
    materials
        .set_texture(wood, Some(KEY.to_string()))
        .expect("texture");
    materials
        .ensure("Red", [4, 5, 6], 0.0)
        .expect("red material");
    apply_materials(&mut app, materials);
    exec_matlist(&mut app, &mut session, 10.0, 20.0).expect("MATLIST");
    let cells = rows(&app);
    assert_eq!(
        cells,
        vec![
            vec!["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"],
            vec!["Wood", "#010203", "25%", KEY],
            vec!["Red", "#040506", "0%", ""],
        ]
    );
    assert_eq!(
        count_empty_texts(&app),
        1,
        "only the plain row has an empty TEXTURE cell"
    );
    assert_eq!(
        table(&app)
            .iter()
            .filter(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text == KEY
            ))
            .count(),
        1,
        "the key appears once, on its own row"
    );
}

#[test]
fn matlist_rerun_replaces_its_own_band_without_duplicating_the_texture_column() {
    let (mut app, mut session) = material_app();
    apply_materials(&mut app, textured_material("Wood", [7, 8, 9], 0.5));
    exec_matlist(&mut app, &mut session, 10.0, 10.0).expect("first");
    let first = table(&app);
    assert!(!first.is_empty());
    exec_matlist(&mut app, &mut session, 20.0, 30.0).expect("second");
    let second = table(&app);
    assert_eq!(second.len(), first.len(), "the table is stable in size");
    for old in &first {
        assert!(
            second.iter().all(|current| current.id != old.id),
            "the previous entity {} is gone",
            old.id.0
        );
    }
    let cells = rows(&app);
    assert_eq!(
        cells,
        vec![
            vec!["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"],
            vec!["Wood", "#070809", "50%", KEY],
        ]
    );
    assert_eq!(
        second
            .iter()
            .filter(|entity| matches!(
                &entity.geometry,
                SemanticGeometry::Text { text, .. } if text == "TEXTURE"
            ))
            .count(),
        1,
        "a re-run does not duplicate the TEXTURE header"
    );
    assert_eq!(undo_depth(&app), 2, "each MATLIST run is one undo step");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        table(&app).len(),
        first.len(),
        "one undo restores the previous table"
    );
    assert_eq!(rows(&app), cells, "the restored table keeps the new column");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        table(&app).is_empty(),
        "the second undo removes the first table"
    );
}
