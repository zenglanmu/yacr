//! GDT-font notation on imported `TOLERANCE` entities and MULTILEADER
//! tolerance content.
//!
//! An imported tolerance whose text switches to AutoCAD's `gdt` font draws the
//! shared `cad_domain::gdt` vector glyphs in their character slots (the same
//! geometry the typed `TOLERANCE` command produces), keeps the frame border and
//! compartment dividers, and reports unknown GDT characters by name without
//! dropping them. Text without a GDT switch keeps the pre-existing single-text
//! compound byte-for-byte.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests_display_dimension_multileader::mleader_with_style;
use std::sync::Arc;

fn make_request() -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

/// A one-entity drawing with a DIMSTYLE "TOL" (DIMTXT 1 * DIMSCALE 2 = text
/// height 2.0, DIMGAP 0.25 * DIMSCALE 2 = gap 0.5).
fn tolerance_document(text: &str) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut style = acadrust::tables::DimStyle::new("TOL");
    style.dimtxt = 1.0;
    style.dimscale = 2.0;
    style.dimgap = 0.25;
    doc.dim_styles.add_or_replace(style);
    let mut tol = acadrust::entities::Tolerance::new();
    tol.dimension_style_name = "TOL".into();
    tol.insertion_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    tol.text = text.into();
    doc.add_entity(EntityType::Tolerance(tol))
        .expect("add tolerance");
    doc
}

fn import_doc(doc: &acadrust::CadDocument) -> ImportedDrawing {
    let bytes = acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic drawing writes");
    let request = ImportRequest {
        bytes: Arc::from(bytes.into_boxed_slice()),
        ..make_request()
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports")
}

/// The children of the imported tolerance compound (a closed border polyline
/// is its signature).
fn tolerance_children(drawing: &ImportedDrawing) -> Vec<SemanticGeometry> {
    drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Compound(children)
                if children.iter().any(|child| {
                    matches!(child, SemanticGeometry::Polyline { closed: true, .. })
                }) =>
            {
                Some(children.clone())
            }
            _ => None,
        })
        .expect("the imported tolerance compound")
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn text_runs(children: &[SemanticGeometry]) -> Vec<(String, Point3)> {
    children
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, position, .. } => Some((text.clone(), *position)),
            _ => None,
        })
        .collect()
}

fn lines(children: &[SemanticGeometry]) -> Vec<(Point3, Point3)> {
    children
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect()
}

fn diagnostics(drawing: &ImportedDrawing) -> Vec<(String, String)> {
    drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.code.clone(), diagnostic.message.clone()))
        .collect()
}

