//! The additive `xref_dependent` / `viewport_overridden` row facts behind the
//! Layer Properties Manager's predefined `Xref` and `Viewport Overrides` filters.
//!
//! Both are read from the drawing's own stored state: the layer table's
//! xref-dependent attribute and each paper viewport's `layer_overrides` map.
//! Neither is inferred from the other, and neither changes `visible` or the
//! session's temporary `overridden` flag.

#![allow(unused_imports, unused_macros)]
use super::*;

fn viewport(overrides: &[(u128, bool)]) -> cad_db::PaperViewport {
    cad_db::PaperViewport {
        clip: vec![
            cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            cad_domain::Point3 {
                x: 100.0,
                y: 50.0,
                z: 0.0,
            },
            cad_domain::Point3 {
                x: 100.0,
                y: 0.0,
                z: 0.0,
            },
        ],
        model_to_paper: cad_domain::Transform3::scale(100.0),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides: overrides
            .iter()
            .map(|(layer, frozen)| (cad_domain::LayerId(*layer), *frozen))
            .collect(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn session_with_origin_flags() -> CadSession {
    let session = fresh_session();
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name) in [
        (0u128, "0"),
        (1, "XREF_WALLS"),
        (2, "VP_THAWED"),
        (3, "SECOND_LAYOUT"),
        (4, "FALSE_ONLY"),
    ] {
        builder
            .insert_layer(cad_db::Layer {
                id: cad_domain::LayerId(id),
                name: name.to_string(),
                visible: true,
            })
            .expect("origin fixture layer inserts");
    }
    builder
        .set_layer_attributes(
            cad_domain::LayerId(1),
            cad_db::LayerAttributes {
                xref_dependent: true,
                ..cad_db::LayerAttributes::default()
            },
        )
        .expect("xref-dependent flag stores");
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Layout1".into(),
            viewports: vec![viewport(&[(1, true), (2, false), (4, false)])],
        })
        .expect("first layout inserts");
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(2),
            name: "Layout2".into(),
            viewports: vec![viewport(&[(2, true), (3, true)])],
        })
        .expect("second layout inserts");
    let drawing = builder.finish().expect("origin fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
    }
    session
}

#[test]
fn xref_dependent_is_projected_from_the_layer_attribute_flag() {
    let session = session_with_origin_flags();
    let layers = session.layers().expect("layers");
    assert!(row(&layers, "XREF_WALLS").xref_dependent);
    // A row whose stored attributes have the default flag is not an xref layer.
    assert!(!row(&layers, "0").xref_dependent);
    assert!(!row(&layers, "VP_THAWED").xref_dependent);
    assert!(!row(&layers, "SECOND_LAYOUT").xref_dependent);
    assert!(!row(&layers, "FALSE_ONLY").xref_dependent);
}

#[test]
fn viewport_overridden_is_projected_from_every_layouts_viewport_maps() {
    let session = session_with_origin_flags();
    let layers = session.layers().expect("layers");
    // Frozen in Layout1's viewport.
    assert!(row(&layers, "XREF_WALLS").viewport_overridden);
    // `false` in Layout1 and `true` in Layout2: any layout's stored freeze counts.
    assert!(row(&layers, "VP_THAWED").viewport_overridden);
    // Frozen only in the second layout.
    assert!(row(&layers, "SECOND_LAYOUT").viewport_overridden);
    // No viewport stores an override for the default layer.
    assert!(!row(&layers, "0").viewport_overridden);
    // A stored `false` entry means the same as an absent key: not frozen in
    // that viewport, so it is not a viewport override.
    assert!(!row(&layers, "FALSE_ONLY").viewport_overridden);
}

#[test]
fn viewport_overrides_are_not_the_session_temporary_override_or_global_flag() {
    let session = session_with_origin_flags();
    let layers = session.layers().expect("layers");
    let xref = row(&layers, "XREF_WALLS");
    // Per-viewport freeze is not the session visibility override, not the
    // global frozen flag, and does not hide the layer in the layer table.
    assert!(!xref.overridden);
    assert!(!xref.frozen);
    assert!(xref.visible);
    assert!(xref.database_visible);
    assert_eq!(layers.overridden, 0);
}
