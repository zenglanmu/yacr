//! `sheet_size` derives a sheet's paper size from any usable border edge.
//!
//! The drawing template (`create_sheet` / `SHEETFORMAT`) draws four border
//! LINEs, a view-region frame and a title block, all on layer 0 in the layout's
//! paper space. These tests delete individual border edges and check that the
//! remaining edges still fix `(width, height)`, while the view-region frame, the
//! title block and unrelated paper lines never move the size.

use super::*;
use crate::app_drawing_sheet::{layout_view_region, sheet_size, view_region};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    DatabaseId, EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

type Seg = ((f64, f64), (f64, f64));

const LAYOUT: LayoutId = LayoutId(1);
const A4: (f64, f64) = (297.0, 210.0);

fn line_on(id: u128, layer: u128, space: SpaceId, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn paper_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    line_on(id, 0, SpaceId::Paper(LAYOUT), a, b)
}

fn database(segments: &[Seg]) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LAYOUT,
            name: "Sheet".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for (index, (a, b)) in segments.iter().enumerate() {
        builder
            .insert_entity(paper_line(index as u128 + 1, *a, *b))
            .unwrap();
    }
    builder.finish().unwrap()
}

/// The four border lines `create_sheet` writes: bottom, right, top, left.
fn border(format: crate::SheetFormat) -> [Seg; 4] {
    let (w, h) = (format.width(), format.height());
    [
        ((10.0, 10.0), (w - 10.0, 10.0)),
        ((w - 10.0, 10.0), (w - 10.0, h - 10.0)),
        ((w - 10.0, h - 10.0), (10.0, h - 10.0)),
        ((10.0, h - 10.0), (10.0, 10.0)),
    ]
}

/// The four view-region frame lines for `format`.
fn view_frame(format: crate::SheetFormat) -> [Seg; 4] {
    let (min, max) = view_region(format.width(), format.height());
    [
        (min, (max.0, min.1)),
        ((max.0, min.1), max),
        (max, (min.0, max.1)),
        ((min.0, max.1), min),
    ]
}

/// The six title-block lines for `format` (outer box + subdivisions).
fn title_block(format: crate::SheetFormat) -> [Seg; 6] {
    let w = format.width();
    let left = w - 130.0;
    let right = w - 10.0;
    [
        ((left, 10.0), (right, 10.0)),
        ((right, 10.0), (right, 48.0)),
        ((right, 48.0), (left, 48.0)),
        ((left, 48.0), (left, 10.0)),
        ((left, 29.0), (right, 29.0)),
        ((left + 63.0, 10.0), (left + 63.0, 48.0)),
    ]
}

#[test]
fn any_single_missing_border_still_yields_the_format_size() {
    for format in crate::SheetFormat::ALL {
        let (width, height) = (format.width(), format.height());
        let all = border(format);
        for missing in 0..4 {
            let kept: Vec<Seg> = all
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != missing)
                .map(|(_, segment)| *segment)
                .collect();
            let drawing = database(&kept);
            assert_eq!(
                sheet_size(&drawing, LAYOUT),
                (width, height),
                "{} missing border {missing}",
                format.token()
            );
        }
    }
}

#[test]
fn top_and_right_borders_alone_yield_the_a3_size() {
    let all = border(crate::SheetFormat::A3);
    for kept in [
        vec![all[2], all[1]], // top + right
        vec![all[2]],         // top only
        vec![all[1]],         // right only
        vec![all[0], all[3]], // lower + left, the historical pair
    ] {
        let drawing = database(&kept);
        assert_eq!(
            sheet_size(&drawing, LAYOUT),
            (420.0, 297.0),
            "kept {kept:?}"
        );
    }
}

#[test]
fn border_lines_in_either_direction_yield_the_format_size() {
    let all = border(crate::SheetFormat::A3);
    let reversed: Vec<Seg> = all.iter().map(|(a, b)| (*b, *a)).collect();
    assert_eq!(sheet_size(&database(&reversed), LAYOUT), (420.0, 297.0));
    // Mixed directions: the upper border already spans right-to-left as
    // `create_sheet` writes it, the others are flipped.
    let mixed = [
        (all[0].1, all[0].0),
        (all[1].1, all[1].0),
        (all[2].0, all[2].1),
        (all[3].1, all[3].0),
    ];
    assert_eq!(sheet_size(&database(&mixed), LAYOUT), (420.0, 297.0));
}

