//! `.las` single-state codec + `LAYERSTATE IMPORT` command contracts.
//!
//! The codec is strict and bounded (line-numbered refusals, LASF content
//! sniff, raw 290/440 handling); the command validates every layer/linetype
//! against the drawing and installs the state in one session-store write, with
//! no layer-table revision or undo step (the same semantics as `LAYERSTATE
//! SAVE`).

use super::laydel::layers;
use super::*;
use crate::{
    decode_layer_state_las, encode_layer_state_las, LasLayerData, LasLayerRow, LasLayerState,
    LayerStateImportCommand,
};
use cad_db::{LayerColor, LayerLineWeight};

fn sample_attributes() -> LayerAttributes {
    LayerAttributes {
        off: true,
        frozen: false,
        frozen_in_new_viewport: true,
        locked: true,
        xref_dependent: false,
        plottable: false,
        color: LayerColor {
            aci: Some(4),
            rgb: [0, 255, 255],
        },
        linetype: "Continuous".into(),
        lineweight: LayerLineWeight::Hundredths(35),
        opacity: 1.0,
        plot_style: Some("Normal".into()),
    }
}

fn sample_las_bytes() -> Vec<u8> {
    encode_layer_state_las(
        "Plan A",
        "from export",
        363,
        1,
        "0",
        &[
            LasLayerData {
                name: "0".into(),
                attributes: LayerAttributes::default(),
            },
            LasLayerData {
                name: "WALLS".into(),
                attributes: sample_attributes(),
            },
        ],
    )
    .expect("sample state encodes")
}

fn sample_state() -> LasLayerState {
    LasLayerState {
        name: "Plan A".into(),
        description: "from export".into(),
        restore_mask: 363,
        space_raw: 1,
        current_layer: "0".into(),
        layers: vec![
            LasLayerRow {
                name: "0".into(),
                off: false,
                frozen: false,
                frozen_in_new_viewport: false,
                locked: false,
                plottable: true,
                color_aci: 7,
                lineweight: LayerLineWeight::ByLayer,
                linetype: "Continuous".into(),
                plot_style: String::new(),
                transparency_raw: 0,
            },
            LasLayerRow {
                name: "WALLS".into(),
                off: true,
                frozen: false,
                frozen_in_new_viewport: true,
                locked: true,
                plottable: false,
                color_aci: 4,
                lineweight: LayerLineWeight::Hundredths(35),
                linetype: "Continuous".into(),
                plot_style: "Normal".into(),
                transparency_raw: 0,
            },
        ],
    }
}

fn import(
    app: &mut Application,
    session: &mut SessionState,
    state: LasLayerState,
    replace: bool,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Import(LayerStateImportCommand {
            state,
            replace,
        })),
    )
}

#[test]
fn las_codec_round_trips_the_supported_single_state_shape() {
    let bytes = sample_las_bytes();
    let text = std::str::from_utf8(&bytes).expect("UTF-8 text");
    assert!(text.starts_with("0\nLAYERSTATEDICTIONARY\n0\nLAYERSTATE\n1\nPlan A\n"));
    assert!(text.contains("91\n363\n301\nfrom export\n290\n1\n302\n0\n"));
    assert!(text.contains("8\nWALLS\n90\n21\n62\n4\n370\n35\n6\nContinuous\n2\nNormal\n440\n0\n"));
    let state = decode_layer_state_las(&bytes).expect("strict decode");
    assert_eq!(state, sample_state());
    // Re-encoding the decoded state is byte-identical.
    let reencoded = encode_layer_state_las(
        &state.name,
        &state.description,
        state.restore_mask,
        state.space_raw,
        &state.current_layer,
        &state
            .layers
            .iter()
            .map(|row| LasLayerData {
                name: row.name.clone(),
                attributes: layer_attributes_from_row(row),
            })
            .collect::<Vec<_>>(),
    )
    .expect("re-encode");
    assert_eq!(reencoded, bytes);
}

