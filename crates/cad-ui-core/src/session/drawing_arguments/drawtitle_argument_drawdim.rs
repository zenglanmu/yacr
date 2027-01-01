impl super::super::CadSession {
    pub(crate) fn drawtitle_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let trimmed = argument.trim_start();
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (field, value) = trimmed.split_at(end);
        if field.is_empty() {
            return self.refuse_argument(format!(
                "drawing.title_field: DRAWTITLE takes <title|sheet|scale> <text>; got {text}"
            ));
        }
        let value = value.trim();
        if value.len() > 256 {
            return self.refuse_argument(
                "drawing.title_too_long: title-block text is limited to 256 bytes".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "DRAWTITLE",
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(DrawingTitleInput {
                field: field.to_string(),
                value: value.to_string(),
            }),
        )
    }

    pub(crate) fn drawdim_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 4 {
            return self.refuse_argument(format!(
                "drawdim.invalid: DRAWDIM takes four paper coordinates <x1> <y1> <x2> <y2>; got {text}"
            ));
        }
        let mut values = [0.0f64; 4];
        for (index, part) in parts.iter().enumerate() {
            let Ok(value) = part.parse::<f64>() else {
                return self.refuse_argument(format!(
                    "drawdim.invalid: coordinate {:?} is not a number",
                    part
                ));
            };
            if !value.is_finite() {
                return self
                    .refuse_argument("drawdim.invalid: coordinates must be finite".to_string());
            }
            values[index] = value;
        }
        if values[0] == values[2] && values[1] == values[3] {
            return self
                .refuse_argument("drawdim.invalid: DRAWDIM needs two distinct points".to_string());
        }
        let points = vec![
            Point3 {
                x: values[0],
                y: values[1],
                z: 0.0,
            },
            Point3 {
                x: values[2],
                y: values[3],
                z: 0.0,
            },
        ];
        self.dispatch_typed_argument(
            "DRAWDIM",
            CommandId::DrawDim,
            CommandPayload::Points(points),
        )
    }
}
/// Parse the three `FEATUREEDIT` forms: the historical `<order> <distance>`
/// scalar, `<order> LOFT CLOSED|OPEN`, and `<order> SWEEP TWIST <deg> LAW
/// <0|1|2>`. Keywords are case-insensitive; the sweep twist obeys the shared
/// `SWEEP` range (`±SWEEP_TWIST_MAX_DEGREES`) and the law is the shared
/// `SWEEP` law number (`0` linear, `1` per segment, `2` eased).
fn parse_featureedit_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::FeatureEditInput, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() >= 2 && parts[1].eq_ignore_ascii_case("LOFT") {
        if parts.len() != 3 {
            return Err(format!(
                "feature.edit_invalid: FEATUREEDIT takes <order> LOFT CLOSED|OPEN; got {text}"
            ));
        }
        let order = parts[0].parse::<u32>().map_err(|_| {
            "feature.edit_invalid: the order must be an unsigned integer".to_string()
        })?;
        let closed = if parts[2].eq_ignore_ascii_case("CLOSED") {
            true
        } else if parts[2].eq_ignore_ascii_case("OPEN") {
            false
        } else {
            return Err(format!(
                "feature.edit_invalid: the loft mode must be CLOSED or OPEN; got {}",
                parts[2]
            ));
        };
        return Ok(cad_app::FeatureEditInput {
            order,
            value: 0.0,
            mode: Some(cad_app::FeatureEditMode::Loft { closed }),
        });
    }
    if parts.len() >= 2 && parts[1].eq_ignore_ascii_case("SWEEP") {
        if parts.len() != 6
            || !parts[2].eq_ignore_ascii_case("TWIST")
            || !parts[4].eq_ignore_ascii_case("LAW")
        {
            return Err(format!(
                "feature.edit_invalid: FEATUREEDIT takes <order> SWEEP TWIST <deg> LAW <0|1|2>; \
                 got {text}"
            ));
        }
        let order = parts[0].parse::<u32>().map_err(|_| {
            "feature.edit_invalid: the order must be an unsigned integer".to_string()
        })?;
        let twist = parts[3].parse::<f64>().map_err(|_| {
            format!(
                "feature.edit_invalid: the sweep twist must be a number; got {}",
                parts[3]
            )
        })?;
        if !twist.is_finite() || twist.abs() > cad_app::draw_tool::SWEEP_TWIST_MAX_DEGREES {
            return Err(format!(
                "feature.edit_invalid: the sweep twist must be finite and within ±{} degrees; \
                 got {}",
                cad_app::draw_tool::SWEEP_TWIST_MAX_DEGREES,
                parts[3]
            ));
        }
        let law = match parts[5].parse::<u8>() {
            Ok(law) if law <= 2 => law,
            _ => {
                return Err(format!(
                    "feature.edit_invalid: the sweep twist law must be 0 (linear), 1 (per \
                     segment) or 2 (eased); got {}",
                    parts[5]
                ))
            }
        };
        return Ok(cad_app::FeatureEditInput {
            order,
            value: 0.0,
            mode: Some(cad_app::FeatureEditMode::Sweep { twist, law }),
        });
    }
    if parts.len() != 2 {
        return Err(format!(
            "feature.edit_invalid: FEATUREEDIT takes <order> <distance>; got {text}"
        ));
    }
    let order = parts[0]
        .parse::<u32>()
        .map_err(|_| "feature.edit_invalid: the order must be an unsigned integer".to_string());
    let value = parts[1]
        .parse::<f64>()
        .map_err(|_| "feature.edit_invalid: the distance must be a number".to_string());
    let (Ok(order), Ok(value)) = (order, value) else {
        return Err(format!(
            "feature.edit_invalid: FEATUREEDIT takes <order> <distance>; got {text}"
        ));
    };
    if !(value.is_finite() && value != 0.0) {
        return Err("feature.edit_invalid: the distance must be finite and non-zero".to_string());
    }
    Ok(cad_app::FeatureEditInput {
        order,
        value,
        mode: None,
    })
}
impl super::super::CadSession {
    /// `FEATUREEDIT <order> <distance>` / `FEATUREEDIT <order> LOFT CLOSED|OPEN`
    /// / `FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>`: rebuild one
    /// applied chain row.
    pub(crate) fn featureedit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_featureedit_argument(argument, text) {
            Ok(input) => self.dispatch_typed_argument(
                "FEATUREEDIT",
                cad_app::CommandId::FeatureEdit,
                cad_app::CommandPayload::FeatureEdit(input),
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
impl super::super::CadSession {
    /// `FEATURESUPPRESS <order>` / `FEATUREUNSUPPRESS <order>`.
    pub(crate) fn feature_suppress_argument(
        &self,
        argument: &str,
        text: &str,
        suppress: bool,
    ) -> Result<(), String> {
        let token = argument.trim();
        let Some(order) = token.parse::<u32>().ok() else {
            return self.refuse_argument(format!(
                "feature.suppress_invalid: FEATURESUPPRESS/FEATUREUNSUPPRESS take one unsigned \
                 order; got {text}"
            ));
        };
        self.dispatch_typed_argument(
            if suppress {
                "FEATURESUPPRESS"
            } else {
                "FEATUREUNSUPPRESS"
            },
            if suppress {
                cad_app::CommandId::FeatureSuppress
            } else {
                cad_app::CommandId::FeatureUnsuppress
            },
            cad_app::CommandPayload::FeatureToggle {
                order,
                suppressed: suppress,
            },
        )
    }
}
impl super::super::CadSession {
    /// `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD
    /// [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`: one projected orthographic
    /// or axonometric view on the sheet. `SCALE` and `ROTATE` (case-insensitive,
    /// either order, each at most once) are optional; an omitted scale is
    /// `1.0`, the accepted scale range is `(0, 1000]`, and `ROTATE` takes any
    /// finite number of degrees. `HIDDEN` is a standalone case-insensitive
    /// token accepted at most once in any position; the host accepts it for
    /// `FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` and `ISO`/`DIMETRIC`/`TRIMETRIC`
    /// (with optional `ROTATE`) and refuses `STANDARD + HIDDEN` by
    /// `drawing.view_hidden`. `STANDARD` with `ROTATE` is syntactically
    /// accepted here and refused by the host's `drawing.view_rotate` check.
    pub(crate) fn drawview_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let direction = parts
            .first()
            .map(|word| word.to_ascii_uppercase())
            .unwrap_or_default();
        if !matches!(
            direction.as_str(),
            "FRONT"
                | "RIGHT"
                | "LEFT"
                | "BACK"
                | "BOTTOM"
                | "ISO"
                | "DIMETRIC"
                | "TRIMETRIC"
                | "STANDARD"
        ) {
            return self.refuse_argument(format!(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, \
                 ISO, DIMETRIC, TRIMETRIC and STANDARD; got {text}"
            ));
        }
        let mut scale = 1.0;
        let mut rotate: Option<f64> = None;
        let mut seen_scale = false;
        let mut hidden = false;
        let mut index = 1;
        while index < parts.len() {
            let keyword = parts[index];
            if keyword.eq_ignore_ascii_case("HIDDEN") {
                if hidden {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>] [HIDDEN] at most once each; got {text}"
                    ));
                }
                hidden = true;
                index += 1;
                continue;
            }
            let Some(value) = parts.get(index + 1).copied() else {
                return self.refuse_argument(format!(
                    "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                     [ROTATE <deg>]; got {text}"
                ));
            };
            if keyword.eq_ignore_ascii_case("SCALE") {
                if seen_scale {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>]; got {text}"
                    ));
                }
                seen_scale = true;
                let Ok(factor) = value.parse::<f64>() else {
                    return self.refuse_argument(format!(
                        "drawing.view_scale: the view scale must be a number; got {value:?}"
                    ));
                };
                if !(factor.is_finite() && factor > 0.0 && factor <= 1000.0) {
                    return self.refuse_argument(format!(
                        "drawing.view_scale: the view scale must be finite, greater than 0 and \
                         at most 1000; got {factor}"
                    ));
                }
                scale = factor;
            } else if keyword.eq_ignore_ascii_case("ROTATE") {
                if rotate.is_some() {
                    return self.refuse_argument(format!(
                        "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                         [ROTATE <deg>]; got {text}"
                    ));
                }
                let Ok(angle) = value.parse::<f64>() else {
                    return self.refuse_argument(format!(
                        "drawing.view_rotate: the view rotation must be a finite number of \
                         degrees; got {value:?}"
                    ));
                };
                if !angle.is_finite() {
                    return self.refuse_argument(format!(
                        "drawing.view_rotate: the view rotation must be a finite number of \
                         degrees; got {value:?}"
                    ));
                }
                rotate = Some(angle);
            } else {
                return self.refuse_argument(format!(
                    "drawing.view_argument: DRAWVIEW takes <DIRECTION> [SCALE <factor>] \
                     [ROTATE <deg>]; got {text}"
                ));
            }
            index += 2;
        }
        self.dispatch_typed_argument(
            "DRAWVIEW",
            cad_app::CommandId::DrawView,
            cad_app::CommandPayload::DrawingView(cad_app::DrawingViewInput {
                direction,
                scale,
                rotate,
                hidden,
            }),
        )
    }
}
/// Parse `BOMSET <item> <field> <value>`: the field is `QTY`, `PART` or a
/// document-defined extra column key (same shape `BomColumn::validate`
/// accepts: 1..=16 uppercase letters/digits/underscores). The field is
/// uppercased and the value trimmed; the remainder keeps interior spaces, so
/// an empty tail clears an extra-column override. A two-token
/// `BOMSET <item> <KEY>` is the same clear with the value omitted (the command
/// pipeline trims the trailing blank); `QTY` and `PART` still require a value.
/// Whether an extra column is defined (or derived) is the host's decision.
pub(crate) fn parse_bomset_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::BomSetInput, String> {
    let parts: Vec<&str> = argument.splitn(3, char::is_whitespace).collect();
    if parts.len() < 2 {
        return Err(format!(
            "drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or \
             <item> <KEY> [<value>]; got {text}"
        ));
    }
    let item = parts[0].parse::<u32>().ok().filter(|item| *item > 0);
    let Some(item) = item else {
        return Err("drawing.bom_argument: the item must be a positive integer".to_string());
    };
    let field = parts[1].to_ascii_uppercase();
    let value = match parts.get(2) {
        Some(raw) => raw.trim().to_string(),
        // A two-token line is the extra-column clear form; QTY/PART still need
        // their operand and a blank field cannot be a column key.
        None if field == "QTY" || field == "PART" || field.is_empty() => {
            return Err(format!(
                "drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or \
                 <item> <KEY> [<value>]; got {text}"
            ))
        }
        None => String::new(),
    };
    if field == "QTY" && value.parse::<u64>().is_err() {
        return Err("drawing.bom_quantity: QTY needs an unsigned integer".to_string());
    }
    let extra_key = !field.is_empty()
        && field.len() <= 16
        && field
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if field != "QTY" && field != "PART" && !extra_key {
        return Err(format!(
            "drawing.bom_field: expected QTY, PART or an extra column key, got {field}"
        ));
    }
    Ok(cad_app::BomSetInput { item, field, value })
}

