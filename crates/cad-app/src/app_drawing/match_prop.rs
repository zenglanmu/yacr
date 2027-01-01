//! `MATCHPROP`: paint the **first selected** entity's display properties onto
//! every other selected entity (AutoCAD's property painter, selection form).
//!
//! ## Selection order is the input
//!
//! The payload is [`CommandPayload::None`] (all properties) or the typed
//! [`MatchPropSettings`] subset. The selection **is** the object input, read
//! from the session at apply time (a stale UI cannot retarget a different
//! object). The entity order is the one [`SelectionSet`] already preserves — the
//! order the user picked, first-seen first. The **first** selected entity is the
//! source; every other selected entity is a destination. The order is never
//! re-sorted by id/handle, so the same pick sequence always yields the same
//! source. Fewer than two selected entities is an explicit refusal
//! (`matchprop.needs_two`): there is no source-without-destination mode.
//!
//! ## Basic and Special property groups (AutoCAD 2026)
//!
//! The Basic group is the six modelled display properties plus linetype scale:
//! [`crate::property_value::SUPPORTED_KEYS`] — `layer`, `color`, `linetype`,
//! `lineweight`, `transparency` — and the entity's own **linetype scale**
//! ([`cad_db::EntityRenderAttributes::linetype_scale`], mirrored inside an
//! explicit linetype). The group has a master switch (`basic`) and each value
//! keeps its own toggle. Plot style and thickness are not modelled on an entity
//! in this build and are a declared remaining boundary.
//!
//! The three **Special** groups are restricted by object class:
//!
//! * **Text** (`text_style`): copy the TEXT/MTEXT style reference (and its font
//!   key). TEXT↔MTEXT is allowed because both use the same [`SemanticGeometry::
//!   Text`] model; the text **height** is never copied.
//! * **Dimension** (`dimension_style`): copy the DIMENSION style name and
//!   resolved snapshot. The dimension **overrides** (text override / text
//!   placement) stay with the destination because they are rebuilt from its own
//!   definition.
//! * **Hatch** (`hatch`): copy the hatch style, pattern/gradient definition and
//!   pattern type. The hatch **origin/elevation** (the plane) is explicitly not
//!   copied.
//!
//! A group applies only when the source is of its class. A destination of
//! another class skips that group (reported in the diagnostic) instead of
//! failing the whole command.
//!
//! [`MatchPropSettings`] toggles each Basic property and each Special group; a
//! disabled property is neither resolved nor written, so a source with an
//! unwritable value for an unticked property does not refuse the command. The
//! accepted subset is reported in the success diagnostic. There is **no second
//! grammar**: each enabled source value is projected with
//! [`crate::property_value::property_value`] and re-parsed with
//! [`crate::property_value::parse`] against the same drawing tables, so the
//! panel, `SETENTITYPROPERTY` and MATCHPROP accept and refuse the same values.
//!
//! Different source and destination entity kinds are allowed — that is the point
//! of a property painter — as long as every value is valid for the destination.
//!
//! ## Locked destination layers
//!
//! A destination that would change and is on a locked layer is refused with the
//! database's stable `layer.locked` reason before anything is staged, even when
//! only display attributes would change (the display path deliberately bypasses
//! the lock). Moving a destination onto a locked source layer is refused the
//! same way; an already-matching destination is a no-op and is not judged.
//!
//! ## All-or-nothing, one transaction, one undo step
//!
//! Every refusal happens before the transaction is opened, so nothing is written
//! and no history entry appears:
//!
//! * `matchprop.needs_two` — fewer than two selected entities;
//! * `matchprop.invalid_payload` — a payload other than `None` or this command's
//!   typed settings;
//! * `property.not_addressable` / `property.target_missing` — a source **or**
//!   destination ref carries an instance path (a block-instance member) or a
//!   sub-element, belongs to another document, or does not resolve: the exact
//!   rule [`super::properties`] enforces (reused, not re-implemented);
//! * `layer.locked` — a destination is on (or would move onto) a locked layer;
//! * `matchprop.source_value` — an **enabled** source value has no writable
//!   projection (`property_value` returns `None`) or the shared grammar refuses
//!   it. The refusal names the source entity **and** the property and carries
//!   the parser's own stable `property.*` code.
//!
//! A destination that already matches the source contributes **no** change and
//! is never staged (so undo restores exactly the entities that changed). When
//! every destination already matches, the command reports `matchprop.unchanged`
//! and opens **no** transaction — never an empty undo entry. Otherwise the
//! changed entities are staged in one transaction / one undo step, with patches
//! over both state layers (entity row + display attributes), exactly like
//! `SETENTITYPROPERTY`.

#![allow(unused_imports, unused_macros)]
use super::properties::{ensure_addressable, plan_entity, StagedChange};
use super::*;
use crate::property_value::{self, PropertyValue};
use cad_db::{
    sanitize_linetype_scale, DbEntity, DrawingDatabase, EntityLineType, EntityRenderAttributes,
};

#[allow(clippy::module_inception)]
mod match_prop;
mod special_report;
pub(crate) use match_prop::{
    apply_special_groups, dimension_ref, enabled, hatch_ref, locked_layer_refusal,
    match_prop_settings, refuse_locked_changes, source_targets, text_style_ref, TextStyleRef,
};
pub(crate) use special_report::{
    apply_linetype_scale, name_refusal, settings_label, source_linetype_scale, SpecialReport,
};
