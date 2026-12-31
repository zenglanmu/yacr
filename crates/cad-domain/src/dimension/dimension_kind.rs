#![allow(unused_imports, unused_macros)]
use super::*;

/// Which dimension subtype this entity is, with the kind-specific scalars the
/// DXF record carries (Linear's group 50 rotation, Ordinate's X/Y datum flag).
///
/// The subtype set is exactly ADR 0017 A.1/A.3's table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DimensionKind {
    /// Rotated/horizontal/vertical linear dimension (DXF type 0); group 50.
    Linear { rotation: f64 },
    /// Aligned dimension (DXF type 1).
    Aligned,
    /// Angular dimension between two lines (DXF type 2).
    Angular2Ln,
    /// Angular dimension through three points (DXF type 5).
    Angular3Pt,
    /// Radius dimension (DXF type 4).
    Radius,
    /// Diameter dimension (DXF type 3).
    Diameter,
    /// Ordinate dimension (DXF type 6); `x_ordinate` mirrors group 70 bit 0x40.
    Ordinate { x_ordinate: bool },
    /// Arc-length dimension (DXF `ARC_DIMENSION`, type 8).
    ///
    /// `radius` is the arc radius (upstream derives it from
    /// `center -> first_extension_point`), the angles are the upstream
    /// `arc_start_parameter` / `arc_end_parameter` in radians, and the two flags
    /// mirror DXF group 70 / 71.
    ArcLength {
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        is_partial: bool,
        has_leader: bool,
    },
    /// Jogged / large-radius radial dimension (DXF `LARGE_RADIAL_DIMENSION`, type
    /// 9); `jog_angle` is DXF group 40 in radians.
    LargeRadial { jog_angle: f64 },
}
/// The DXF-equivalent definition points, grouped by the subtype that consumes
/// them (ADR 0017 A.3). Every variant's `text_middle` (group 11) and
/// `text_rotation` (group 53) live on [`DimensionDefinition`] because every
/// subtype carries them.
#[derive(Debug, Clone, PartialEq)]
pub enum DimensionPoints {
    /// Groups `13`/`14` (extension-line origins) and `10` (dimension line).
    Linear {
        first: Point3,
        second: Point3,
        dimension_line: Point3,
    },
    /// Groups `15` (point on the circle/arc), `10` (centre for Radius or the
    /// opposite chord point for Diameter) and `40` (leader length).
    Radial {
        center: Point3,
        point_on_arc: Point3,
        leader_length: f64,
    },
    /// Two lines: `13`->`14` and `15`->`10`; `16` is the dimension arc location.
    Angular2Ln {
        line1_start: Point3,
        line1_end: Point3,
        line2_start: Point3,
        line2_end: Point3,
        arc_point: Point3,
    },
    /// `15` vertex, `13`/`14` extension endpoints, `10` dimension arc location.
    Angular3Pt {
        vertex: Point3,
        first: Point3,
        second: Point3,
        arc_point: Point3,
    },
    /// `13` feature point, `14` leader endpoint, `10` creation datum.
    Ordinate {
        feature: Point3,
        leader_end: Point3,
        base: Point3,
    },
    /// Arc-length dimension points: `15` centre, `13`/`14` the two extension
    /// points on the arc, `10` the dimension-arc location, and `16`/`17` the
    /// optional leader endpoints (upstream `DimensionArc`).
    ArcLength {
        center: Point3,
        first_extension: Point3,
        second_extension: Point3,
        arc_point: Point3,
        first_leader: Point3,
        second_leader: Point3,
    },
    /// Large-radial dimension points: `10` definition point, `15` chord point,
    /// `13` override centre and `14` jog point (upstream
    /// `DimensionLargeRadial`).
    LargeRadial {
        definition: Point3,
        chord: Point3,
        override_center: Point3,
        jog: Point3,
    },
}
/// A dimension's subtype plus its DXF-equivalent definition points and the two
/// common text fields (group 11 middle point, group 53 rotation).
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionDefinition {
    pub kind: DimensionKind,
    pub points: DimensionPoints,
    /// Group 11: text middle point.
    pub text_middle: Point3,
    /// Group 53: explicit text rotation in radians (`0.0` = derive from the
    /// dimension line).
    pub text_rotation: f64,
    /// The dimension plane's extrusion normal (DXF group 210).
    ///
    /// The importer carries the source `base.normal` so an angular dimension's
    /// arc keeps the winding the pre-P5a synthesis gave it (a `-Z` extrusion is
    /// not flattened onto `+Z`). The export writes the world-Z normal and reports
    /// a drop when this differs (ADR 0017 A.3 group 210; review N1).
    pub normal: Point3,
}
impl DimensionDefinition {
    /// Whether the subtype and the point slot agree, and every point is finite.
    pub fn is_consistent(&self) -> bool {
        let kind_matches = matches!(
            (self.kind, &self.points),
            (
                DimensionKind::Linear { .. } | DimensionKind::Aligned,
                DimensionPoints::Linear { .. }
            ) | (
                DimensionKind::Radius | DimensionKind::Diameter,
                DimensionPoints::Radial { .. }
            ) | (
                DimensionKind::Angular2Ln,
                DimensionPoints::Angular2Ln { .. }
            ) | (
                DimensionKind::Angular3Pt,
                DimensionPoints::Angular3Pt { .. }
            ) | (
                DimensionKind::Ordinate { .. },
                DimensionPoints::Ordinate { .. }
            ) | (
                DimensionKind::ArcLength { .. },
                DimensionPoints::ArcLength { .. }
            ) | (
                DimensionKind::LargeRadial { .. },
                DimensionPoints::LargeRadial { .. }
            )
        );
        let scalars_finite = match self.kind {
            DimensionKind::ArcLength {
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                radius.is_finite()
                    && radius > 0.0
                    && start_angle.is_finite()
                    && end_angle.is_finite()
            }
            DimensionKind::LargeRadial { jog_angle } => jog_angle.is_finite(),
            _ => true,
        };
        kind_matches
            && scalars_finite
            && self.points_are_finite()
            && is_finite_point(self.text_middle)
            && is_finite_point(self.normal)
    }

