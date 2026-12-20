//! `VPLAYEROVERRIDESMODE` at the display scene build: the `DisplaySettings`
//! gate reaches `build_paper_space_with_viewport_overrides` for the active
//! paper layout, so mode `1` hides a frozen layer and mode `0` shows it while
//! the stored `layer_overrides` row stays untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};
use cad_domain::{EntityId, ObjectId, Revision, SemanticGeometry, SpaceId};

const DOC: DocumentId = DocumentId(1);

fn line(id: u128, layer: LayerId, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: point(20.0, 30.0),
            end: point(80.0, 30.0),
        },
        draw_order: 1,
    }
}

fn frozen_viewport() -> PaperViewport {
    let mut layer_overrides = std::collections::BTreeMap::new();
    layer_overrides.insert(cad_domain::LayerId(1), true);
    PaperViewport {
        clip: vec![
            point(10.0, 10.0),
            point(90.0, 10.0),
            point(90.0, 60.0),
            point(10.0, 60.0),
        ],
        model_to_paper: cad_domain::Transform3::translation(point(0.0, 0.0)),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn fixture() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "WALLS")] {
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
            id: LayoutId(1),
            name: "Sheet One".into(),
            viewports: vec![frozen_viewport()],
        })
        .unwrap();
    builder
        .insert_entity(line(2, LayerId(1), SpaceId::Model))
        .unwrap();
    builder
        .insert_entity(line(3, LayerId(0), SpaceId::Model))
        .unwrap();
    let drawing = builder.finish().expect("valid fixture");
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DOC, [800.0, 600.0]),
    );
    let mut session = SessionState::new(DOC, AppMode::Work);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn emitted_entities(
    app: &Application,
    overrides_enabled: bool,
) -> std::collections::BTreeSet<u128> {
    let database = app.workspace.documents[&DOC].drawing.as_ref();
    let display = crate::render_scene::DisplaySettings {
        viewport_layer_overrides: overrides_enabled,
        ..crate::render_scene::DisplaySettings::default()
    };
    let (delta, _stats, _ranges) = crate::render_scene::build_scene_stats_with_vendor_indexed(
        database,
        TaskStamp::new(DOC, 0),
        None,
        None,
        &crate::layers::LayerOverrideSet::new(),
        cad_representation::SpaceSelection::Paper(LayoutId(1)),
        None,
        display,
        None,
    )
    .expect("paper scene builds");
    delta
        .added
        .iter()
        .flat_map(|batch| batch.sources.iter().map(|source| source.entity.0))
        .collect()
}

#[test]
pub(crate) fn vplayer_overrides_mode_gates_the_display_scene() {
    let (app, _session) = fixture();
    let enabled = emitted_entities(&app, true);
    assert!(
        enabled.contains(&3),
        "unfrozen layer 0 still draws: {enabled:?}"
    );
    assert!(
        !enabled.contains(&2),
        "mode 1 applies the viewport freeze to the display: {enabled:?}"
    );

    let disabled = emitted_entities(&app, false);
    assert!(
        disabled.contains(&2),
        "mode 0 ignores the viewport freeze and shows WALLS: {disabled:?}"
    );
    assert!(disabled.contains(&3), "mode 0 keeps unfrozen geometry");

    // The gate never edits the stored override row.
    assert_eq!(
        app.workspace.documents[&DOC]
            .drawing
            .layout(LayoutId(1))
            .expect("layout")
            .viewports[0]
            .layer_overrides
            .get(&cad_domain::LayerId(1)),
        Some(&true)
    );
}

#[test]
pub(crate) fn display_settings_default_keeps_viewport_overrides_enabled() {
    let (app, session) = fixture();
    let settings = cad_host_display(&session);
    assert!(settings.viewport_layer_overrides, "default is mode 1");
    assert!(!emitted_entities(&app, false).is_empty());
}

fn cad_host_display(session: &SessionState) -> crate::render_scene::DisplaySettings {
    // Mirror the host mapping in the one place a cad-app test can read it:
    // the session mirror is the source the host passes to `DisplaySettings`.
    crate::render_scene::DisplaySettings {
        viewport_layer_overrides: session.vplayer_overrides_mode(),
        ..crate::render_scene::DisplaySettings::default()
    }
}
