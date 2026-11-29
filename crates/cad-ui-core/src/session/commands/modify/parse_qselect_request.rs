#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse `<PROPERTY> <operator> <value> [APPEND|EXCLUDE] [SELECTION]`.
///
/// This is the structured `QSELECT` form. `None` keeps the legacy
/// `<PROPERTY> <value>` line working (it has no operator token, so it never
/// reaches this parser's success path).
pub fn parse_qselect_request(argument: &str) -> Option<cad_app::QSelectRequest> {
    let tokens = split_tokens(argument)?;
    if tokens.len() < 3 {
        return None;
    }
    let property = SelectionProperty::parse(&tokens[0])?;
    let operator = parse_selection_operator(&tokens[1])?;
    let value = tokens[2].clone();
    if value.is_empty() {
        return None;
    }
    let mut apply = cad_app::SelectionApply::IncludeNew;
    let mut scope = cad_app::SelectionScope::EntireDrawing;
    let mut seen_apply = false;
    let mut seen_scope = false;
    for token in &tokens[3..] {
        match token.to_ascii_uppercase().as_str() {
            "APPEND" if !seen_apply => {
                seen_apply = true;
                apply = cad_app::SelectionApply::Append;
            }
            "EXCLUDE" if !seen_apply => {
                seen_apply = true;
                apply = cad_app::SelectionApply::ExcludeNew;
            }
            "SELECTION" if !seen_scope => {
                seen_scope = true;
                scope = cad_app::SelectionScope::CurrentSelection;
            }
            _ => return None,
        }
    }
    Some(cad_app::QSelectRequest {
        object_type: None,
        predicate: cad_app::SelectionPredicate {
            property,
            operator,
            value,
        },
        scope,
        apply,
    })
}
/// Parse `<LOGIC> <term> [...]` or one `PROPERTY OP VALUE` term into the
/// structured `FILTER` request.
///
/// The grammar is functional prefix notation with parenthesised groups:
/// `AND`, `OR`, `XOR`, `NOT` each take their members from the rest of the group,
/// and a term is `PROPERTY OP VALUE`. The value may be double-quoted to contain
/// spaces. A term with a missing operator returns `None`, which keeps the
/// legacy `PROPERTY VALUE` line on its existing path.
pub fn parse_filter_request(argument: &str) -> Option<cad_app::FilterRequest> {
    let tokens = split_tokens(argument)?;
    if tokens.is_empty() {
        return None;
    }
    let mut index = 0;
    let expression = parse_filter_expression(&tokens, &mut index)?;
    if index != tokens.len() {
        return None;
    }
    Some(cad_app::FilterRequest {
        expression,
        scope: cad_app::SelectionScope::EntireDrawing,
        apply: cad_app::SelectionApply::Append,
    })
}
pub(crate) fn parse_filter_expression(
    tokens: &[String],
    index: &mut usize,
) -> Option<cad_app::FilterExpression> {
    let token = tokens.get(*index)?;
    if token == "(" {
        *index += 1;
        let expression = parse_filter_expression(tokens, index)?;
        if tokens.get(*index)? != ")" {
            return None;
        }
        *index += 1;
        return Some(expression);
    }
    let keyword = token.to_ascii_uppercase();
    let logic = match keyword.as_str() {
        "AND" => Some(cad_app::FilterLogic::And),
        "OR" => Some(cad_app::FilterLogic::Or),
        "XOR" => Some(cad_app::FilterLogic::Xor),
        "NOT" => Some(cad_app::FilterLogic::Not),
        _ => None,
    };
    if let Some(logic) = logic {
        *index += 1;
        let mut members = Vec::new();
        match logic {
            cad_app::FilterLogic::And | cad_app::FilterLogic::Or => {
                while let Some(next) = tokens.get(*index) {
                    if next == ")" {
                        break;
                    }
                    members.push(parse_filter_expression(tokens, index)?);
                }
                if members.is_empty() {
                    return None;
                }
            }
            cad_app::FilterLogic::Xor => {
                for _ in 0..2 {
                    members.push(parse_filter_expression(tokens, index)?);
                }
            }
            cad_app::FilterLogic::Not => {
                members.push(parse_filter_expression(tokens, index)?);
            }
        }
        return Some(cad_app::FilterExpression::Group { logic, members });
    }
    // A term: `PROPERTY OP VALUE`.
    if tokens.len() < *index + 3 {
        return None;
    }
    let property = SelectionProperty::parse(&tokens[*index])?;
    let operator = parse_selection_operator(&tokens[*index + 1])?;
    let value = tokens[*index + 2].clone();
    if value.is_empty() {
        return None;
    }
    *index += 3;
    Some(cad_app::FilterExpression::Predicate(
        cad_app::SelectionPredicate {
            property,
            operator,
            value,
        },
    ))
}
/// Whether the argument has a `PROPERTY <operator> …` shape.
///
/// Used only to tell a **malformed structured** `QSELECT` line (which must be
/// refused rather than silently downgraded) from the legacy
/// `PROPERTY VALUE` line that has no operator token.
pub fn looks_like_structured_query(argument: &str) -> bool {
    let Some(tokens) = split_tokens(argument) else {
        return false;
    };
    tokens.len() >= 3
        && SelectionProperty::parse(&tokens[0]).is_some()
        && parse_selection_operator(&tokens[1]).is_some()
}
/// Whether the argument starts with a FILTER logic keyword or a group.
pub fn looks_like_filter_expression(argument: &str) -> bool {
    let Some(tokens) = split_tokens(argument) else {
        return false;
    };
    matches!(
        tokens.first().map(|token| token.to_ascii_uppercase()),
        Some(keyword)
            if matches!(keyword.as_str(), "AND" | "OR" | "XOR" | "NOT")
    ) || tokens.first().is_some_and(|token| token == "(")
}
pub(crate) fn parse_selection_operator(token: &str) -> Option<cad_app::SelectionOperator> {
    match token {
        "=" | "==" => Some(cad_app::SelectionOperator::Equals),
        "!=" | "<>" => Some(cad_app::SelectionOperator::NotEqual),
        ">" => Some(cad_app::SelectionOperator::GreaterThan),
        "<" => Some(cad_app::SelectionOperator::LessThan),
        ">=" => Some(cad_app::SelectionOperator::GreaterThanOrEqual),
        "<=" => Some(cad_app::SelectionOperator::LessThanOrEqual),
        "~" => Some(cad_app::SelectionOperator::WildcardMatch),
        "*" => Some(cad_app::SelectionOperator::SelectAll),
        _ => None,
    }
}
/// Split on whitespace, keeping double-quoted runs (including spaces) in one
/// token and treating `(` / `)` as standalone tokens. An unbalanced quote is
/// refused.
pub(crate) fn split_tokens(text: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut started = false;
    for ch in text.trim().chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            '(' | ')' if !quoted => {
                if started || !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                    started = false;
                }
                tokens.push(ch.to_string());
            }
            c if c.is_whitespace() && !quoted => {
                if started || !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            c => {
                current.push(c);
                started = true;
            }
        }
    }
    if quoted {
        return None;
    }
    if started || !current.is_empty() {
        tokens.push(current);
    }
    Some(tokens)
}
/// The stable refusal for a structured `QSELECT` argument outside the grammar.
pub fn invalid_qselect_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (QSELECT needs `<PROPERTY> <OP> <VALUE> [APPEND|EXCLUDE] \
         [SELECTION]`, OP one of = != > < >= <= ~, or the legacy `<PROPERTY> <VALUE>`)",
        text.trim()
    )
}
/// The stable refusal for a structured `FILTER` argument outside the grammar.
pub fn invalid_filter_logic_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (FILTER needs `AND|OR|XOR|NOT <term> [...]` with \
         parenthesised groups and `PROPERTY OP VALUE` terms, or the legacy `PROPERTY VALUE`)",
        text.trim()
    )
}
