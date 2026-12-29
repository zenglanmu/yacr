
/// Apply one `<field> <value>` pair to a stored multileader style.
pub(crate) fn apply_mleader_style_field(
    style: &mut MLeaderStyle,
    field: &str,
    value: &str,
    lookups: &MLeaderStyleLookups<'_>,
) -> Result<(), String> {
    let key = field.to_ascii_lowercase();
    match key.as_str() {
        "text_height" | "45" => style.text_height = positive(value, field)?,
        "arrowhead_size" | "44" => style.arrowhead_size = positive(value, field)?,
        "landing_gap" | "42" => style.landing_gap = non_negative(value, field)?,
        "dogleg_length" | "43" => style.dogleg_length = non_negative(value, field)?,
        "text_style" | "text_style_name" | "342" => {
            if !(lookups.text_style)(value) {
                return Err(format!(
                    "mleaderstyle.unknown_text_style: the drawing has no text style named \
                     '{value}'"
                ));
            }
            style.text_style_name = value.trim().to_string();
        }
        "path_type" | "173" => {
            style.path_type = if value.eq_ignore_ascii_case("INVISIBLE")
                || value.eq_ignore_ascii_case("NONE")
                || value == "0"
            {
                MLeaderPathType::Invisible
            } else if value.eq_ignore_ascii_case("STRAIGHT")
                || value.eq_ignore_ascii_case("SEGMENTS")
                || value == "1"
            {
                MLeaderPathType::StraightLineSegments
            } else if value.eq_ignore_ascii_case("SPLINE") || value == "2" {
                MLeaderPathType::Spline
            } else {
                return Err(format!(
                    "mleaderstyle.value_range: path_type must be INVISIBLE, STRAIGHT or SPLINE, \
                     got {value}"
                ));
            };
        }
        "content_type" | "170" => {
            let parsed = integer(value, field)?;
            if !(0..=3).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: content_type must be 0..=3, got {value}"
                ));
            }
            style.content_type = parsed;
        }
        "left_attachment" | "174" => {
            let parsed = integer(value, field)?;
            if !(0..=10).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: left_attachment must be 0..=10, got {value}"
                ));
            }
            style.left_attachment = parsed;
        }
        // DXF style `175` (the entity `174` mirror): a three-way mode, never a
        // rotation, so a number outside `0..=2` is refused rather than clamped.
        "text_angle_type" | "text_angle" | "175" => {
            style.text_angle_type = if value.eq_ignore_ascii_case("PARALLEL")
                || value.eq_ignore_ascii_case("LAST_SEGMENT")
                || value == "0"
            {
                MLeaderTextAngle::ParallelToLastLeaderLine
            } else if value.eq_ignore_ascii_case("HORIZONTAL") || value == "1" {
                MLeaderTextAngle::Horizontal
            } else if value.eq_ignore_ascii_case("OPTIMIZED") || value == "2" {
                MLeaderTextAngle::Optimized
            } else {
                return Err(format!(
                    "mleaderstyle.value_range: text_angle_type must be PARALLEL, HORIZONTAL or \
                     OPTIMIZED, got {value}"
                ));
            };
        }
        // ── Extended fields (minor 70): variable name and DXF code aliases ──
        "leader_color" | "91" => style.leader_color = mleader_color(value, field)?,
        "leader_linetype" | "340" => style.leader_linetype = (lookups.linetype)(value)?,
        "leader_lineweight" | "92" => style.leader_lineweight = (lookups.lineweight)(value)?,
        "arrowhead_block" | "341" => {
            style.arrowhead_block =
                block_or_builtin(value, field, lookups.block, "mleaderstyle.unknown_block")?;
        }
        "break_size" | "143" => style.break_size = non_negative(value, field)?,
        "max_leader_points" | "90" => style.max_leader_points = non_negative_i32(value, field)?,
        "first_segment_angle" | "40" => style.first_segment_angle = finite(value, field)?,
        "second_segment_angle" | "41" => style.second_segment_angle = finite(value, field)?,
        "enable_landing" | "auto_landing" | "290" => style.enable_landing = boolean(value, field)?,
        "annotative" | "296" => style.annotative = boolean(value, field)?,
        "scale_factor" | "142" => style.scale_factor = positive(value, field)?,
        "default_text" | "300" => style.default_text = plain_text(value, field)?,
        "text_color" | "93" => style.text_color = mleader_color(value, field)?,
        "text_always_left" | "always_left_justify" | "297" => {
            style.text_always_left = boolean(value, field)?
        }
        "text_frame" | "frame_text" | "292" => style.text_frame = boolean(value, field)?,
        "right_attachment" | "178" => style.right_attachment = attachment(value, field)?,
        "top_attachment" | "273" => style.top_attachment = attachment(value, field)?,
        "bottom_attachment" | "272" => style.bottom_attachment = attachment(value, field)?,
        "block_name" | "source_block" | "343" => {
            style.block_name =
                block_or_builtin(value, field, lookups.block, "mleaderstyle.unknown_block")?;
        }
        "block_connection" | "block_attachment" | "177" => {
            let parsed = integer(value, field)?;
            if !(0..=1).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: {field} must be 0 (block extents) or 1 \
                     (insertion point), got {value}"
                ));
            }
            style.block_connection = parsed;
        }
        "block_color" | "94" => style.block_color = mleader_color(value, field)?,
        "block_scale" | "47" => style.block_scale = positive(value, field)?,
        other => {
            return Err(format!(
                "mleaderstyle.unknown_field: '{other}' is not a stored MLEADERSTYLE variable; the \
                 writable set is the fields of cad_db::MLeaderStyle"
            ))
        }
    }
    Ok(())
}

