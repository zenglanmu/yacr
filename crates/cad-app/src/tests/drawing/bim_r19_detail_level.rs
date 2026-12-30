//! Round-19 BIM view detail level: `DETAIL <COARSE|MEDIUM|FINE>`.
//!
//! The token lives on `SessionState::view_extras.detail_level` (default
//! `Medium`) and is session-only: no database write, revision bump,
//! `cad-history` entry or `ChangeSet`. This build approximates detail level by
//! **curve chord-segment density**: `DisplaySettings` scales the `VIEWRES`
//! chord-segment ceiling (or the default 4096 budget) by 0.5/1.0/2.0 and clamps
//! it to `2..=4096`. `Medium` (scale 1.0) is byte-identical to the pre-`DETAIL`
//! display; only chord-tessellated curves change (analytic circles, arcs and
//! ellipses stay analytic).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::layers::LayerOverrideSet;
use crate::render_scene::{CadSceneController, DisplaySettings};
use cad_representation::SpaceSelection;
use cad_db::{DrawingDatabase, DrawingDatabaseBuilder};
use cad_domain::{DatabaseId, ObjectId, Revision};

fn document_drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

#[test]
fn detail_level_defaults_to_medium_and_accepts_case_insensitive_tokens() {
    let mut extras = ViewExtras::default();
    assert_eq!(extras.detail_level(), DetailLevel::Medium);
    assert_eq!(extras.detail_level().as_token(), "medium");
    assert_eq!(DetailLevel::Coarse.as_token(), "coarse");
    assert_eq!(DetailLevel::Fine.as_token(), "fine");
    assert_eq!(DetailLevel::Coarse.scale(), 0.5);
    assert_eq!(DetailLevel::Medium.scale(), 1.0);
    assert_eq!(DetailLevel::Fine.scale(), 2.0);

    for (spelling, level) in [
        ("COARSE", DetailLevel::Coarse),
        ("medium", DetailLevel::Medium),
        ("  FiNe  ", DetailLevel::Fine),
    ] {
        extras
            .set_detail_level(spelling)
            .unwrap_or_else(|error| panic!("{spelling} is admitted: {error}"));
        assert_eq!(extras.detail_level(), level, "{spelling}");
        assert_eq!(extras.detail_level().as_token(), level.as_token());
    }
}

#[test]
fn detail_level_invalid_values_are_refused_by_name_and_change_nothing() {
    let mut extras = ViewExtras::default();
    extras.set_detail_level("FINE").unwrap();
    for bad in ["", "EXTREME", "detail", "fine coarse", "FINEST", "high"] {
        let error = extras
            .set_detail_level(bad)
            .expect_err("invalid detail level must be refused");
        let text = format!("{error}");
        assert!(text.contains("detaillevel.value"), "{bad}: {text}");
        assert_eq!(
            extras.detail_level(),
            DetailLevel::Fine,
            "{bad} must not change the stored level"
        );
    }
}

#[test]
fn detail_level_command_is_session_only() {
    let (mut app, mut session) = application_with_document();
    let revision = document_drawing(&app).revision();
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Medium);

    for level in [DetailLevel::Coarse, DetailLevel::Fine, DetailLevel::Medium] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::DetailLevel,
            CommandPayload::DetailLevel(level),
        )
        .expect("DETAIL stores the session token");
        assert_eq!(session.view_extras.detail_level(), level);
        let diagnostic = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "detaillevel.set")
            .expect("a stable detaillevel.set diagnostic");
        assert!(
            diagnostic.message.contains(level.as_token()),
            "{}",
            diagnostic.message
        );
        assert!(
            diagnostic.message.contains("curve chord-segment density"),
            "the declared approximation is reported: {}",
            diagnostic.message
        );
        assert!(
            diagnostic.message.contains("was not written"),
            "{}",
            diagnostic.message
        );
        assert_eq!(
            document_drawing(&app).revision(),
            revision,
            "DETAIL writes no drawing"
        );
        assert!(!app.can_undo(&DocumentId(1)), "DETAIL records no undo step");
    }

    // A foreign payload is refused by name and leaves the token unchanged.
    let refused = execute(
        &mut app,
        &mut session,
        CommandId::DetailLevel,
        CommandPayload::ViewRes(50),
    );
    let error = format!("{}", refused.expect_err("foreign payload is refused"));
    assert!(error.contains("detaillevel.payload"), "{error}");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Medium);
}

