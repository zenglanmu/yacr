//! `ADCINSERT <path> <LAYER|LINETYPE|STYLE> <name>`: copy one non-block
//! definition from a source drawing into the current drawing.
//!
//! The source extraction lives in
//! `cad_connector_acadrust::design_center_definition` and returns the selected
//! table row plus the linetype row a selected layer resolves through (when the
//! source carries it). This module:
//!
//! 1. refuses a same-name local definition with `adcinsert.item_exists` before
//!    any row is copied (inserting never replaces or silently reuses the
//!    selected definition itself);
//! 2. for a layer, resolves its linetype dependency explicitly: a same-name
//!    local linetype is reused (`adcinsert.dependency_reused`), a missing one
//!    is copied from the source with a fresh id, the built-in default names
//!    (`Continuous`/`ByLayer`/`ByBlock`) resolve implicitly, and a name missing
//!    from both sides refuses with `adcinsert.dependency_missing` and zero
//!    writes;
//! 3. allocates a fresh id for the copied row, stages the row and its reversible
//!    patch, and commits everything through the same combined write as the
//!    block path (one revision, one `ChangeSet`, one undo step);
//! 4. copies text styles' stored font tokens as names only — font files are
//!    not copied.

use std::sync::Arc;

use super::*;
use cad_connector_acadrust::design_center_definition::{
    DesignCenterDefinitionBundle, DesignCenterDefinitionKind,
};
use cad_db::{
    LayerPatch, LinetypePatch, Style, StyleAttributesPatch, StylePatch, DEFAULT_LINETYPE_NAME,
};

use crate::design_center_insert::CopiedDependencies;

/// The user-facing noun for one definition category in diagnostics and refusals.
pub(crate) fn design_center_definition_noun(kind: DesignCenterDefinitionKind) -> &'static str {
    match kind {
        DesignCenterDefinitionKind::Layer => "layer",
        DesignCenterDefinitionKind::Linetype => "linetype",
        DesignCenterDefinitionKind::TextStyle => "text style",
    }
}

/// Whether the current drawing already has a same-name definition of `kind`.
///
/// Layer and linetype uniqueness is case-insensitive across the trimmed name;
/// text styles use the database's exact-first/case-insensitive lookup. Returns
/// the stored name and id so the refusal can report them without guessing.
pub(crate) fn design_center_definition_exists(
    drawing: &DrawingDatabase,
    kind: DesignCenterDefinitionKind,
    name: &str,
) -> Option<(String, u128)> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    match kind {
        DesignCenterDefinitionKind::Layer => drawing
            .layers()
            .find(|layer| layer.name.trim().eq_ignore_ascii_case(trimmed))
            .map(|layer| (layer.name.clone(), layer.id.0)),
        DesignCenterDefinitionKind::Linetype => drawing
            .linetypes()
            .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(trimmed))
            .map(|linetype| (linetype.name.clone(), linetype.id.0)),
        DesignCenterDefinitionKind::TextStyle => drawing
            .style_by_name(trimmed)
            .map(|style| (style.name.clone(), style.id.0)),
    }
}

/// Stable refusal for a selected definition whose name already exists locally.
pub(crate) fn design_center_item_exists_error(
    kind: DesignCenterDefinitionKind,
    existing_name: &str,
    id: u128,
) -> CadError {
    CadError::InvalidInput(format!(
        "adcinsert.item_exists: this drawing already has a {} named '{existing_name}' (id \
         {id}); inserting does not replace an existing definition",
        design_center_definition_noun(kind)
    ))
}

fn is_builtin_linetype_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("continuous")
        || name.eq_ignore_ascii_case("bylayer")
        || name.eq_ignore_ascii_case("byblock")
}

fn merge_layer(
    candidate: &mut DrawingDatabase,
    bundle: &DesignCenterDefinitionBundle,
    deps: &mut CopiedDependencies,
    diagnostics: &mut Vec<Diagnostic>,
) -> CadResult<()> {
    let row = bundle.layers.first().ok_or_else(|| {
        CadError::Invariant("adcinsert.internal: the extracted layer bundle is empty".into())
    })?;
    if let Some((existing_name, id)) = design_center_definition_exists(
        candidate,
        DesignCenterDefinitionKind::Layer,
        &row.layer.name,
    ) {
        return Err(design_center_item_exists_error(
            DesignCenterDefinitionKind::Layer,
            &existing_name,
            id,
        ));
    }

    let linetype_name = row.attributes.linetype.trim().to_string();
    if !linetype_name.is_empty() {
        let existing_name = candidate
            .linetypes()
            .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(&linetype_name))
            .map(|linetype| linetype.name.clone());
        if let Some(existing_name) = existing_name {
            diagnostics.push(Diagnostic {
                object: None,
                code: "adcinsert.dependency_reused".into(),
                message: format!(
                    "ADCINSERT: linetype '{}' already exists in the current drawing and was \
                     reused",
                    existing_name
                ),
            });
        } else if is_builtin_linetype_name(&linetype_name) {
            // Continuous/ByLayer/ByBlock resolve to the drawing's implicit
            // default; no table row is invented or copied for them.
        } else if let Some(source) = bundle
            .linetypes
            .iter()
            .find(|linetype| linetype.name.trim().eq_ignore_ascii_case(&linetype_name))
        {
            let id = candidate.allocate_linetype_id();
            let mut copied = source.clone();
            copied.id = id;
            deps.linetype_changes.push((id, Some(copied.clone())));
            deps.linetype_patches.push(LinetypePatch {
                id,
                before: None,
                after: Some(copied),
            });
        } else {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.dependency_missing: layer '{}' references linetype '{}' which is \
                 missing from both the current drawing and the source drawing; nothing was \
                 copied",
                row.layer.name, linetype_name
            )));
        }
    }

    let id = candidate.next_layer_id();
    let mut new_row = row.clone();
    new_row.layer.id = id;
    new_row.layer.visible = !(new_row.attributes.off || new_row.attributes.frozen);
    deps.layer_changes.push((id, Some(new_row.clone())));
    deps.layer_patches.push(LayerPatch {
        id,
        before: None,
        after: Some(new_row),
    });
    Ok(())
}

