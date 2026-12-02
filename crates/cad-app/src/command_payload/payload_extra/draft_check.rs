//! `DRAFTCHECK` typed payload.

/// `DRAFTCHECK <X|Y|Z> [<min-deg>]`: pull direction and minimum draft angle.
#[derive(Debug, Clone, PartialEq)]
pub struct DraftCheckInput {
    pub axis: String,
    pub min_angle: f64,
}