#[test]
fn a_partial_frame_without_width_or_height_falls_back_to_a4_as_a_whole() {
    let a3 = border(crate::SheetFormat::A3);
    // Lower border only fixes width; height is unknowable -> whole-size A4.
    assert_eq!(sheet_size(&database(&[a3[0]]), LAYOUT), A4);
    // Left border only fixes height; width is unknowable -> whole-size A4.
    assert_eq!(sheet_size(&database(&[a3[3]]), LAYOUT), A4);
    // Nothing at all.
    assert_eq!(sheet_size(&database(&[]), LAYOUT), A4);
}

#[test]
fn view_frame_and_title_block_lines_do_not_define_the_sheet_size() {
    let format = crate::SheetFormat::A3;
    let all = border(format);
    let frame = view_frame(format);
    let title = title_block(format);

    // Template lines without any border: no dimension is inferred.
    assert_eq!(sheet_size(&database(&frame), LAYOUT), A4, "view frame only");
    assert_eq!(
        sheet_size(&database(&title), LAYOUT),
        A4,
        "title block only"
    );
    let mut template_only: Vec<Seg> = frame.to_vec();
    template_only.extend(title);
    assert_eq!(sheet_size(&database(&template_only), LAYOUT), A4);

    // Lower border + title block: the title verticals end at y = 48, below the
    // right-border guard, so no height is inferred and the whole size falls
    // back to A4.
    let mut bottom_and_title = vec![all[0]];
    bottom_and_title.extend(title);
    assert_eq!(sheet_size(&database(&bottom_and_title), LAYOUT), A4);

    // Lower border + view frame: the frame lines start at x = 30 / y = 60, off
    // the inset grid, so no height is inferred.
    let mut bottom_and_frame = vec![all[0]];
    bottom_and_frame.extend(frame);
    assert_eq!(sheet_size(&database(&bottom_and_frame), LAYOUT), A4);

    // The complete template keeps the A3 size.
    let mut complete: Vec<Seg> = all.to_vec();
    complete.extend(frame);
    complete.extend(title);
    assert_eq!(sheet_size(&database(&complete), LAYOUT), (420.0, 297.0));
}

#[test]
fn deleting_one_border_keeps_the_size_with_the_template_still_drawn() {
    let format = crate::SheetFormat::A3;
    let all = border(format);
    let mut template: Vec<Seg> = view_frame(format).to_vec();
    template.extend(title_block(format));
    for missing in 0..4 {
        let mut segments: Vec<Seg> = all
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != missing)
            .map(|(_, segment)| *segment)
            .collect();
        segments.extend(template.iter().copied());
        let drawing = database(&segments);
        assert_eq!(
            sheet_size(&drawing, LAYOUT),
            (420.0, 297.0),
            "missing border {missing}"
        );
    }
}

#[test]
fn unrelated_paper_lines_and_other_layers_do_not_define_the_size() {
    let miscellaneous = [
        ((100.0, 100.0), (200.0, 100.0)), // horizontal, off the x = 10 grid
        ((50.0, 10.0), (200.0, 10.0)),    // lower-like, off the x = 10 grid
        ((10.0, 30.0), (10.0, 35.0)),     // short vertical
        ((12.0, 10.0), (12.0, 120.0)),    // long vertical, off the inset grid
        ((0.0, 0.0), (50.0, 50.0)),       // diagonal
    ];
    assert_eq!(sheet_size(&database(&miscellaneous), LAYOUT), A4);

    let all = border(crate::SheetFormat::A3);
    // The same border geometry on layer 1 paper space is ignored.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "1")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LAYOUT,
            name: "Sheet".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for (index, (a, b)) in all.iter().enumerate() {
        builder
            .insert_entity(line_on(
                index as u128 + 1,
                1,
                SpaceId::Paper(LAYOUT),
                *a,
                *b,
            ))
            .unwrap();
    }
    let layer_one = builder.finish().unwrap();
    assert_eq!(sheet_size(&layer_one, LAYOUT), A4);

    // The same border geometry in model space is ignored.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LAYOUT,
            name: "Sheet".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for (index, (a, b)) in all.iter().enumerate() {
        builder
            .insert_entity(line_on(index as u128 + 1, 0, SpaceId::Model, *a, *b))
            .unwrap();
    }
    let model_space = builder.finish().unwrap();
    assert_eq!(sheet_size(&model_space, LAYOUT), A4);
}

