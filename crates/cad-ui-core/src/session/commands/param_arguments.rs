//! The `-PARAMETERS` command-line grammar (ADR-0043 D9; no solver is
//! implemented, so only the user-parameter table exists).
//!
//! `PARAMETERS` (no dash) is the chrome-local Parameters Manager *panel*; the
//! dashed spelling is the **command-line** form. Its bare name is the read-only
//! list ([`crate::CommandId::ParamList`]); the typed forms below are the one
//! structural/editor surface the panel itself drives:
//!
//! ```text
//! -PARAMETERS                          list every user parameter
//! -PARAMETERS ?                        the same list (explicit report form)
//! -PARAMETERS NEW <name> <kind> <expr> create a row at the next sequence
//! -PARAMETERS SET <target> <expr>      replace one row's expression
//! -PARAMETERS RENAME <target> <name>   rename one row (references survive)
//! -PARAMETERS DELETE <target>          delete one unreferenced row
//! -PARAMETERS CONFIG [<name>]          activate a configuration or the base table
//! -PARAMETERS CONFIGNEW <name> [PARENT <parent>]  add an empty configuration
//! -PARAMETERS CONFIGRENAME <name> <new-name>      rename a stored configuration
//! -PARAMETERS CONFIGDELETE <name>                 delete a childless, inactive one
//! -PARAMETERS CONFIGDESC <name> [<description...>] set/clear a configuration's description
//! -PARAMETERS CONFIGSET <config> <target> <expr>  set one configuration's override
//! -PARAMETERS CONFIGUNSET <config> <target>       remove one configuration's override
//! -PARAMETERS CONFIGSUPPRESS <config> <target>    suppress one parameter in a configuration
//! -PARAMETERS CONFIGUNSUPPRESS <config> <target>  remove a configuration's suppression
//! -PARAMETERS CONFIGPARENT <config> <parent|NONE> reset a configuration's parent link
//! ```
//!
//! `CONFIGPARENT` takes exactly two operands; a bare `NONE` (case-insensitive)
//! clears the parent link, while a quoted `"NONE"` names the configuration
//! `NONE` literally like any other stored name. The table's own validation
//! refuses an unknown parent or a cycle (`param.unknown_config` /
//! `param.config_cycle`), the same rule as `CONFIGNEW ... PARENT`.
//!
//! * `<name>` is one token; a name with spaces is quoted (`"My width"`). Names
//!   are compared **exactly** by the parameter table, so the command-line tail
//!   is forwarded with the typed spelling (the React chrome treats it as a
//!   case-preserving tail) and the host never case-folds a name.
//! * `<kind>` is `length`, `number` or `angle`, case-insensitive: the same three
//!   tokens the parameter table stores.
//! * `<target>` is an exact parameter name first, then a numeric sequence.
//! * `<expr>` is a number or an arithmetic expression over **parameter names**,
//!   `pi`, the operators `+ - * / ^` and parentheses. It is parsed into the
//!   domain's own [`Expr`] tree here; dimensions, references, cycles and budgets
//!   stay the domain/database call (one merged write path), never a second
//!   grammar. Functions (`sqrt`, `if`, …) are stored forms a document may carry
//!   but are not admitted on this typed line: a function name is refused as an
//!   unknown parameter by name.
//!
//! Every form performs exactly one `PARAM` op. Parameter-table edits are one
//! transaction/revision/undo step; configuration-table edits (`CONFIGNEW`,
//! `CONFIGRENAME`, `CONFIGDELETE`, `CONFIGDESC`, `CONFIGSET`, `CONFIGUNSET`,
//! `CONFIGSUPPRESS`, `CONFIGUNSUPPRESS`, `CONFIGPARENT`) are stored table edits
//! with one revision and no undo step (no configuration-table history patch
//! type exists).
//! Nothing is defaulted: a missing operand, an unknown keyword, an empty target
//! or an unparsable expression is a stable refusal and writes nothing.
//!
//! The grammar is split from `session/point_style.rs` (the argument dispatch)
//! because it is a pure parser here and a session read there; every SQL-free
//! contract test can exercise it directly.

#![allow(unused_imports, unused_macros)]
use cad_domain::param::{BinaryOp, Expr, ParamConst, ParamKind, ParamSeq};

mod dash_parameters_selector;
mod peek;
pub use dash_parameters_selector::{
    invalid_dash_parameters_argument_reason, parse_dash_parameters_argument, parse_expression,
    DashParametersOps, ParamArgumentError, ParamTarget, DASH_PARAMETERS_SELECTOR,
};
pub(crate) use dash_parameters_selector::{
    parse_kind, parse_target, take_name, take_token, tokenize_expression, ExpressionParser,
    ExpressionToken,
};
