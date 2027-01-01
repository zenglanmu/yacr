//! DIMENSION export: a real DXF DIMENSION with a generated `*D...` content
//! block, group 42 measurement and a DIMSTYLE record (ADR 0017 A.5).
//!
//! Submodule of [`crate::export`]. AutoCAD requires a DIMENSION's graphical
//! representation (the content block); the `ExportReport` records every
//! conversion and the deliberate drops (groups 51/52/71/72, group 70 bit 32).
//! In particular group 72 (horizontal text justification) is not written even
//! though `DIMTEDIT LEFT|RIGHT|CENTER` now stores a glyph alignment: the
//! generated content block already carries the placed text, so a re-import
//! defaults to `Center` (declared).

use acadrust::entities::{
    Dimension, DimensionAligned, DimensionAngular2Ln, DimensionAngular3Pt, DimensionArc,
    DimensionBase, DimensionDiameter, DimensionLargeRadial, DimensionLinear, DimensionOrdinate,
    DimensionRadius, DimensionType, EntityType,
};
use acadrust::tables::{BlockRecord, DimStyle};
use acadrust::types::Vector3;
use acadrust::CadDocument;
use cad_db::{DbEntity, DimStyle as DbDimStyle};
use cad_domain::*;

use super::common::{common_for, v3};
use super::entity::{emit, EntityContext, ExportAccumulator};
use super::report::MappingOutcome;
use super::tables::ensure_text_style;