    fn points_are_finite(&self) -> bool {
        let all = |points: &[Point3]| points.iter().all(|p| is_finite_point(*p));
        match &self.points {
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            } => all(&[*first, *second, *dimension_line]),
            DimensionPoints::Radial {
                center,
                point_on_arc,
                ..
            } => all(&[*center, *point_on_arc]),
            DimensionPoints::Angular2Ln {
                line1_start,
                line1_end,
                line2_start,
                line2_end,
                arc_point,
            } => all(&[
                *line1_start,
                *line1_end,
                *line2_start,
                *line2_end,
                *arc_point,
            ]),
            DimensionPoints::Angular3Pt {
                vertex,
                first,
                second,
                arc_point,
            } => all(&[*vertex, *first, *second, *arc_point]),
            DimensionPoints::Ordinate {
                feature,
                leader_end,
                base,
            } => all(&[*feature, *leader_end, *base]),
            DimensionPoints::ArcLength {
                center,
                first_extension,
                second_extension,
                arc_point,
                first_leader,
                second_leader,
            } => all(&[
                *center,
                *first_extension,
                *second_extension,
                *arc_point,
                *first_leader,
                *second_leader,
            ]),
            DimensionPoints::LargeRadial {
                definition,
                chord,
                override_center,
                jog,
            } => all(&[*definition, *chord, *override_center, *jog]),
        }
    }

    /// Transform every definition point by a similarity and add the rotation
    /// delta to the kind's group-50 rotation and the group-53 text rotation.
    ///
    /// The caller has already checked the transform is a rotation + uniform
    /// scale (no mirror); a non-uniform or mirrored transform is refused before
    /// this is reached so no distorted definition points are produced.
    pub(crate) fn transformed(&self, transform: &Transform3, delta: f64) -> Self {
        let p = |point: Point3| transform.apply_point(point);
        let points = match &self.points {
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            } => DimensionPoints::Linear {
                first: p(*first),
                second: p(*second),
                dimension_line: p(*dimension_line),
            },
            DimensionPoints::Radial {
                center,
                point_on_arc,
                leader_length,
            } => DimensionPoints::Radial {
                center: p(*center),
                point_on_arc: p(*point_on_arc),
                leader_length: *leader_length,
            },
            DimensionPoints::Angular2Ln {
                line1_start,
                line1_end,
                line2_start,
                line2_end,
                arc_point,
            } => DimensionPoints::Angular2Ln {
                line1_start: p(*line1_start),
                line1_end: p(*line1_end),
                line2_start: p(*line2_start),
                line2_end: p(*line2_end),
                arc_point: p(*arc_point),
            },
            DimensionPoints::Angular3Pt {
                vertex,
                first,
                second,
                arc_point,
            } => DimensionPoints::Angular3Pt {
                vertex: p(*vertex),
                first: p(*first),
                second: p(*second),
                arc_point: p(*arc_point),
            },
            DimensionPoints::Ordinate {
                feature,
                leader_end,
                base,
            } => DimensionPoints::Ordinate {
                feature: p(*feature),
                leader_end: p(*leader_end),
                base: p(*base),
            },
            DimensionPoints::ArcLength {
                center,
                first_extension,
                second_extension,
                arc_point,
                first_leader,
                second_leader,
            } => DimensionPoints::ArcLength {
                center: p(*center),
                first_extension: p(*first_extension),
                second_extension: p(*second_extension),
                arc_point: p(*arc_point),
                first_leader: p(*first_leader),
                second_leader: p(*second_leader),
            },
            DimensionPoints::LargeRadial {
                definition,
                chord,
                override_center,
                jog,
            } => DimensionPoints::LargeRadial {
                definition: p(*definition),
                chord: p(*chord),
                override_center: p(*override_center),
                jog: p(*jog),
            },
        };
        let scale_factor = transform.max_scale();
        let kind = match self.kind {
            DimensionKind::Linear { rotation } => DimensionKind::Linear {
                rotation: rotation + delta,
            },
            DimensionKind::ArcLength {
                radius,
                start_angle,
                end_angle,
                is_partial,
                has_leader,
            } => DimensionKind::ArcLength {
                radius: radius * scale_factor,
                start_angle: start_angle + delta,
                end_angle: end_angle + delta,
                is_partial,
                has_leader,
            },
            DimensionKind::LargeRadial { jog_angle } => DimensionKind::LargeRadial {
                jog_angle: jog_angle + delta,
            },
            other => other,
        };
        // Group 11 and group 53 use zero as a "not set / derive" sentinel; a
        // transform must preserve that meaning rather than turn an unset field
        // into an explicit one.
        let text_middle = if length(self.text_middle) < 1e-9 {
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }
        } else {
            p(self.text_middle)
        };
        let text_rotation = if self.text_rotation.abs() < 1e-12 {
            0.0
        } else {
            self.text_rotation + delta
        };
        DimensionDefinition {
            kind,
            points,
            text_middle,
            text_rotation,
            normal: mapped_normal(self.normal, transform),
        }
    }
}

