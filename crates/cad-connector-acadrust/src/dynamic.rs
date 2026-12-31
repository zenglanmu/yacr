//! Dynamic-block visibility mapping (spec §3.2).
//!
//! acadrust parses the `AcDbBlockVisibilityParameter` side view of a dynamic
//! block: the union of governed member entities (`all_blocks`) and, per named
//! state, the members that state makes visible. The currently shown state is
//! baked into the anonymous block by marking the other states' entities
//! invisible (`EntityCommon::invisible`).
//!
//! This module turns that side view into the neutral [`DynamicBlockVisibility`]
//! descriptor. The active state is resolved honestly from the member visibility
//! flags; when the flags are ambiguous (no state matches, or several do) the
//! active state stays `None` and the result is `Partial` with a stable reason
//! code. Nothing is guessed.

use std::collections::BTreeMap;

use acadrust::objects::{BlockEvalValue, BlockVisibilityParameter};
use cad_db::{
    DynamicBlockParameter, DynamicBlockParameterValue, DynamicBlockState, DynamicBlockVisibility,
};
use cad_domain::{Completeness, EntityId};

/// Stable reason code recorded when the active visibility state cannot be
/// resolved from the source flags.
pub(crate) const REASON_ACTIVE_UNKNOWN: &str = "dynamic_block_active_state_unknown";

/// Stable reason code recorded when a governed/visible member handle has no
/// imported entity (a dangling reference in the parameter).
pub(crate) const REASON_MEMBER_UNRESOLVED: &str = "dynamic_block_member_unresolved";

/// Stable reason code recorded when the upstream dynamic-property projection
/// cannot be read for a definition (missing evaluation node, unsupported
/// object, malformed saved cache).
pub(crate) const REASON_PARAMETERS_UNREADABLE: &str = "dynamic_block_parameters_unreadable";

/// Stable reason code recorded when a reference cannot expose dynamic
/// properties because its insertion scale is not uniform (acadrust returns an
/// empty property list for such a reference, as AutoCAD exposes none).
pub(crate) const REASON_SCALE_NONUNIFORM: &str = "dynamic_block_instance_scale_nonuniform";

/// Stable reason-code prefix recorded for one parameter whose source could not
/// be resolved: a declarative lookup with no action (the upstream empty
/// property), a non-scalar or non-finite value, or a missing parameter handle.
/// The parameter name follows the prefix after `:`.
pub(crate) const REASON_PARAMETER_UNRESOLVED: &str = "dynamic_block_parameter_unresolved";

/// The result of mapping one visibility parameter.
pub(crate) struct MappedVisibility {
    pub descriptor: DynamicBlockVisibility,
    pub completeness: Completeness,
}

/// Map a parsed [`BlockVisibilityParameter`] into the database descriptor.
///
/// `member_ids` maps a source handle value to the entity id the importer
/// assigned, for the entities of the block this parameter governs.
/// `visible_flags` maps a source handle value to the entity's actual
/// `!invisible` flag, used to resolve the active state.
pub(crate) fn map_visibility(
    param: &BlockVisibilityParameter,
    member_ids: &BTreeMap<u64, EntityId>,
    visible_flags: &BTreeMap<u64, bool>,
) -> MappedVisibility {
    let mut reasons: Vec<String> = Vec::new();

    let mut member_entities: Vec<EntityId> = param
        .all_blocks
        .iter()
        .filter_map(|h| member_ids.get(&h.value()).copied())
        .collect();
    if member_entities.len() != param.all_blocks.len() {
        reasons.push(REASON_MEMBER_UNRESOLVED.to_string());
    }
    // `all_blocks` is the union of the states in practice, but a malformed or
    // truncated parameter may leave it empty. Fall back to the union of the
    // states' members so the governed set is never understated.
    for state in &param.states {
        for handle in &state.visible_blocks {
            match member_ids.get(&handle.value()).copied() {
                Some(id) => {
                    if !member_entities.contains(&id) {
                        member_entities.push(id);
                    }
                }
                None => {
                    if !reasons.iter().any(|r| r == REASON_MEMBER_UNRESOLVED) {
                        reasons.push(REASON_MEMBER_UNRESOLVED.to_string());
                    }
                }
            }
        }
    }
    member_entities.sort();
    member_entities.dedup();

    let mut states = Vec::with_capacity(param.states.len());
    for state in &param.states {
        let mut entities: Vec<EntityId> = Vec::with_capacity(state.visible_blocks.len());
        for handle in &state.visible_blocks {
            match member_ids.get(&handle.value()).copied() {
                Some(id) => entities.push(id),
                None => {
                    if !reasons.iter().any(|r| r == REASON_MEMBER_UNRESOLVED) {
                        reasons.push(REASON_MEMBER_UNRESOLVED.to_string());
                    }
                }
            }
        }
        entities.sort();
        entities.dedup();
        states.push(DynamicBlockState {
            name: state.name.clone(),
            entities,
        });
    }

    let active_state = resolve_active_state(param, member_ids, visible_flags, &states);

    let descriptor = DynamicBlockVisibility {
        member_entities,
        states,
        active_state,
    };

    if descriptor.active_state.is_none() {
        reasons.push(REASON_ACTIVE_UNKNOWN.to_string());
    }

    let completeness = if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    };
    MappedVisibility {
        descriptor,
        completeness,
    }
}