/// Write a DIMENSION with a generated `*D...` content block, group 42
/// measurement and a DIMSTYLE record (ADR 0017 A.5).
pub(super) fn emit_dimension(
    doc: &mut CadDocument,
    entity: &DbEntity,
    dimension: &DimensionGeometry,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
) -> CadResult<()> {
    let object = Some(entity.object.id);
    let definition = dimension.definition();

    // A DIMENSION without a content block is not opened by AutoCAD, so always
    // generate one whose members are the display children. The name must not
    // collide with a block definition already written for the drawing (a block
    // reference may legitimately be named `*D0`), so an occupied name is skipped
    // rather than replaced.
    let block_name = loop {
        let counter = acc.dim_block_counter;
        acc.dim_block_counter += 1;
        let candidate = format!("*D{counter}");
        if doc.block_records.get(&candidate).is_none() {
            break candidate;
        }
    };
    let block_handle = doc.allocate_handle();
    let block_entity_handle = doc.allocate_handle();
    let block_end_handle = doc.allocate_handle();
    let mut record = BlockRecord::new(block_name.clone());
    record.handle = block_handle;
    record.block_entity_handle = block_entity_handle;
    record.block_end_handle = block_end_handle;
    record.base_point = Vector3::ZERO;
    doc.block_records.add_or_replace(record);

    // Content-block members: the display children, already in the dimension's
    // own (placed) coordinates. Their records are suppressed because the
    // dimension is a single source geometry with a single outcome.
    let previous_suppress = acc.suppress_records;
    acc.suppress_records = true;
    let mut member_result: CadResult<()> = Ok(());
    for member in dimension.display() {
        let mut child_entity = DbEntity {
            geometry: member.clone(),
            ..entity.clone()
        };
        // Tolerance height scopes (`\H<n>x;`) are MTEXT control codes. A
        // single-line tolerance text with a non-default DIMTFAC therefore has
        // no newline for the TEXT→MTEXT content heuristic to catch; mark the
        // member's object type as MTEXT so the exporter writes the value
        // verbatim instead of a TEXT whose group 1 would show the codes
        // literally. Unformatted dimension text keeps its previous type.
        let formatted_text = matches!(
            member,
            SemanticGeometry::Text { text, .. }
                if text.contains("\\H")
                    || text.contains("\\S")
                    || text.contains("\\P")
                    || text.contains("\\p")
        );
        if formatted_text {
            child_entity.object.type_key = "AcDbMText".into();
        }
        let start = acc.entities.len();
        let mut stack = Vec::new();
        if let Err(error) = emit(
            doc,
            &child_entity,
            &Transform3::identity(),
            0,
            ctx,
            acc,
            &mut stack,
            None,
        ) {
            member_result = Err(error);
            break;
        }
        for (_, written) in &mut acc.entities[start..] {
            written.common_mut().owner_handle = block_handle;
        }
    }
    acc.suppress_records = previous_suppress;
    member_result?;

    // Write the DIMSTYLE record so group 3 does not dangle; ensure the text
    // style it names also exists so group 340 resolves.
    let style_name = dimension.style_name();
    let (_, text_reasons) = ensure_text_style(
        doc,
        &dimension.style().text_style_name,
        dimension.style().text_font.as_deref(),
    );
    // Write (or replace) the DIMSTYLE record with the resolved snapshot, so
    // group 3 always resolves to the values the entity actually used rather
    // than to a stale table entry.
    let entry = dimstyle_entry(style_name, dimension.style(), ctx.database, doc);
    doc.dim_styles.add_or_replace(entry);
    // DXF has exactly one DIMSTYLE record per name. When the table row has been
    // edited after this dimension was created (the ADR 0017 non-retroactive
    // rule), the record above is the entity's baked snapshot and the row's
    // newer display-driving values cannot also be written; state that instead
    // of losing it silently. B.2(b) values below do come from the row.
    let superseded_table_row = ctx
        .database
        .dim_style_by_name(style_name)
        .filter(|row| {
            !row.resolved(
                dimension.style().text_style_name.clone(),
                dimension.style().text_style,
                dimension.style().text_font.clone(),
            )
            .eq(dimension.style())
        })
        .map(|row| row.name.trim().to_string());
    let mut style_reason = format!("DIMSTYLE record '{style_name}' written so group 3 resolves");
    if !text_reasons.is_empty() {
        style_reason.push_str(&format!(" ({})", text_reasons.join("; ")));
    }
    let style_reason = Some(style_reason);

    let (common, reasons) = common_for(doc, entity, ctx);
    // `text`/`user_text` mirror `DimensionBase::set_text_override`: the group-1
    // override is stored in both.
    let text_override = dimension.text_override().map(str::to_string);
    // DXF group 42 is the raw DXF measurement: an **angle in radians** for the
    // angular subtypes, a distance for every other kind. Our `measurement()` is in
    // degrees for angular dimensions because the drawn text formats it with the
    // degree suffix, so the export converts the unit here (the fixtures' group 42
    // values, e.g. 1.975688 for 113.2 degrees, confirm radians).
    let measurement = match definition.kind {
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => {
            dimension.measurement().to_radians()
        }
        _ => dimension.measurement(),
    };
    let base = DimensionBase {
        common,
        text_middle_point: v3(definition.text_middle),
        text_rotation: definition.text_rotation,
        style_name: style_name.to_string(),
        block_name: block_name.clone(),
        actual_measurement: measurement,
        normal: Vector3::UNIT_Z,
        text: text_override.clone().unwrap_or_default(),
        user_text: text_override,
        ..DimensionBase::default()
    };

    let dxf = build_dimension(definition, base)?;
    acc.push(EntityType::Dimension(Box::new(dxf)), ctx)?;

    // R58: the bounded association record (`cad:Dimension.assoc`) is a
    // .ymodel-only record. DXF/DWG have `ACAD_DIMASSOC` dictionaries this build
    // does not write, so an associated dimension is exported without its source
    // association and the drop is named on the report; a re-import is
    // non-associative.
    let association_line = if let Some(assoc) = dimension.assoc() {
        acc.notes.push(super::report::ExportDiagnostic {
            object,
            code: "export.dimension.association_dropped".into(),
            outcome: super::report::ExportOutcome::Note,
            message: format!(
                "bounded association record to source entity {} ({} anchor) dropped: no \
                 ACAD_DIMASSOC is written, so a re-import is non-associative",
                assoc.source().0,
                assoc.anchor().token()
            ),
        });
        "bounded association record dropped: no ACAD_DIMASSOC is written".to_string()
    } else {
        "non-associative: no ACAD_DIMASSOC is written".to_string()
    };

    // R60: the `DIMJOGLINE` jog / `DIMBREAK` gap records are `.ymodel`-only.
    // DXF/DWG have no jog-line / dimension-break record written by this build,
    // so each decoration is named as dropped on the report; the generated
    // content block still carries the drawn (jogged / split) display segments,
    // so the visual geometry survives but a re-import has no decoration record.
    let jog_line = if let Some(jog) = dimension.jog() {
        acc.notes.push(super::report::ExportDiagnostic {
            object,
            code: "export.dimension.jog_dropped".into(),
            outcome: super::report::ExportOutcome::Note,
            message: format!(
                "DIMJOGLINE jog record (position {}, {}, {}; height {}) dropped: no jog-line \
                 record is written, so a re-import has no jog; the generated content block still \
                 contains the drawn jog segments",
                jog.position().x,
                jog.position().y,
                jog.position().z,
                jog.height()
            ),
        });
        "DIMJOGLINE jog record dropped: no jog-line record is written".to_string()
    } else {
        "no jog line record".to_string()
    };
    let break_line = if dimension.breaks().is_empty() {
        "no break records".to_string()
    } else {
        let count = dimension.breaks().len();
        acc.notes.push(super::report::ExportDiagnostic {
            object,
            code: "export.dimension.break_dropped".into(),
            outcome: super::report::ExportOutcome::Note,
            message: format!(
                "{count} DIMBREAK gap record(s) dropped: no dimension-break record is written, \
                 so a re-import has no breaks; the generated content block still contains the \
                 split display lines; the gap source links are not written either (no \
                 ACAD_DIMASSOC)"
            ),
        });
        format!("{count} DIMBREAK gap record(s) dropped: no dimension-break record is written")
    };
    let mut conversion = vec![
        format!(
            "content block '{block_name}' generated (the reference format requires a DIMENSION's \
             graphical representation)"
        ),
        // The writer recomputes group 42 for Ordinate as the datum-relative
        // projection; our measurement is reconciled to the same value (review
        // B2), so the written group 42 and the drawn text agree. For every other
        // subtype the writer writes our measurement verbatim.
        match definition.kind {
            DimensionKind::Ordinate { .. } => "group 42 written; the writer recomputes it for \
                 Ordinate as the datum-relative projection, which equals our measurement"
                .to_string(),
            DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => "group 42 written in \
                 radians (the DXF angle unit); the drawn text stays in degrees"
                .to_string(),
            _ => "group 42 measurement written explicitly".to_string(),
        },
        association_line,
        jog_line,
        break_line,
        "group 51/52 (horizontal direction / oblique angle) dropped (not modelled)".to_string(),
        "group 71/72 (text attachment / line spacing) written as the fixed writer defaults"
            .to_string(),
        "group 70 bit 32 (block referenced only by this dimension) is not written (built-in \
         writer constraint)"
            .to_string(),
        // N2: the 0x80 bit (text positioned at a user-defined location) is never
        // written because we never user-position text; an imported dimension that
        // had it set loses it.
        "group 70 bit 128 (0x80, text user-positioned) is not modelled and never written; an \
         imported dimension that had it set loses it"
            .to_string(),
        "DIMSCALE is not preserved; the resolved values are written with DIMSCALE=1".to_string(),
    ];
    // N4(i): when the dimension's style name is not in the table, the pinned
    // metric Standard's B.2(b) values are written for it; say so rather than let
    // the fallback be silent.
    if ctx.database.dim_style_by_name(style_name).is_none() {
        conversion.push(format!(
            "DIMSTYLE '{style_name}' is not in the table; the pinned metric Standard's \
             snapshot-only values are written for it (declared fallback)"
        ));
    }
    // N4(ii): a desktop/unknown DIMLUNIT format is a declared degradation on
    // export (the record still writes the source code so it is not silently
    // rewritten to decimal).
    if let Some(reason) = dimension.style().measurement_unit_degradation() {
        conversion.push(reason);
    }
    // The angular unit format, the alternate-unit format and an out-of-range
    // DIMFRAC use the same declared-degradation channel: gradians/radians fall
    // back to decimal degrees, DIMALTU 8/unknown falls back to decimal and
    // DIMFRAC outside 0..=2 renders not stacked.
    if let Some(reason) = dimension.style().angular_unit_degradation() {
        conversion.push(reason);
    }
    if let Some(reason) = dimension.style().alternate_unit_degradation() {
        conversion.push(reason);
    }
    if let Some(reason) = dimension.style().fraction_format_degradation() {
        conversion.push(reason);
    }
    // N4(iii): the declared NOT-IMPLEMENTED style variables are written as
    // `DimStyle::new` neutral defaults, not the source values. The Batch A1,
    // A2 and A3 fields are now carried below (the text-format A1 angular and A2
    // fields from the entity snapshot since minor 123, the rest from the table
    // row), so they are no longer in this list.
    conversion.push(
        "declared NOT-IMPLEMENTED style variables (DIMLTYPE/DIMLDRBLK/DIMCONTINUEMODE/...) \
         are written as DimStyle::new neutral defaults, not the source values"
            .to_string(),
    );
    // N1: the export forces the world-Z normal; a dimension on a non-+Z plane
    // loses group 210 rather than being silently re-oriented.
    if (definition.normal.z - 1.0).abs() > 1e-9
        || definition.normal.x.abs() > 1e-9
        || definition.normal.y.abs() > 1e-9
    {
        conversion.push(
            "group 210 (extrusion normal) dropped: the export writes the world-Z normal, so a \
             dimension on a non-+Z plane loses its orientation"
                .to_string(),
        );
    }
    conversion.extend(reasons);
    if let Some(reason) = style_reason {
        conversion.push(reason);
    }
    if let Some(table_name) = superseded_table_row {
        acc.notes.push(super::report::ExportDiagnostic {
            object,
            code: "export.dimstyle_table_superseded".into(),
            outcome: super::report::ExportOutcome::Note,
            message: format!(
                "dimension style '{table_name}' resolves to values this dimension did not use: \
                 the DIMSTYLE record written for it is the entity's baked snapshot (style edits \
                 are not retroactive, ADR 0017), so the row's newer display-driving values are \
                 not in the file; its snapshot-only variables (DIMJUST/DIMTIH/DIMTOH/DIMATFIT/\
                 DIMTIX/DIMTOFL/DIMCLR*/DIMDLE/DIMDLI) are still written from the row"
            ),
        });
    }
    acc.record(object, "dimension", MappingOutcome::Converted(conversion));
    Ok(())
}