// ---------------------------------------------------------------------------
// Resolved style snapshot (ADR 0017 B.2(a) — the display-driving subset).
// ---------------------------------------------------------------------------
/// The resolved DIMSTYLE values a synthesized dimension consumes (ADR 0017
/// B.2(a)), already scaled by `DIMSCALE` where AutoCAD scales them.
///
/// This is a **snapshot**: editing the DIMSTYLE table does not retroactively
/// update an existing dimension (ADR 0017 B.1). The importer resolves the source
/// `DimStyle` into this struct; the creation path builds it from the active
/// style (via `cad-db`'s `DimStyle::resolved` / `DrawingDatabase::resolve_dim_style`,
/// P5b). Every field here is consumed by the synthesis or the formatting path, so
/// storing one without honouring it is not possible by construction; the B.2(b)
/// "snapshot only" set lives in `cad-db`'s DIMSTYLE table instead.
///
/// Since `.ymodel` minor **123** the text-format subset of the minor-71
/// Batch A1 angular fields (`DIMAUNIT`/`DIMADEC`/`DIMAZIN`) and of the minor-73
/// Batch A2 Alternate Units + Tolerances fields lives in [`Self::text_format`]
/// and is consumed by the measurement-text composition. Since minor **126**
/// `DIMTOLJ` (tolerance vertical alignment) and `DIMFRAC` (fraction format)
/// are carried there too and consumed; the remaining stored-only Batch
/// A1/A2/A3 fields stay outside this snapshot.
///
/// `DIMSCALE` (group 40) is not a field: it is already baked into the scaled
/// sizes (`arrow_size`, `ext_offset`, `ext_beyond`, `text_height`, `text_gap`,
/// `center_mark`) at resolve time, exactly as AutoCAD scales them.
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionStyleValues {
    /// `DIMASZ`: arrowhead length in drawing units.
    pub arrow_size: f64,
    /// `DIMEXO`: gap between the measured point and the extension line.
    pub ext_offset: f64,
    /// `DIMEXE`: how far the extension line runs past the dimension line.
    pub ext_beyond: f64,
    /// `DIMTXT`: measurement text height.
    pub text_height: f64,
    /// `DIMGAP`: gap between the dimension line and the measurement text.
    pub text_gap: f64,
    /// `DIMCEN`: centre mark/line size. `> 0` draws a centre mark, `< 0` a
    /// centre line (the cross extends past the circle), `0` draws nothing.
    pub center_mark: f64,
    /// `DIMDLI`: baseline dimension row spacing (DXF group 43, default `3.75`).
    ///
    /// **Creation-only, one declared deviation (ADR 0017 decision C, P5f).** This
    /// value is read by `DIMBASELINE` alone, as the distance between consecutive
    /// stacked dimension lines. The synthesis **ignores it**: it never changes a
    /// dimension's display geometry, which is why a stored dimension's rendered
    /// output is identical whether or not the style carries a non-default value.
    /// It is resolved (and `DIMSCALE`-scaled) like the other sizes so the row
    /// spacing tracks the drawing's dimension scale.
    pub dim_line_increment: f64,
    /// `DIMTAD`: vertical text position, `0` centred / `1` above / `2` outside
    /// (far side) / `3` JIS / `4` below. Any other code is treated as `1`.
    ///
    /// Applied to the linear/aligned text placement; radial and angular text
    /// keep their own leader/arc placement and do not read this (declared).
    pub text_vertical: i16,
    /// `DIMTVP`: text vertical offset as a fraction of the text height, applied
    /// only when `text_vertical == 0` (AutoCAD ignores it otherwise).
    pub text_vertical_position: f64,
    /// `DIMSE1`: suppress the first extension line.
    pub suppress_ext1: bool,
    /// `DIMSE2`: suppress the second extension line.
    pub suppress_ext2: bool,
    /// `DIMSD1`: suppress the first dimension-line segment and its arrow.
    pub suppress_dim1: bool,
    /// `DIMSD2`: suppress the second dimension-line segment and its arrow.
    pub suppress_dim2: bool,
    /// `DIMLFAC`: linear measurement scale factor.
    pub linear_factor: f64,
    /// `DIMDEC`: decimal places for the measurement.
    pub decimals: usize,
    /// `DIMRND`: distance rounding applied to the displayed measurement (`0`
    /// disables it). Group 42 keeps the unrounded measurement.
    pub rounding: f64,
    /// `DIMPOST`: measurement prefix/suffix template; `<>` is the measurement
    /// placeholder. Empty (or `<>`) renders the bare measurement; a template
    /// without `<>` is the official suffix form, and `.` resets it. The suffix
    /// is also applied to tolerance values (the prefix is main-only).
    pub postfix: String,
    /// `DIMZIN`: zero-suppression bit field. Bits `4` (suppress the leading
    /// zero) and `8` (suppress trailing zeros) are consumed by every decimal
    /// component; the low two bits `0..=3` are the official feet/inch mode
    /// consumed by the engineering (decimal inches) and architectural
    /// (fractional inches) unit formats.
    pub zero_suppression: i16,
    /// `DIMLUNIT`: linear unit format. `1..=5` (scientific, decimal,
    /// engineering, architectural, fractional) are implemented; `6` (Windows
    /// desktop) and unknown codes are a declared degradation
    /// ([`Self::measurement_unit_degradation`]).
    pub linear_unit_format: i16,
    /// `DIMDSEP`: decimal separator character code (`46` = `.`).
    pub decimal_separator: i16,
    /// Resolved `DIMTXSTY` name (DXF group 340 reference), kept so the DIMSTYLE
    /// table can be written without a dangling text-style reference.
    pub text_style_name: String,
    /// The text style identity the measurement `Text` child carries.
    pub text_style: StyleId,
    /// The font resource key the measurement `Text` child carries, when known.
    pub text_font: Option<String>,
    /// The tolerance, alternate-unit and angular text-format subset of the
    /// resolved DIMSTYLE (`.ymodel` minor 123).
    ///
    /// This nested snapshot is what the text composition consumes; see
    /// [`DimensionTextFormat`] for the individual variables and declared
    /// boundaries.
    pub text_format: DimensionTextFormat,
}

