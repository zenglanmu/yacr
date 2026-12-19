#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn press_pull_routes_to_its_one_pick_tool_and_the_host_refuses_without_a_modeler() {
    // PRESSPULL graduated in 2026-11-25: it is the same one-pick shape as
    // CHAMFEREDGE, routed through `BeginDraw(PressPull)`. This synthetic session
    // has no solid modeler, so the host's tool-start gate answers the stable
    // capability refusal before any capture is armed.
    assert_eq!(
        normalize_command("PRESSPULL"),
        Some(CommandId::Extended(ExtendedCommandId::PressPull))
    );
    assert!(admissible_names().contains(&"PRESSPULL"));
    assert!(CommandId::Extended(ExtendedCommandId::PressPull).requires_work_mode());
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("PRESSPULL").unwrap_err();
    assert!(
        error.contains("unsupported-runtime: solid-modeler"),
        "the router started the tool, whose start gate refused by name: {error}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "a refused start arms no capture"
    );
}
#[test]
pub(crate) fn the_layer_table_selectors_and_the_newlayer_synonym_are_admitted() {
    // The three structural layer commands are canonical selectors with a real
    // `CommandId`, and all three are Work-only like every other database write.
    for (selector, id) in [
        ("CREATELAYER", CommandId::CreateLayer),
        ("RENAMELAYER", CommandId::RenameLayer),
        ("DELETELAYER", CommandId::DeleteLayer),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert!(admissible_names().contains(&selector), "{selector}");
        assert!(id.requires_work_mode(), "{id:?} must be Work-only");
    }
    // `NEWLAYER` is the project's word synonym for create (there is no AutoCAD
    // command of that name); it only normalizes onto the canonical selector.
    assert_eq!(normalize_command("NEWLAYER"), Some(CommandId::CreateLayer));
    assert_eq!(canonical_command_name(" newlayer "), Some("CREATELAYER"));
    // A bare structural selector carries no name, so the application layer
    // refuses it explicitly (the panel/IPC path supplies the payload).
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert!(session.command("CREATELAYER").is_err());
}
#[test]
pub(crate) fn layoff_is_admitted_and_layon_is_the_restore_alias() {
    // LAYOFF is LAYISO's sibling: a canonical selector with a real `CommandId`,
    // payload-free (the selection is the input) and **not** Work-only — it is a
    // session view operation, so a Viewer may turn layers off.
    assert_eq!(normalize_command("LAYOFF"), Some(CommandId::LayOff));
    assert_eq!(normalize_command(" layoff "), Some(CommandId::LayOff));
    assert_eq!(canonical_command_name("LAYOFF"), Some("LAYOFF"));
    assert!(admissible_names().contains(&"LAYOFF"));
    assert!(
        !CommandId::LayOff.requires_work_mode(),
        "LAYOFF is session view state, not a database edit"
    );
    // It is neither a measurement selector nor a zoom step, so no earlier lookup
    // table can shadow it.
    assert_eq!(measurement_selector_kind("LAYOFF"), None);
    assert_eq!(zoom_step_factor("LAYOFF"), None);
    // LAYON carries **no** `CommandId`: it is an alias of the one "clear every
    // override" path (`RESTORELAYERS`), exactly like LAYUNISO.
    assert_eq!(normalize_command("LAYON"), Some(CommandId::RestoreLayers));
    assert_eq!(canonical_command_name("LAYON"), Some("RESTORELAYERS"));
    assert!(admissible_names().contains(&"LAYON"));
    assert_eq!(command_name(CommandId::LayOff), Some("LAYOFF"));
}
#[test]
pub(crate) fn layerp_is_its_own_previous_state_command_not_a_restore_alias() {
    // `LAYERP` is AutoCAD's previous layer state. It used to be an alias of
    // `RESTORELAYERS` (which clears **every** override) — that silently threw the
    // previous state away instead of restoring it. It is now a canonical selector
    // with a real `CommandId`, and the alias row is gone.
    assert_eq!(normalize_command("LAYERP"), Some(CommandId::LayerPrevious));
    assert_eq!(
        normalize_command(" layerp "),
        Some(CommandId::LayerPrevious)
    );
    assert_eq!(canonical_command_name("LAYERP"), Some("LAYERP"));
    assert_eq!(command_name(CommandId::LayerPrevious), Some("LAYERP"));
    assert!(admissible_names().contains(&"LAYERP"));
    // No alias maps onto `LAYERP`'s target through the alias table any more, so
    // `canonical_command_name` reaches it through `COMMAND_TABLE` only.
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "LAYERP"),
        "LAYERP must not be an alias row"
    );
    assert!(
        !COMMAND_ALIASES
            .iter()
            .any(|(_, target)| *target == "LAYERP"),
        "no alias may point at LAYERP"
    );
    // The other two restores keep resolving to the one clear path.
    for alias in ["LAYUNISO", "LAYON"] {
        assert_eq!(
            normalize_command(alias),
            Some(CommandId::RestoreLayers),
            "{alias}"
        );
    }
    // It is a session view operation, so a Viewer may run it.
    assert!(!CommandId::LayerPrevious.requires_work_mode());
    // It is neither a measurement selector nor a zoom step.
    assert_eq!(measurement_selector_kind("LAYERP"), None);
    assert_eq!(zoom_step_factor("LAYERP"), None);
}
#[test]
pub(crate) fn area_object_is_a_canonical_multiword_selector_distinct_from_area() {
    // `AREA OBJECT` is our selection-based exact area of one closed object; the
    // bare `AREA` stays the interactive point measurement. Distinct names, no
    // alias between them, no measurement-selector collision.
    assert_eq!(
        normalize_command("AREA OBJECT"),
        Some(CommandId::AreaObject)
    );
    assert_eq!(
        normalize_command(" area object "),
        Some(CommandId::AreaObject)
    );
    assert_eq!(canonical_command_name("AREA OBJECT"), Some("AREA OBJECT"));
    assert_eq!(command_name(CommandId::AreaObject), Some("AREA OBJECT"));
    assert!(admissible_names().contains(&"AREA OBJECT"));
    assert_eq!(
        measurement_selector_kind("AREA"),
        Some(cad_app::MeasurementToolKind::Area),
        "the bare selector keeps its interactive point meaning"
    );
    assert_eq!(measurement_selector_kind("AREA OBJECT"), None);
    // The multi-word name is not an argument form either: `AREA` takes no typed
    // argument, so the vocabulary must not split it into `AREA` + `OBJECT`.
    assert_eq!(typed_command_argument("AREA OBJECT"), None);
    // Work-only like the other measurement commands (it needs Work to measure).
    assert!(CommandId::AreaObject.requires_work_mode());
    // No alias spells it.
    assert!(
        !COMMAND_ALIASES
            .iter()
            .any(|(alias, _)| *alias == "AREA OBJECT"),
        "AREA OBJECT must be canonical, not an alias"
    );
}
#[test]
pub(crate) fn reserved_drawing_names_are_not_measurement_selectors() {
    // `SNAP` is a real command now (grid snap, F9), but it is **not** a
    // measurement selector and must not shadow one. `ANGLE` is not an AutoCAD
    // command at all (the real ones are `DIMANGULAR`/`MEASUREGEOM`), so it must
    // not shadow anything. `PLINE` is now the polyline **draw** selector
    // (`COMMAND_TABLE` → `BeginDraw(Polyline)`), never a measurement selector;
    // the explicit measurement selectors are `MEASUREPOLYLINE` / `MEASUREANGLE`.
    assert_eq!(normalize_command("SNAP"), Some(CommandId::ToggleSnapGrid));
    assert_eq!(measurement_selector_kind("SNAP"), None);
    assert_eq!(canonical_command_name("ANGLE"), None);
    assert_eq!(normalize_command("ANGLE"), None);
    assert!(!admissible_names().contains(&"ANGLE"));
    assert_eq!(normalize_command("PLINE"), Some(CommandId::CreatePolyline));
    assert_eq!(measurement_selector_kind("PLINE"), None);
    assert!(admissible_names().contains(&"PLINE"));
    // An unbound name is refused before the host, leaving the tool untouched.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert!(session.command("ANGLE").is_err());
    assert_eq!(session.snapshot(None, None, 0).tool, None);
    for selector in ["MEASUREPOLYLINE", "MEASUREANGLE"] {
        assert!(
            admissible_names().contains(&selector),
            "{selector} must be advertised"
        );
        assert_eq!(canonical_command_name(selector), Some(selector));
    }
}
#[test]
pub(crate) fn admissible_names_cover_the_vocabulary_exactly_once() {
    let names = admissible_names();
    // Every canonical `CommandId` selector is advertised.
    for (canonical, _) in COMMAND_TABLE {
        assert!(
            names.contains(canonical),
            "{canonical} missing from the admissible list"
        );
    }
    // Every interaction-only selector (measurement kinds + zoom steps) is
    // advertised, so the frontend enables them without a second list.
    for (selector, _) in MEASUREMENT_SELECTORS {
        assert!(
            names.contains(selector),
            "{selector} missing from the admissible list"
        );
    }
    for (selector, _) in ZOOM_STEP_SELECTORS {
        assert!(
            names.contains(selector),
            "{selector} missing from the admissible list"
        );
    }
    // Every alias is advertised (an alias is a name the host admits).
    for (alias, canonical) in COMMAND_ALIASES {
        assert!(
            names.contains(alias),
            "{alias} missing from the admissible list"
        );
        assert!(names.contains(canonical), "{canonical} missing");
    }
    // No duplicates: a frontend may build a set from this list.
    let unique: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len(), "duplicate admissible name");
    // Every advertised name is actually admitted by the normalizer.
    for name in &names {
        assert!(
            canonical_command_name(name).is_some(),
            "{name} is advertised but does not normalize"
        );
    }
}
/// The measurement selector table is exhaustive over [`cad_app::MeasurementToolKind`]
/// and shares no name with any other selector family.
///
/// `MEASUREMENT_SELECTORS` is hand-written, so without this contract a fifth
/// `MeasurementToolKind` could silently have no selector and a measurement
/// button would start the wrong algorithm. `MeasurementToolKind::key` is an
/// exhaustive `match` in `cad-app` (no wildcard arm), so a new variant cannot
/// compile until it is listed there and in `ALL`; this test then fails until
/// every kind is covered exactly once. The disjointness is a **tested
/// invariant**, not prose: `CadSession::command` resolves the measurement
/// selectors *before* `normalize_command`, so a name shared with
/// `COMMAND_TABLE`, an alias or `ZOOM_STEP_SELECTORS` would silently prefer the
/// measurement path. No such collision exists today.
///
/// ## Distance is the one kind whose selector lives in `COMMAND_TABLE`
///
/// 2026-12-19: `DIST` is the official distance-measurement name and it is now the
/// canonical selector of [`CommandId::Measure`] — the very command the old
/// `MEASURE` spelling dispatched. The tool did not move: `interaction_request_for`
/// still turns that id into `BeginMeasurement(Distance)`. Listing `DIST` in both
/// tables would be the one shared name this test forbids (and the session would
/// silently prefer the measurement path), so the kind's coverage is asserted
/// against the command table here instead. `MEASURE` became the drawing command
/// (`CommandId::MeasurePoints`), which is why it is no longer the Distance
/// selector.
#[test]
pub(crate) fn measurement_selectors_are_exhaustive_and_disjoint_from_the_command_vocabulary() {
    // No missing, no extra, no duplicate: one selector per kind, and each
    // selector resolves back to exactly its own kind. Distance's selector is the
    // `DIST` command-table row, so the interaction-only table is one row shorter
    // than the kind list.
    assert_eq!(
        MEASUREMENT_SELECTORS.len() + 1,
        cad_app::MeasurementToolKind::ALL.len(),
        "MEASUREMENT_SELECTORS must cover MeasurementToolKind::ALL one-to-one \
         (plus the command-table `DIST` row for Distance)"
    );
    for kind in cad_app::MeasurementToolKind::ALL {
        let selectors: Vec<&str> = MEASUREMENT_SELECTORS
            .iter()
            .filter(|(_, mapped)| *mapped == kind)
            .map(|(name, _)| *name)
            .collect();
        if kind == cad_app::MeasurementToolKind::Distance {
            // `DIST` is a command (`CommandId::Measure`); it must not appear in
            // the interaction-only table, and its command must route to the
            // Distance capture (the tool did not move, only its name did).
            assert!(
                selectors.is_empty(),
                "DIST lives in COMMAND_TABLE, not MEASUREMENT_SELECTORS: {selectors:?}"
            );
            assert_eq!(normalize_command("DIST"), Some(CommandId::Measure));
            assert_eq!(measurement_selector_kind("DIST"), None);
            assert_eq!(
                crate::session::commands::interaction_request_for(CommandId::Measure),
                Some(cad_app::interaction::InteractionRequest::BeginMeasurement(
                    cad_app::MeasurementToolKind::Distance
                )),
                "DIST must start the Distance capture"
            );
            // `MEASURE` is the drawing command now, never a measurement selector.
            assert_eq!(measurement_selector_kind("MEASURE"), None);
            assert_eq!(normalize_command("MEASURE"), Some(CommandId::MeasurePoints));
            continue;
        }
        assert_eq!(
            selectors.len(),
            1,
            "{kind:?} must have exactly one selector: {selectors:?}"
        );
        assert_eq!(measurement_selector_kind(selectors[0]), Some(kind));
        assert_eq!(canonical_command_name(selectors[0]), Some(selectors[0]));
        assert_eq!(
            normalize_command(selectors[0]),
            None,
            "carries no CommandId"
        );
    }
    let unique: std::collections::BTreeSet<&str> = MEASUREMENT_SELECTORS
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        unique.len(),
        MEASUREMENT_SELECTORS.len(),
        "duplicate measurement selector name"
    );

    // Disjoint from every other selector family (the lookup-order invariant).
    for (name, _) in MEASUREMENT_SELECTORS {
        assert!(
            !COMMAND_TABLE.iter().any(|(candidate, _)| candidate == name),
            "{name} collides with COMMAND_TABLE (would silently prefer the measurement path)"
        );
        assert!(
            !COMMAND_ALIASES.iter().any(|(alias, _)| alias == name),
            "{name} collides with a COMMAND_ALIASES alias"
        );
        assert!(
            !COMMAND_ALIASES
                .iter()
                .any(|(_, canonical)| canonical == name),
            "{name} is an alias target and would shadow the measurement dispatch"
        );
        assert!(
            !ZOOM_STEP_SELECTORS
                .iter()
                .any(|(candidate, _)| candidate == name),
            "{name} collides with ZOOM_STEP_SELECTORS"
        );
    }
}
