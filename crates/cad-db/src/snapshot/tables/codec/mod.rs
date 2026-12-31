#![allow(unused_imports, unused_macros)]
    use super::*;
    /// Build one row object; keys serialize sorted (the canonical order).
    macro_rules! row {
        ($($key:literal => $value:expr),* $(,)?) => {{
            #[allow(unused_mut)]
            let mut map = Map::new();
            $(map.insert($key.to_string(), $value);)*
            Value::Object(map)
        }};
    }
    /// Generate both directions of a flat row table: each field is a scalar
    /// with one encode helper and one [`Reader`] accessor.
    macro_rules! flat_table {
        ($encode_fn:ident, $decode_fn:ident, $db_map:ident, $ty:ident, $path:literal,
         { $($field:ident : $enc:ident / $take:ident),* $(,)? }) => {
            fn $encode_fn(db: &DrawingDatabase) -> Vec<Value> {
                db.$db_map.values().map(|row| {
                    let mut map = Map::new();
                    $( map.insert(stringify!($field).to_string(), $enc(&row.$field)); )*
                    Value::Object(map)
                }).collect()
            }
            fn $decode_fn(value: &Value) -> Result<$ty, String> {
                let mut r = Reader::new(value, $path)?;
                let decoded = $ty { $( $field: r.$take(stringify!($field))?, )* };
                r.finish()?; Ok(decoded)
            }
        };
    }
    /// A flat table whose **extended** fields were added after the first archive
    /// shape. The required set is always written and must be present; each
    /// extended field is written only when it differs from `$defaults` and
    /// decodes back to the default when its key is absent, so a row written by
    /// an older build still decodes and a default row stays byte-identical to
    /// the older shape.
    macro_rules! flat_table_compat {
        ($encode_fn:ident, $decode_fn:ident, $db_map:ident, $ty:ident, $path:literal,
         $defaults:expr,
         { $($field:ident : $enc:ident / $take:ident),* $(,)? },
         { $($efield:ident : $eenc:ident / $etake:ident),* $(,)? }) => {
            fn $encode_fn(db: &DrawingDatabase) -> Vec<Value> {
                #[allow(unused_variables)]
                let base: $ty = $defaults;
                db.$db_map.values().map(|row| {
                    let mut map = Map::new();
                    $( map.insert(stringify!($field).to_string(), $enc(&row.$field)); )*
                    $(
                        if row.$efield != base.$efield {
                            map.insert(stringify!($efield).to_string(), $eenc(&row.$efield));
                        }
                    )*
                    Value::Object(map)
                }).collect()
            }
            fn $decode_fn(value: &Value) -> Result<$ty, String> {
                let mut r = Reader::new(value, $path)?;
                let mut decoded: $ty = $defaults;
                $( decoded.$field = r.$take(stringify!($field))?; )*
                $(
                    if let Some(found) = r.$etake(stringify!($efield))? {
                        decoded.$efield = found;
                    }
                )*
                r.finish()?; Ok(decoded)
            }
        };
    }
    /// Decode every row of one table keyed by a field (`value.<key>`).
    macro_rules! collect_by_field {
        ($tables:expr, $kind:ident, $row_fn:ident, $key:ident, $what:literal) => {{
            let mut map = BTreeMap::new();
            for row in rows($tables, TableKind::$kind) {
                let value = $row_fn(row).map_err(|d| row_error(TableKind::$kind, row, d))?;
                if map.insert(value.$key, value).is_some() {
                    return Err(row_error(TableKind::$kind, row,
                                         format!("duplicate {} row", $what)));
                }
            }
            map
        }};
    }
mod tables;
pub(crate) use tables::{DecodedTables, encode, encode_layers, encode_layer_attributes, encode_line_weight, encode_blocks, encode_dynamic_visibility, encode_dynamic_parameter, encode_layouts, encode_viewport, encode_transform3, encode_completeness, encode_plot_settings, encode_mleader_styles, encode_linetypes, encode_xrefs, decode, LayerTables, decode_layers, decode_layer_row, decode_layer_attributes, decode_layer_color, decode_line_weight, DecodedBlocks, BlockRow};
mod rows;
pub(crate) use rows::{decode_blocks, decode_block_row, decode_dynamic_visibility, decode_dynamic_state, decode_dynamic_parameter, decode_layout_row, decode_viewport, decode_transform3, decode_completeness, decode_plot_row, decode_mleader_style, decode_mleader_color, decode_linetype, decode_xrefs, decode_xref, rows, row_error, pid, entity_ids, f64s, bytes, text, num, int, flag, kind_tag, strings, read_unit_tag, encode_mleader_color, Reader, value_of_str, value_of_i16, value_of_i32, value_of_u32, value_of_uint, value_of_f64, value_of_id};
#[cfg(test)]
mod tests;
