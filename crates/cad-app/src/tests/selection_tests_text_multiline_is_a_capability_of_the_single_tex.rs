#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn text_multiline_is_a_capability_of_the_single_text_target() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(3));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity_typed(
        1,
        "AcDbText",
        text_geometry("ONE"),
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity_typed(
        2,
        "AcDbMText",
        text_geometry("TWO\\PTHREE"),
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity_typed(
        3,
        "AcDbMLeader",
        leader_geometry(Some("LEADER\\PNOTE")),
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity_typed(
        4,
        "AcDbMLeader",
        leader_geometry(None),
        LayerId(0),
    ))
    .unwrap();
    let database = b.finish().unwrap();
    let doc = DocumentId(3);

    let props = |refs: Vec<SelectionRef>| {
        SelectionProperties::extract(&database, &SelectionSet::from_refs(refs))
    };
    let single = |entity: u128| props(vec![ref_of(doc, EntityId(entity))]);

    // AcDbText: editable, single-line.
    let text = single(1);
    assert_eq!(text.text.as_deref(), Some("ONE"));
    assert!(!text.text_multiline);

    // AcDbMText: editable, multiline (the raw `\P` is preserved).
    let mtext = single(2);
    assert_eq!(mtext.text.as_deref(), Some("TWO\\PTHREE"));
    assert!(mtext.text_multiline);

    // A MULTILEADER with text content is multiline.
    let leader = single(3);
    assert_eq!(leader.text.as_deref(), Some("LEADER\\PNOTE"));
    assert!(leader.text_multiline);

    // A content-less leader has nothing editable, so no capability.
    let empty_leader = single(4);
    assert_eq!(empty_leader.text, None);
    assert!(!empty_leader.text_multiline);

    // No selection: `text: null` and `text_multiline: false`.
    let none = props(Vec::new());
    assert_eq!(none.text, None);
    assert!(!none.text_multiline);

    // A multi-selection is never one object's text target.
    let multi = props(vec![ref_of(doc, EntityId(1)), ref_of(doc, EntityId(2))]);
    assert_eq!(multi.text, None);
    assert!(!multi.text_multiline);

    // An unresolved entity has no text capability to report.
    let unresolved = single(999);
    assert_eq!(unresolved.text, None);
    assert!(!unresolved.text_multiline);

    // An instance path never reaches into block internals.
    let instance = props(vec![SelectionRef {
        instance: InstancePath(vec![EntityId(1)]),
        ..ref_of(doc, EntityId(2))
    }]);
    assert_eq!(instance.text, None);
    assert!(!instance.text_multiline);
}