/// The text-format subset of a resolved DIMSTYLE snapshot (`DIMTOL`/`DIMLIM`
/// tolerances and limits, `DIMALT*` alternate units, and `DIMAUNIT`/`DIMADEC`/
/// `DIMAZIN` angular formatting).
///
/// The defaults are the pinned metric **Standard** values (ADR 0017 N7),
/// matching `cad_db::DimStyle::standard_metric`. A default value writes no
/// `text_format` key into the `.ymodel` dimension payload (minor 123), so an
/// ordinary document keeps its lower minor.
///
/// Since `.ymodel` minor **126** the struct also carries `DIMTOLJ`
/// ([`Self::tolerance_vertical`]) and `DIMFRAC` ([`Self::fraction_format`]),
/// which drive the tolerance-stack row layout and the fraction style of the
/// architectural/fractional unit formats. Both keys are written sparsely inside
/// a present `text_format` object (only when non-default), so a minor-123
/// text-format object written before this tier still decodes to the defaults
/// and keeps its lower minor.
///
/// Declared boundaries:
/// - `DIMTOLJ` is applied to the deviation stack (`DIMTOL` with differing
///   allowances), per the official "no effect unless DIMTOL is on" rule;
///   symmetric `±` (one line) and `DIMLIM` limits are not affected. The
///   synthetic text is plain multi-line text anchored Middle, so only the
///   bottom mode (`0`) changes the row layout (the lower deviation shares the
///   nominal's row); top (`2`) and middle (`1`) both use the pre-126 two-row
///   layout because the text model has no half-line vertical offset.
/// - `DIMLUNIT` `1..=5` (scientific, decimal, engineering, architectural,
///   fractional) and `DIMALTU` `1..=7` render their official formats;
///   `DIMLUNIT 6` / `DIMALTU 8` (Windows desktop) and unknown codes fall back
///   to decimal and report a named `Partial` degradation. `DIMLUNIT 4/5`
///   treat `DIMDEC` as the fraction denominator exponent (`2^DIMDEC`);
///   `DIMALTU 4/5` are stacked horizontal fractions and `6/7` are not stacked.
/// - Stacked fractions use the MTEXT `\S<num>#<den>;` (horizontal, `DIMFRAC 0`)
///   and `\S<num>/<den>;` (diagonal, `DIMFRAC 1`) codes; `DIMFRAC 2` and the
///   non-stacked alt codes are plain `<num>/<den>`. The repository's MTEXT
///   layout draws `\S` fractions inline as `num<sep>den` (its existing
///   `STACKED_FRACTION_FLAT` issue), so the display is a flat approximation
///   while the exported MTEXT keeps the stacked meaning. `DIMTFAC` scopes the
///   stacked digits with `{\H<factor>x;...}` when it differs from `1.0`.
/// - Feet/inch zero suppression (`DIMZIN`/`DIMALTZ`/`DIMTZIN` low two bits
///   `0..=3`) is consumed only by the feet/inch unit formats (engineering,
///   architectural); decimal and fractional-only output ignore it.
/// - Angular dimensions compose tolerances/limits in the angular unit format
///   (`DIMAUNIT`/`DIMADEC`/`DIMAZIN` for the measurement, `DIMTDEC`/`DIMTZIN`
///   for the allowances); `DIMALT` remains not applicable to angular
///   dimensions (official).
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionTextFormat {
    /// `DIMTFAC` (146): tolerance/fraction text height as a multiple of `DIMTXT`.
    pub text_fraction_scale: f64,
    /// `DIMALT` (170): display alternate units.
    pub display_alternate_units: bool,
    /// `DIMALTU` (273): alternate unit format (`1` scientific, `2` decimal,
    /// `3` engineering, `4` architectural stacked, `5` fractional stacked,
    /// `6` architectural, `7` fractional, `8` Windows desktop decimal).
    pub alt_unit_format: i16,
    /// `DIMALTD` (171): alternate unit precision (`0..=8`).
    pub alt_decimals: usize,
    /// `DIMALTF` (143): alternate units multiplier.
    pub alt_multiplier: f64,
    /// `DIMALTRND` (148): alternate distance rounding (`0` disables).
    pub alt_round: f64,
    /// `DIMAPOST` (4): alternate prefix/suffix template (`<>` placeholder).
    pub alt_post: String,
    /// `DIMALTZ` (285): alternate zero-suppression bit field (`0..=15`).
    pub alt_zero_suppression: i16,
    /// `DIMTOL` (71): generate tolerance values.
    pub tolerance_generate: bool,
    /// `DIMLIM` (72): generate limit dimensions (mutually exclusive with
    /// `DIMTOL`; when a stored style has both set, limits take precedence).
    pub tolerance_limits: bool,
    /// `DIMTDEC` (272): tolerance/limit decimal places (`0..=8`).
    pub tolerance_decimals: usize,
    /// `DIMTP` (47): upper tolerance/limit allowance.
    pub tolerance_upper: f64,
    /// `DIMTM` (48): lower tolerance/limit allowance (deviation text shows the
    /// negated value).
    pub tolerance_lower: f64,
    /// `DIMTZIN` (284): tolerance zero-suppression bit field (`0..=15`; low
    /// two bits `0..=3` are the feet/inch mode used by the feet/inch formats).
    pub tolerance_zero_suppression: i16,
    /// `DIMTOLJ` (283): tolerance vertical alignment (`0` bottom, `1` middle,
    /// `2` top; official default `1`). Applied to the deviation stack only
    /// (see the struct-level declared boundaries).
    pub tolerance_vertical: i16,
    /// `DIMFRAC` (276): fraction format for `DIMLUNIT 4/5` (`0` horizontal
    /// stacked, `1` diagonal stacked, `2` not stacked; default `0`).
    pub fraction_format: i16,
    /// `DIMALTTD` (274): alternate tolerance decimal places (`0..=8`).
    pub alt_tolerance_decimals: usize,
    /// `DIMALTTZ` (286): alternate tolerance zero-suppression bit field.
    pub alt_tolerance_zero_suppression: i16,
    /// `DIMAUNIT` (275): angular unit format (`0` decimal degrees, `1`
    /// degrees/minutes/seconds; `2`/`3` degrade to decimal degrees).
    pub angular_unit_format: i16,
    /// `DIMADEC` (179): angular precision (`-1` follows `DIMDEC`, `0..=8`).
    pub angular_decimals: i16,
    /// `DIMAZIN` (79): angular zero suppression (`0..=3`: 1 leading, 2 trailing).
    pub angular_zero_suppression: i16,
}

