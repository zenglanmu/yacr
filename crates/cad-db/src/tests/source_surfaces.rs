//! Imported source views/sheets/viewports (`tables/source-views.json`, minor 58).
//!
//! The table is metadata only: a source row is installed by an importer and
//! survives a snapshot round trip; an empty table writes no entry.

use cad_domain::{
    DatabaseId, DocumentIdentity, Revision, SourceSurface, SourceSurfaceKind, SourceSurfaceTable,
    UnitContext,
};

use super::*;

fn table() -> SourceSurfaceTable {
    SourceSurfaceTable::from_rows(vec![
        SourceSurface {
            id: 10,
            kind: SourceSurfaceKind::View,
            name: "3D Duct".into(),
            number: None,
            parent: None,
            class: Some("DBView3d".into()),
            is_3d: Some(true),
            has_camera: true,
            source: "rvt".into(),
            restore: None,
            view: None,
        },
        SourceSurface {
            id: 20,
            kind: SourceSurfaceKind::Sheet,
            name: "Mechanical".into(),
            number: Some("M100".into()),
            parent: None,
            class: Some("DBViewSheet".into()),
            is_3d: None,
            has_camera: false,
            source: "rvt".into(),
            restore: None,
            view: None,
        },
        SourceSurface {
            id: 21,
            kind: SourceSurfaceKind::Viewport,
            name: "1".into(),
            number: None,
            parent: Some(20),
            class: Some("Viewport".into()),
            is_3d: None,
            has_camera: false,
            source: "rvt".into(),
            restore: None,
            view: None,
        },
    ])
    .expect("source table")
}

#[test]
fn source_surfaces_survive_a_snapshot_round_trip_and_earn_the_table_only_when_present() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder.set_source_surfaces(table()).expect("install");
    let db = builder.finish().expect("finish");
    assert_eq!(db.source_surfaces(), &table());

    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(0),
        )
        .expect("snapshot");
    assert!(snapshot.has_source_surfaces());
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert_eq!(reopened.source_surfaces(), &table());
}

#[test]
fn an_empty_source_table_writes_no_entry() {
    let builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let db = builder.finish().expect("finish");
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(0),
        )
        .expect("snapshot");
    assert!(!snapshot.has_source_surfaces());
}