#[test]
fn title_and_view_region_follow_the_size_derived_from_the_remaining_borders() {
    let all = border(crate::SheetFormat::A3);
    // Delete the lower border: right, top and left still fix 420 x 297.
    let drawing = database(&[all[1], all[2], all[3]]);
    assert_eq!(crate::drawing_title::sheet_width(&drawing, LAYOUT), 420.0);
    assert_eq!(
        layout_view_region(&drawing, LAYOUT),
        ((30.0, 60.0), (400.0, 277.0))
    );

    let title_anchor = crate::drawing_title::DrawingTitleField::Title.anchor_on(420.0);
    assert_eq!((title_anchor.x, title_anchor.y), (293.0, 33.0));
    assert!(crate::drawing_title::anchor_matches(
        &title_anchor,
        crate::drawing_title::DrawingTitleField::Title,
        420.0
    ));
    let a4_anchor = crate::drawing_title::DrawingTitleField::Title.anchor_on(297.0);
    assert!(!crate::drawing_title::anchor_matches(
        &a4_anchor,
        crate::drawing_title::DrawingTitleField::Title,
        420.0
    ));
}

#[test]
fn drawtitle_finds_and_rewrites_a_title_field_when_the_lower_border_is_deleted() {
    let format = crate::SheetFormat::A3;
    let all = border(format);
    let kept = [all[1], all[2], all[3]];
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LAYOUT,
            name: "Sheet".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for (index, (a, b)) in kept.into_iter().enumerate() {
        builder
            .insert_entity(paper_line(index as u128 + 1, a, b))
            .unwrap();
    }
    let width = format.width();
    for (offset, field) in crate::drawing_title::DrawingTitleField::ALL
        .into_iter()
        .enumerate()
    {
        let text = match field {
            crate::drawing_title::DrawingTitleField::Title => "OLD TITLE",
            crate::drawing_title::DrawingTitleField::Sheet => "SHEET 1/1",
            crate::drawing_title::DrawingTitleField::Scale => "SCALE 1:2.00",
            crate::drawing_title::DrawingTitleField::Project => "PROJECT",
            crate::drawing_title::DrawingTitleField::Author => "AUTHOR",
            crate::drawing_title::DrawingTitleField::ProjectNumber => "PROJECT NO.",
            crate::drawing_title::DrawingTitleField::Client => "CLIENT",
            crate::drawing_title::DrawingTitleField::IssueDate => "ISSUE DATE",
        };
        builder
            .insert_entity(crate::drawing_title::text_entity(
                EntityId(100 + offset as u128),
                LAYOUT,
                field,
                width,
                text.to_string(),
                100 + offset as i64,
            ))
            .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LAYOUT);
    app.execute(
        &mut session,
        command(
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "title".into(),
                value: "A3 BOTTOM DELETED".into(),
            }),
        ),
    )
    .expect("DRAWTITLE on an A3 frame with the lower border deleted");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(crate::drawing_title::sheet_width(drawing, LAYOUT), 420.0);
    let fields = crate::drawing_title_fields(drawing, LAYOUT);
    assert_eq!(
        fields.len(),
        8,
        "all eight title fields match the A3 anchors"
    );
    assert_eq!(fields[0].value, "A3 BOTTOM DELETED");
    assert_eq!(fields[1].value, "SHEET 1/1");
    assert_eq!(fields[2].value, "SCALE 1:2.00");
    assert_eq!(fields[3].field, "project");
    assert_eq!(fields[3].value, "PROJECT");
    assert_eq!(fields[4].field, "author");
    assert_eq!(fields[4].value, "AUTHOR");
    assert_eq!(fields[5].field, "project_number");
    assert_eq!(fields[5].value, "PROJECT NO.");
    assert_eq!(fields[6].field, "client");
    assert_eq!(fields[6].value, "CLIENT");
    assert_eq!(fields[7].field, "issue_date");
    assert_eq!(fields[7].value, "ISSUE DATE");
    let entity = drawing.entity(EntityId(100)).expect("title row");
    let SemanticGeometry::Text { position, text, .. } = &entity.geometry else {
        panic!("the title row must stay a TEXT entity");
    };
    assert_eq!((position.x, position.y), (293.0, 33.0));
    assert_eq!(text, "A3 BOTTOM DELETED");
}