fn layer_attributes_from_row(row: &LasLayerRow) -> LayerAttributes {
    LayerAttributes {
        off: row.off,
        frozen: row.frozen,
        frozen_in_new_viewport: row.frozen_in_new_viewport,
        locked: row.locked,
        xref_dependent: false,
        plottable: row.plottable,
        color: LayerColor {
            aci: Some(row.color_aci),
            rgb: [0, 0, 0],
        },
        linetype: row.linetype.clone(),
        lineweight: row.lineweight,
        opacity: 1.0,
        plot_style: (!row.plot_style.is_empty()).then(|| row.plot_style.clone()),
    }
}

#[test]
fn las_codec_refuses_malformed_files_with_line_numbers_and_lasf_sniffing() {
    let text = String::from_utf8(sample_las_bytes()).unwrap();
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    // Replace the group code on line 7 (`91`) with an unknown one.
    lines[6] = "92".into();
    let error = decode_layer_state_las(lines.join("\n").as_bytes()).expect_err("bad code");
    assert_eq!(error.code, "las.unexpected_code");
    assert_eq!(error.line, 7, "{error}");

    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    lines[7] = "abc".into();
    let error = decode_layer_state_las(lines.join("\n").as_bytes()).expect_err("bad mask");
    assert_eq!(error.code, "las.value_invalid");
    assert_eq!(error.line, 8, "{error}");

    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    lines[17] = "32".into();
    let error = decode_layer_state_las(lines.join("\n").as_bytes()).expect_err("bad flags");
    assert_eq!(error.code, "las.layer_flags");
    assert_eq!(error.line, 18, "{error}");

    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    lines[27] = "1".into();
    let error = decode_layer_state_las(lines.join("\n").as_bytes()).expect_err("unconfirmed 440");
    assert_eq!(error.code, "las.transparency_unconfirmed");
    assert_eq!(error.line, 28, "{error}");

    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    lines[13] = "MISSING".into();
    let error = decode_layer_state_las(lines.join("\n").as_bytes()).expect_err("bad current layer");
    assert_eq!(error.code, "las.current_layer_missing");
    assert_eq!(error.line, 14, "{error}");

    let error = decode_layer_state_las(b"LASF\x00\x00\x00").expect_err("point-cloud LAS");
    assert_eq!(error.code, "las.point_cloud");
    assert_eq!(error.line, 1);

    let error = decode_layer_state_las(b"\xff\xfe").expect_err("non-UTF-8");
    assert_eq!(error.code, "las.encoding");

    let mut multi = text.clone();
    multi.push_str("0\nLAYERSTATE\n");
    let error = decode_layer_state_las(multi.as_bytes()).expect_err("two states");
    assert_eq!(error.code, "las.multiple_states");
}

#[test]
fn las_codec_refuses_unrepresentable_attributes_instead_of_dropping_them() {
    let base = LayerAttributes::default();
    let layers = |attributes: LayerAttributes| {
        vec![LasLayerData {
            name: "0".into(),
            attributes,
        }]
    };
    let encode = |attributes: LayerAttributes| {
        encode_layer_state_las("S", "", 2047, 0, "0", &layers(attributes))
    };
    let true_color = LayerAttributes {
        color: LayerColor {
            aci: None,
            rgb: [1, 2, 3],
        },
        ..base.clone()
    };
    assert_eq!(
        encode(true_color).unwrap_err().code,
        "las.export_true_color"
    );
    let transparent = LayerAttributes {
        opacity: 0.5,
        ..base.clone()
    };
    assert_eq!(
        encode(transparent).unwrap_err().code,
        "las.export_transparency"
    );
    let xref = LayerAttributes {
        xref_dependent: true,
        ..base
    };
    assert_eq!(encode(xref).unwrap_err().code, "las.export_xref_dependent");
    assert_eq!(
        encode_layer_state_las("S\n", "", 2047, 0, "0", &layers(LayerAttributes::default()))
            .unwrap_err()
            .code,
        "las.export_name"
    );
}

