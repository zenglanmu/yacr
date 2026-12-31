//! The DIMSTYLE table (ADR 0017 B.1/B.2).
//!
//! A [`DimStyle`] is the stored style model: the full B.2(a) display-driving
//! variable set plus the B.2(b) "snapshot only" set. The entity-level snapshot
//! ([`cad_domain::DimensionStyleValues`]) carries B.2(a) and, since `.ymodel`
//! minor 123, the tolerance/alternate-unit/angular text-format subset
//! ([`cad_domain::DimensionTextFormat`]); the remaining B.2(b) fields exist here
//! so the DIMSTYLE table can be written and resolved without a dangling group-3
//! reference, and they are declared as not driving the display (ADR 0017
//! B.2(b), decision B.3).
//!
//! ## Pinned defaults (ADR 0017 N7)
//!
//! The repository previously carried **two contradictory** default sets
//! (acadrust's `DimStyle::dxf_defaults` and `DimStyle::new`) plus a third set in
//! the importer's fallbacks. This table pins **one** source: the Autodesk
//! *Standard* dimension-style initial values, **metric** — the rest of the
//! repository is metric. [`DimStyle::standard_metric`] is that set.
//!
//! Rows the ADR names as known-wrong are reconciled here and why:
//!
//! - `DIMTIH`/`DIMTOH` are **not** "ON/OFF"-by-name and not acadrust's split
//!   (`dxf_defaults` `true/true`, `DimStyle::new` `false/false`): the Autodesk
//!   metric Standard initial values are both **On**, so `text_inside_horizontal`
//!   and `text_outside_horizontal` are `true`.
//! - `DIMPOST`'s Autodesk Standard initial value is the **empty** template (no
//!   prefix/suffix); acadrust's `"<>"` renders the same bare measurement, so we
//!   pin `""` and let the renderer treat `""` and `"<>"` identically.
//! - `DIMTOFL`'s "OFF–ON" notation is ambiguous, so it is pinned to a **single**
//!   value (`true`, the metric Standard).
//! - `DIMCEN`'s metric default is **unverified** (ADR 0017 U-4: the variable page
//!   and command pages disagree), so it is pinned to `0.0` — the neutral value
//!   that does not add a centre mark to an otherwise unchanged display — rather
//!   than inventing an unverified constant. Its consumption is pinned by a
//!   non-default test in `cad-domain`.
//!
//! ## Extended display variables
//!
//! The 2026 style form also exposes `DIMLTYPE`, `DIMLWD`, `DIMLWE`, `DIMTFAC`,
//! `DIMFRAC`, `DIMARCSYM`, `DIMBLK1`, `DIMBLK2` and `DIMLDRBLK`. They are stored
//! here (and persisted by the DIMSTYLE table codec) with the documented initial
//! values: the linetype/lineweights are the symbolic `ByBlock` token (DXF group
//! 345/371/372 initial state), `DIMTFAC` is `1.0`, `DIMFRAC`/`DIMARCSYM` are
//! `0`, and the three arrow-block names are empty (the built-in arrow).
//!
//! `DIMTFAC` now drives the tolerance/limit text height and the stacked-fraction
//! digit height in the measurement-text composition (its resolved value lives
//! in [`cad_domain::DimensionTextFormat::text_fraction_scale`]). Since `.ymodel`
//! minor 126 `DIMFRAC` is consumed too (it lives in
//! [`cad_domain::DimensionTextFormat::fraction_format`] and selects the fraction
//! style of `DIMLUNIT 4/5`), and the scientific/engineering/architectural/
//! fractional unit formats are rendered rather than printed as decimal. The
//! remaining extended variables (linetypes/lineweights/arrow blocks/arc symbol)
//! stay **stored, not display-driving** in this build: the synthesizer still
//! draws its own line geometry and built-in arrows. They round-trip through
//! save/open and the DXF table record.
//!
//! ## Batch A1 variables (minor 71)
//!
//! The 12 Batch A1 controls add these DIMSTYLE table columns:
//! `DIMFXLON` (290) / `DIMFXL` (49) fixed-length extension lines,
//! `DIMJOGANG` (50, stored in **degrees**) radius jog angle,
//! `DIMTFILL` (69) / `DIMTFILLCLR` (70, second group) text background fill,
//! `DIMTXTDIRECTION` (295) text view direction, `DIMSOXD` (175) suppress
//! outside arrows, `DIMTMOVE` (279) text movement, `DIMUPT` (288) user-placed
//! text, and `DIMAUNIT` (275) / `DIMADEC` (179) / `DIMAZIN` (79) angular
//! formatting. Since `.ymodel` minor 123, `DIMAUNIT`/`DIMADEC`/`DIMAZIN` are
//! consumed: [`DimStyle::resolved`] copies them into the entity snapshot's
//! [`cad_domain::DimensionTextFormat`] and the angular measurement text uses
//! them. The other Batch A1 fields remain **stored-only**: [`DimStyle::resolved`]
//! does not read them and the synthesizer draws the same dimension geometry and
//! text whether or not one of them is non-default.
//!
//! Two round-trip boundaries are declared rather than hidden: the fill colour
//! true-colour override is DWG-only and not stored here (the ACI code is), and
//! the upstream DXF writer emits groups 69+70 only when `DIMTFILL != 0` and
//! clamps `DIMJOGANG` to `5..=90` degrees. The import path normalises an
//! out-of-range source value to its pinned default with a diagnostic so the
//! stored row always satisfies the same range the modify grammar enforces.
//!
//! ## Batch A2 variables (minor 73): Alternate Units + Tolerances
//!
//! The 16 Batch A2 columns cover the Alternate Units and Tolerances tabs:
//! `DIMALT` (170) / `DIMALTU` (273) / `DIMALTD` (171) / `DIMALTF` (143) /
//! `DIMALTRND` (148) / `DIMAPOST` (4) / `DIMALTZ` (285), and `DIMTOL` (71) /
//! `DIMLIM` (72) / `DIMTDEC` (272) / `DIMTP` (47) / `DIMTM` (48) /
//! `DIMTOLJ` (283) / `DIMTZIN` (284) / `DIMALTTD` (274) / `DIMALTTZ` (286).
//! Since `.ymodel` minor 123 they are consumed: [`DimStyle::resolved`] copies
//! them into the entity snapshot's [`cad_domain::DimensionTextFormat`] and the
//! measurement-text composition renders symmetric/deviation tolerances, limit
//! dimensions and the bracketed alternate-unit line from them. Since `.ymodel`
//! minor 126 `DIMTOLJ` (vertical alignment of the tolerance stack) is copied
//! into the snapshot too ([`cad_domain::DimensionTextFormat::tolerance_vertical`])
//! and the deviation layout consumes it (bottom mode puts the lower deviation on
//! the nominal's row; see the `DimensionTextFormat` declared boundaries).
//!
//! The Tolerances `Method` is **derived** from the stored variables, exactly as
//! the official dialog describes it: None = `DIMTOL=0, DIMLIM=0` with a
//! non-negative `DIMGAP`; Symmetrical = `DIMTOL=1, DIMLIM=0` with the upper
//! value repeated in the lower value; Deviation = `DIMTOL=1, DIMLIM=0` with
//! distinct upper/lower values; Limits = `DIMTOL=0, DIMLIM=1`; Basic =
//! `DIMTOL=0, DIMLIM=0` with a negative `DIMGAP` (the existing text-frame
//! flag). There is no separate stored method column: the mapping is lossy when
//! Symmetrical and Deviation carry the same value, which is declared here and
//! pinned by tests rather than hidden.
//!
//! Zero suppression (`DIMALTZ`/`DIMTZIN`/`DIMALTTZ`) is one shared bit field
//! per variable: low bits `0..=3` are the official feet/inch combination,
//! bit `4` is leading and bit `8` is trailing (0..=15).
//!
//! Pinned metric defaults follow the official metric Standard initial values,
//! not acadrust's `new()`/`dxf_defaults()` where they disagree:
//! `DIMALTD`/`DIMALTTD` = 3 (acadrust `new()` 3, `dxf_defaults` 2; imperial 2),
//! `DIMALTF` = 0.0394 (imperial 25.4), `DIMTDEC` = 2 (dxf_defaults 4),
//! `DIMTOLJ` = 1 Middle (official; acadrust `new()` 0, `dxf_defaults` 1) and
//! `DIMTZIN` = 8 (acadrust `new()` 8, `dxf_defaults` 0). Every field is
//! round-tripped through save/open and the DXF table record.
//!
//! ## Batch A3 stored-only variables (minor 75): Annotative, extension-line
//! linetypes and sub-units
//!
//! The seven Batch A3 columns are `annotative` (`DIMANNO`, stored as the
//! `AcadAnnotative` XDATA flag), `ext_line1_linetype`/`ext_line2_linetype`
//! (`DIMLTEX1`/`DIMLTEX2`: `ByLayer`, `ByBlock` or a LTYPE-table name; the DXF
//! record carries the resolved handle in groups 346/347) and the primary /
//! alternate sub-unit pairs (`sub_units_factor`/`sub_unit_suffix` =
//! `DIMTMZF`/`DIMTMZS`, `alt_sub_units_factor`/`alt_sub_unit_suffix` =
//! `DIMALTMZF`/`DIMALTMZS`; factor default `100`, suffix default empty).
//! They are **stored-only** in this build: [`DimStyle::resolved`] does not read
//! them, the entity-level snapshot has no slot for them, and the synthesizer
//! draws the same dimension whether or not one is non-default. Annotative is a
//! stored flag only — no annotation-scale display is claimed — and `DIMSCALE 0`
//! ("scale dimensions to layout") keeps the existing positive fallback of `1.0`
//! in `resolved` so the display does not collapse.
//!
//! The sub-unit variables have **no DIMSTYLE DXF group code**: they round-trip
//! through `.ymodel` and the DWG table record, while the DXF export reports
//! `export.dimstyle_subunits_not_written` instead of claiming a DXF round-trip.

use cad_domain::{DimStyleId, DimensionStyleValues, DimensionTextFormat, StyleId};
include!("dim_style_standard.rs");
include!("standard_metric.rs");