impl Default for DimensionTextFormat {
    fn default() -> Self {
        Self {
            text_fraction_scale: 1.0,
            display_alternate_units: false,
            alt_unit_format: 2,
            alt_decimals: 3,
            alt_multiplier: 0.0394,
            alt_round: 0.0,
            alt_post: String::new(),
            alt_zero_suppression: 0,
            tolerance_generate: false,
            tolerance_limits: false,
            tolerance_decimals: 2,
            tolerance_upper: 0.0,
            tolerance_lower: 0.0,
            tolerance_zero_suppression: 8,
            tolerance_vertical: 1,
            fraction_format: 0,
            alt_tolerance_decimals: 3,
            alt_tolerance_zero_suppression: 0,
            angular_unit_format: 0,
            angular_decimals: 0,
            angular_zero_suppression: 0,
        }
    }
}

impl DimensionTextFormat {
    /// Whether every field is at its pinned metric-Standard default (the
    /// sparse `.ymodel` payload writer omits the whole `text_format` key then).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
impl DimensionStyleValues {
    /// `DIMZIN` bit 3: suppress trailing zeros (`12.5000` -> `12.5`).
    pub fn suppress_trailing_zeros(&self) -> bool {
        self.zero_suppression & 8 != 0
    }

    /// `DIMZIN` bit 2: suppress the leading zero (`0.5000` -> `.5000`).
    pub fn suppress_leading_zeros(&self) -> bool {
        self.zero_suppression & 4 != 0
    }