/// `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]` /
/// `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`: one of the nine source-view
/// direction words (`FRONT|BACK|LEFT|RIGHT|TOP|BOTTOM|ISO|DIMETRIC|TRIMETRIC`,
/// ASCII case-insensitive) followed by optional `SCALE <factor>` (finite,
/// `(0, 1000]`, default `1.0`) and a standalone `HIDDEN` token, each at most
/// once and in any order. The host owns the selection, layout, exact-body and
/// budget refusals; this mirrors `app_drawing_viewbase::validate_direction` /
/// `validate_scale`.
fn parse_source_view_argument(
    argument: &str,
    command: &str,
    text: &str,
) -> Result<(String, f64, bool), String> {
    let code = command.to_ascii_lowercase();
    let parts: Vec<&str> = argument.split_whitespace().collect();
    // The direction and the options may appear in any order (`HIDDEN TOP
    // SCALE 2` is as valid as `TOP SCALE 2 HIDDEN`); the direction token is
    // located first and the remaining tokens are read as options.
    let direction_index = parts.iter().position(|word| {
        matches!(
            word.to_ascii_uppercase().as_str(),
            "FRONT"
                | "BACK"
                | "LEFT"
                | "RIGHT"
                | "TOP"
                | "BOTTOM"
                | "ISO"
                | "DIMETRIC"
                | "TRIMETRIC"
        )
    });
    let Some(direction_index) = direction_index else {
        return Err(format!(
            "{code}.argument: {command} takes <FRONT|BACK|LEFT|RIGHT|TOP|BOTTOM|ISO|DIMETRIC|\
             TRIMETRIC> [SCALE <factor>] [HIDDEN]; got {text}"
        ));
    };
    if parts
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != direction_index)
        .any(|(_, word)| {
            matches!(
                word.to_ascii_uppercase().as_str(),
                "FRONT"
                    | "BACK"
                    | "LEFT"
                    | "RIGHT"
                    | "TOP"
                    | "BOTTOM"
                    | "ISO"
                    | "DIMETRIC"
                    | "TRIMETRIC"
            )
        })
    {
        return Err(format!(
            "{code}.argument: {command} takes <DIRECTION> [SCALE <factor>] [HIDDEN] at most once \
             each; got {text}"
        ));
    }
    let mut scale = 1.0;
    let mut seen_scale = false;
    let mut hidden = false;
    let mut index = 0;
    while index < parts.len() {
        if index == direction_index {
            index += 1;
            continue;
        }
        let keyword = parts[index];
        if keyword.eq_ignore_ascii_case("HIDDEN") {
            if hidden {
                return Err(format!(
                    "{code}.argument: {command} takes <DIRECTION> [SCALE <factor>] [HIDDEN] \
                     at most once each; got {text}"
                ));
            }
            hidden = true;
            index += 1;
            continue;
        }
        let Some(value) = parts.get(index + 1).copied() else {
            return Err(format!(
                "{code}.argument: {command} takes <DIRECTION> [SCALE <factor>] [HIDDEN]; got \
                 {text}"
            ));
        };
        if keyword.eq_ignore_ascii_case("SCALE") {
            if seen_scale {
                return Err(format!(
                    "{code}.argument: {command} takes <DIRECTION> [SCALE <factor>] [HIDDEN] \
                     at most once each; got {text}"
                ));
            }
            seen_scale = true;
            let Ok(factor) = value.parse::<f64>() else {
                return Err(format!(
                    "{code}.scale: the view scale must be a number; got {value:?}"
                ));
            };
            if !(factor.is_finite() && factor > 0.0 && factor <= 1000.0) {
                return Err(format!(
                    "{code}.scale: the view scale must be finite, greater than 0 and at most \
                     1000; got {factor}"
                ));
            }
            scale = factor;
        } else {
            return Err(format!(
                "{code}.argument: {command} takes <DIRECTION> [SCALE <factor>] [HIDDEN]; got \
                 {text}"
            ));
        }
        index += 2;
    }
    Ok((parts[direction_index].to_ascii_uppercase(), scale, hidden))
}