#[test]
fn layerstate_import_validates_stores_once_and_restores_the_masked_imported_attributes() {
    let (mut app, mut session) = app_with(layers(), Vec::new());
    let before = state(&app);
    let outcome = import(&mut app, &mut session, sample_state(), false).expect("import");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.imported"]);
    assert!(outcome.changes.is_none());
    assert_eq!(
        state(&app),
        before,
        "import writes no drawing row and no undo step"
    );
    let stored = session
        .layer_states
        .resolve("Plan A")
        .expect("the state is stored");
    assert_eq!(stored.description, "from export");
    assert_eq!(stored.restore_mask, 363);
    assert_eq!(stored.space_raw, 1);
    assert_eq!(stored.active_layer, LayerId(0));
    assert_eq!(stored.attributes.len(), 2);
    assert_eq!(stored.attributes[&LayerId(3)], sample_attributes());
    // The layer table itself was not changed by the import; RESTORE applies it.
    assert_eq!(
        layer_attributes(&app, LayerId(3)),
        LayerAttributes::default()
    );
    execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Restore("Plan A".into())),
    )
    .expect("restore the imported state");
    // The stored mask 363 is applied bit by bit: On/Off (0x001), Frozen
    // (0x002), Plot (0x008), Color (0x020), Linetype (0x040) and Plot Style
    // (0x100). Locked, new-viewport freeze, lineweight and transparency are not
    // checked, so those properties keep the current (default) values.
    let restored = layer_attributes(&app, LayerId(3));
    assert!(restored.off);
    assert!(!restored.plottable);
    assert_eq!(restored.color, sample_attributes().color);
    assert_eq!(restored.linetype, "Continuous");
    assert_eq!(restored.plot_style, Some("Normal".into()));
    assert!(!restored.locked, "mask 363 excludes Locked (0x004)");
    assert!(
        !restored.frozen_in_new_viewport,
        "mask 363 excludes New VP Frozen (0x010)"
    );
    assert_eq!(
        restored.lineweight,
        LayerLineWeight::ByLayer,
        "mask 363 excludes Lineweight (0x080)"
    );
    assert_eq!(
        restored.opacity, 1.0,
        "mask 363 excludes Transparency (0x400)"
    );
}

#[test]
fn layerstate_import_refuses_name_conflict_missing_layers_linetypes_and_capacity() {
    let (mut app, mut session) = app_with(layers(), Vec::new());
    import(&mut app, &mut session, sample_state(), false).expect("seed");

    // Same name without REPLACE: refusal, nothing written.
    let error = import(&mut app, &mut session, sample_state(), false).expect_err("conflict");
    assert!(refusal(error).starts_with("layerstate.import_exists:"));
    assert_eq!(session.layer_states.len(), 1);

    // REPLACE overwrites in place (the store keeps one row and appends it last).
    let mut changed = sample_state();
    changed.description = "replaced".into();
    let outcome = import(&mut app, &mut session, changed, true).expect("replace");
    assert!(outcome.diagnostics[0].message.contains("replaced"));
    assert_eq!(session.layer_states.len(), 1);
    assert_eq!(
        session.layer_states.resolve("Plan A").unwrap().description,
        "replaced"
    );

    let mut unknown = sample_state();
    unknown.name = "Unknown layer".into();
    unknown.layers[1].name = "NOPE".into();
    let error = import(&mut app, &mut session, unknown, false).expect_err("unknown layer");
    assert!(refusal(error).starts_with("layerstate.import_missing_layer:"));
    assert_eq!(session.layer_states.len(), 1);

    let mut missing_linetype = sample_state();
    missing_linetype.name = "Missing ltype".into();
    missing_linetype.layers[1].linetype = "DASHED".into();
    let error =
        import(&mut app, &mut session, missing_linetype, false).expect_err("missing linetype");
    assert!(refusal(error).starts_with("layerstate.import_missing_linetype:"));
    assert_eq!(session.layer_states.len(), 1);

    // A full store refuses a new name instead of dropping the oldest state.
    while session.layer_states.len() < crate::LAYER_STATE_CAP {
        let index = session.layer_states.len();
        session.layer_states.save(
            &format!("FILL {index}"),
            std::collections::BTreeMap::new(),
            LayerId(0),
            crate::layers::LayerOverrideSet::new(),
        );
    }
    let mut extra = sample_state();
    extra.name = "One too many".into();
    let error = import(&mut app, &mut session, extra, false).expect_err("capacity");
    assert!(refusal(error).starts_with("layerstate.import_capacity:"));
    assert_eq!(session.layer_states.len(), crate::LAYER_STATE_CAP);
    assert!(session.layer_states.resolve("Plan A").is_some());
}