#[test]
fn display_settings_scale_the_chord_segment_budget_without_changing_medium() {
    let default = DisplaySettings::default();
    assert_eq!(default.detail_level, DetailLevel::Medium);
    assert_eq!(default.detail_scale(), 1.0);
    assert_eq!(
        default.effective_curve_segments(),
        None,
        "the default Medium scene keeps the build's own tessellation budget"
    );

    for (level, scale, expected) in [
        (DetailLevel::Coarse, 0.5, Some(500)),
        (DetailLevel::Medium, 1.0, Some(1000)),
        (DetailLevel::Fine, 2.0, Some(2000)),
    ] {
        let settings = DisplaySettings {
            curve_segments: Some(1000),
            detail_level: level,
            ..DisplaySettings::default()
        };
        assert_eq!(settings.detail_scale(), scale, "{level:?}");
        assert_eq!(settings.effective_curve_segments(), expected, "{level:?}");
    }

    // The default session VIEWRES is 1000: Medium is byte-identical to the old
    // Some(1000) ceiling, Coarse halves it and Fine doubles it.
    let ceiling = cad_representation::viewres_segment_ceiling(1000);
    for (level, expected) in [
        (DetailLevel::Coarse, Some(500)),
        (DetailLevel::Medium, Some(1000)),
        (DetailLevel::Fine, Some(2000)),
    ] {
        let settings = DisplaySettings {
            curve_segments: Some(ceiling),
            detail_level: level,
            ..DisplaySettings::default()
        };
        assert_eq!(settings.effective_curve_segments(), expected);
    }

    // Clamps: the scaled budget is never below 2 and never above 4096.
    let low = DisplaySettings {
        curve_segments: Some(3),
        detail_level: DetailLevel::Coarse,
        ..DisplaySettings::default()
    };
    assert_eq!(low.effective_curve_segments(), Some(2));
    let high = DisplaySettings {
        curve_segments: Some(4096),
        detail_level: DetailLevel::Fine,
        ..DisplaySettings::default()
    };
    assert_eq!(high.effective_curve_segments(), Some(4096));
    // No VIEWRES ceiling: the default 4096 budget scales (Coarse 2048; Fine is
    // capped at the 4096 ceiling).
    let no_viewres_coarse = DisplaySettings {
        detail_level: DetailLevel::Coarse,
        ..DisplaySettings::default()
    };
    assert_eq!(no_viewres_coarse.effective_curve_segments(), Some(2048));
    let no_viewres_fine = DisplaySettings {
        detail_level: DetailLevel::Fine,
        ..DisplaySettings::default()
    };
    assert_eq!(no_viewres_fine.effective_curve_segments(), Some(4096));
}

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// A drawing holding one bulged polyline whose arc is chord-tessellated.
fn bulge_drawing() -> DrawingDatabase {
    use cad_db::{DbEntity, DbObject, Layer};
    use cad_domain::{EntityId, LayerId, SpaceId};

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(41));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbPolyline".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Polyline {
                points: vec![p(-100_000.0, 0.0), p(100_000.0, 0.0)],
                bulges: vec![1.0],
                closed: false,
                width: 0.0,
            },
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}

fn prepare(controller: &mut CadSceneController, db: &DrawingDatabase) {
    controller
        .prepare(
            Some(db),
            DocumentId(91),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Model,
        )
        .unwrap();
}

fn vertices(controller: &CadSceneController) -> usize {
    controller
        .ready
        .as_ref()
        .expect("prepared")
        .base
        .resident_batches()
        .expect("resident payload")
        .into_iter()
        .map(|batch| batch.vertices.len())
        .sum()
}

#[test]
fn detail_level_changes_the_built_chord_batch_and_rebuilds_the_base() {
    let db = bulge_drawing();
    let mut controller = CadSceneController::default();
    // A base ceiling below the tolerance-driven demand so the ceiling binds for
    // all three levels: 100 -> Coarse 50, Medium 100, Fine 200.
    let mut settings = DisplaySettings {
        curve_segments: Some(100),
        detail_level: DetailLevel::Medium,
        ..DisplaySettings::default()
    };
    assert!(controller.set_display_settings(settings));
    prepare(&mut controller, &db);
    let medium = vertices(&controller);
    let medium_revision = controller.ready.as_ref().unwrap().base_revision;
    assert!(medium > 7, "the arc has many chords");

    assert!(controller.set_detail_level(DetailLevel::Coarse));
    prepare(&mut controller, &db);
    let coarse = vertices(&controller);
    let coarse_revision = controller.ready.as_ref().unwrap().base_revision;
    assert!(
        coarse < medium,
        "Coarse ({coarse}) must build fewer chords than Medium ({medium})"
    );
    assert!(
        coarse_revision > medium_revision,
        "the detail-level flip is part of SceneVersion, so the base is rebuilt"
    );

    assert!(controller.set_detail_level(DetailLevel::Fine));
    prepare(&mut controller, &db);
    let fine = vertices(&controller);
    let fine_revision = controller.ready.as_ref().unwrap().base_revision;
    assert!(
        fine > medium,
        "Fine ({fine}) must build more chords than Medium ({medium})"
    );
    assert!(fine_revision > coarse_revision);

    // A repeated sync of the same settings is free (no base churn).
    settings.detail_level = DetailLevel::Fine;
    assert!(!controller.set_display_settings(settings));
    prepare(&mut controller, &db);
    assert_eq!(
        controller.ready.as_ref().unwrap().base_revision,
        fine_revision
    );
}

#[test]
fn detail_level_multiplies_the_viewres_ceiling() {
    // VIEWRES 250 gives a ceiling of 250; DETAIL scales that ceiling.
    let ceiling = cad_representation::viewres_segment_ceiling(250);
    assert_eq!(ceiling, 250);
    for (level, expected) in [
        (DetailLevel::Coarse, Some(125)),
        (DetailLevel::Medium, Some(250)),
        (DetailLevel::Fine, Some(500)),
    ] {
        let settings = DisplaySettings {
            curve_segments: Some(ceiling),
            detail_level: level,
            ..DisplaySettings::default()
        };
        assert_eq!(
            settings.effective_curve_segments(),
            expected,
            "VIEWRES 250 + {level:?}"
        );
    }
}