    /// The six size/offset fields `DIMSCALE` scales, multiplied by `factor`
    /// (ADR 0017 B.2(a)).
    ///
    /// Used by [`DimensionGeometry::transformed`] to keep the style snapshot in
    /// step with the display under a uniform transform: after a ×k scale the
    /// display and the measurement scale, so the snapshot's sizes must too — or a
    /// re-export would write the pre-scale sizes with `DIMSCALE=1` and a
    /// re-import would render `1/k` text and arrows (review N2).
    pub fn scaled(&self, factor: f64) -> Self {
        let mut scaled = self.clone();
        scaled.arrow_size *= factor;
        scaled.ext_offset *= factor;
        scaled.ext_beyond *= factor;
        scaled.text_height *= factor;
        scaled.text_gap *= factor;
        scaled.center_mark *= factor;
        scaled
    }

    /// The declared degradation for a `DIMLUNIT` format this build does not
    /// render: `1..=5` (scientific, decimal, engineering, architectural,
    /// fractional) are implemented; `6` (Windows desktop) and unknown codes
    /// fall back to decimal with the `DIMDSEP` separator and are reported here.
    ///
    /// The importer folds the returned reason into the dimension's
    /// `Completeness::Partial` rather than silently rendering a desktop/unknown
    /// format as plain decimal (ADR 0017 F.4 / B.2(b)).
    pub fn measurement_unit_degradation(&self) -> Option<String> {
        match self.linear_unit_format {
            1..=5 => None,
            6 => Some(
                "DIMLUNIT 6 (Windows desktop decimal) is not modelled; the measurement is rendered \
                 as decimal with the DIMDSEP separator (declared degradation)"
                    .to_string(),
            ),
            other => Some(format!(
                "DIMLUNIT {other} is not a known linear unit format; the measurement is rendered \
                 as decimal (declared degradation)"
            )),
        }
    }

