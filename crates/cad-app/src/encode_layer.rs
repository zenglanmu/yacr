
/// Encode one state as a single-state `.las` file.
///
/// Every unrepresentable attribute is refused by name (never silently dropped
/// or invented): xref-dependent rows, true-colour rows (no ACI index), rows
/// with non-opaque opacity, and names carrying control characters.
pub fn encode_layer_state_las(
    name: &str,
    description: &str,
    restore_mask: i32,
    space_raw: u8,
    current_layer: &str,
    layers: &[LasLayerData],
) -> Result<Vec<u8>, LasEncodeError> {
    export_name(name, "las.export_name", "state name")?;
    if description.contains('\n') || description.contains('\r') {
        return Err(LasEncodeError::new(
            "las.export_description",
            "the description contains a line break",
        ));
    }
    if space_raw > 1 {
        return Err(LasEncodeError::new(
            "las.export_space_raw",
            format!("the raw space value must be 0 or 1, got {space_raw}"),
        ));
    }
    export_name(
        current_layer,
        "las.export_current_layer",
        "current layer name",
    )?;
    if layers.is_empty() {
        return Err(LasEncodeError::new(
            "las.export_no_layers",
            "the state captures no layers",
        ));
    }
    if layers.len() > LAS_MAX_LAYERS {
        return Err(LasEncodeError::new(
            "las.export_too_many_layers",
            format!(
                "the state captures {} layers, more than the {LAS_MAX_LAYERS}-layer bound",
                layers.len()
            ),
        ));
    }

    let mut out = String::new();
    push_pair(&mut out, 0, DICTIONARY);
    push_pair(&mut out, 0, STATE);
    push_pair(&mut out, 1, name);
    push_pair(&mut out, 91, &restore_mask.to_string());
    push_pair(&mut out, 301, description);
    push_pair(&mut out, 290, &space_raw.to_string());
    push_pair(&mut out, 302, current_layer);

    let mut seen: Vec<&str> = Vec::with_capacity(layers.len());
    let mut current_found = false;
    for layer in layers {
        export_name(&layer.name, "las.export_layer_name", "layer name")?;
        if seen
            .iter()
            .any(|other| other.eq_ignore_ascii_case(&layer.name))
        {
            return Err(LasEncodeError::new(
                "las.export_duplicate_layer",
                format!("layer `{}` is listed twice", layer.name),
            ));
        }
        seen.push(&layer.name);
        if layer.name.eq_ignore_ascii_case(current_layer) {
            current_found = true;
        }
        let attributes = &layer.attributes;
        if attributes.xref_dependent {
            return Err(LasEncodeError::new(
                "las.export_xref_dependent",
                format!(
                    "layer `{}` is xref-dependent; a single-state .las has no field for that flag",
                    layer.name
                ),
            ));
        }
        let Some(aci) = attributes.color.aci else {
            return Err(LasEncodeError::new(
                "las.export_true_color",
                format!(
                    "layer `{}` has a true-colour value without an ACI index; group 62 cannot \
                     carry it",
                    layer.name
                ),
            ));
        };
        if aci == 0 {
            return Err(LasEncodeError::new(
                "las.export_color",
                format!(
                    "layer `{}` has ACI 0, which is not a colour index",
                    layer.name
                ),
            ));
        }
        if (attributes.opacity - 1.0).abs() > f32::EPSILON {
            return Err(LasEncodeError::new(
                "las.export_transparency",
                format!(
                    "layer `{}` has opacity {}; group 440 has no confirmed mapping in this build \
                     and only the opaque default (0) is written",
                    layer.name, attributes.opacity
                ),
            ));
        }
        export_name(&attributes.linetype, "las.export_linetype", "linetype name")?;
        let plot_style = attributes.plot_style.as_deref().unwrap_or("");
        if plot_style.chars().any(char::is_control) {
            return Err(LasEncodeError::new(
                "las.export_plot_style",
                format!(
                    "layer `{}` has a plot-style name with a control character",
                    layer.name
                ),
            ));
        }
        let flags: i32 = (attributes.off as i32)
            | ((attributes.frozen as i32) << 1)
            | ((attributes.locked as i32) << 2)
            | ((attributes.plottable as i32) << 3)
            | ((attributes.frozen_in_new_viewport as i32) << 4);
        let lineweight = match attributes.lineweight {
            LayerLineWeight::Default => -3,
            LayerLineWeight::ByLayer => -1,
            LayerLineWeight::Hundredths(value) => i32::from(value),
        };
        push_pair(&mut out, 8, &layer.name);
        push_pair(&mut out, 90, &flags.to_string());
        push_pair(&mut out, 62, &aci.to_string());
        push_pair(&mut out, 370, &lineweight.to_string());
        push_pair(&mut out, 6, &attributes.linetype);
        push_pair(&mut out, 2, plot_style);
        push_pair(&mut out, 440, "0");
    }
    if !current_found {
        return Err(LasEncodeError::new(
            "las.export_current_layer_missing",
            format!("current layer `{current_layer}` is not one of the captured layers"),
        ));
    }
    Ok(out.into_bytes())
}
