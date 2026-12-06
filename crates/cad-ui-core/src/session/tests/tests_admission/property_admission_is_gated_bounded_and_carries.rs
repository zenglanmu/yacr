#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn property_admission_is_gated_bounded_and_carries_the_pair_verbatim() {
    let mut queue: Vec<(String, String)> = Vec::new();

    // The modal popup gate comes first, like every other CAD mutation: while a
    // popup owns input the write is refused by name.
    assert_eq!(
        admit_selected_property(&mut queue, true, true, "layer".to_string(), "0".to_string())
            .unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert!(queue.is_empty(), "a gated refusal queues nothing");

    // Probe mode (no CAD session) is refused explicitly.
    assert_eq!(
        admit_selected_property(
            &mut queue,
            false,
            false,
            "layer".to_string(),
            "0".to_string()
        )
        .unwrap_err(),
        "CAD is disabled in probe mode"
    );
    assert!(queue.is_empty(), "a probe-mode refusal queues nothing");

    // Admitted verbatim: no entity id, no trimming, no clamping.
    admit_selected_property(
        &mut queue,
        true,
        false,
        "transparency".to_string(),
        "60".to_string(),
    )
    .expect("admitted");
    assert_eq!(queue, vec![("transparency".to_string(), "60".to_string())]);

    // Bounded: filling to capacity then one more is an explicit refusal.
    queue.clear();
    for _ in 0..CAD_SELECTED_PROPERTY_CAP {
        admit_selected_property(
            &mut queue,
            true,
            false,
            "layer".to_string(),
            "0".to_string(),
        )
        .expect("within capacity");
    }
    assert_eq!(queue.len(), CAD_SELECTED_PROPERTY_CAP);
    assert_eq!(
        admit_selected_property(
            &mut queue,
            true,
            false,
            "layer".to_string(),
            "0".to_string()
        )
        .unwrap_err(),
        "CAD selected-property queue is full"
    );
}
#[test]
pub(crate) fn settings_admission_is_typed_bounded_and_has_no_modal_gate() {
    // The admission signature intentionally has no `modal_open` parameter: an
    // Options write from the popup window is not CAD input and must stay
    // allowed while the modal gate refuses commands.
    let mut queue = VecDeque::new();
    admit_setting(
        &mut queue,
        true,
        CadSettingKey::Grid,
        CadSettingValue::Bool(true),
    )
    .unwrap();
    assert_eq!(queue.len(), 1);

    // Validation happens before the queue.
    assert_eq!(
        admit_setting(
            &mut queue,
            true,
            CadSettingKey::PlotFormat,
            CadSettingValue::Text("png".to_string()),
        )
        .unwrap_err(),
        SETTINGS_INVALID_PLOT_FORMAT
    );
    assert_eq!(queue.len(), 1);

    // Probe mode is explicit.
    assert!(admit_setting(
        &mut VecDeque::new(),
        false,
        CadSettingKey::Grid,
        CadSettingValue::Bool(true),
    )
    .is_err());

    // The queue is bounded.
    let mut full = VecDeque::new();
    for _ in 0..CAD_SETTING_CAP {
        admit_setting(
            &mut full,
            true,
            CadSettingKey::Grid,
            CadSettingValue::Bool(true),
        )
        .unwrap();
    }
    assert!(admit_setting(
        &mut full,
        true,
        CadSettingKey::Grid,
        CadSettingValue::Bool(true),
    )
    .is_err());
}
#[test]
pub(crate) fn orbit_wire_angles_must_be_finite() {
    // The `cad_orbit` wire form has no string shape for the angles: `{yaw, pitch}`
    // arrive as radians and are carried verbatim. The one content rule is
    // finiteness — a NaN/infinite delta would corrupt the camera instead of
    // orbiting it, so it is refused with its stable code before any host gate runs.
    assert_eq!(
        parse_orbit(0.25, -0.5, OrbitPhase::Update),
        Ok(OrbitDelta {
            yaw: 0.25,
            pitch: -0.5,
            phase: OrbitPhase::Update,
        })
    );
    // Zero is a legal delta: it orbits by nothing, it is not a malformed request.
    assert_eq!(
        parse_orbit(0.0, 0.0, OrbitPhase::Update),
        Ok(OrbitDelta {
            yaw: 0.0,
            pitch: 0.0,
            phase: OrbitPhase::Update,
        })
    );

    for (yaw, pitch) in [
        (f64::NAN, 0.1),
        (0.1, f64::NAN),
        (f64::INFINITY, 0.1),
        (0.1, f64::NEG_INFINITY),
        (f64::NAN, f64::NAN),
    ] {
        assert_eq!(
            parse_orbit(yaw, pitch, OrbitPhase::Update).unwrap_err(),
            ORBIT_ANGLES_NOT_FINITE,
            "yaw={yaw} pitch={pitch}"
        );
    }
    assert_eq!(
        ORBIT_ANGLES_NOT_FINITE,
        "orbit.angles_not_finite: cad_orbit needs finite yaw and pitch"
    );
}

