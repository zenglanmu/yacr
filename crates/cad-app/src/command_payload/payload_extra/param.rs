//! The `PARAM` structural op (ADR-0043 D9).
//!
//! Split out of `command_payload.rs` because that file is at the 1000-line code
//! gate. The enum's variants are re-exported through `payload_extra`, so the
//! public path is `cad_app::ParamOp` exactly as if it lived beside
//! [`crate::CommandPayload`].

/// One structural edit of the document's parameter table or one element's slot
/// bindings (ADR-0043 D9, the payload of [`crate::CommandId::Param`]).
///
/// One command performs exactly one op. [`ParamOp::Config`] is a runtime
/// evaluation mode with no configuration-selection patch type, and
/// [`ParamOp::ConfigCreate`], [`ParamOp::ConfigRename`], [`ParamOp::ConfigDelete`],
/// [`ParamOp::ConfigDesc`], [`ParamOp::ConfigSet`], [`ParamOp::ConfigUnset`],
/// [`ParamOp::ConfigSuppress`], [`ParamOp::ConfigUnsuppress`] and
/// [`ParamOp::ConfigParent`] are stored table edits with no configuration-table
/// history patch type yet, so those ten record no undo step. Every other op is
/// one transaction and one undo step.
///
/// [`ParamOp::SetValue`] is the table-level value/expression write: it replaces
/// one row's expression and lets the merged write path re-derive every bound
/// element. The properties command's `param.<name>` write remains the
/// **selection-scoped** spelling of the same edit (it refuses a parameter the
/// selection does not bind); both end in the one parametric transaction.
pub enum ParamOp {
    /// Add a row at the next free sequence, keeping the document's names unique.
    Create {
        name: String,
        kind: cad_domain::param::ParamKind,
        expr: cad_domain::param::Expr,
    },
    /// Replace one row's stored expression (`value` or expression form).
    ///
    /// The expression is validated against the row's own kind by the one merged
    /// write path ([`cad_db::DrawingDatabase::apply_parametric_update`]): an
    /// unknown reference, a cycle or a dimension mismatch refuses the whole
    /// batch before anything is stored, so the row, its dependents and the
    /// document revision move together or not at all. A base row the active
    /// configuration overrides or suppresses is refused (`param.config_override`)
    /// exactly like the property write: the derived value comes from the overlay,
    /// so writing the base row would report a change it cannot show.
    SetValue {
        seq: cad_domain::param::ParamSeq,
        expr: cad_domain::param::Expr,
    },
    /// Apply a named configuration overlay (`None` clears it).
    ///
    /// This is a runtime evaluation mode, not a stored edit: no undo step is
    /// recorded (there is no configuration-selection patch type). The derived
    /// geometry still lands in one revision/`ChangeSet`.
    Config { name: Option<String> },
    /// Add one empty named configuration (`tables/configurations.json`).
    ///
    /// The optional parent is another configuration in the **final** table; the
    /// database's apply validation refuses an unknown parent, a cycle or an
    /// over-budget table. A stored table edit, not a runtime mode: it is one
    /// revision and one `ChangeSet` scoped to `TableKind::Configurations`, and it
    /// records no undo step (no configuration-table patch type exists yet).
    ConfigCreate {
        name: String,
        parent: Option<String>,
    },
    /// Rename one stored configuration and every child that names it as parent.
    ///
    /// Overrides and suppression are preserved. If the renamed row is the active
    /// selection, the new name becomes active in the same write. A stored table
    /// edit with no undo step, like [`ParamOp::ConfigCreate`].
    ConfigRename { name: String, next: String },
    /// Delete one stored configuration.
    ///
    /// The command refuses an unknown name (`param.unknown_config`), a
    /// configuration another row names as parent (`param.config_has_children`)
    /// and the active selection (`param.config_active`). A stored table edit with
    /// no undo step, like [`ParamOp::ConfigCreate`].
    ConfigDelete { name: String },
    /// Set one stored configuration's description; an empty text clears it.
    ///
    /// The name must exist (`param.unknown_config`); the domain validates the
    /// description (`param.config_description`). The active configuration may be
    /// described too: a description is metadata and changes no derived geometry.
    /// A stored table edit with no undo step, like [`ParamOp::ConfigCreate`].
    ConfigDesc { name: String, description: String },
    /// Set one stored configuration's override for a base parameter
    /// (`tables/configurations.json`).
    ///
    /// The configuration must exist (`param.unknown_config`) and the sequence
    /// must name a base row (`param.unknown_reference`). The expression's shape
    /// is checked by [`cad_domain::param::ParamConfig::set_override`]; its
    /// dimension against the base row's kind (plus reference and cycle checks)
    /// is enforced before the table commits. A stored table edit with no undo
    /// step, like [`ParamOp::ConfigCreate`].
    ConfigSet {
        name: String,
        seq: cad_domain::param::ParamSeq,
        expr: cad_domain::param::Expr,
    },
    /// Remove one stored configuration's override for a base parameter.
    ///
    /// The configuration must exist (`param.unknown_config`) and the sequence
    /// must name a base row (`param.unknown_reference`). Removing an override
    /// the configuration does not carry is a no-op. A stored table edit with no
    /// undo step, like [`ParamOp::ConfigCreate`].
    ConfigUnset {
        name: String,
        seq: cad_domain::param::ParamSeq,
    },
    /// Suppress one base parameter in a stored configuration
    /// (`tables/configurations.json`).
    ///
    /// The configuration must exist (`param.unknown_config`) and the sequence
    /// must name a base row (`param.unknown_reference`). An override stored for
    /// the same sequence is kept, never cleared: suppression wins over it
    /// within one configuration, and unsuppressing makes that override
    /// effective again. Suppressing an already suppressed row is a no-op. A
    /// stored table edit with no undo step, like [`ParamOp::ConfigCreate`].
    ConfigSuppress {
        name: String,
        seq: cad_domain::param::ParamSeq,
    },
    /// Remove one stored configuration's suppression of a base parameter.
    ///
    /// The configuration must exist (`param.unknown_config`) and the sequence
    /// must name a base row (`param.unknown_reference`). An override stored for
    /// the same sequence is kept and becomes effective again; a parent's
    /// suppression is not affected. Removing a suppression the configuration
    /// does not carry is a no-op. A stored table edit with no undo step, like
    /// [`ParamOp::ConfigCreate`].
    ConfigUnsuppress {
        name: String,
        seq: cad_domain::param::ParamSeq,
    },
    /// Reset one stored configuration's parent link; `None` clears it
    /// (`tables/configurations.json`).
    ///
    /// The configuration must exist (`param.unknown_config`); a parent name
    /// must name another configuration in the same table
    /// (`param.unknown_config`). The new link must not close a parent cycle,
    /// including naming the configuration itself (`param.config_cycle`), so the
    /// call is refused before the table commits. Setting the parent the row
    /// already carries, or clearing an absent parent, is a no-op. Overrides,
    /// suppression and the active selection are untouched; the derived geometry
    /// is re-derived by the next `PARAM CONFIG` selection. A stored table edit
    /// with no undo step, like [`ParamOp::ConfigCreate`].
    ConfigParent {
        name: String,
        parent: Option<String>,
    },
    /// Remove a row that no binding and no other expression references.
    Delete { seq: cad_domain::param::ParamSeq },
    /// Change a row's name; references address the sequence, so they keep working.
    Rename {
        seq: cad_domain::param::ParamSeq,
        name: String,
    },
    /// Bind (or replace) slots on every currently selected element.
    Bind {
        slots: Vec<(String, cad_domain::param::Expr)>,
    },
    /// Remove slots from every currently selected element.
    Unbind { slots: Vec<String> },
}