/// Build the acadrust dimension subtype from a domain definition and base.
fn build_dimension(definition: &DimensionDefinition, base: DimensionBase) -> CadResult<Dimension> {
    Ok(match (definition.kind, &definition.points) {
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => Dimension::Aligned(DimensionAligned {
            base,
            first_point: v3(*first),
            second_point: v3(*second),
            definition_point: v3(*dimension_line),
            ..DimensionAligned::default()
        }),
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => Dimension::Linear(DimensionLinear {
            base,
            first_point: v3(*first),
            second_point: v3(*second),
            definition_point: v3(*dimension_line),
            rotation,
            ..DimensionLinear::default()
        }),
        (
            DimensionKind::Radius,
            DimensionPoints::Radial {
                center,
                point_on_arc,
                leader_length,
            },
        ) => Dimension::Radius(DimensionRadius {
            base,
            angle_vertex: v3(*center),
            definition_point: v3(*point_on_arc),
            leader_length: *leader_length,
        }),
        (
            DimensionKind::Diameter,
            DimensionPoints::Radial {
                center,
                point_on_arc,
                leader_length,
            },
        ) => Dimension::Diameter(DimensionDiameter {
            base,
            // ADR 0017 A.3 group order: for a Diameter the radial `center` slot
            // holds the **opposite chord point** (group 10) and `point_on_arc`
            // the first chord point (group 15). acadrust's writer maps
            // `definition_point` -> group 10 and `angle_vertex` -> group 15
            // (`write_dimension_diameter`), and its reader documents the same
            // convention ("Group 15 is the first chord; group 10 is its
            // opposite"), so the opposite point is written through
            // `definition_point`. The radial synthesis is symmetric in the two
            // points, so this group order does not change the display.
            angle_vertex: v3(*point_on_arc),
            definition_point: v3(*center),
            leader_length: *leader_length,
        }),
        (
            DimensionKind::Angular2Ln,
            DimensionPoints::Angular2Ln {
                line1_start,
                line1_end,
                line2_start,
                line2_end,
                arc_point,
            },
        ) => Dimension::Angular2Ln(DimensionAngular2Ln {
            base,
            first_point: v3(*line1_start),
            second_point: v3(*line1_end),
            angle_vertex: v3(*line2_start),
            definition_point: v3(*line2_end),
            dimension_arc: v3(*arc_point),
        }),
        (
            DimensionKind::Angular3Pt,
            DimensionPoints::Angular3Pt {
                vertex,
                first,
                second,
                arc_point,
            },
        ) => Dimension::Angular3Pt(DimensionAngular3Pt {
            base,
            angle_vertex: v3(*vertex),
            first_point: v3(*first),
            second_point: v3(*second),
            definition_point: v3(*arc_point),
        }),
        (
            DimensionKind::Ordinate { x_ordinate },
            DimensionPoints::Ordinate {
                feature,
                leader_end,
                base: datum,
            },
        ) => Dimension::Ordinate(DimensionOrdinate {
            base,
            definition_point: v3(*datum),
            feature_location: v3(*feature),
            leader_endpoint: v3(*leader_end),
            is_ordinate_type_x: x_ordinate,
        }),
        (
            DimensionKind::ArcLength {
                radius: _,
                start_angle,
                end_angle,
                is_partial,
                has_leader,
            },
            DimensionPoints::ArcLength {
                center,
                first_extension,
                second_extension,
                arc_point,
                first_leader,
                second_leader,
            },
        ) => {
            let mut base = base;
            base.dimension_type = DimensionType::ArcLength;
            Dimension::Arc(DimensionArc {
                base,
                definition_point: v3(*arc_point),
                first_extension_point: v3(*first_extension),
                second_extension_point: v3(*second_extension),
                center_point: v3(*center),
                is_partial,
                arc_start_parameter: start_angle,
                arc_end_parameter: end_angle,
                has_leader,
                first_leader_point: v3(*first_leader),
                second_leader_point: v3(*second_leader),
            })
        }
        (
            DimensionKind::LargeRadial { jog_angle },
            DimensionPoints::LargeRadial {
                definition,
                chord,
                override_center,
                jog,
            },
        ) => {
            let mut base = base;
            base.dimension_type = DimensionType::LargeRadial;
            Dimension::LargeRadial(DimensionLargeRadial {
                base,
                definition_point: v3(*definition),
                chord_point: v3(*chord),
                jog_angle,
                override_center: v3(*override_center),
                jog_point: v3(*jog),
            })
        }
        _ => {
            return Err(CadError::InvalidInput(
                "dimension subtype and point slots disagree".to_string(),
            ));
        }
    })
}

