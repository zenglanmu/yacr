#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn empty_and_illegal_names_are_refused_before_any_mutation() {
    let mut db = table_db();
    let start = db.revision();
    for bad in ["   ", "a/b", "a:b"] {
        let row = style(7, bad, &[]);
        let error = db
            .apply_style_table_changes(
                "bad name",
                TransactionId(1),
                StyleTableChanges {
                    styles: &[(StyleId(7), Some(row))],
                    ..Default::default()
                },
            )
            .unwrap_err();
        let text = format!("{error}");
        assert!(
            text.contains("style.name_empty") || text.contains("style.name_illegal_char"),
            "{text}"
        );
    }
    assert_eq!(db.revision(), start);
    assert!(db.style(StyleId(7)).is_none());
}
#[test]
pub(crate) fn a_referenced_text_style_cannot_be_deleted() {
    let mut db = table_db();
    let error = db
        .apply_style_table_changes(
            "delete in use",
            TransactionId(1),
            StyleTableChanges {
                styles: &[(StyleId(1), None)],
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(format!("{error}").contains("style.in_use"), "{error}");

    // A text style named by DIMTXSTY is referenced too.
    let error = db
        .apply_style_table_changes(
            "delete standard",
            TransactionId(2),
            StyleTableChanges {
                styles: &[(StyleId(0), None)],
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(format!("{error}").contains("style.in_use"), "{error}");
    assert!(db.style(StyleId(0)).is_some());
}
#[test]
pub(crate) fn renaming_a_text_style_retargets_dim_and_leader_names_in_one_revision() {
    let mut db = table_db();
    let mut leader = MLeaderStyle::standard_metric(MLeaderStyleId(0));
    leader.text_style_name = "Standard".into();
    db.apply_style_table_changes(
        "seed leader",
        TransactionId(1),
        StyleTableChanges {
            mleader_styles: &[(MLeaderStyleId(0), Some(leader))],
            ..Default::default()
        },
    )
    .unwrap();
    // The seed batch is itself one revision; capture the state it leaves.
    let start = db.revision();
    let mut style_row = db.style(StyleId(0)).unwrap().clone();
    style_row.name = "Body".into();
    let mut dim = db.dim_style(DimStyleId(0)).unwrap().clone();
    dim.text_style_name = "Body".into();
    let mut leader_row = db.mleader_style(MLeaderStyleId(0)).unwrap().clone();
    leader_row.text_style_name = "Body".into();
    let change = db
        .apply_style_table_changes(
            "cascade rename",
            TransactionId(2),
            StyleTableChanges {
                styles: &[(StyleId(0), Some(style_row))],
                dim_styles: &[(DimStyleId(0), Some(dim))],
                mleader_styles: &[(MLeaderStyleId(0), Some(leader_row))],
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(change.after, Revision(start.0 + 1), "one revision");
    assert_eq!(db.style(StyleId(0)).unwrap().name, "Body");
    assert_eq!(db.dim_style(DimStyleId(0)).unwrap().text_style_name, "Body");
    assert_eq!(
        db.mleader_style(MLeaderStyleId(0)).unwrap().text_style_name,
        "Body"
    );
}
#[test]
pub(crate) fn both_standard_rows_are_undeletable_and_names_resolve_by_index() {
    let mut db = table_db();
    for error in [
        db.apply_style_table_changes(
            "delete dim standard",
            TransactionId(1),
            StyleTableChanges {
                dim_styles: &[(DimStyleId(0), None)],
                ..Default::default()
            },
        )
        .unwrap_err(),
        db.apply_style_table_changes(
            "delete leader standard",
            TransactionId(2),
            StyleTableChanges {
                mleader_styles: &[(MLeaderStyleId(0), None)],
                ..Default::default()
            },
        )
        .unwrap_err(),
    ] {
        let text = format!("{error}");
        assert!(
            text.contains("standard_undeletable"),
            "expected the Standard refusal, got {text}"
        );
    }

    // Renaming a dim style moves its exact-name index entry.
    let mut fancy = db.dim_style(DimStyleId(1)).unwrap().clone();
    fancy.name = "Detail".into();
    db.apply_style_table_changes(
        "rename dim",
        TransactionId(3),
        StyleTableChanges {
            dim_styles: &[(DimStyleId(1), Some(fancy))],
            ..Default::default()
        },
    )
    .unwrap();
    assert!(db.dim_style_by_name("Fancy").is_none());
    assert_eq!(db.dim_style_by_name("Detail").unwrap().id, DimStyleId(1));
    // Case-insensitive fallback still resolves through the table scan.
    assert_eq!(db.dim_style_by_name("detail").unwrap().id, DimStyleId(1));
}
#[test]
pub(crate) fn duplicate_keys_and_delete_of_a_missing_row_are_refused() {
    let mut db = table_db();
    let start = db.revision();
    let error = db
        .apply_style_table_changes(
            "twice",
            TransactionId(1),
            StyleTableChanges {
                styles: &[(StyleId(0), None), (StyleId(0), None)],
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(format!("{error}").contains("twice"), "{error}");

    let error = db
        .apply_style_table_changes(
            "missing",
            TransactionId(2),
            StyleTableChanges {
                styles: &[(StyleId(42), None)],
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(format!("{error}").contains("unknown_id"), "{error}");
    assert_eq!(db.revision(), start);
}