/// One finite non-negative `i32` (the maximum leader-points count).
fn non_negative_i32(value: &str, field: &str) -> Result<i32, String> {
    let parsed = value.trim().parse::<i32>().map_err(|_| {
        format!(
            "mleaderstyle.value_integer: {field} must be an integer that fits i32, got '{value}'"
        )
    })?;
    if parsed < 0 {
        return Err(format!(
            "mleaderstyle.value_range: {field} must be >= 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One text attachment index (`0..=10`), refused rather than clamped.
fn attachment(value: &str, field: &str) -> Result<i16, String> {
    let parsed = integer(value, field)?;
    if !(0..=10).contains(&parsed) {
        return Err(format!(
            "mleaderstyle.value_range: {field} must be an integer in 0..=10, got {value}"
        ));
    }
    Ok(parsed)
}

/// One free-text style value: empty allowed, control characters refused.
fn plain_text(value: &str, field: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err(format!(
            "mleaderstyle.value_text: {field} cannot contain control characters"
        ));
    }
    Ok(value.to_string())
}

/// A block name where the empty string means the built-in/absent entry; any
/// other name must resolve in the drawing's BLOCK table.
fn block_or_builtin(
    value: &str,
    field: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
    code: &str,
) -> Result<String, String> {
    let name = value.trim();
    if name.is_empty() {
        return Ok(String::new());
    }
    resolve(name).ok_or_else(|| format!("{code}: {field}: the drawing has no block named '{name}'"))
}

/// One MLEADERSTYLE colour token: `ByBlock` (`0`), `ByLayer` (`256`), `None`
/// (`257`), an ACI index `1..=255`, or `#rrggbb` (packed true colour).
fn mleader_color(value: &str, field: &str) -> Result<MLeaderColor, String> {
    let token = value.trim();
    let describe = || {
        format!(
            "mleaderstyle.value_color: {field} must be ByBlock, ByLayer, None, an ACI index \
             1..=255 or #rrggbb, got '{value}'"
        )
    };
    if token.eq_ignore_ascii_case("BYBLOCK") || token == "0" {
        return Ok(MLeaderColor {
            index: Some(0),
            true_color: None,
        });
    }
    if token.eq_ignore_ascii_case("BYLAYER") || token == "256" {
        return Ok(MLeaderColor {
            index: Some(256),
            true_color: None,
        });
    }
    if token.eq_ignore_ascii_case("NONE") || token == "257" {
        return Ok(MLeaderColor {
            index: Some(257),
            true_color: None,
        });
    }
    if let Some(hex) = token.strip_prefix('#') {
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let rgb = u32::from_str_radix(hex, 16).map_err(|_| describe())?;
            return Ok(MLeaderColor {
                index: None,
                true_color: Some(rgb as i32),
            });
        }
        return Err(describe());
    }
    if let Ok(index) = token.parse::<i64>() {
        if (1..=255).contains(&index) {
            return Ok(MLeaderColor {
                index: Some(index as u16),
                true_color: None,
            });
        }
    }
    Err(describe())
}

/// One finite decimal (plain or exponent) for a size/offset field.
fn finite(value: &str, field: &str) -> Result<f64, String> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite())
        .ok_or_else(|| {
            format!("dimstyle.value_number: {field} must be a finite decimal, got '{value}'")
        })
}

/// One strictly positive finite decimal.
fn positive(value: &str, field: &str) -> Result<f64, String> {
    let parsed = finite(value, field)?;
    if parsed <= 0.0 {
        return Err(format!(
            "dimstyle.value_range: {field} must be > 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One finite, non-negative decimal.
fn non_negative(value: &str, field: &str) -> Result<f64, String> {
    let parsed = finite(value, field)?;
    if parsed < 0.0 {
        return Err(format!(
            "dimstyle.value_range: {field} must be >= 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One `i16` integer.
fn integer(value: &str, field: &str) -> Result<i16, String> {
    value.trim().parse::<i16>().map_err(|_| {
        format!("dimstyle.value_integer: {field} must be an integer that fits i16, got '{value}'")
    })
}

/// One ON/OFF-style boolean (`ON`/`OFF`, `TRUE`/`FALSE`, `YES`/`NO`, `1`/`0`).
fn boolean(value: &str, field: &str) -> Result<bool, String> {
    if ["ON", "TRUE", "YES", "1"]
        .iter()
        .any(|word| value.eq_ignore_ascii_case(word))
    {
        return Ok(true);
    }
    if ["OFF", "FALSE", "NO", "0"]
        .iter()
        .any(|word| value.eq_ignore_ascii_case(word))
    {
        return Ok(false);
    }
    Err(format!(
        "dimstyle.value_boolean: {field} must be ON/OFF (or TRUE/FALSE, YES/NO, 1/0), got \
         '{value}'"
    ))
}
