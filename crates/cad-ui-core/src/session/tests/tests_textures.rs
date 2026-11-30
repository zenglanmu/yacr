//! The materials library's document-texture read (`cad_textures` /
//! `kind: "textures"`).
//!
//! Contract level: no GUI, no GPU.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_textures_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    assert_eq!(
        HostReadRequest::Textures.kind(),
        crate::texture::TEXTURES_KIND
    );
    assert_eq!(
        serde_json::to_value(&HostReadRequest::Textures).unwrap(),
        serde_json::json!({ "kind": "textures" })
    );
    let decoded: HostReadRequest =
        serde_json::from_value(serde_json::json!({ "kind": "textures" })).expect("decode");
    assert_eq!(decoded, HostReadRequest::Textures);
    let answer = HostReadAnswer::Textures(crate::texture::TexturesResponse::default());
    assert!(matches!(answer, HostReadAnswer::Textures(_)));
    assert_eq!(
        no_seam_refusal(&HostReadRequest::Textures),
        crate::texture::TEXTURES_UNSUPPORTED
    );

    let session = fresh_session();
    let list = session.textures();
    assert!(
        list.textures.is_empty(),
        "no document, no fabricated textures"
    );
    assert_eq!(list.total, 0);
    assert!(!list.truncated);
}

#[test]
fn the_wire_row_copies_the_host_texture_fields() {
    use crate::texture::TexturesResponse;
    let wire = TexturesResponse::from_host(cad_host::TextureList {
        rows: vec![cad_host::TextureListRow {
            key: "0123456789abcdef0123456789abcdef.png".into(),
            bytes: 42,
        }],
        total: 1,
        truncated: false,
    });
    assert_eq!(wire.textures.len(), 1);
    assert_eq!(wire.textures[0].bytes, 42);
    assert_eq!(wire.textures[0].key, "0123456789abcdef0123456789abcdef.png");
    assert_eq!(wire.total, 1);
}
