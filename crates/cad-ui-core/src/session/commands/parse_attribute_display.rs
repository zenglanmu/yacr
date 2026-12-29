
/// Parse `ATTDISP NORMAL|ON|OFF`.
pub fn parse_attribute_display(argument: &str) -> Option<AttributeDisplayMode> {
    match argument.trim().to_ascii_uppercase().as_str() {
        "NORMAL" | "N" => Some(AttributeDisplayMode::Normal),
        "ON" => Some(AttributeDisplayMode::On),
        "OFF" => Some(AttributeDisplayMode::Off),
        _ => None,
    }
}

/// The stable rejection reason for an attribute command line outside its grammar.
pub fn invalid_attribute_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported or malformed {selector} argument in `{}`; type the documented `{selector}` \
         form and nothing was changed",
        text.trim()
    )
}

fn parse_number(text: &str) -> Option<f64> {
    let value = text.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn parse_boolean(text: &str) -> Option<bool> {
    match text.to_ascii_uppercase().as_str() {
        "ON" | "TRUE" | "1" | "YES" => Some(true),
        "OFF" | "FALSE" | "0" | "NO" => Some(false),
        _ => None,
    }
}

fn parse_align_h(text: &str) -> Option<TextAlignH> {
    match text.to_ascii_uppercase().as_str() {
        "LEFT" | "L" => Some(TextAlignH::Left),
        "CENTER" | "CENTRE" | "CENTERED" | "C" => Some(TextAlignH::Center),
        "RIGHT" | "R" => Some(TextAlignH::Right),
        _ => None,
    }
}

fn parse_align_v(text: &str) -> Option<TextAlignV> {
    match text.to_ascii_uppercase().as_str() {
        "BASELINE" | "BASE" | "B" => Some(TextAlignV::Baseline),
        "BOTTOM" => Some(TextAlignV::Bottom),
        "MIDDLE" | "MID" | "M" => Some(TextAlignV::Middle),
        "TOP" | "T" => Some(TextAlignV::Top),
        _ => None,
    }
}

/// Whether a token starts an option rather than an optional coordinate.
fn is_option(token: &str) -> bool {
    matches!(
        token.to_ascii_uppercase().as_str(),
        "PROMPT"
            | "POSITION"
            | "HEIGHT"
            | "ROTATION"
            | "ORDER"
            | "WIDTH"
            | "WRAP"
            | "OBLIQUE"
            | "BACKWARDS"
            | "UPSIDE_DOWN"
            | "UPSIDEDOWN"
            | "MULTILINE"
            | "MULTI"
            | "STYLE"
            | "JUSTIFY"
            | "ANNOTATIVE"
            | "LAYER"
            | "COLOR"
            | "LINETYPE"
            | "LINEWEIGHT"
            | "CONSTANT"
            | "INVISIBLE"
            | "VERIFY"
            | "PRESET"
            | "LOCK"
            | "LOCKPOSITION"
    )
}
