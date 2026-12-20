//! MULTILEADER export: a real DXF `MULTILEADER` entity, one `MLEADERSTYLE`
//! object per distinct style name and the two `CLASSES` entries (ADR 0019
//! decision E).
//!
//! The entity is written from the domain definition (`style + text + roots +
//! lines + reserved`), **never** from the derived display: the display is what
//! this build renders, the `MULTILEADER` record is what AutoCAD recomputes.
//! The `90` property-override mask is written **verbatim** (our scaling refusal,
//! decision C.5, is what keeps mask and geometry consistent), and no computed
//! text layout is written.
//!
//! The honest deviations that make this a `Converted` mapping, never `Exact`:
//!
//! * `91`/`341`/`171` (leader colour / linetype / lineweight) are written from
//!   defaults because the import resolves them but does not apply them.
//! * The `MLEADERSTYLE` record carries this build's **resolved effective**
//!   snapshot (P7b-1 deviation 1), not the source record, so a field the `90`
//!   mask suppresses is not a verbatim round-trip — its value re-resolves from
//!   that snapshot on load.
//! * The parsed source groups with no model field — entity-tail text frame
//!   (`292`), annotation scale (`293`), text direction negative (`294`), text
//!   align in IPE (`178`), extend leader to text (`295`) and context text
//!   boundary height (`44`), text height automatic (`293`) and word break
//!   (`295`) — are **normalised to acadrust defaults by design** and are not
//!   round-tripped. The report names them unconditionally because the writer
//!   never reads them and so cannot tell whether a source file set them.
//!
//! These named deviations are **exhaustive for what the writer knows about**,
//! not a claim that the file loses nothing: the writer can only report what the
//! domain model retains. The entity-level custom arrowhead block handle
//! (entity-tail `342`) is exactly such a case — the domain model never reads
//! it, so the writer cannot see it; the importer names that loss in the
//! migrated entity's `Completeness` instead. (Preserving `342` in `reserved` is
//! a declared follow-up, not a current capability.)
//!
//! Further reported deviations: MULTILEADER seed values the entity model does
//! not carry are written empty/identity, while the `MLEADERSTYLE` row's default
//! text (`300`) and block scale (`47`/`49`/`140`) come from the stored style
//! table; a raw per-line arrowhead/linetype handle is
//! written verbatim even though the handle is not remapped to an exported
//! object; and `CONTEXT_DATA`'s text colour, flow direction, alignment and line
//! spacing have no model field, so they are written from defaults. The
//! `MLEADERSTYLE` table pass writes every stored style row (referenced or not)
//! and the entity pass updates only the creation-read values of the record it
//! names, keeping its extended minor-70 columns; `271`/`291` are not stored and
//! the writer emits the horizontal/true defaults.
//! The text normal and direction are derived from the plane frame and the
//! rotation because the model stores neither.
//!
//! "Never write computed text layout" (decision E) holds by construction: only
//! the string, its placement, the width boundary and the height are written.
//! The legacy leader-line break mirror fields (`segment_index`,
//! `break_info_count`) are re-derived by the writer from the break records, so
//! they are not written as independent source values.

#![allow(unused_imports, unused_macros)]
use acadrust::classes::{DxfClass, ProxyFlags};
use acadrust::entities::multileader::LeaderLineBreakInfo;
use acadrust::entities::{
    LeaderLine as AcadLeaderLine, LeaderRoot as AcadLeaderRoot, MultiLeader as AcadMultiLeader,
    MultiLeaderAnnotContext, MultiLeaderPathType as AcadPathType,
    MultiLeaderPropertyOverrideFlags as AcadMask, StartEndPointPair,
    TextAngleType as AcadTextAngle, TextAttachmentDirectionType, TextAttachmentPointType,
    TextAttachmentType,
};
use acadrust::objects::{
    LeaderContentType as StyleContentType, MultiLeaderPathType as StylePathType, MultiLeaderStyle,
    ObjectType, TextAlignmentType as StyleTextAlignment, TextAngleType as StyleTextAngle,
    TextAttachmentType as StyleTextAttachment,
};
use acadrust::types::{Color, Handle, LineWeight, Vector3};
use acadrust::CadDocument;
use cad_db::DbEntity;
use cad_domain::*;

use super::common::{common_for, v3};
use super::entity::{EntityContext, ExportAccumulator};
use super::report::MappingOutcome;
use super::tables::ensure_text_style;

mod multileader_application;
mod style_dictionary;
pub(crate) use multileader_application::{
    emit_multileader, ensure_classes, ensure_style_handle, resolve_style_name,
    MLEADERSTYLE_APPLICATION, MLEADERSTYLE_PROXY_FLAGS, MULTILEADER_APPLICATION,
    MULTILEADER_PROXY_FLAGS, REASON_CONTEXT_DEFAULTS, REASON_EFFECTIVE_STYLE, REASON_LINE_DEFAULTS,
    REASON_MASK_VERBATIM, REASON_SEEDS, REASON_TOLERANCE_READER, REASON_UNMODELLED_GROUPS,
    UNMODELLED_FLOW_DIRECTION, UNMODELLED_RIGHT_ATTACHMENT, UNMODELLED_STYLE_RIGHT_ATTACHMENT,
};
pub(crate) use style_dictionary::{
    acad_color, acad_path_type, acad_text_angle, attachment_direction, build_context, build_roots,
    content_type, ensure_style_record, existing_style_handle, has_breaks, pair, plane_normal,
    reserved_root, style_content_type, style_dictionary, style_path_type, style_record,
    style_text_angle, text_direction, write_mleader_styles,
};
