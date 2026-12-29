impl CadSettingKey {

    /// Validate a typed value for this key.
    ///
    /// Returns the stable refusal code on mismatch. `plotFormat` accepts only its
    /// two representable vector formats, `wgpu_backend` only the three
    /// [`WGPU_BACKEND_VALUES`] tokens (any other string, and any non-string, is
    /// [`SETTINGS_INVALID_VALUE`] — never coerced to `auto`), the two backgrounds
    /// accept only a canonical `#rrggbb` colour, `crosshairSize` accepts only an
    /// integer percentage in `1..=100`, `pickboxSize` an integer pixel count in
    /// `1..=50`, `apertureSize` an integer pixel count in `1..=50`,
    /// `gripObjLimit` an integer object count in `0..=32767` (`0` = no limit),
    /// `gpuBudgetPercent` an integer percentage of the graphics card's memory in
    /// `10..=80` (all four rejected, never clamped), `msaaMode` only the three
    /// canvas-anti-aliasing tokens (`off`/`2x`/`4x`), `snapSpacing` a finite
    /// spacing greater than zero drawing units (an integer or a real; `0`,
    /// negative, non-finite and a wrong shape are rejected, never defaulted),
    /// `orbitSensitivityPercent` a finite percentage in `25..=200` (again an
    /// integer or a real, rejected rather than clamped), `orbitPoleMode` only the
    /// three pole-policy tokens (`clamp`/`free`/`roll`), and
    /// every switch (including `gridSnapEnabled`, `orthoEnabled`, `leftDragPans`
    /// and `dynamicPrompt`) is a boolean, and `dynMode` is an integer in `0..=3`.
    pub fn validate(self, value: &CadSettingValue) -> Result<(), &'static str> {
        match self {
            Self::WgpuBackend => match value {
                CadSettingValue::Text(token) if WGPU_BACKEND_VALUES.contains(&token.as_str()) => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The UI theme is one of the two tokens this build draws. An unknown
            // token is refused, never normalized to the default.
            Self::Theme => match value {
                CadSettingValue::Text(token) if THEME_VALUES.contains(&token.as_str()) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The xref path-type default is the database's closed token set
            // (`full`/`relative`/`none`), parsed through `XrefPathType::parse`
            // (case-insensitive, surrounding whitespace ignored). Any other
            // token or a non-string shape is refused, never normalized to the
            // default.
            Self::RefPathType => match value {
                CadSettingValue::Text(token)
                    if cad_db::XrefPathType::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The ViewCube display bitmask is exactly `0..=3` (bit 1 = 3D class,
            // bit 2 = 2D class). Out of range is refused, never clamped.
            Self::NavvcubeDisplay => match value {
                CadSettingValue::Number(display) if *display <= 3 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The Tool Palettes View Options preference: one strict JSON-text
            // object with exactly `style`/`size`/`applyTo`, each in its closed
            // token set. Any other shape or token is refused, never defaulted or
            // clamped.
            Self::ToolPalettesView => match value {
                CadSettingValue::Text(text)
                    if ToolPalettesViewSettings::parse_json(text).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The Support File Search Path list: a `TextList` whose entries all
            // trim to a non-empty, control-character-free folder path. Order is
            // preserved; a wrong shape, an empty entry or a control character
            // refuses the whole list, never silently drops an entry.
            Self::SupportFileSearchPaths => match value {
                CadSettingValue::TextList(paths)
                    if normalize_support_file_search_paths(paths).is_ok() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Profiles actions: one strict JSON-text action. Structured errors
            // (bad JSON, unknown/extra field, unknown action such as Export or
            // Import, invalid name/description) return their stable
            // `profiles.*` code; any non-text shape is the generic invalid value.
            Self::Profiles => match value {
                CadSettingValue::Text(text) => {
                    crate::profiles::validate_profiles_action_text(text)
                }
                CadSettingValue::Bool(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
            Self::PlotFormat => match value {
                CadSettingValue::Text(format) if format == "svg" || format == "pdf" => Ok(()),
                CadSettingValue::Text(_) => Err(SETTINGS_INVALID_PLOT_FORMAT),
                CadSettingValue::Bool(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
            // The Save-As payload/container tokens. An unknown token is refused
            // with `settings.invalid_value`, never normalized to a default.
            Self::AcisVersion => crate::settings_export::acis_version_setting(value),
            Self::DxfVersion => crate::settings_export::dxf_version_setting(value),
            // The `SNAPUNIT` spacing: finite and strictly positive, the same rule
            // the session setter and the config validator enforce. An integer
            // wire number and a fractional one are both accepted, and neither is
            // silently clamped or truncated.
            Self::SnapSpacing => match value {
                CadSettingValue::Number(spacing) if *spacing > 0 => Ok(()),
                CadSettingValue::Real(spacing) if cad_app::snap_spacing_is_valid(*spacing) => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The 3D orbit sensitivity: a percentage of the host's base rate,
            // refused outside `25..=200` rather than clamped. Both an integer wire
            // number and a fractional one are accepted; a non-finite real is
            // refused (the parser already rejects it, this is the table's own
            // guarantee).
            Self::OrbitSensitivityPercent => match value {
                CadSettingValue::Number(percent) if (25..=200).contains(percent) => Ok(()),
                CadSettingValue::Real(percent)
                    if percent.is_finite() && (25.0..=200.0).contains(percent) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The 3D orbit pole policy: exactly the schema's three tokens
            // (`clamp`/`free`/`roll`). An unknown token or a non-string is the
            // generic invalid value, never a default.
            Self::OrbitPoleMode => match value {
                CadSettingValue::Text(token) if cad_app::OrbitPoleMode::parse(token).is_some() => {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::BackgroundModel | Self::BackgroundPaper => match value {
                CadSettingValue::Text(text) if HexColor::parse(text).is_some() => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::CrosshairSize => match value {
                CadSettingValue::Number(percent) if (1..=100).contains(percent) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // AutoCAD's own option ranges, in pixels (the same unit the schema
            // documents). Out-of-range values are refused, never clamped.
            Self::PickboxSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewPickbox::RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::ApertureSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewAperture::RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `GRIPOBJLIMIT`: the documented system variable range, refused
            // outside it rather than clamped. `0` is the system variable's own
            // "always display grips" value and stays a legal write.
            Self::GripObjLimit => match value {
                CadSettingValue::Number(limit)
                    if cad_app::viewer_config::ViewGrip::RANGE.contains(limit) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `GRIPSIZE`: the marker/hit square in logical pixels. `0` is not a
            // size (it would draw nothing and be unhittable), so the accepted
            // range starts at 1; out-of-range values are refused, never clamped.
            Self::GripSize => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::ViewGrip::SIZE_RANGE.contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The share of the graphics card's memory CAD may use. The renderer
            // lane reads the effective config; this table only refuses values
            // outside `10..=80`, never clamps them.
            Self::GpuBudgetPercent => match value {
                CadSettingValue::Number(percent)
                    if cad_app::viewer_config::ViewGpuBudget::RANGE.contains(percent) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The drawing/display unit tokens are the schema's stable lowercase
            // set; an unknown token is refused with the generic invalid value,
            // never normalized to `drawing`.
            Self::DrawingUnit | Self::DisplayUnit => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::UnitToken::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Unit precision: `0..=8` decimal places, the schema's own ceiling.
            Self::UnitPrecision => match value {
                CadSettingValue::Number(places)
                    if *places
                        <= u32::from(cad_app::viewer_config::UnitsConfig::MAX_DECIMAL_PLACES) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The recovery interval in seconds: `0` disables the writes, `3600`
            // is the accepted ceiling. Out of range is refused, never clamped.
            Self::RecoveryInterval => match value {
                CadSettingValue::Number(seconds)
                    if *seconds <= cad_app::viewer_config::RecoveryConfig::MAX_INTERVAL_SECONDS =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The persisted font directory: `""` clears the override, otherwise
            // the path must be absolute **and** an existing directory. A
            // relative path, a file, a missing directory and any non-string are
            // refused with the generic code — never trimmed, canonicalized or
            // silently replaced with the default.
            Self::FontsDir => match value {
                CadSettingValue::Text(path) if path.is_empty() => Ok(()),
                CadSettingValue::Text(path) if paths::fonts_dir_is_usable(path) => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The edge-segment import budget: the schema's own range, refused
            // rather than clamped. `0` is not a sentinel here (the reader
            // default is the default value), so it is an out-of-range refusal.
            Self::ImportMaxMeshEdges => match value {
                CadSettingValue::Number(segments)
                    if cad_app::viewer_config::ImportConfig::RANGE.contains(segments) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Canvas anti-aliasing: exactly the schema's three tokens. A number
            // such as `4` is not a token and `8x` is not a choice, so both are
            // refused with the generic code — never clamped to a neighbour.
            Self::MsaaMode => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::MsaaMode::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Local Quick Properties customization: the wire value is a JSON
            // string carrying `{ general, types }`; the dedicated model rejects
            // bad JSON, unknown/duplicate keys, unsupported types and an empty
            // `types` object before anything is persisted.
            Self::QuickPropertiesCustomization => match value {
                CadSettingValue::Text(text)
                    if crate::quick_properties_customization::QuickPropertiesCustomization::parse_json(
                        text,
                    )
                    .is_ok() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // Quick Properties palette preferences: the quadrant token set is
            // closed, the distance/row ranges are refused rather than clamped.
            Self::QpQuadrant => match value {
                CadSettingValue::Text(token)
                    if cad_app::viewer_config::QuickPropertiesQuadrant::parse(token).is_some() =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::QpDistancePx => match value {
                CadSettingValue::Number(pixels)
                    if cad_app::viewer_config::QuickPropertiesConfig::DISTANCE_RANGE
                        .contains(pixels) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::QpMinRows => match value {
                CadSettingValue::Number(rows)
                    if cad_app::viewer_config::QuickPropertiesConfig::MIN_ROWS_RANGE
                        .contains(rows) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // `DYNMODE` is the closed AutoCAD 0..=3 set. Out of range is refused,
            // never clamped to a neighbour.
            Self::DynMode => match value {
                CadSettingValue::Number(mode) if *mode <= 3 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The seven dynamic-input preference tokens: each a closed integer
            // range (DYNDIGRIP is the 0..=31 bitcode). Out-of-range, fractional
            // and wrong-shape values are refused, never clamped.
            Self::DynPiVis => match value {
                CadSettingValue::Number(vis) if *vis <= 2 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynPiCoords => match value {
                CadSettingValue::Number(coords) if *coords <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynPiFormat => match value {
                CadSettingValue::Number(format) if *format <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynDigrip => match value {
                CadSettingValue::Number(bits) if *bits <= 31 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynDiVis => match value {
                CadSettingValue::Number(vis) if *vis <= 2 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynTooltips => match value {
                CadSettingValue::Number(tips) if *tips <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::DynInfoTips => match value {
                CadSettingValue::Number(tips) if *tips <= 1 => Ok(()),
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            // The two-finger gesture deadzones: the schema's own CSS-pixel range,
            // refused rather than clamped.
            Self::PinchPanDeadzonePx | Self::PinchZoomDeadzonePx => match value {
                CadSettingValue::Number(deadzone)
                    if cad_app::viewer_config::InteractionConfig::PINCH_DEADZONE_RANGE
                        .contains(deadzone) =>
                {
                    Ok(())
                }
                _ => Err(SETTINGS_INVALID_VALUE),
            },
            Self::Grid
            | Self::Axes
            | Self::SelectionHighlight
            | Self::SnapHints
            | Self::PdfIncludeLayers
            | Self::SnapEnabled
            | Self::HoverPreview
            | Self::GridSnapEnabled
            | Self::OrthoEnabled
            | Self::LeftDragPans
            | Self::PinchSwitchChannel
            | Self::DynamicPrompt
            | Self::QpAutoCollapse
            | Self::NavbarVisible
            | Self::ViewCubeIn2d
            | Self::ViewCubeIn3d
            | Self::GpuStorageDisabled
            | Self::FormatNoticeEnabled
            | Self::ZoomWheel => match value {
                CadSettingValue::Bool(_) => Ok(()),
                CadSettingValue::Text(_)
                | CadSettingValue::Number(_)
                | CadSettingValue::Real(_)
                | CadSettingValue::TextList(_) => Err(SETTINGS_INVALID_VALUE),
            },
        }
    }
}
