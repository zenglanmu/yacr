impl ParsedAssignments {
    pub(crate) fn parse(
        drawing: &cad_db::DrawingDatabase,
        session: &SessionState,
        assignments: &[SysVarAssignment],
    ) -> CadResult<ParsedAssignments> {
        let mut parsed = ParsedAssignments::default();
        let mut seen: Vec<String> = Vec::with_capacity(assignments.len());
        for assignment in assignments {
            let name = assignment.name.trim().to_ascii_uppercase();
            if name.is_empty() {
                return Err(CadError::InvalidInput(
                    "sysvdlg.empty_name: an assignment needs a variable name".into(),
                ));
            }
            if !MODELLED_SYSTEM_VARIABLES.contains(&name.as_str()) {
                return Err(unknown_variable(&name));
            }
            if seen.contains(&name) {
                return Err(CadError::InvalidInput(format!(
                    "sysvdlg.duplicate_variable: '{name}' appears more than once; nothing was \
                     written"
                )));
            }
            seen.push(name.clone());
            let value = assignment.value.trim();
            match name.as_str() {
                "PDMODE" => {
                    parsed.point_mode =
                        Some(value.parse::<i16>().map_err(|_| {
                            invalid_value(&name, value, "one integer that fits i16")
                        })?)
                }
                "PDSIZE" => parsed.point_size = Some(finite(&name, value, "one finite decimal")?),
                "SNAPUNIT" => {
                    parsed.snap_unit = Some(positive(&name, value, "one positive finite decimal")?)
                }
                "LTSCALE" => {
                    parsed.linetype_scale =
                        Some(positive(&name, value, "one positive finite decimal")?)
                }
                "CANNOSCALE" => {
                    let requested = value.trim();
                    if requested.is_empty() || requested.chars().any(char::is_control) {
                        return Err(invalid_value(
                            &name,
                            value,
                            "one existing annotation scale name",
                        ));
                    }
                    let scale = drawing.scale_by_name(requested).ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "sysvdlg.unknown_annotation_scale: the drawing has no annotation \
                             scale named '{requested}'; nothing was written"
                        ))
                    })?;
                    parsed.annotation_scale = Some(scale.name.clone());
                }
                "MAXACTVP" => {
                    let text = value.trim();
                    let parsed_value =
                        if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
                            text.parse::<u16>()
                                .ok()
                                .filter(|value| (1..=256).contains(value))
                        } else {
                            None
                        };
                    parsed.max_act_viewports =
                        Some(parsed_value.ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 1..=256")
                        })?);
                }
                "GRID" | "GRIDMODE" | "SNAP" | "SNAPMODE" | "ORTHO" | "ORTHOMODE" => {
                    let enabled = parse_bool(value)
                        .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?;
                    match name.as_str() {
                        "GRID" | "GRIDMODE" => parsed.grid = Some(enabled),
                        "SNAP" | "SNAPMODE" => parsed.snap = Some(enabled),
                        _ => parsed.ortho = Some(enabled),
                    }
                }
                "OSMODE" => {
                    parsed.osnap_mode =
                        Some(SessionState::parse_osnap_mode(value).ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 0..=32767")
                        })?)
                }
                "QPMODE" => {
                    parsed.qp_mode = Some(SessionState::parse_qp_mode(value).ok_or_else(|| {
                        invalid_value(&name, value, "one integer in -32768..=32767")
                    })?)
                }
                "QPLOCATION" => {
                    parsed.qp_location =
                        Some(SessionState::parse_qp_location(value).ok_or_else(|| {
                            invalid_value(&name, value, "0 (cursor-dependent) or 1 (static)")
                        })?)
                }
                "SELECTIONCYCLING" => {
                    parsed.selection_cycling =
                        Some(SessionState::parse_selection_cycling(value).ok_or_else(|| {
                            invalid_value(
                                &name,
                                value,
                                "-2..=2 (0 off, 1 badge + candidate list box, 2 opens the \
                                 candidate dialog instead of the list box, negative = off but \
                                 the setting is stored)",
                            )
                        })?)
                }
                "PICKADD" => {
                    parsed.pickadd = Some(SessionState::parse_pickadd(value).ok_or_else(|| {
                        invalid_value(
                            &name,
                            value,
                            "0..=3 (0 replace, 1 add, 2 add and keep objects selected after \
                             SELECT, 3 replace)",
                        )
                    })?)
                }
                "HPASSOC" => {
                    parsed.hatch_assoc = Some(
                        SessionState::parse_hatch_assoc(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "DIMASSOC" => {
                    parsed.dim_assoc = Some(
                        SessionState::parse_dim_assoc(value)
                            .ok_or_else(|| invalid_value(&name, value, "0, 1 or 2"))?,
                    )
                }
                "HPGAPTOL" => {
                    parsed.hpgap_tol =
                        Some(SessionState::parse_hpgap_tol(value).ok_or_else(|| {
                            invalid_value(&name, value, "one non-negative finite decimal")
                        })?)
                }
                "VPLAYEROVERRIDES" => {
                    return Err(CadError::InvalidInput(format!(
                        "sysvdlg.read_only_variable: {name} is read-only (whether the current \
                         paper layout's current viewport stores a layer override); use \
                         `SYSVDLG {name}` to read it and `VPLAYER FREEZE|THAW` to change \
                         overrides — nothing was written"
                    )));
                }
                "VPLAYEROVERRIDESMODE" => {
                    parsed.vplayer_overrides_mode = Some(
                        SessionState::parse_vplayer_overrides_mode(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "ZOOMWHEEL" => {
                    parsed.zoom_wheel = Some(
                        SessionState::parse_zoom_wheel(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "LAYEREVAL" => {
                    parsed.layereval = Some(
                        SessionState::parse_layereval(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=2"))?,
                    )
                }
                "LAYERNOTIFY" => {
                    parsed.layernotify = Some(
                        SessionState::parse_layernotify(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=63"))?,
                    )
                }
                "VISRETAIN" => {
                    parsed.visretain = Some(
                        SessionState::parse_visretain(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "XREFOVERRIDE" => {
                    parsed.xrefoverride = Some(
                        SessionState::parse_xrefoverride(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "LAYEREVALCTL" => {
                    parsed.layer_eval_ctl = Some(
                        SessionState::parse_layer_eval_ctl(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "SHOWLAYERUSAGE" => {
                    parsed.show_layer_usage = Some(
                        SessionState::parse_show_layer_usage(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "VISRETAINMODE" => {
                    parsed.vis_retain_mode =
                        Some(SessionState::parse_vis_retain_mode(value).ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 0..=2047")
                        })?)
                }
                // The polar-tracking tokens: the same strict grammars `SETVAR`
                // uses, so a restore can never store a value the writer refuses.
                "AUTOSNAP" => {
                    parsed.autosnap = Some(
                        SessionState::parse_autosnap(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=63"))?,
                    )
                }
                "POLARANG" => {
                    parsed.polar_increment =
                        Some(SessionState::parse_polar_increment(value).ok_or_else(|| {
                            invalid_value(&name, value, "one decimal increment in (0, 360)")
                        })?)
                }
                "POLARADDANG" => {
                    parsed.polar_additional =
                        Some(SessionState::parse_polar_additional(value).ok_or_else(|| {
                            invalid_value(
                                &name,
                                value,
                                "up to ten `;`-separated angles in [0, 360) (empty clears)",
                            )
                        })?)
                }
                "POLARMODE" => {
                    parsed.polar_mode = Some(
                        SessionState::parse_polar_mode(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=15"))?,
                    )
                }
                "POLARDIST" => {
                    parsed.polar_distance =
                        Some(SessionState::parse_polar_distance(value).ok_or_else(|| {
                            invalid_value(&name, value, "one finite distance >= 0")
                        })?)
                }
                "SNAPTYPE" => {
                    parsed.snap_type =
                        Some(SessionState::parse_snap_type(value).ok_or_else(|| {
                            invalid_value(&name, value, "0 (grid snap) or 1 (PolarSnap)")
                        })?)
                }
                // Round 57: the session active layer, the session `VIEWRES`
                // percentage and the four numeric session tool parameters.
                "CLAYER" => {
                    let requested = value.trim();
                    if requested.is_empty() || requested.chars().any(char::is_control) {
                        return Err(invalid_value(&name, value, "one existing layer name"));
                    }
                    parsed.clayer = Some(crate::app_drawing::layer_edit::resolve_layer(
                        drawing, requested,
                    )?);
                }
                "VIEWRES" => {
                    let percent = value
                        .parse::<u32>()
                        .map_err(|_| invalid_value(&name, value, "one integer in 1..=1000"))?;
                    if !(1..=1000).contains(&percent) {
                        return Err(invalid_value(&name, value, "one integer in 1..=1000"));
                    }
                    parsed.viewres = Some(percent);
                }
                "POLYSIDES" => {
                    let sides = value
                        .parse::<i64>()
                        .map_err(|_| invalid_value(&name, value, "one integer in 3..=1024"))?;
                    if !(3..=1024).contains(&sides) {
                        return Err(invalid_value(&name, value, "one integer in 3..=1024"));
                    }
                    parsed.polygon_sides = Some(sides as f64);
                }
                "FILLETRAD" | "CHAMFERA" | "CHAMFERB" => {
                    let distance = non_negative(&name, value, "one finite decimal >= 0")?;
                    match name.as_str() {
                        "FILLETRAD" => parsed.fillet_radius = Some(distance),
                        "CHAMFERA" => parsed.chamfer_a = Some(distance),
                        _ => parsed.chamfer_b = Some(distance),
                    }
                }
                "TEXTSIZE" => {
                    let height = positive(&name, value, "one positive finite text height")?;
                    ToolParameter::TextHeight
                        .validate(ToolValue::Number(height))
                        .map_err(|error| {
                            CadError::InvalidInput(format!(
                                "sysvdlg.invalid_value: {name}: {error}"
                            ))
                        })?;
                    parsed.text_size = Some(height);
                }
                "WIPEOUTFRAME" => {
                    let raw = value
                        .parse::<i64>()
                        .map_err(|_| invalid_value(&name, value, "0, 1 or 2"))?;
                    parsed.wipeout = Some(
                        WipeoutFrames::from_number(raw)
                            .ok_or_else(|| invalid_value(&name, value, "0, 1 or 2"))?,
                    );
                }
                "CVPORT" => {
                    let index = value
                        .parse::<usize>()
                        .map_err(|_| invalid_value(&name, value, "one positive viewport index"))?;
                    if index == 0 {
                        return Err(invalid_value(&name, value, "one positive viewport index"));
                    }
                    let SpaceId::Paper(layout) = &session.active_space else {
                        return Err(CadError::InvalidInput(
                            "sysvdlg.cvport_requires_paper: CVPORT is a paper-space value; the \
                             current space is model space, so nothing was written"
                                .into(),
                        ));
                    };
                    let viewports = drawing
                        .layout(*layout)
                        .map(|row| row.viewports.len())
                        .ok_or_else(|| {
                            CadError::InvalidInput(format!(
                                "sysvdlg.cvport_layout_missing: the active paper layout {} is not \
                                 in the drawing's layout table",
                                layout.0
                            ))
                        })?;
                    if index > viewports {
                        return Err(CadError::InvalidInput(format!(
                            "sysvdlg.cvport_out_of_range: layout {} has {viewports} viewport(s), \
                             so CVPORT {index} does not exist; nothing was written",
                            layout.0
                        )));
                    }
                    parsed.cvport = Some(index);
                }
                "INSBASE" => {
                    let [x, y, z] = parse_point(value, &name)?;
                    parsed.insertion_base = Some(Point3 { x, y, z });
                }
                "LIMMIN" => parsed.limits_min = Some(parse_corner(value, &name)?),
                "LIMMAX" => parsed.limits_max = Some(parse_corner(value, &name)?),
                "ELEV" => parsed.elev = Some(finite(&name, value, "one finite height")?),
                "FSMODE" => {
                    parsed.fs_mode = Some(
                        parse_bool(value)
                            .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?,
                    )
                }
                // `EXPLMODE`/`EXPMODE` is the same session switch `EXPLODE MODE`
                // writes; a restore must not trip the closed-set guard.
                "EXPLMODE" | "EXPMODE" => {
                    parsed.explode_mode = Some(
                        parse_bool(value)
                            .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?,
                    )
                }
                "CECOLOR" => {
                    let aci = if value.eq_ignore_ascii_case("BYLAYER") {
                        256
                    } else if value.eq_ignore_ascii_case("BYBLOCK") {
                        0
                    } else {
                        value.parse::<i16>().map_err(|_| {
                            invalid_value(
                                &name,
                                value,
                                "BYLAYER, BYBLOCK or an ACI integer in 0..=256",
                            )
                        })?
                    };
                    if !(0..=256).contains(&aci) {
                        return Err(invalid_value(
                            &name,
                            value,
                            "BYLAYER, BYBLOCK or an ACI integer in 0..=256",
                        ));
                    }
                    parsed.color_aci = Some(aci);
                }
                "CELTYPE" => {
                    parsed.linetype = Some(
                        crate::property_value::canonical_value(drawing, "linetype", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "CELWEIGHT" => {
                    parsed.lineweight = Some(
                        crate::property_value::canonical_value(drawing, "lineweight", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "CETRANSPARENCY" => {
                    parsed.transparency = Some(
                        crate::property_value::canonical_value(drawing, "transparency", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "TEXTSTYLE" => {
                    let requested = value.trim();
                    if requested.is_empty() || requested.chars().any(char::is_control) {
                        return Err(invalid_value(&name, value, "one existing text style name"));
                    }
                    let style = drawing.style_by_name(requested).ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "sysvdlg.unknown_text_style: the drawing has no text style named                              '{requested}'; nothing was written"
                        ))
                    })?;
                    parsed.text_style = Some(style.name.clone());
                }
                name if DynInputSetting::from_name(name).is_some() => {
                    let setting = DynInputSetting::from_name(name)
                        .expect("the guarded token resolves to its dynamic-input setting");
                    let expected = format!("one integer in {}", setting.range_text());
                    let parsed_value = setting
                        .parse_value(value)
                        .ok_or_else(|| invalid_value(name, value, &expected))?;
                    match setting {
                        DynInputSetting::PiVis => parsed.dyn_pi_vis = Some(parsed_value),
                        DynInputSetting::PiCoords => parsed.dyn_pi_coords = Some(parsed_value),
                        DynInputSetting::PiFormat => parsed.dyn_pi_format = Some(parsed_value),
                        DynInputSetting::DiGrip => parsed.dyn_digrip = Some(parsed_value),
                        DynInputSetting::DiVis => parsed.dyn_di_vis = Some(parsed_value),
                        DynInputSetting::Tooltips => parsed.dyn_tooltips = Some(parsed_value),
                        DynInputSetting::InfoTips => parsed.dyn_info_tips = Some(parsed_value),
                    }
                }
                _ => unreachable!("the closed set was checked above"),
            }
        }
        // `ELEV`'s setter has the same finite rule; keep the validation here so
        // a bad value refuses before any header write.
        if let Some(elev) = parsed.elev {
            if !elev.is_finite() {
                return Err(invalid_value(
                    "ELEV",
                    &elev.to_string(),
                    "one finite height",
                ));
            }
        }
        Ok(parsed)
    }
}

fn invalid_value(name: &str, value: &str, expected: &str) -> CadError {
    CadError::InvalidInput(format!(
        "sysvdlg.invalid_value: {name} needs {expected}, got '{value}'; nothing was written"
    ))
}

fn finite(name: &str, value: &str, expected: &str) -> CadResult<f64> {
    let parsed = value
        .parse::<f64>()
        .map_err(|_| invalid_value(name, value, expected))?;
    if !parsed.is_finite() {
        return Err(invalid_value(name, value, expected));
    }
    Ok(parsed)
}

fn positive(name: &str, value: &str, expected: &str) -> CadResult<f64> {
    let parsed = finite(name, value, expected)?;
    if parsed <= 0.0 {
        return Err(invalid_value(name, value, expected));
    }
    Ok(parsed)
}

fn non_negative(name: &str, value: &str, expected: &str) -> CadResult<f64> {
    let parsed = finite(name, value, expected)?;
    if parsed < 0.0 {
        return Err(invalid_value(name, value, expected));
    }
    Ok(parsed)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_uppercase().as_str() {
        "ON" | "TRUE" | "1" => Some(true),
        "OFF" | "FALSE" | "0" => Some(false),
        _ => None,
    }
}

/// Parse `x,y[,z]` (also accepts whitespace-separated components).
fn parse_point(value: &str, name: &str) -> CadResult<[f64; 3]> {
    let parts: Vec<&str> = value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect();
    if !(2..=3).contains(&parts.len()) {
        return Err(invalid_value(name, value, "2 or 3 finite components"));
    }
    let mut components = [0.0f64; 3];
    for (index, part) in parts.iter().enumerate() {
        let parsed = part
            .parse::<f64>()
            .map_err(|_| invalid_value(name, value, "2 or 3 finite components"))?;
        if !parsed.is_finite() {
            return Err(invalid_value(name, value, "2 or 3 finite components"));
        }
        components[index] = parsed;
    }
    Ok(components)
}

fn parse_corner(value: &str, name: &str) -> CadResult<[f64; 2]> {
    let [x, y, _] = parse_point(value, name)?;
    Ok([x, y])
}
