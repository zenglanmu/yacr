//! One paper-table placement: the bottom-left sheet coordinate the table writer
//! consumes. The table kind is the command id, so the coordinate is the only
//! payload data a table command carries.

/// The bottom-left paper coordinate of one static table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaperTableInput {
    pub x: f64,
    pub y: f64,
}
