
impl NumericSpec {
    fn parse(data_type: TableCellDataType, format_string: &str) -> Result<Self, TableFormatError> {
        let mut spec = NumericSpec {
            precision: None,
            zero_suppression: ZeroSuppression::default(),
            decimal_separator: None,
            thousands_separator: None,
            prefix: String::new(),
            suffix: String::new(),
            conversion: None,
        };
        let mut seen_linear = false;
        let mut seen_precision = false;
        let mut seen_zero = false;
        let mut seen_decimal = false;
        let mut seen_thousands = false;
        let mut seen_affix = false;
        let mut seen_conversion = false;

        let bytes = format_string.as_bytes();
        let mut index = 0usize;
        while index < bytes.len() {
            if bytes[index] != b'%' {
                return Err(format_error(
                    TableFormatReason::UnexpectedLiteral,
                    format!(
                        "format string has literal text at byte {index}: `{}`; text must be in %ps[...]",
                        format_string
                    ),
                ));
            }
            index += 1;
            let code_start = index;
            while index < bytes.len()
                && bytes[index].is_ascii_alphabetic()
                && index - code_start < 3
            {
                index += 1;
            }
            let code = &format_string[code_start..index];
            match code {
                "lu" => {
                    if seen_linear {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    if digits != "2" {
                        return Err(format_error(
                            TableFormatReason::UnsupportedFormatCode,
                            format!(
                                "linear unit format %lu{digits} is not part of the rendered subset; only %lu2 (decimal) is"
                            ),
                        ));
                    }
                    seen_linear = true;
                }
                "pr" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%pr", data_type));
                    }
                    if seen_precision {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    let value = digits.parse::<u8>().map_err(|_| {
                        format_error(
                            TableFormatReason::InvalidPrecision,
                            format!("invalid precision `{digits}`"),
                        )
                    })?;
                    if value > 8 {
                        return Err(format_error(
                            TableFormatReason::InvalidPrecision,
                            format!("precision {value} is outside the documented 0..=8 range"),
                        ));
                    }
                    spec.precision = Some(value);
                    seen_precision = true;
                }
                "zs" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%zs", data_type));
                    }
                    if seen_zero {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    let value = digits.parse::<u16>().map_err(|_| {
                        format_error(
                            TableFormatReason::InvalidZeroSuppression,
                            format!("invalid zero-suppression value `{digits}`"),
                        )
                    })?;
                    spec.zero_suppression = match value {
                        4 => ZeroSuppression {
                            leading: true,
                            trailing: false,
                        },
                        8 => ZeroSuppression {
                            leading: false,
                            trailing: true,
                        },
                        12 => ZeroSuppression {
                            leading: true,
                            trailing: true,
                        },
                        1..=3 => {
                            return Err(format_error(
                                TableFormatReason::UnsupportedFormatCode,
                                format!(
                                    "zero suppression %zs{value} applies to architectural feet/inches only and is not rendered here"
                                ),
                            ));
                        }
                        _ => {
                            return Err(format_error(
                                TableFormatReason::InvalidZeroSuppression,
                                format!(
                                    "zero suppression %zs{value} is not one of 4 (leading), 8 (trailing) or 12 (both)"
                                ),
                            ));
                        }
                    };
                    seen_zero = true;
                }
                "ds" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%ds", data_type));
                    }
                    if seen_decimal {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    spec.decimal_separator = Some(parse_separator("%ds", &digits)?);
                    seen_decimal = true;
                }
                "th" => {
                    if seen_thousands {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    spec.thousands_separator = Some(parse_separator("%th", &digits)?);
                    seen_thousands = true;
                }
                "ps" => {
                    if seen_affix {
                        return Err(duplicate_code(code));
                    }
                    if index >= bytes.len() || bytes[index] != b'[' {
                        return Err(malformed("%ps", "expected `[prefix,suffix]`"));
                    }
                    index += 1;
                    let content_start = index;
                    while index < bytes.len() && bytes[index] != b']' {
                        index += 1;
                    }
                    if index >= bytes.len() {
                        return Err(malformed("%ps", "missing closing `]`"));
                    }
                    let content = &format_string[content_start..index];
                    index += 1;
                    match content.split_once(',') {
                        Some((prefix, suffix)) => {
                            spec.prefix = prefix.to_string();
                            spec.suffix = suffix.to_string();
                        }
                        None => spec.prefix = content.to_string(),
                    }
                    seen_affix = true;
                }
                "ct" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%ct", data_type));
                    }
                    if seen_conversion {
                        return Err(duplicate_code(code));
                    }
                    if index < bytes.len() && bytes[index].is_ascii_digit() {
                        let digits = take_digits(format_string, &mut index)?;
                        if digits != "8" {
                            return Err(format_error(
                                TableFormatReason::UnsupportedFormatCode,
                                format!(
                                    "conversion %ct{digits} is not part of the rendered subset; only %ct8[factor] is"
                                ),
                            ));
                        }
                        if index >= bytes.len() || bytes[index] != b'[' {
                            return Err(malformed("%ct8", "expected `[factor]`"));
                        }
                        index += 1;
                        let factor_start = index;
                        while index < bytes.len() && bytes[index] != b']' {
                            index += 1;
                        }
                        if index >= bytes.len() {
                            return Err(malformed("%ct8", "missing closing `]`"));
                        }
                        let factor_text = &format_string[factor_start..index];
                        index += 1;
                        let factor = factor_text.parse::<f64>().map_err(|_| {
                            format_error(
                                TableFormatReason::InvalidConversionFactor,
                                format!("invalid conversion factor `{factor_text}`"),
                            )
                        })?;
                        if !factor.is_finite() || factor == 0.0 {
                            return Err(format_error(
                                TableFormatReason::InvalidConversionFactor,
                                format!(
                                    "conversion factor `{factor_text}` must be finite and non-zero"
                                ),
                            ));
                        }
                        spec.conversion = Some(factor);
                        seen_conversion = true;
                    } else {
                        return Err(malformed("%ct", "expected `8[factor]`"));
                    }
                }
                other => {
                    return Err(format_error(
                        TableFormatReason::UnknownFormatCode,
                        format!("unknown format code `%{other}` in `{format_string}`"),
                    ));
                }
            }
        }
        if !seen_linear {
            return Err(format_error(
                TableFormatReason::MissingLinearCode,
                format!("format string `{format_string}` has no %lu2 code"),
            ));
        }
        if data_type == TableCellDataType::DecimalNumber && spec.precision.is_none() {
            return Err(format_error(
                TableFormatReason::MissingPrecisionCode,
                format!("Decimal Number format `{format_string}` has no %pr precision code"),
            ));
        }
        Ok(spec)
    }

    fn render_decimal(&self, value: f64) -> Result<String, TableFormatError> {
        if !value.is_finite() {
            return Err(format_error(
                TableFormatReason::NonFiniteValue,
                format!("cannot render non-finite number {value}"),
            ));
        }
        let mut value = value;
        if let Some(factor) = self.conversion {
            value *= factor;
            if !value.is_finite() {
                return Err(format_error(
                    TableFormatReason::NonFiniteValue,
                    format!("conversion of {value} produced a non-finite value"),
                ));
            }
        }
        if value == 0.0 {
            value = 0.0;
        }
        let precision = usize::from(self.precision.unwrap_or(0));
        let fixed = format!("{value:.precision$}");
        let negative = fixed.starts_with('-');
        let body = if negative { &fixed[1..] } else { &fixed[..] };
        let (integer_part, fraction_part) = body.split_once('.').unwrap_or((body, ""));
        let mut fraction = fraction_part.to_string();
        if self.zero_suppression.trailing {
            while fraction.ends_with('0') {
                fraction.pop();
            }
        }
        let suppress_integer_zero =
            self.zero_suppression.leading && integer_part == "0" && !fraction.is_empty();
        let integer = if suppress_integer_zero {
            String::new()
        } else {
            group_digits(integer_part, self.thousands_separator)
        };
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        out.push_str(&integer);
        if !fraction.is_empty() {
            out.push(self.decimal_separator.unwrap_or('.'));
            out.push_str(&fraction);
        }
        Ok(format!("{}{}{}", self.prefix, out, self.suffix))
    }

    fn render_integer(&self, value: i64) -> String {
        self.render_integer_text(value < 0, &value.unsigned_abs().to_string())
    }

    fn render_whole_number(&self, value: f64) -> Result<String, TableFormatError> {
        if !value.is_finite() {
            return Err(format_error(
                TableFormatReason::NonFiniteValue,
                format!("cannot render non-finite number {value}"),
            ));
        }
        if value.fract() != 0.0 {
            return Err(format_error(
                TableFormatReason::ValueNotRenderableForDataType,
                format!("Whole Number data type cannot render fractional value {value}"),
            ));
        }
        let integer = value as i64;
        if integer as f64 != value {
            return Err(format_error(
                TableFormatReason::ValueNotRenderableForDataType,
                format!("value {value} is outside the exact integer range of this model"),
            ));
        }
        Ok(self.render_integer(integer))
    }

    fn render_integer_text(&self, negative: bool, digits: &str) -> String {
        let grouped = group_digits(digits, self.thousands_separator);
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        out.push_str(&grouped);
        format!("{}{}{}", self.prefix, out, self.suffix)
    }
}

