//! The document texture library read: keys and byte sizes, bounded, no decode.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayerId};

fn install_textures(core: &HostCore, keys: &[(&str, &[u8])]) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (key, bytes) in keys {
        builder
            .insert_texture(*key, std::sync::Arc::from(*bytes))
            .expect("valid texture key");
    }
    let drawing = std::sync::Arc::new(builder.finish().unwrap());
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the host has a document")
        .drawing = drawing;
}

#[test]
fn the_texture_library_lists_every_document_key_and_size() {
    let core = core();
    let key = "0123456789abcdef0123456789abcdef.png";
    install_textures(&core, &[(key, b"png-bytes")]);
    let list = core.textures();
    assert_eq!(list.total, 1);
    assert!(!list.truncated);
    assert_eq!(list.rows.len(), 1);
    assert_eq!(list.rows[0].key, key);
    assert_eq!(list.rows[0].bytes, 9);
}

#[test]
fn no_document_answers_an_empty_texture_library() {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.application.workspace.documents.clear();
    }
    let list = core.textures();
    assert_eq!(list.total, 0);
    assert!(list.rows.is_empty());
    assert!(!list.truncated);
}