fn merge_linetype(
    candidate: &mut DrawingDatabase,
    bundle: &DesignCenterDefinitionBundle,
    deps: &mut CopiedDependencies,
) -> CadResult<()> {
    let row = bundle.linetypes.first().ok_or_else(|| {
        CadError::Invariant("adcinsert.internal: the extracted linetype bundle is empty".into())
    })?;
    if let Some((existing_name, id)) =
        design_center_definition_exists(candidate, DesignCenterDefinitionKind::Linetype, &row.name)
    {
        return Err(design_center_item_exists_error(
            DesignCenterDefinitionKind::Linetype,
            &existing_name,
            id,
        ));
    }
    if row.name.trim().eq_ignore_ascii_case(DEFAULT_LINETYPE_NAME) {
        return Err(CadError::InvalidInput(format!(
            "adcinsert.definition_unsupported: linetype '{}' is the drawing's default linetype \
             and cannot be inserted as a new table row",
            DEFAULT_LINETYPE_NAME
        )));
    }
    let id = candidate.allocate_linetype_id();
    let mut copied = row.clone();
    copied.id = id;
    deps.linetype_changes.push((id, Some(copied.clone())));
    deps.linetype_patches.push(LinetypePatch {
        id,
        before: None,
        after: Some(copied),
    });
    Ok(())
}

fn merge_text_style(
    candidate: &mut DrawingDatabase,
    bundle: &DesignCenterDefinitionBundle,
    deps: &mut CopiedDependencies,
) -> CadResult<()> {
    let copy = bundle.text_styles.first().ok_or_else(|| {
        CadError::Invariant("adcinsert.internal: the extracted text style bundle is empty".into())
    })?;
    if let Some(existing) = candidate.style_by_name(&copy.style.name) {
        return Err(design_center_item_exists_error(
            DesignCenterDefinitionKind::TextStyle,
            &existing.name,
            existing.id.0,
        ));
    }
    let id = candidate.next_style_id();
    let new_style = Style {
        id,
        name: copy.style.name.clone(),
        resource_keys: copy.style.resource_keys.clone(),
    };
    let attributes = copy.attributes.clone();
    deps.style_changes.push((id, Some(new_style.clone())));
    if let Some(attributes) = &attributes {
        deps.style_attribute_changes
            .push((id, Some(attributes.clone())));
    }
    deps.style_patches.push(StylePatch {
        id,
        before: None,
        after: Some(new_style),
        attributes: StyleAttributesPatch {
            before: None,
            after: attributes,
        },
    });
    Ok(())
}

/// Build the candidate copy, copy the selected definition (and its linetype
/// dependency), and commit everything in one combined write.
pub(crate) fn merge_design_center_definition(
    app: &mut Application,
    command: &Command,
    drawing: &DrawingDatabase,
    bundle: &DesignCenterDefinitionBundle,
    source_path: &str,
) -> CadResult<CommandOutcome> {
    let mut candidate = drawing.clone();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut deps = CopiedDependencies::default();
    match bundle.kind {
        DesignCenterDefinitionKind::Layer => {
            merge_layer(&mut candidate, bundle, &mut deps, &mut diagnostics)?
        }
        DesignCenterDefinitionKind::Linetype => merge_linetype(&mut candidate, bundle, &mut deps)?,
        DesignCenterDefinitionKind::TextStyle => {
            merge_text_style(&mut candidate, bundle, &mut deps)?
        }
    }
    let change_set = app.commit_design_center_write(
        command,
        candidate,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        deps,
    )?;

    let summary = match bundle.kind {
        DesignCenterDefinitionKind::Layer => format!(
            "ADCINSERT: copied layer '{}' from '{source_path}' in one transaction (one revision \
             and one ChangeSet); undo removes the copied layer and any copied linetype row in one \
             step",
            bundle.name
        ),
        DesignCenterDefinitionKind::Linetype => format!(
            "ADCINSERT: copied linetype '{}' from '{source_path}' in one transaction (one revision \
             and one ChangeSet); undo removes the copied row in one step",
            bundle.name
        ),
        DesignCenterDefinitionKind::TextStyle => format!(
            "ADCINSERT: copied text style '{}' from '{source_path}' with its stored font names \
             (font files are not copied) in one transaction (one revision and one ChangeSet); undo \
             removes the copied row in one step",
            bundle.name
        ),
    };
    diagnostics.push(Diagnostic {
        object: None,
        code: "adcinsert.summary".into(),
        message: summary,
    });
    Ok(CommandOutcome {
        objects: Vec::new(),
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}
