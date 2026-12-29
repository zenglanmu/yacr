/// The field words a `TABLEDIT FORMAT` line can carry, so a `DOUBLE` without an
/// explicit spacing does not swallow the next field.
pub(crate) fn is_format_field(token: &str) -> bool {
    const FIELDS: [&str; 13] = [
        "ALIGN",
        "ROTATION",
        "COLOR",
        "COLOUR",
        "FILL",
        "LINEWEIGHT",
        "BORDERCOLOR",
        "BORDERCOLOUR",
        "BORDER",
        "MARGIN",
        "DATATYPE",
        "UNIT",
        "FMT",
    ];
    FIELDS.iter().any(|field| token.eq_ignore_ascii_case(field))
}
/// One table colour token: an ACI index `1..=255`, or the field's own symbolic
/// "no colour" word (`BYLAYER` for a text colour, `NONE` for a fill).
///
/// `0` and `256` are deliberately **not** accepted: they are the symbolic
/// `ByBlock`/`ByLayer` DXF values, not palette entries, and a table cell stores
/// the resolved colour rather than a second symbolic layer.
pub(crate) fn parse_cell_color(token: &str, symbolic: &str) -> Option<TableColorValue> {
    if token.eq_ignore_ascii_case(symbolic) {
        return Some(TableColorValue::None);
    }
    let index = parse_positive_integer(token)?;
    // `u8::try_from` already bounds the index to `1..=255` (the parser rejected
    // `0`), which is exactly the palette range a cell record can carry.
    u8::try_from(index).ok().map(TableColorValue::Aci)
}