#[test]
fn tolerance_gdt_import_draws_shared_vector_glyphs_and_text_runs() {
    let drawing = import_doc(&tolerance_document("{\\Fgdt;j}%%v0.05%%vA"));
    let children = tolerance_children(&drawing);
    // Height 2.0: advance 1.24, padding 1.0, row height 3.2.
    // 1 border + 2 dividers + position glyph (circle + 2 lines) + TEXT 0.05 + TEXT A.
    assert_eq!(children.len(), 1 + 2 + 3 + 2, "{children:?}");

    let border = children
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Polyline { points, closed, .. } if *closed => Some(points.clone()),
            _ => None,
        })
        .expect("the frame border");
    assert_eq!(border.len(), 4);
    assert_eq!(
        border[0],
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    // Cell widths: symbol 1*1.24+2, "0.05" 4*1.24+2, "A" 1*1.24+2.
    let max_x = border.iter().map(|p| p.x).fold(f64::MIN, f64::max);
    let max_y = border.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    assert!(approx(max_x, 13.44), "{max_x}");
    assert!(approx(max_y, 3.2), "{max_y}");

    // Dividers sit on the compartment boundaries.
    let divider_x: Vec<f64> = lines(&children)
        .iter()
        .filter(|(start, end)| approx(start.x, end.x) && approx(end.y - start.y, 3.2))
        .map(|(start, _)| start.x)
        .collect();
    assert_eq!(divider_x.len(), 2, "{divider_x:?}");
    assert!(divider_x.iter().any(|x| approx(*x, 3.24)), "{divider_x:?}");
    assert!(divider_x.iter().any(|x| approx(*x, 10.2)), "{divider_x:?}");

    // The position glyph: circle centred in the first character slot.
    let (centre, radius) = children
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("the position circle");
    assert!(approx(centre.x, 1.0 + 0.62), "{}", centre.x);
    assert!(approx(centre.y, 1.6), "{}", centre.y);
    assert!(approx(radius, 0.26 * 1.24), "{radius}");
    // The crosshair through the circle's centre is a line, not text.
    assert!(
        lines(&children)
            .iter()
            .any(|(start, end)| approx(start.y, 1.6) && approx(end.y, 1.6)),
        "the position glyph has a horizontal crosshair"
    );

    // Plain text runs stay TEXT and land after the symbol's slot.
    let runs = text_runs(&children);
    assert_eq!(runs.len(), 2, "{runs:?}");
    let label = runs
        .iter()
        .find(|(text, _)| text == "0.05")
        .expect("the tolerance text");
    assert!(approx(label.1.x, 3.24 + 1.0), "{}", label.1.x);
    assert!(approx(label.1.y, 1.6), "{}", label.1.y);
    let datum = runs.iter().find(|(text, _)| text == "A").expect("datum A");
    assert!(approx(datum.1.x, 3.24 + 6.96 + 1.0), "{}", datum.1.x);
    assert_eq!(
        children
            .iter()
            .filter(|child| matches!(child, SemanticGeometry::Text { .. }))
            .count(),
        2,
        "the GDT cell must not leave the raw markup as text"
    );

    // No unknown character: no GDT diagnostic.
    assert!(
        diagnostics(&drawing)
            .iter()
            .all(|(code, _)| code != "import.tolerance_gdt_symbol"),
        "{:?}",
        diagnostics(&drawing)
    );
}

#[test]
fn tolerance_gdt_import_multiple_symbols_and_bare_switch() {
    // A bare `\Fgdt;` lasts to the end of its compartment: j + k = 3 + 1 glyphs.
    let drawing = import_doc(&tolerance_document("\\Fgdt;jk%%v0.05"));
    let children = tolerance_children(&drawing);
    // 1 border + 1 divider + 4 glyph primitives + TEXT 0.05.
    assert_eq!(children.len(), 1 + 1 + 4 + 1, "{children:?}");
    assert!(
        children
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Arc { .. })),
        "k is the line-profile arc"
    );
    assert!(
        children
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Circle { .. })),
        "j is the position circle"
    );
    let runs = text_runs(&children);
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].0, "0.05");
    // Two symbol slots: 2*1.24 + 2 padding = 4.48; content starts at 4.48 + 1.0.
    assert!(approx(runs[0].1.x, 4.48 + 1.0), "{}", runs[0].1.x);

    // Two symbol groups in one compartment: j (3) + b (2) glyphs.
    let drawing = import_doc(&tolerance_document("{\\Fgdt;j}{\\Fgdt;b}%%v0.05"));
    let children = tolerance_children(&drawing);
    assert_eq!(children.len(), 1 + 1 + 5 + 1, "{children:?}");
    let runs = text_runs(&children);
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].0, "0.05");
    assert!(approx(runs[0].1.x, 4.48 + 1.0), "{}", runs[0].1.x);
}

#[test]
fn tolerance_gdt_import_unknown_character_is_named_and_kept() {
    let drawing = import_doc(&tolerance_document("{\\Fgdt;j}%%v{\\Fgdt;q}%%v0.05"));
    let children = tolerance_children(&drawing);
    // Border + 2 dividers + j glyph (3) + TEXT "q" (kept, not dropped) + TEXT "0.05".
    assert_eq!(children.len(), 1 + 2 + 3 + 2, "{children:?}");
    let runs = text_runs(&children);
    let texts: Vec<&str> = runs.iter().map(|(text, _)| text.as_str()).collect();
    assert!(
        texts.contains(&"q"),
        "the unknown character stays visible: {texts:?}"
    );
    assert!(texts.contains(&"0.05"), "{texts:?}");
    // The unknown character occupies the slot where the symbol would have been.
    let q = runs.iter().find(|(text, _)| text == "q").expect("kept q");
    assert!(approx(q.1.x, 3.24 + 1.0), "{}", q.1.x);

    let found = diagnostics(&drawing);
    assert!(
        found.iter().any(|(code, message)| {
            code == "import.tolerance_gdt_symbol"
                && message.contains("tolerance.gdt_symbol")
                && message.contains("'q'")
                && message.contains("U+0071")
        }),
        "the unknown GDT character is reported by name: {found:?}"
    );
}

