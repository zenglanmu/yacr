//! `DATUMPLANE` typed payload.

/// `DATUMPLANE <X|Y|Z> <offset> [name]`: a named world-parallel reference plane.
#[derive(Debug, Clone, PartialEq)]
pub struct DatumPlaneInput {
    pub axis: String,
    pub offset: f64,
    pub name: Option<String>,
}