/// Determine which state the member visibility flags currently show.
///
/// Considers every governed member handle: `all_blocks` plus each state's
/// `visible_blocks` (the union, matching the descriptor's membership). A state
/// is consistent when its membership agrees with the member's actual
/// `!invisible` flag for every governed member. Returns `Some(name)` only when
/// exactly one state is consistent; any other outcome (no governed members, no
/// states, zero or several consistent states, or a governed handle with no
/// known flag) returns `None`: an unresolved active state is never guessed.
fn resolve_active_state(
    param: &BlockVisibilityParameter,
    member_ids: &BTreeMap<u64, EntityId>,
    visible_flags: &BTreeMap<u64, bool>,
    states: &[DynamicBlockState],
) -> Option<String> {
    if states.is_empty() {
        return None;
    }
    // The set of governed source handles: all_blocks plus every state member.
    let mut governed: Vec<u64> = param.all_blocks.iter().map(|h| h.value()).collect();
    for state in &param.states {
        for handle in &state.visible_blocks {
            governed.push(handle.value());
        }
    }
    governed.sort();
    governed.dedup();
    if governed.is_empty() {
        return None;
    }

    let mut actual_visible: BTreeMap<EntityId, bool> = BTreeMap::new();
    for handle_value in governed {
        // A governed member with no imported entity or no known flag makes the
        // active state unresolvable; do not guess.
        let (Some(id), Some(visible)) = (
            member_ids.get(&handle_value),
            visible_flags.get(&handle_value),
        ) else {
            return None;
        };
        actual_visible.insert(*id, *visible);
    }

    let mut matches: Vec<&DynamicBlockState> = Vec::new();
    for state in states {
        let consistent = actual_visible.iter().all(|(id, visible)| {
            let in_state = state.entities.contains(id);
            *visible == in_state
        });
        if consistent {
            matches.push(state);
        }
    }
    match matches.as_slice() {
        [only] => Some(only.name.clone()),
        _ => None,
    }
}

/// The result of projecting a definition's read-only dynamic parameters.
pub(crate) struct MappedParameters {
    pub descriptor: Vec<DynamicBlockParameter>,
    pub completeness: Completeness,
    /// Upstream error text when the projection itself failed.
    pub error: Option<String>,
}

/// Project a dynamic definition's scalar properties with acadrust 0.7.0's
/// `dynamic_block_properties(definition, None)`.
///
/// `None` means "definition defaults": no sample INSERT state is overlaid, no
/// action is run, and no geometry or visibility is computed. The visibility
/// parameter (when `visibility` names its handle) is skipped because it already
/// has [`DynamicBlockVisibility`]; every other property becomes a read-only
/// [`DynamicBlockParameter`].
///
/// A property whose source cannot be resolved is still recorded (with
/// `source_unresolved`) and named in a `Partial` reason. When the upstream
/// projection fails as a whole, no descriptor is guessed: the list stays empty
/// and the result is `Partial` with [`REASON_PARAMETERS_UNREADABLE`].
pub(crate) fn map_parameters(
    doc: &acadrust::CadDocument,
    definition: acadrust::Handle,
    visibility: Option<acadrust::Handle>,
) -> MappedParameters {
    map_properties(doc, definition, None, visibility)
}

