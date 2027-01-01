//! The shared create funnel's input types and session-colour resolution.
//!
//! Split out of `trim_extend.rs` (2026-11-16) so both files stay inside the
//! 1000-line code gate; nothing here changed behaviour. `NewEntityInsert` is the
//! bundle the funnel takes instead of six positional parameters, and
//! `new_entity_color` is the one place the session `COLOR` token becomes a
//! stored display colour.

use super::*;

/// The per-insertion options of the shared create funnel
/// ([`Application::insert_new_entities`]).
///
/// Bundled instead of six positional parameters so the stored `type_key` override
/// fits without a second, near-identical funnel. `type_key: None` is exactly the
/// pre-existing behaviour ([`class_name`]'s answer).
pub(crate) struct NewEntityInsert<'a> {
    pub(super) layer: LayerId,
    pub(super) space: SpaceId,
    /// A captured display state (render attributes + dynamic-visibility
    /// membership); only the single-entity OFFSET path captures one.
    pub(super) display: Option<cad_db::EntityDisplayState>,
    /// The session current-property display state (COLOR/CELTYPE/CELWEIGHT)
    /// stamped on the inserted rows; `None` stages no display state at all,
    /// which is exactly the pre-token behaviour.
    pub(super) style: Option<cad_db::EntityDisplayState>,
    /// The stored `type_key` override; `None` = [`class_name`].
    pub(super) type_key: Option<&'a str>,
    /// The retained `XLINE` / `RAY` construct-line record (`base`, unit
    /// direction, ray flag) written beside the new entity row. `None` for every
    /// ordinary creation; `Some` only for the single-entity construct-line
    /// create path.
    pub(super) construct: Option<cad_domain::ConstructLine>,
    /// The transaction / undo label (also used in refusal messages).
    pub(super) label: &'a str,
}

/// The session `COLOR` colour the create funnel stamps on a new entity.
///
/// `256` is AutoCAD's ByLayer token and `0` its ByBlock token. ByLayer is the
/// **absence** of a per-entity override, so it returns `None` and the inserted
/// row keeps exactly the pre-`COLOR` behaviour; `0` stays symbolic (`ByBlock`)
/// because the block-reference resolution is the model's, not this funnel's.
/// `1..=255` resolves through the one ACI table the build owns
/// ([`crate::property_value::rgb_for_aci`]) — the same table
/// `SETENTITYPROPERTY color aci:N` writes — so a created entity and a recoloured
/// one store the identical value and both export the same way.
///
/// The token's closed domain is enforced by
/// [`crate::session_state::DraftingExtras::set_current_color`], so an
/// unresolvable index here is an invariant violation, never a silent fallback to
/// ByLayer.
pub(super) fn new_entity_color(session: &SessionState) -> CadResult<Option<cad_db::EntityColor>> {
    match session.drafting_extras.current_color() {
        256 => Ok(None),
        0 => Ok(Some(cad_db::EntityColor::ByBlock)),
        aci => crate::property_value::rgb_for_aci(aci as u16)
            .map(|rgb| Some(cad_db::EntityColor::Explicit(rgb)))
            .ok_or_else(|| {
                CadError::Invariant(format!(
                    "color.invalid_value: the session COLOR token {aci} is outside the ACI palette \
                     this build resolves, so a created entity's colour cannot be derived from it"
                ))
            }),
    }
}

/// The full session current-property display state for one newly created
/// entity: the session `COLOR` token plus `CELTYPE`/`CELWEIGHT` resolved against
/// the drawing's own tables through the shared property grammar.
///
/// `None` means every token is its default `ByLayer`: no display state is
/// staged, byte-identical to the pre-token create path. Any non-default token
/// produces one state carrying all three attributes, so a created entity gets
/// exactly what the Properties palette/Ribbon shows as current.
pub(super) fn new_entity_style(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
) -> CadResult<Option<cad_db::EntityDisplayState>> {
    let mut state = cad_db::EntityDisplayState::default();
    let mut any = false;
    if let Some(color) = new_entity_color(session)? {
        state.attributes.color = color;
        any = true;
    }
    match crate::property_value::parse(
        drawing,
        "linetype",
        session.drafting_extras.current_linetype(),
    )? {
        crate::property_value::PropertyValue::Linetype(
            crate::property_value::LinetypeTarget::ByLayer,
        ) => {}
        crate::property_value::PropertyValue::Linetype(
            crate::property_value::LinetypeTarget::ByBlock,
        ) => {
            state.attributes.linetype = cad_db::EntityLineType::ByBlock;
            any = true;
        }
        crate::property_value::PropertyValue::Linetype(
            crate::property_value::LinetypeTarget::Named { name, pattern },
        ) => {
            state.attributes.linetype = cad_db::EntityLineType::Explicit {
                name,
                pattern,
                scale: 1.0,
            };
            any = true;
        }
        _ => {
            return Err(CadError::Invariant(
                "linetype.current: session CELTYPE did not resolve to a linetype".into(),
            ))
        }
    }
    match crate::property_value::parse(
        drawing,
        "lineweight",
        session.drafting_extras.current_lineweight(),
    )? {
        crate::property_value::PropertyValue::Lineweight(cad_db::EntityLineWeight::ByLayer) => {}
        crate::property_value::PropertyValue::Lineweight(weight) => {
            state.attributes.lineweight = weight;
            any = true;
        }
        _ => {
            return Err(CadError::Invariant(
                "lineweight.current: session CELWEIGHT did not resolve to a lineweight".into(),
            ))
        }
    }
    match crate::property_value::parse(
        drawing,
        "transparency",
        session.drafting_extras.current_transparency(),
    )? {
        crate::property_value::PropertyValue::Transparency(
            cad_db::EntityTransparency::ByLayer,
        ) => {}
        crate::property_value::PropertyValue::Transparency(transparency) => {
            state.attributes.transparency = transparency;
            any = true;
        }
        _ => {
            return Err(CadError::Invariant(
                "transparency.current: session CETRANSPARENCY did not resolve to a                  transparency"
                    .into(),
            ))
        }
    }
    Ok(any.then_some(state))
}