#[test]
fn tolerance_gdt_import_plain_text_keeps_the_old_single_text_compound() {
    let drawing = import_doc(&tolerance_document("single"));
    let children = tolerance_children(&drawing);
    // Pre-GDT import: one closed border polyline + one raw TEXT at the insertion point.
    assert_eq!(children.len(), 2, "{children:?}");
    let runs = text_runs(&children);
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].0, "single");
    assert_eq!(
        runs[0].1,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert!(
        diagnostics(&drawing)
            .iter()
            .all(|(code, _)| code != "import.tolerance_gdt_symbol"),
        "{:?}",
        diagnostics(&drawing)
    );
}

/// Turn an mleader helper into a tolerance-content leader with the given frame
/// text, drawn at the given height.
fn mleader_tolerance(
    text: &str,
    height: f64,
) -> (acadrust::CadDocument, acadrust::entities::MultiLeader) {
    let (mut doc, mut ml) = mleader_with_style();
    ml.content_type = acadrust::entities::LeaderContentType::None; // what `172 = 3` parses as
    ml.context.has_text_contents = true;
    ml.context.text_string = text.into();
    ml.context.text_height = height;
    ml.context.text_location = acadrust::types::Vector3::new(10.0, 2.0, 0.0);
    if let Some(acadrust::objects::ObjectType::MultiLeaderStyle(style)) =
        ml.style_handle.and_then(|handle| doc.objects.get(&handle))
    {
        let mut style = style.clone();
        style.content_type = acadrust::objects::LeaderContentType::Tolerance;
        doc.objects.insert(
            ml.style_handle.expect("style handle"),
            acadrust::objects::ObjectType::MultiLeaderStyle(style),
        );
    }
    (doc, ml)
}

#[test]
fn multileader_tolerance_gdt_content_draws_glyphs_and_names_unknown_chars() {
    let (doc, ml) = mleader_tolerance("{\\Fgdt;j}%%v0.05%%vA", 0.5);
    let req = make_request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let SemanticGeometry::MultiLeader(leader) = &geometry else {
        panic!("tolerance content belongs to the variant: {geometry:?}");
    };
    let display = leader.display().to_vec();
    let texts: Vec<String> = display
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"0.05".to_string()), "{texts:?}");
    assert!(texts.contains(&"A".to_string()), "{texts:?}");
    assert!(
        !texts.iter().any(|text| text.contains("Fgdt")),
        "the GDT markup must not stay a raw text run: {texts:?}"
    );
    assert!(
        display
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Circle { .. })),
        "the position symbol is a vector glyph: {display:?}"
    );
    let closed = display
        .iter()
        .filter(|child| matches!(child, SemanticGeometry::Polyline { closed: true, .. }))
        .count();
    assert_eq!(closed, 1, "one closed frame border");
    let dividers = display
        .iter()
        .filter(|child| match child {
            SemanticGeometry::Line { start, end } => {
                (start.x - end.x).abs() < 1e-12 && (end.y - start.y - 0.8).abs() < 1e-9
            }
            _ => false,
        })
        .count();
    assert_eq!(dividers, 2, "one divider per internal compartment boundary");
    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons
            .iter()
            .all(|reason| !reason.contains("tolerance.gdt_symbol")),
        "a known GDT symbol is not a diagnostic: {reasons:?}"
    );

    // An unknown GDT character: the symbol is replaced by the kept text run and
    // the loss is a named Partial reason.
    let (doc, ml) = mleader_tolerance("{\\Fgdt;q}%%v0.05", 0.5);
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let SemanticGeometry::MultiLeader(leader) = &geometry else {
        panic!("tolerance content belongs to the variant: {geometry:?}");
    };
    let display = leader.display().to_vec();
    let texts: Vec<String> = display
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"q".to_string()), "q is kept: {texts:?}");
    assert!(texts.contains(&"0.05".to_string()), "{texts:?}");
    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("tolerance.gdt_symbol")
                && reason.contains("'q'")
                && reason.contains("U+0071")),
        "{reasons:?}"
    );
}
