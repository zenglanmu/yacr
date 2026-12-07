//! Stable SQL refusal markers.
//!
//! Every failure carries one of these markers as the prefix of a
//! `CadError::Unsupported` reason so the plugin API and the UI console can
//! branch on the code instead of the sentence. ADR 0117 is the contract.

use cad_domain::CadError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlError {
    Syntax,
    Unsupported,
    UnknownTable,
    UnknownColumn,
    AmbiguousColumn,
    ReadOnlyTable,
    ReadOnlyColumn,
    UnknownFunction,
    BadValue,
    BadColumn,
    NoDocument,
    Stale,
    TransactionActive,
    NoTransaction,
    ParameterMissing,
    ParameterUnknown,
    StatementTooLarge,
    AstTooLarge,
    OutputTooLarge,
    Invariant,
}

impl SqlError {
    pub fn marker(self) -> &'static str {
        match self {
            SqlError::Syntax => "sql.syntax",
            SqlError::Unsupported => "sql.unsupported",
            SqlError::UnknownTable => "sql.schema.unknown_table",
            SqlError::UnknownColumn => "sql.schema.unknown_column",
            SqlError::AmbiguousColumn => "sql.schema.ambiguous_column",
            SqlError::ReadOnlyTable => "sql.schema.read_only_table",
            SqlError::ReadOnlyColumn => "sql.schema.read_only_column",
            SqlError::UnknownFunction => "sql.schema.unknown_function",
            SqlError::BadValue => "sql.type.invalid_value",
            SqlError::BadColumn => "sql.schema.unknown_column",
            SqlError::NoDocument => "sql.no_document",
            SqlError::Stale => "sql.tx.stale",
            SqlError::TransactionActive => "sql.tx.active",
            SqlError::NoTransaction => "sql.tx.none",
            SqlError::ParameterMissing => "sql.parameter.missing",
            SqlError::ParameterUnknown => "sql.parameter.unknown",
            SqlError::StatementTooLarge => "sql.limit.statement_size",
            SqlError::AstTooLarge => "sql.limit.ast_nodes",
            SqlError::OutputTooLarge => "sql.limit.rows",
            SqlError::Invariant => "sql.internal",
        }
    }

    pub fn refusal(self, detail: impl std::fmt::Display) -> CadError {
        CadError::Unsupported(format!("{}: {detail}", self.marker()))
    }
}

impl std::fmt::Display for SqlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.marker())
    }
}
