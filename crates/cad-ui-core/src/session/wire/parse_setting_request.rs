#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse one `cad_set_setting` request into the typed key/value pair.
///
/// The wire is `{ key: <stable camelCase key>, value: <bool|string|number|array> }`.
/// An unknown key is refused with `settings.unknown_key`; a wrong value shape is
/// refused with `settings.invalid_value`; a `plotFormat` other than `svg`/`pdf`
/// is refused by the key table's own validation, as is a colour that is not
/// `#rrggbb`, a crosshair percentage outside `1..=100` and a GPU budget outside
/// `10..=80` (the same authority the owner thread uses). Nothing is coerced and
/// no file is touched here.
///
/// A JSON array becomes [`CadSettingValue::TextList`] only when every element is
/// a JSON string; any other element shape is refused at this boundary. The key
/// table then decides whether the key accepts a list (the Support File Search
/// Path key does; every scalar key refuses it) and whether each entry is valid
/// (trimmed, non-empty, no control character).
///
/// A JSON number has two typed shapes: a non-negative integer that fits `u32`
/// becomes [`CadSettingValue::Number`]; a fractional one becomes
/// [`CadSettingValue::Real`] (never truncated into the integer shape, so
/// `snapSpacing: 2.5` cannot become `2`). Negative integers and integers outside
/// `u32` stay refused at this boundary: no key accepts them, and widening them
/// into `Real` would silently re-validate a value that was never a legal number.
/// Which keys accept which shape — and that a float on a boolean-or-integer key
/// is still [`super::super::SETTINGS_INVALID_VALUE`] — is [`CadSettingKey::validate`]'s
/// decision, not this parser's.
pub fn parse_setting_request(
    key: &str,
    value: &serde_json::Value,
) -> Result<(CadSettingKey, CadSettingValue), String> {
    let key =
        CadSettingKey::parse(key).ok_or_else(|| super::super::SETTINGS_UNKNOWN_KEY.to_string())?;
    let value = match value {
        serde_json::Value::Bool(enabled) => CadSettingValue::Bool(*enabled),
        serde_json::Value::String(text) => CadSettingValue::Text(text.clone()),
        serde_json::Value::Array(items) => {
            let mut paths = Vec::with_capacity(items.len());
            for item in items {
                let Some(text) = item.as_str() else {
                    return Err(super::super::SETTINGS_INVALID_VALUE.to_string());
                };
                paths.push(text.to_string());
            }
            CadSettingValue::TextList(paths)
        }
        serde_json::Value::Number(number) => {
            if let Some(integer) = number
                .as_u64()
                .and_then(|number| u32::try_from(number).ok())
            {
                CadSettingValue::Number(integer)
            } else if number.is_f64() {
                // A real that is not a non-negative `u32` integer. A non-finite
                // real cannot arrive from JSON, but the shape is refused rather
                // than carried to the host as a special value.
                match number.as_f64() {
                    Some(real) if real.is_finite() => CadSettingValue::Real(real),
                    _ => return Err(super::super::SETTINGS_INVALID_VALUE.to_string()),
                }
            } else {
                // A negative or out-of-`u32` integer: no key accepts it.
                return Err(super::super::SETTINGS_INVALID_VALUE.to_string());
            }
        }
        _ => return Err(super::super::SETTINGS_INVALID_VALUE.to_string()),
    };
    key.validate(&value).map_err(str::to_string)?;
    Ok((key, value))
}
