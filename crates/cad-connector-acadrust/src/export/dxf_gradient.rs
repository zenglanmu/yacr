
fn dxf_gradient(gradient: &HatchGradient) -> HatchGradientPattern {
    let mut dxf = HatchGradientPattern::new();
    dxf.enabled = true;
    match gradient {
        HatchGradient::TwoColor {
            name,
            reserved,
            angle_raw,
            shift,
            stops,
        } => {
            dxf.name = name.clone();
            dxf.reserved = *reserved;
            dxf.angle = *angle_raw;
            dxf.shift = *shift;
            dxf.is_single_color = false;
            dxf.color_tint = 0.0;
            dxf.colors = gradient_colors(stops);
        }
        HatchGradient::SingleColor {
            name,
            reserved,
            angle_raw,
            shift,
            tint,
            stops,
        } => {
            dxf.name = name.clone();
            dxf.reserved = *reserved;
            dxf.angle = *angle_raw;
            dxf.shift = *shift;
            dxf.is_single_color = true;
            dxf.color_tint = *tint;
            dxf.colors = gradient_colors(stops);
        }
    }
    dxf
}

fn gradient_stops(gradient: &HatchGradient) -> &[GradientStop] {
    match gradient {
        HatchGradient::TwoColor { stops, .. } | HatchGradient::SingleColor { stops, .. } => stops,
    }
}

fn gradient_colors(stops: &[GradientStop]) -> Vec<GradientColorEntry> {
    stops
        .iter()
        .map(|stop| GradientColorEntry {
            value: stop.value,
            color: Color::from_rgb(stop.rgb[0], stop.rgb[1], stop.rgb[2]),
            // The importer drops these, so there is nothing to write back.
            color_name: None,
            book_name: None,
        })
        .collect()
}

fn dxf_style(style: HatchStyle) -> DxfStyleType {
    match style {
        HatchStyle::Normal => DxfStyleType::Normal,
        HatchStyle::Outer => DxfStyleType::Outer,
        HatchStyle::Ignore => DxfStyleType::Ignore,
    }
}

fn dxf_pattern_type(pattern_type: HatchPatternType) -> DxfPatternType {
    match pattern_type {
        HatchPatternType::UserDefined => DxfPatternType::UserDefined,
        HatchPatternType::Predefined => DxfPatternType::Predefined,
        HatchPatternType::Custom => DxfPatternType::Custom,
    }
}