#[test]
pub(crate) fn orbit_phase_is_optional_and_an_unknown_token_refuses() {
    // Omitted input is the legacy `{yaw, pitch}` shape and means `update`, so old
    // callers keep working unchanged.
    assert_eq!(parse_orbit_phase(None), Ok(OrbitPhase::Update));
    assert_eq!(parse_orbit_phase(Some("begin")), Ok(OrbitPhase::Begin));
    assert_eq!(parse_orbit_phase(Some("update")), Ok(OrbitPhase::Update));
    assert_eq!(parse_orbit_phase(Some("end")), Ok(OrbitPhase::End));

    // A present-but-unknown token is a named refusal, never a silent `update`.
    for bad in ["", "BEGIN", "start", "stop", "0"] {
        assert_eq!(
            parse_orbit_phase(Some(bad)).unwrap_err(),
            ORBIT_UNKNOWN_PHASE,
            "{bad:?}"
        );
    }
    assert_eq!(
        ORBIT_UNKNOWN_PHASE,
        "orbit.unknown_phase: cad_orbit phase must be begin, update or end"
    );

    // The enum's own serde spelling is the wire spelling (lowercase), which is
    // what the wasm argument struct would accept if it ever decoded the enum.
    for (wire, phase) in [
        ("\"begin\"", OrbitPhase::Begin),
        ("\"update\"", OrbitPhase::Update),
        ("\"end\"", OrbitPhase::End),
    ] {
        assert_eq!(serde_json::from_str::<OrbitPhase>(wire).unwrap(), phase);
        assert_eq!(serde_json::to_string(&phase).unwrap(), wire);
    }

    // The parsed phase travels into the typed delta, with the angles verbatim.
    assert_eq!(
        parse_orbit(0.1, -0.2, OrbitPhase::End),
        Ok(OrbitDelta {
            yaw: 0.1,
            pitch: -0.2,
            phase: OrbitPhase::End,
        })
    );
}
#[test]
pub(crate) fn orbit_admission_is_bounded_and_refuses_probe_mode_and_the_modal_gate() {
    // The `cad_orbit` ack path: the typed delta is only *queued* for the owner
    // thread. The gates are the standard-view ones, in the same order: the modal
    // popup gate first, then a disabled CAD session, then the bound.
    let delta = OrbitDelta {
        yaw: 0.3,
        pitch: 0.2,
        phase: OrbitPhase::Update,
    };

    let mut queue: VecDeque<OrbitDelta> = VecDeque::new();
    assert_eq!(
        admit_orbit(&mut queue, false, false, delta).unwrap_err(),
        "CAD is disabled in probe mode"
    );
    assert_eq!(
        admit_orbit(&mut queue, true, true, delta).unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert!(queue.is_empty(), "refusals queue nothing");

    admit_orbit(&mut queue, true, false, delta).expect("accepted");
    assert_eq!(queue.pop_front(), Some(delta));

    for _ in 0..CAD_ORBIT_CAP {
        admit_orbit(&mut queue, true, false, delta).expect("within capacity");
    }
    assert_eq!(queue.len(), CAD_ORBIT_CAP);
    assert_eq!(
        admit_orbit(&mut queue, true, false, delta).unwrap_err(),
        "CAD orbit queue is full"
    );
    // The modal gate is checked before the bound, exactly like `admit_command` and
    // `admit_standard_view`: a full queue behind an open modal reports the modal
    // reason.
    assert_eq!(
        admit_orbit(&mut queue, true, true, delta).unwrap_err(),
        POPUP_MODAL_OPEN
    );
    // The orbit bound is the standard-view bound, not a second invented number.
    assert_eq!(CAD_ORBIT_CAP, CAD_STANDARD_VIEW_CAP);
}
#[test]
pub(crate) fn drained_orbits_apply_in_order_and_collect_refusals() {
    // Two queued deltas apply in admission order (the last one leaves the camera)
    // and the queue is emptied. A real refusal is returned, never swallowed, and
    // does not stop the remaining deltas.
    let mut queue = VecDeque::from([
        OrbitDelta {
            yaw: 0.1,
            pitch: 0.0,
            phase: OrbitPhase::Begin,
        },
        OrbitDelta {
            yaw: 0.2,
            pitch: 0.0,
            phase: OrbitPhase::Update,
        },
    ]);
    let mut applied = Vec::new();
    let refusals = drain_orbits(&mut queue, |delta| {
        applied.push(delta);
        Ok(())
    });
    assert!(refusals.is_empty(), "{refusals:?}");
    assert_eq!(
        applied,
        vec![
            OrbitDelta {
                yaw: 0.1,
                pitch: 0.0,
                phase: OrbitPhase::Begin,
            },
            OrbitDelta {
                yaw: 0.2,
                pitch: 0.0,
                phase: OrbitPhase::Update,
            }
        ],
        "admission order is preserved"
    );
    assert!(queue.is_empty(), "everything queued was drained");

    let mut queue = VecDeque::from([
        OrbitDelta {
            yaw: 1.0,
            pitch: 0.0,
            phase: OrbitPhase::Update,
        },
        OrbitDelta {
            yaw: 2.0,
            pitch: 0.0,
            phase: OrbitPhase::End,
        },
    ]);
    let mut applied = Vec::new();
    let refusals = drain_orbits(&mut queue, |delta| {
        applied.push(delta);
        if delta.yaw == 1.0 {
            Err("orbit.refused: test refusal".into())
        } else {
            Ok(())
        }
    });
    assert_eq!(applied.len(), 2, "a refusal does not skip the rest");
    assert_eq!(refusals, vec!["orbit.refused: test refusal".to_string()]);
    assert!(queue.is_empty());
}
#[test]
pub(crate) fn set_view_wire_parses_one_preset_or_one_validated_camera() {
    use crate::session::wire::{SetViewCameraArgs, SetViewProjectionArgs};
    use cad_app::{ViewModeRequest, ViewPlacement, ViewPreset};

    for preset in ViewPreset::ALL {
        assert_eq!(
            parse_set_view(Some(preset.key()), None),
            Ok(ViewPlacement::Preset(preset)),
            "{}",
            preset.key()
        );
    }
    assert_eq!(
        parse_set_view(Some(" OVERVIEW "), None),
        Ok(ViewPlacement::Preset(ViewPreset::Overview))
    );

    let error = parse_set_view(Some("diagonal"), None).unwrap_err();
    assert!(error.starts_with("view.set.unknown_preset"), "{error}");
    let error = parse_set_view(Some(""), None).unwrap_err();
    assert!(error.starts_with("view.set.unknown_preset"), "{error}");

    let perspective = SetViewCameraArgs {
        eye: [0.0, -10.0, 10.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        projection: SetViewProjectionArgs::Perspective {
            vertical_fov_radians: std::f64::consts::FRAC_PI_4,
        },
        mode: "3d".into(),
    };
    let Ok(ViewPlacement::Camera { camera, mode }) =
        parse_set_view(None, Some(perspective.clone()))
    else {
        panic!("a valid 3d camera must parse");
    };
    assert_eq!(mode, ViewModeRequest::ThreeD);
    assert_eq!(
        camera.eye,
        cad_domain::Point3 {
            x: 0.0,
            y: -10.0,
            z: 10.0
        }
    );
    assert!(!camera.projection.is_orthographic());

    let orthographic = SetViewCameraArgs {
        eye: [0.0, 0.0, 10.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        projection: SetViewProjectionArgs::Orthographic { scale: 1.0 },
        mode: "2d".into(),
    };
    assert!(matches!(
        parse_set_view(None, Some(orthographic.clone())),
        Ok(ViewPlacement::Camera {
            mode: ViewModeRequest::Plan,
            ..
        })
    ));

    let mismatch = SetViewCameraArgs {
        mode: "2d".into(),
        ..perspective.clone()
    };
    let error = parse_set_view(None, Some(mismatch)).unwrap_err();
    assert!(
        error.starts_with("view.set.mode_projection_mismatch"),
        "{error}"
    );

    let mismatch = SetViewCameraArgs {
        mode: "3d".into(),
        ..orthographic.clone()
    };
    let error = parse_set_view(None, Some(mismatch)).unwrap_err();
    assert!(
        error.starts_with("view.set.mode_projection_mismatch"),
        "{error}"
    );

    let unknown_mode = SetViewCameraArgs {
        mode: "orbit".into(),
        ..perspective.clone()
    };
    let error = parse_set_view(None, Some(unknown_mode)).unwrap_err();
    assert!(error.starts_with("view.set.unknown_mode"), "{error}");

    let non_finite = SetViewCameraArgs {
        eye: [f64::NAN, 0.0, 1.0],
        ..perspective.clone()
    };
    let error = parse_set_view(None, Some(non_finite)).unwrap_err();
    assert!(error.starts_with("view.set.invalid_camera"), "{error}");

    let coincident = SetViewCameraArgs {
        eye: [0.0, 0.0, 0.0],
        ..perspective.clone()
    };
    let error = parse_set_view(None, Some(coincident)).unwrap_err();
    assert!(error.starts_with("view.set.invalid_camera"), "{error}");

    let invalid_projection = SetViewCameraArgs {
        projection: SetViewProjectionArgs::Perspective {
            vertical_fov_radians: f64::NAN,
        },
        ..perspective.clone()
    };
    let error = parse_set_view(None, Some(invalid_projection)).unwrap_err();
    assert!(error.starts_with("view.set.invalid_projection"), "{error}");

    assert!(parse_set_view(None, None)
        .unwrap_err()
        .starts_with("view.set.request_invalid"));
    assert!(parse_set_view(Some("plan"), Some(orthographic))
        .unwrap_err()
        .starts_with("view.set.request_invalid"));
}