impl super::super::CadSession {
    /// `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]`: record one base view of
    /// the selected exact model sources on the active paper sheet.
    pub(crate) fn viewbase_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let (direction, scale, hidden) = parse_source_view_argument(argument, "VIEWBASE", text)?;
        self.dispatch_typed_argument(
            "VIEWBASE",
            cad_app::CommandId::ViewBase,
            cad_app::CommandPayload::ViewBase(cad_app::ViewBaseInput {
                direction,
                scale,
                hidden,
            }),
        )
    }

    /// `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`: record one projected
    /// view re-derived from the selected (or only) recorded view's sources.
    pub(crate) fn viewproj_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let (direction, scale, hidden) = parse_source_view_argument(argument, "VIEWPROJ", text)?;
        self.dispatch_typed_argument(
            "VIEWPROJ",
            cad_app::CommandId::ViewProjection,
            cad_app::CommandPayload::ViewProjection(cad_app::ViewProjInput {
                direction,
                scale,
                hidden,
            }),
        )
    }
}

/// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`: three finite
/// parent-view coordinates followed by optional `SCALE <factor>` (finite,
/// `(0, 1000]`, default `1.0`) and a standalone `HIDDEN` token, each at most
/// once and in any order. The host owns the radius range, the parent-view
/// lookup, the empty/budget refusals and the symbol/layer allocation.
fn parse_viewdetail_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::ViewDetailInput, String> {
    let refused = || {
        format!(
            "viewdetail.argument: VIEWDETAIL takes <x> <y> <radius> [SCALE <factor>] [HIDDEN]; \
             got {text}"
        )
    };
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(refused());
    }
    let mut numbers = [0.0_f64; 3];
    for (slot, word) in numbers.iter_mut().zip(&parts[..3]) {
        let Ok(value) = word.parse::<f64>() else {
            return Err(refused());
        };
        if !value.is_finite() {
            return Err(refused());
        }
        *slot = value;
    }
    let mut scale = 1.0;
    let mut seen_scale = false;
    let mut hidden = false;
    let mut index = 3;
    while index < parts.len() {
        let keyword = parts[index];
        if keyword.eq_ignore_ascii_case("HIDDEN") {
            if hidden {
                return Err(refused());
            }
            hidden = true;
            index += 1;
            continue;
        }
        let Some(word) = parts.get(index + 1).copied() else {
            return Err(refused());
        };
        if keyword.eq_ignore_ascii_case("SCALE") {
            if seen_scale {
                return Err(refused());
            }
            seen_scale = true;
            let Ok(factor) = word.parse::<f64>() else {
                return Err(format!(
                    "viewdetail.scale: the view scale must be a number; got {word:?}"
                ));
            };
            if !(factor.is_finite() && factor > 0.0 && factor <= 1000.0) {
                return Err(format!(
                    "viewdetail.scale: the view scale must be finite, greater than 0 and at \
                     most 1000; got {factor}"
                ));
            }
            scale = factor;
        } else {
            return Err(refused());
        }
        index += 2;
    }
    Ok(cad_app::ViewDetailInput {
        center: [numbers[0], numbers[1]],
        radius: numbers[2],
        scale,
        hidden,
    })
}

/// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`:
/// four finite parent-view cut-line coordinates followed by optional
/// `ANGLE <deg>` (finite, default 0), `SCALE <factor>` (finite, `(0, 1000]`,
/// default `1.0`) and a standalone `HIDDEN` token, each at most once and in
/// any order. The host owns the distinct-endpoint check, the parent-view
/// lookup, the empty/budget refusals and the layer allocation.
fn parse_viewsection_argument(
    argument: &str,
    text: &str,
) -> Result<cad_app::ViewSectionInput, String> {
    let refused = || {
        format!(
            "viewsection.argument: VIEWSECTION takes <x1> <y1> <x2> <y2> [ANGLE <deg>] \
             [SCALE <factor>] [HIDDEN]; got {text}"
        )
    };
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(refused());
    }
    let mut numbers = [0.0_f64; 4];
    for (slot, word) in numbers.iter_mut().zip(&parts[..4]) {
        let Ok(value) = word.parse::<f64>() else {
            return Err(refused());
        };
        if !value.is_finite() {
            return Err(refused());
        }
        *slot = value;
    }
    let mut angle_deg = 0.0;
    let mut scale = 1.0;
    let mut seen_angle = false;
    let mut seen_scale = false;
    let mut hidden = false;
    let mut index = 4;
    while index < parts.len() {
        let keyword = parts[index];
        if keyword.eq_ignore_ascii_case("HIDDEN") {
            if hidden {
                return Err(refused());
            }
            hidden = true;
            index += 1;
            continue;
        }
        let Some(word) = parts.get(index + 1).copied() else {
            return Err(refused());
        };
        if keyword.eq_ignore_ascii_case("ANGLE") {
            if seen_angle {
                return Err(refused());
            }
            seen_angle = true;
            let Ok(angle) = word.parse::<f64>() else {
                return Err(format!(
                    "viewsection.angle: ANGLE must be a finite number of degrees; got {word:?}"
                ));
            };
            if !angle.is_finite() {
                return Err(format!(
                    "viewsection.angle: ANGLE must be a finite number of degrees; got {word:?}"
                ));
            }
            angle_deg = angle;
        } else if keyword.eq_ignore_ascii_case("SCALE") {
            if seen_scale {
                return Err(refused());
            }
            seen_scale = true;
            let Ok(factor) = word.parse::<f64>() else {
                return Err(format!(
                    "viewsection.scale: the view scale must be a number; got {word:?}"
                ));
            };
            if !(factor.is_finite() && factor > 0.0 && factor <= 1000.0) {
                return Err(format!(
                    "viewsection.scale: the view scale must be finite, greater than 0 and at \
                     most 1000; got {factor}"
                ));
            }
            scale = factor;
        } else {
            return Err(refused());
        }
        index += 2;
    }
    Ok(cad_app::ViewSectionInput {
        start: [numbers[0], numbers[1]],
        end: [numbers[2], numbers[3]],
        angle_deg,
        scale,
        hidden,
    })
}

impl super::super::CadSession {
    /// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`: record one
    /// detail view of a circular region of a recorded base/projected view.
    pub(crate) fn viewdetail_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_viewdetail_argument(argument, text) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "VIEWDETAIL",
            cad_app::CommandId::ViewDetail,
            cad_app::CommandPayload::ViewDetail(input),
        )
    }

    /// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>]
    /// [HIDDEN]`: record one section view of a recorded base/projected view.
    pub(crate) fn viewsection_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let input = match parse_viewsection_argument(argument, text) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            "VIEWSECTION",
            cad_app::CommandId::ViewSection,
            cad_app::CommandPayload::ViewSection(input),
        )
    }
}
