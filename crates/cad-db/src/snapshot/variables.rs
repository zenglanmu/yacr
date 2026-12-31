//! Document header variables (`document.json` → `variables`).
//!
//! These are the document-level scalars that are neither element rows nor table
//! rows: linetype scale, point display mode/size, insertion base, model limits,
//! code page and the active annotation scale. They live in the header rather
//! than in a table so a reader finds every document-level scalar in one place.
//!
//! `cad_domain::ymodel::DocumentHeader::variables` is an opaque object on the
//! domain side; this module owns its shape, so adding a variable does not touch
//! `cad-domain` and does not need a format bump as long as the key is new.
//!
//! # Keys (part of the format)
//!
//! ```text
//! linetype_scale          f64            $LTSCALE
//! point_display_mode      i16            $PDMODE, raw
//! point_display_size      f64            $PDSIZE, raw (may be non-finite)
//! insertion_base          null | {x,y,z} $INSBASE; null is a real "not stored"
//! limits_min              null | [x,y]   $LIMMIN
//! limits_max              null | [x,y]   $LIMMAX
//! code_page               null | string  $DWGCODEPAGE, raw
//! active_annotation_scale null | {name, value, named, scale}
//! metadata                absent | {title?, author?, subject?, keywords?,
//!                         comments?, custom?: {name: value}}
//! units_display           absent | {length_format, angle_format,
//!                         angle_precision, angle_base_degrees, angle_clockwise}
//! layer_pmode             absent | bool  (absent = On)
//! file_settings           absent | {snap_unit?, grid?, snap?, ortho?,
//!                         text_size?, wipeout_frame?, cvport?: [{layout, index}],
//!                         elev?, cecolor?, celtype?, celweight?,
//!                         cetransparency?, textstyle?, layereval?, layernotify?,
//!                         visretain?, xrefoverride?} (each field optional;
//!                         absent = documented default; absent block = all defaults)
//! named_ucs               absent | [{name, origin, x_axis, y_axis, z_axis}]
//! multiline_styles        absent | {current, styles: [{name, spacing}]}
//! layer_states            absent | [{name, active_layer,
//!                                  layers: [{layer, attributes}],
//!                                  overrides?: [{layer, visible}]}]
//! page_setups             absent | [{name, paper, width, height, rotation,
//!                                  margins?: {left, bottom, right, top},
//!                                  scale?: [numerator, denominator],
//!                                  plot_type?, paper_units?,
//!                                  device_name?, plot_style_sheet?}]
//! plot_style              absent | {mode?: "named",
//!                                  current?: {kind: "by-layer" | "by-block" |
//!                                            "dictionary-default" | "named",
//!                                            name?: string}}
//! document_times          absent | {created_at, updated_at} (Unix seconds)
//! ```
//!
//! `metadata` is the `DWGPROPS` summary block. It is **absent** when nothing is
//! stored, so a document with no metadata writes exactly the pre-metadata
//! header; it needs no format bump. Fields inside the block are optional
//! (absent = `None`), and `custom` is a string→string object. Unknown keys are
//! refused, like every other header variable.
//!
//! `units_display` is the same opt-in shape: absent (or `null`) means the
//! documented `UnitsDisplay::default` values, and it is written only when a
//! setting differs from that default. The block carries all five fields.
//!
//! `layer_pmode` follows the same opt-in rule: On is the default, so only an
//! explicit Off writes the key (`false`). An absent key (or `null`) decodes to
//! On, and an old archive stays byte-identical.
//!
//! `document_times` is opt-in for a different reason: an unsaved or
//! pre-timestamp document has no real instant to write, so the key is absent
//! until the first durable save stamps it. Both fields are optional inside the
//! block; an absent field is `None`, never an epoch.
//!
//! `file_settings` and `named_ucs` are the AutoCAD "Saved In: Drawing"
//! file-level settings (`SNAPUNIT`, `GRID`, `SNAP`, `ORTHO`, `TEXTSIZE`,
//! `WIPEOUTFRAME`, `CVPORT`, `ELEV`, `CECOLOR`, `CELTYPE`, `CELWEIGHT`,
//! `CETRANSPARENCY`, `TEXTSTYLE`, `LAYEREVAL`, `LAYERNOTIFY`, `VISRETAIN`,
//! `XREFOVERRIDE`) and the named UCS table. Both are opt-in: a default settings
//! value / empty UCS table writes no key, and an old archive without either key
//! decodes to the documented defaults. Inside `file_settings` each field is
//! optional with its default, so a compact block carries only the non-default
//! values. The four Layer Settings keys (`layereval`, `layernotify`,
//! `visretain`, `xrefoverride`) are the minor-76 tier: a document that carries
//! any of them is stamped 76, a pre-76 reader refuses it rather than silently
//! dropping the stored values, and a document without them keeps its lower
//! minor. The other keys do not bump the minor on their own.
//! `cvport` is a per-paper-layout array of zero-based markers; a document with
//! no explicit marker writes none (model space never claims a viewport).
//!
//! `multiline_styles` is the `MLSTYLE` table (`CMLSTYLE` names the current
//! row): `styles` is required and holds every row in definition order,
//! `current` is the current style's name and defaults to the first row when
//! absent. It is opt-in like the two blocks above — the default table (one
//! `STANDARD` style at spacing 1) writes no key and an old archive decodes to
//! it — and a name that matches no stored row, a duplicate name, an empty
//! table, a name over the length limit and a non-positive spacing are all
//! refused rather than repaired.
//!
//! Every `f64` goes through [`cad_domain::ymodel::json`], so a legacy non-finite
//! `$PDSIZE` survives bit-exactly as `{"$f64":"nan"}` instead of forcing the
//! whole header to be refused. Decoding is strict: an unknown key, a missing key
//! and a wrong JSON type are all errors naming the variable ([`SnapshotError`]),
//! because the writer re-serializes the whole header and would otherwise drop a
//! field it does not model (ADR-0037 D11).
//!
//! `layer_states` is the named `LAYERSTATE` store (`cad_app::LayerStates`),
//! written from the session by `SnapshotInput::build` and restored by
//! `install_snapshot`. It is opt-in like the blocks above — an empty store
//! writes no key and an old archive decodes to an empty store — and each row is
//! `{name, active_layer, layers: [{layer, attributes}], overrides?}`:
//! persistent layer ids, the **same** `attributes` object `tables/layers.json`
//! stores, and the session's active layer and temporary override set at save
//! time. `overrides` is absent when the state captured no override. A duplicate
//! or empty name, an out-of-cap block, an active layer the state does not
//! capture, an override naming an uncaptured layer and an unknown key inside a
//! row are all refused rather than repaired.
//!
//! `page_setups` is the named page-setup library (`cad_app::PageSetupLibrary`),
//! written from the session by `SnapshotInput::build` and restored by
//! `install_snapshot`. It is opt-in like the blocks above — an empty library
//! writes no key and an old archive decodes to an empty one — and each row is
//! `{name, paper, width, height, rotation, margins?, scale?, plot_type?,
//! paper_units?}`: the plot fields of one captured page setup, with `margins`,
//! `scale`, `plot_type` and `paper_units` written only when they differ from
//! their documented default (zero margins, `1:1`, `layout`, millimetres).
//! `paper` is the stored paper name verbatim, so it may contain spaces;
//! `rotation` is the quarter turn in degrees. A duplicate or empty name, a name
//! over the length limit, an out-of-cap block, a non-positive dimension or scale
//! component, a negative margin, an unknown plot-area or paper-unit token and an
//! unknown key inside a row are all refused rather than repaired.
//!
//! `plot_style` is the document-level current plot style (`$CEPSNTYPE` /
//! `$CEPSNID` / CPSNID) plus `$PSTYLEMODE`, opt-in like the blocks above: an
//! ordinary color-dependent ByLayer document writes no key and an old archive
//! decodes to the documented default. `mode` is omitted for color-dependent
//! (the default) and `current` for ByLayer; the named forms carry the
//! `ACAD_PLOTSTYLENAME` dictionary key in `name`. A non-default block is the
//! minor-118 tier: a lower-minor archive carrying the key is refused rather
//! than losing the stored selection.
//!
//! `active_annotation_scale.scale` repeats the Scale table row the name resolves
//! to (id, name, paper units, drawing units) so the header entry is readable on
//! its own; it must agree with `tables/scales.json`, and a row that does not is a
//! malformed document, not a silent overwrite.

#![allow(unused_imports, unused_macros)]
use cad_domain::ymodel::id::{IdKind, PersistentId};
use cad_domain::ymodel::json::{
    decode_f64, decode_f64x2, decode_point3, encode_f64, encode_f64x2, encode_point3,
};
use cad_domain::ymodel::PersistentIdOf;
use cad_domain::{LayerId, LayoutId, Point3, ScaleId, WorkPlane};
use serde_json::{Map, Value};

use super::SnapshotError;
use crate::drawing::{DocumentFileSettings, DocumentMetadata, DrawingDatabase, NamedUcsEntry};
use crate::tables::{ActiveAnnotationScale, Scale};

mod encode_with_times;
pub(crate) mod new;
pub(crate) use encode_with_times::{
    apply_to, encode_active, encode_file_settings, encode_layer_states, encode_metadata,
    encode_multiline_styles, encode_named_ucs, encode_page_setups, encode_scale,
    encode_units_display, encode_with_times, Reader, ROOT,
};
pub(crate) use new::decode_scale;
