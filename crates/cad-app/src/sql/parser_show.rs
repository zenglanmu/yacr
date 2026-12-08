//! `SHOW DATABASES` / `SHOW TABLES` parsing.
//!
//! Kept out of `parser.rs` so the statement dispatcher stays under the
//! file-size ceiling; the grammar is the two catalog listings only.

use cad_domain::CadResult;

use super::ast::{Ident, ShowTarget, ShowWhat, Span};
use super::lexer::syntax;

pub(super) fn show_target(text: &str, ident: Ident, start: Span) -> CadResult<ShowTarget> {
    let what = ShowWhat::from_ident(&ident).ok_or_else(|| {
        syntax(
            text,
            ident.span.start as usize,
            "expected DATABASES or TABLES",
        )
    })?;
    Ok(ShowTarget {
        what,
        span: start.join(ident.span),
    })
}