/// A DIMSTYLE table record carrying the resolved (already-scaled) B.2(a)
/// values plus the remaining B.2(b) values from the database's style table,
/// with `DIMSCALE=1` so reading it back reproduces the same display.
fn dimstyle_entry(
    name: &str,
    style: &DimensionStyleValues,
    database: &cad_db::DrawingDatabase,
    doc: &CadDocument,
) -> DimStyle {
    let mut entry = DimStyle::new(name);
    // B.2(a): the resolved snapshot, already scaled, so DIMSCALE=1 round-trips.
    entry.dimscale = 1.0;
    entry.dimasz = style.arrow_size;
    entry.dimexo = style.ext_offset;
    entry.dimexe = style.ext_beyond;
    entry.dimtxt = style.text_height;
    entry.dimgap = style.text_gap;
    entry.dimtad = style.text_vertical;
    entry.dimtvp = style.text_vertical_position;
    entry.dimlfac = style.linear_factor;
    entry.dimdec = style.decimals as i16;
    entry.dimzin = style.zero_suppression;
    entry.dimrnd = style.rounding;
    entry.dimpost = style.postfix.clone();
    entry.dimcen = style.center_mark;
    entry.dimse1 = style.suppress_ext1;
    entry.dimse2 = style.suppress_ext2;
    entry.dimsd1 = style.suppress_dim1;
    entry.dimsd2 = style.suppress_dim2;
    entry.dimtxsty = style.text_style_name.clone();
    // N1: DIMLUNIT/DIMDSEP are display-driving (they live in the entity snapshot
    // and feed the measurement formatting), so the record carries the snapshot's
    // values — what the drawn text actually used — not the DB table's, which may
    // differ from the entity's resolved style.
    entry.dimlunit = style.linear_unit_format;
    entry.dimdsep = style.decimal_separator;
    // B.2(b): the stored style table entry (ADR 0017 B.2(b)); the pinned metric
    // default when the style is not in the table. These exist for export
    // fidelity (group 3 must resolve), not to drive the display.
    let defaults = DbDimStyle::standard_metric(DimStyleId(0));
    let table = database.dim_style_by_name(name).unwrap_or(&defaults);
    entry.dimjust = table.text_justification;
    entry.dimtih = table.text_inside_horizontal;
    entry.dimtoh = table.text_outside_horizontal;
    entry.dimatfit = table.text_fit;
    entry.dimtix = table.text_inside_extensions;
    entry.dimtofl = table.text_outside_flow_line;
    entry.dimclrd = table.dim_line_color;
    entry.dimclre = table.ext_line_color;
    entry.dimclrt = table.text_color;
    entry.dimdle = table.dim_line_extension;
    entry.dimdli = table.dim_line_increment;
    // Extended variables: carry the table row's stored values so an exported
    // DIMENSION's DIMSTYLE record agrees with the table record for the same
    // style (the acadrust name groups are R13/R14-only; see `tables.rs`).
    entry.dimlwd = super::tables::lineweight_code(table.dim_line_lineweight());
    entry.dimlwe = super::tables::lineweight_code(table.ext_line_lineweight());
    // DIMTFAC now drives the tolerance/limit text height and the stacked
    // fraction digit height in the snapshot.
    entry.dimtfac = style.text_format.text_fraction_scale;
    // DIMTOLJ/DIMFRAC are display-driving since `.ymodel` minor 126: the
    // record carries the dimension's baked snapshot so a re-import reproduces
    // the same tolerance-stack alignment and fraction style even after the
    // style row was edited.
    entry.dimfrac = style.text_format.fraction_format;
    entry.dimarcsym = table.arc_length_symbol();
    entry.dimblk1_name = table.arrow_block_1().to_string();
    entry.dimblk2_name = table.arrow_block_2().to_string();
    // Batch A1 fields (minor 71): the angular text-format fields are part of
    // the entity snapshot since minor 123 and are written below from it; the
    // remaining fields are stored-only, so the record takes the table row's
    // stored values (defaults when the style is absent).
    entry.dimfxl = table.fixed_length_ext_length;
    entry.dimfxlon = table.fixed_length_ext;
    entry.dimjogang = table.radius_jog_angle.to_radians();
    entry.dimtfill = table.text_fill;
    entry.dimtfillclr = table.text_fill_color;
    entry.dimtxtdirection = table.text_direction;
    entry.dimsoxd = table.suppress_outside_arrows;
    entry.dimtmove = table.text_move;
    entry.dimupt = table.place_text_manually;
    // Angular text-format fields are display-driving since minor 123: the
    // record carries the dimension's baked snapshot so a re-import reproduces
    // the same angular text even after the style row was edited.
    entry.dimaunit = style.text_format.angular_unit_format;
    entry.dimadec = style.text_format.angular_decimals;
    entry.dimazin = style.text_format.angular_zero_suppression;
    // Batch A2 fields (minor 73): Alternate Units and Tolerances are
    // display-driving since minor 123, so they come from the entity's baked
    // snapshot (not the possibly newer table row) to reproduce the drawn text.
    entry.dimalt = style.text_format.display_alternate_units;
    entry.dimaltu = style.text_format.alt_unit_format;
    entry.dimaltd = style.text_format.alt_decimals as i16;
    entry.dimaltf = style.text_format.alt_multiplier;
    entry.dimaltrnd = style.text_format.alt_round;
    entry.dimapost = style.text_format.alt_post.clone();
    entry.dimaltz = style.text_format.alt_zero_suppression;
    entry.dimtol = style.text_format.tolerance_generate;
    entry.dimlim = style.text_format.tolerance_limits;
    entry.dimtdec = style.text_format.tolerance_decimals as i16;
    entry.dimtp = style.text_format.tolerance_upper;
    entry.dimtm = style.text_format.tolerance_lower;
    entry.dimtolj = style.text_format.tolerance_vertical;
    entry.dimtzin = style.text_format.tolerance_zero_suppression;
    entry.dimalttd = style.text_format.alt_tolerance_decimals as i16;
    entry.dimalttz = style.text_format.alt_tolerance_zero_suppression;
    // Batch A3 stored-only fields (minor 75): the entity snapshot does not
    // carry them, so the record takes the table row's stored values (defaults
    // when the style is absent), keeping the table and entity records in
    // agreement. The extension-line linetypes resolve to the LTYPE handles the
    // table pass already wrote (groups 346/347; NULL when unresolvable).
    entry.annotative = table.annotative;
    entry.dimltex1_handle =
        super::tables::resolve_dimstyle_linetype_handle(doc, &table.ext_line1_linetype)
            .unwrap_or(acadrust::Handle::NULL);
    entry.dimltex2_handle =
        super::tables::resolve_dimstyle_linetype_handle(doc, &table.ext_line2_linetype)
            .unwrap_or(acadrust::Handle::NULL);
    entry.dimmzf = table.sub_units_factor;
    entry.dimmzs = table.sub_unit_suffix.clone();
    entry.dimaltmzf = table.alt_sub_units_factor;
    entry.dimaltmzs = table.alt_sub_unit_suffix.clone();
    // DIMCONTINUEMODE is drawing-level and has no acadrust `DimStyle` field, so
    // it cannot be written here (declared, ADR 0017 B.2(b)).
    entry
}
