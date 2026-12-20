//! Layout viewport P2 (`.ymodel` minor 67): the `PaperViewport::off` flag and
//! the drawing-header `$MAXACTVP` value round-trip, default rows stay
//! byte-identical, and the tier predicate/validation are pinned.

use super::*;
use crate::scope::TableKind;

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn viewport(off: bool) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, 5.0),
            point(0.0, 5.0),
        ],
        model_to_paper: Transform3::scale(1.0),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off,
    }
}

fn builder(off: bool, maxactvp: Option<u16>) -> DrawingDatabaseBuilder {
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
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![viewport(off)],
        })
        .unwrap();
    if let Some(value) = maxactvp {
        builder
            .set_max_act_viewports(value)
            .expect("1..=256 validates");
    }
    builder
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(1),
    )
    .expect("snapshot")
}

#[test]
fn viewport_off_round_trips_and_the_default_omits_the_key() {
    let off_db = builder(true, None).finish().expect("valid database");
    let off_snapshot = snapshot(&off_db);
    assert!(off_snapshot.has_viewport_p2());
    let rows = off_snapshot
        .tables
        .get(TableKind::Layouts)
        .expect("layouts table");
    assert_eq!(
        rows[0]["viewports"][0]["off"],
        serde_json::Value::Bool(true)
    );
    let hydrated = DrawingDatabase::from_snapshot(&off_snapshot).expect("hydrate");
    let row = &hydrated.layout(LayoutId(1)).expect("layout").viewports[0];
    assert!(row.off, "off survived the round trip");
    let again = snapshot(&hydrated);
    assert_eq!(
        off_snapshot.tables.get(TableKind::Layouts),
        again.tables.get(TableKind::Layouts)
    );

    let on_db = builder(false, None).finish().expect("valid database");
    let on_snapshot = snapshot(&on_db);
    assert!(!on_snapshot.has_viewport_p2());
    let plain_row = &on_snapshot.tables.get(TableKind::Layouts).unwrap()[0]["viewports"][0];
    assert!(
        plain_row.get("off").is_none(),
        "an on viewport omits `off` and keeps its pre-67 bytes"
    );
    let hydrated = DrawingDatabase::from_snapshot(&on_snapshot).expect("hydrate");
    assert!(!hydrated.layout(LayoutId(1)).unwrap().viewports[0].off);
}

#[test]
fn maxactvp_round_trips_default_is_omitted_and_range_is_enforced() {
    let default_db = builder(false, None).finish().expect("valid database");
    assert_eq!(default_db.max_act_viewports(), 64);
    let default_snapshot = snapshot(&default_db);
    assert!(!default_snapshot.has_viewport_p2());
    assert!(
        default_snapshot.header.variables.get("maxactvp").is_none(),
        "the default 64 omits the header key"
    );

    let custom_db = builder(false, Some(32)).finish().expect("valid database");
    let custom_snapshot = snapshot(&custom_db);
    assert!(custom_snapshot.has_viewport_p2());
    assert_eq!(custom_snapshot.header.variables["maxactvp"], 32);
    let hydrated = DrawingDatabase::from_snapshot(&custom_snapshot).expect("hydrate");
    assert_eq!(hydrated.max_act_viewports(), 32);

    let mut out_of_range = custom_snapshot.clone();
    out_of_range.header.variables["maxactvp"] = serde_json::Value::from(300);
    let error = DrawingDatabase::from_snapshot(&out_of_range)
        .expect_err("a stored MAXACTVP outside 1..=256 is refused");
    assert!(
        error.to_string().contains("maxactvp"),
        "the refusal names the variable: {error}"
    );

    let mut db = builder(false, None).finish().expect("valid database");
    let before = db.revision();
    for bad in [0u16, 257u16] {
        let error = db
            .set_max_act_viewports(bad, TransactionId(1), "bad")
            .expect_err("out-of-range MAXACTVP is refused");
        assert!(
            error.to_string().contains("maxactvp.out_of_range"),
            "{error}"
        );
    }
    assert_eq!(db.revision(), before, "refusals change nothing");

    let change = db
        .set_max_act_viewports(16, TransactionId(2), "set maxactvp")
        .expect("16 is legal");
    assert_eq!(change.after, Revision(before.0 + 1), "one revision bump");
    assert!(change.scope.header, "a header-only change");
    assert_eq!(db.max_act_viewports(), 16);
    let repeat = db
        .set_max_act_viewports(16, TransactionId(3), "repeat")
        .expect("matching value is a no-op");
    assert_eq!(repeat.before, repeat.after);
    assert_eq!(db.revision(), change.after);
}
