//! `DATUMAXIS` typed payload.

/// `DATUMAXIS <X|Y|Z> <offset> [name]`: a named world-parallel reference axis.
#[derive(Debug, Clone, PartialEq)]
pub struct DatumAxisInput {
    pub axis: String,
    pub offset: f64,
    pub name: Option<String>,
}