/// Project one **INSERT reference's** scalar dynamic properties with
/// acadrust 0.7.0's `dynamic_block_properties(definition, Some(insert))`.
///
/// `Some(insert)` overlays that reference's saved evaluation cache (linear,
/// point, rotation, lookup, visibility/flip state) on the definition values
/// and scales distance/area values by the reference's uniform insertion scale.
/// It still performs no action evaluation and writes no geometry: every value
/// is the saved read-only state. The visibility parameter is included here
/// (unlike the definition projection, which leaves visibility to its separate
/// descriptor) because its saved value is the reference's current visibility
/// state.
///
/// A non-uniformly scaled reference exposes no property collection in
/// acadrust (nor in AutoCAD); it returns no descriptor and a `Partial` reason
/// with an explanatory error instead of guessing values.
pub(crate) fn map_instance_parameters(
    doc: &acadrust::CadDocument,
    definition: acadrust::Handle,
    insert: acadrust::Handle,
) -> MappedParameters {
    let nonuniform = match doc.get_entity(insert) {
        Some(acadrust::EntityType::Insert(reference)) => {
            let scale = reference.x_scale().abs();
            (reference.y_scale().abs() - scale).abs() > 1e-10 * scale.max(1.0)
                || (reference.z_scale().abs() - scale).abs() > 1e-10 * scale.max(1.0)
        }
        _ => false,
    };
    if nonuniform {
        return MappedParameters {
            descriptor: Vec::new(),
            completeness: Completeness::Partial(vec![REASON_SCALE_NONUNIFORM.to_string()]),
            error: Some("non-uniformly scaled reference exposes no dynamic properties".into()),
        };
    }
    map_properties(doc, definition, Some(insert), None)
}

/// Shared projection for the definition (`insert: None`) and one reference
/// (`insert: Some`) property lists.
fn map_properties(
    doc: &acadrust::CadDocument,
    definition: acadrust::Handle,
    insert: Option<acadrust::Handle>,
    skip_visibility: Option<acadrust::Handle>,
) -> MappedParameters {
    let mut reasons: Vec<String> = Vec::new();
    let mut descriptor: Vec<DynamicBlockParameter> = Vec::new();
    let mut error = None;
    match doc.dynamic_block_properties(definition, insert) {
        Ok(properties) => {
            for property in properties {
                if Some(property.parameter_handle) == skip_visibility {
                    continue;
                }
                let handle = (property.parameter_handle.value() != 0)
                    .then(|| property.parameter_handle.value());
                let value = scalar_value(&property.value);
                let mut value_unresolved = value.is_none();
                let mut allowed_values = Vec::with_capacity(property.allowed_values.len());
                for allowed in &property.allowed_values {
                    match scalar_value(allowed) {
                        Some(value) => allowed_values.push(value),
                        None => value_unresolved = true,
                    }
                }
                // The upstream lookup with no action is a read-only property
                // with an empty text value and no allowed choices.
                let empty_lookup = property.read_only
                    && property.allowed_values.is_empty()
                    && matches!(&property.value, BlockEvalValue::Text(text) if text.is_empty());
                let source_unresolved = handle.is_none() || value_unresolved || empty_lookup;
                if source_unresolved {
                    reasons.push(format!("{REASON_PARAMETER_UNRESOLVED}:{}", property.name));
                }
                descriptor.push(DynamicBlockParameter {
                    name: property.name,
                    description: property.description,
                    type_code: property.type_code,
                    units: property.units,
                    value: value.unwrap_or(DynamicBlockParameterValue::Empty),
                    allowed_values,
                    show: property.show,
                    visible: property.visible,
                    // Yacr projects these values read-only: no action, no
                    // evaluation and no edit path exists for them.
                    read_only: true,
                    parameter_handle: handle,
                    source_unresolved,
                });
            }
        }
        Err(upstream) => {
            reasons.push(REASON_PARAMETERS_UNREADABLE.to_string());
            error = Some(upstream.to_string());
        }
    }
    let completeness = if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    };
    MappedParameters {
        descriptor,
        completeness,
        error,
    }
}

/// Map one upstream scalar value; non-scalar and non-finite values return
/// `None` so the caller records `Empty` with `source_unresolved`.
fn scalar_value(value: &BlockEvalValue) -> Option<DynamicBlockParameterValue> {
    match value {
        BlockEvalValue::Real(value) if value.is_finite() => {
            Some(DynamicBlockParameterValue::Real(*value))
        }
        BlockEvalValue::Text(value) => Some(DynamicBlockParameterValue::Text(value.clone())),
        BlockEvalValue::Short(value) => {
            Some(DynamicBlockParameterValue::Integer(i64::from(*value)))
        }
        BlockEvalValue::Long(value) => Some(DynamicBlockParameterValue::Integer(i64::from(*value))),
        _ => None,
    }
}