fn take_digits(format_string: &str, index: &mut usize) -> Result<String, TableFormatError> {
    let bytes = format_string.as_bytes();
    let start = *index;
    while *index < bytes.len() && bytes[*index].is_ascii_digit() {
        *index += 1;
    }
    if *index == start {
        return Err(format_error(
            TableFormatReason::MalformedFormatCode,
            format!("expected a numeric argument at byte {start} of `{format_string}`"),
        ));
    }
    Ok(format_string[start..*index].to_string())
}

fn parse_separator(code: &str, digits: &str) -> Result<char, TableFormatError> {
    let value = digits.parse::<u32>().map_err(|_| {
        format_error(
            TableFormatReason::InvalidSeparator,
            format!("invalid ASCII code `{digits}` for {code}"),
        )
    })?;
    if !(32..=126).contains(&value) {
        return Err(format_error(
            TableFormatReason::InvalidSeparator,
            format!("{code}{digits} must be a printable ASCII code (32..=126)"),
        ));
    }
    Ok(char::from_u32(value).unwrap_or('?'))
}

fn group_digits(digits: &str, separator: Option<char>) -> String {
    let Some(separator) = separator else {
        return digits.to_string();
    };
    if digits.len() <= 3 {
        return digits.to_string();
    }
    let mut out = String::new();
    let head = digits.len() % 3;
    if head != 0 {
        out.push_str(&digits[..head]);
    }
    let mut index = head;
    while index < digits.len() {
        if !out.is_empty() {
            out.push(separator);
        }
        out.push_str(&digits[index..index + 3]);
        index += 3;
    }
    out
}

fn duplicate_code(code: &str) -> TableFormatError {
    format_error(
        TableFormatReason::DuplicateFormatCode,
        format!("format code `%{code}` appears more than once"),
    )
}

fn not_allowed(code: &str, data_type: TableCellDataType) -> TableFormatError {
    format_error(
        TableFormatReason::FormatCodeNotAllowedForDataType,
        format!(
            "format code `{code}` does not apply to data type `{}`",
            data_type.canonical_name()
        ),
    )
}

fn malformed(code: &str, what: &str) -> TableFormatError {
    format_error(
        TableFormatReason::MalformedFormatCode,
        format!("malformed `{code}`: {what}"),
    )
}
