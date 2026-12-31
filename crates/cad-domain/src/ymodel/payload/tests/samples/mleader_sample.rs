#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn mleader_sample() -> MultiLeaderGeometry {
    MultiLeaderGeometry::from_persisted(
        mleader_style_sample(),
        "Standard".to_string(),
        0x2000,
        MLeaderContent::Block(MLeaderBlockContent {
            block: Some(BlockId(6)),
            name: "TAG".to_string(),
            handle: Some(0x1f),
            base_point: Some(p(0.5, 0.5, 0.0)),
            location: p(10.0, 10.0, 0.0),
            scale: p(2.0, 2.0, 1.0),
            rotation: 0.5,
            connection: 1,
        }),
        MLeaderText {
            string: "NOTE".to_string(),
            location: p(10.0, 10.0, 0.0),
            rotation: 0.1,
            height: 3.0,
            width: 40.0,
            attachment_point: 2,
            left_attachment: 5,
        },
        vec![MLeaderRoot {
            leader_index: 0,
            landing_point: p(10.0, 10.0, 0.0),
            dogleg_vector: p(1.0, 0.0, 0.0),
            dogleg_length: 5.0,
        }],
        vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![p(0.0, 0.0, 0.0), p(5.0, 5.0, 0.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 17,
            arrowhead_size: 2.5,
            arrowhead_handle: Some(0x2a),
        }],
        MLeaderReserved {
            roots: vec![MLeaderRootExtras {
                root_index: 0,
                content_valid: true,
                unknown: false,
                text_attachment_direction: 1,
                breaks: vec![MLeaderBreak {
                    start: p(1.0, 1.0, 0.0),
                    end: p(2.0, 2.0, 0.0),
                }],
            }],
            lines: vec![MLeaderLineExtras {
                root_index: 0,
                line_index: 0,
                segment_index: 1,
                breaks: vec![MLeaderLineBreak {
                    segment_index: 1,
                    points: vec![MLeaderBreak {
                        start: p(3.0, 3.0, 0.0),
                        end: p(4.0, 4.0, 0.0),
                    }],
                }],
                break_info_count: 1,
                legacy_breaks: Vec::new(),
                line_color: MLeaderColor {
                    index: Some(7),
                    true_color: Some(0x00ff_00ff),
                },
                line_type_handle: Some(0x33),
                line_weight: 25,
            }],
            background: Some(MLeaderBackground {
                fill_enabled: true,
                mask_fill_on: false,
                fill_color: MLeaderColor {
                    index: None,
                    true_color: Some(0x0012_3456),
                },
                scale_factor: 1.5,
                transparency: 20,
            }),
            columns: Some(MLeaderColumns {
                column_type: 2,
                width: 10.0,
                gutter: 1.0,
                flow_reversed: true,
                sizes: vec![10.0, 12.0],
            }),
        },
        PlaneFrame {
            origin: p(1.0, 2.0, 3.0),
            u: p(0.0, 1.0, 0.0),
            v: p(-1.0, 0.0, 0.0),
            normal_reversed: true,
        },
        display_child(),
    )
}
pub(crate) fn table_cell_sample() -> TableCellGeometry {
    TableCellGeometry {
        text: "Q1".to_string(),
        text_height: 2.5,
        style_name: "Standard".to_string(),
        style: StyleId(5),
        font: Some("arial.ttf".to_string()),
        alignment: TableCellAlignment {
            horizontal: TableCellAlignH::Right,
            vertical: TableCellAlignV::Bottom,
        },
        rotation: 0.125,
        merge_width: 2,
        merge_height: 1,
        borders: TableCellBorders {
            top: TableBorder {
                visible: true,
                double_spacing: 0.1,
                color: Some([1, 2, 3]),
                lineweight_hundredths: Some(25),
                linetype: None,
            },
            right: TableBorder::VISIBLE,
            bottom: TableBorder::HIDDEN,
            left: TableBorder::default(),
        },
        text_color: Some([10, 20, 30]),
        fill_color: Some([40, 50, 60]),
        format: crate::TableCellFormat::default(),
        state: crate::TableCellState::NONE,
    }
}
pub(crate) fn table_row_style_sample() -> TableRowStyle {
    TableRowStyle {
        text_height: 3.0,
        text_style_name: "Title".to_string(),
        alignment: TableCellAlignment::DEFAULT,
        borders: TableCellBorders {
            top: TableBorder::HIDDEN,
            right: TableBorder::VISIBLE,
            bottom: TableBorder::VISIBLE,
            left: TableBorder::VISIBLE,
        },
        text_color: Some([7, 8, 9]),
        fill_color: None,
        format: crate::TableCellFormat::general(),
        rotation: 0.0,
    }
}
pub(crate) fn table_style_sample() -> TableStyleValues {
    TableStyleValues {
        name: "Standard".to_string(),
        description: "default table".to_string(),
        horizontal_margin: 0.06,
        vertical_margin: 0.06,
        text_height: 2.5,
        text_style_name: "Standard".to_string(),
        borders: TableCellBorders {
            top: TableBorder::VISIBLE,
            right: TableBorder::VISIBLE,
            bottom: TableBorder::VISIBLE,
            left: TableBorder::VISIBLE,
        },
        data_row_alignment: TableCellAlignment::DEFAULT,
        text_color: None,
        fill_color: Some([200, 200, 200]),
        title_row: Some(table_row_style_sample()),
        header_row: None,
        title_suppressed: false,
        header_suppressed: true,
        data_row_format: crate::TableCellFormat::general(),
        data_row_rotation: 0.0,
        direction: crate::TableDirection::Down,
    }
}
pub(crate) fn table_sample() -> TableGeometry {
    TableGeometry::from_persisted(
        TableFrame {
            origin: p(1.0, 2.0, 0.0),
            horizontal: p(1.0, 0.0, 0.0),
            normal: z_axis(),
        },
        vec![
            TableColumnGeometry {
                width: 20.0,
                name: "A".to_string(),
            },
            TableColumnGeometry {
                width: 30.0,
                name: "B".to_string(),
            },
        ],
        vec![
            TableRowGeometry {
                height: 5.0,
                cells: vec![table_cell_sample()],
            },
            TableRowGeometry {
                height: 6.0,
                cells: vec![
                    TableCellGeometry {
                        text: String::new(),
                        ..table_cell_sample()
                    },
                    TableCellGeometry {
                        text: "Q2".to_string(),
                        merge_width: 1,
                        ..table_cell_sample()
                    },
                ],
            },
        ],
        table_style_sample(),
        vec![
            ((0, 1), TableCellMargins::uniform(0.2)),
            (
                (1, 0),
                TableCellMargins {
                    left: Some(0.1),
                    top: None,
                    right: Some(0.3),
                    bottom: None,
                },
            ),
        ],
        "Schedule".to_string(),
        "linked table".to_string(),
        display_child(),
        vec![
            TableDisplayAppearance::border(Some([1, 2, 3]), Some(25)),
            TableDisplayAppearance::NONE,
        ],
    )
}