    /// The declared degradation for an angular unit format this build does not
    /// render: `DIMAUNIT` 2 (gradians) and 3 (radians) fall back to decimal
    /// degrees. `None` for the implemented decimal degrees and
    /// degrees/minutes/seconds formats.
    pub fn angular_unit_degradation(&self) -> Option<String> {
        match self.text_format.angular_unit_format {
            0 | 1 => None,
            2 => Some(
                "DIMAUNIT 2 (gradians) is not implemented; angular text is rendered as decimal \
                 degrees (declared degradation)"
                    .to_string(),
            ),
            3 => Some(
                "DIMAUNIT 3 (radians) is not implemented; angular text is rendered as decimal \
                 degrees (declared degradation)"
                    .to_string(),
            ),
            other => Some(format!(
                "DIMAUNIT {other} is not a known angular unit format; angular text is rendered \
                 as decimal degrees (declared degradation)"
            )),
        }
    }

    /// The declared degradation for a `DIMALTU` alternate unit format this build
    /// does not render: `1..=7` (scientific, decimal, engineering, architectural
    /// stacked, fractional stacked, architectural, fractional) are implemented;
    /// `8` (Windows desktop) and unknown codes fall back to decimal with the
    /// `DIMDSEP` separator. `None` when alternate units are off (the code
    /// changes nothing).
    pub fn alternate_unit_degradation(&self) -> Option<String> {
        if !self.text_format.display_alternate_units {
            return None;
        }
        match self.text_format.alt_unit_format {
            1..=7 => None,
            8 => Some(
                "DIMALTU 8 (Windows desktop decimal) is not modelled; the alternate measurement is \
                 rendered as decimal with the DIMDSEP separator (declared degradation)"
                    .to_string(),
            ),
            other => Some(format!(
                "DIMALTU {other} is not a known alternate unit format; the alternate measurement \
                 is rendered as decimal (declared degradation)"
            )),
        }
    }

    /// The declared degradation for a `DIMFRAC` code outside `0..=2` while a
    /// fraction-bearing unit format is active (`DIMLUNIT 4/5`): the fraction is
    /// rendered not stacked. `None` when no fraction format can consume it or
    /// the code is one of the three official modes.
    pub fn fraction_format_degradation(&self) -> Option<String> {
        if !matches!(self.linear_unit_format, 4 | 5) {
            return None;
        }
        match self.text_format.fraction_format {
            0..=2 => None,
            other => Some(format!(
                "DIMFRAC {other} is not a known fraction format (0 horizontal, 1 diagonal, \
                 2 not stacked); fractions are rendered not stacked (declared degradation)"
            )),
        }
    }
}

// ---------------------------------------------------------------------------
// The entity type.
// ---------------------------------------------------------------------------
/// The display provenance of a dimension: whether `display` is our synthesis or
/// an external picture block's expanded members.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DisplaySource {
    Synthesized,
    Picture,
}
