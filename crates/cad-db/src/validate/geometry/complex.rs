//! The container geometry checks behind [`super::validate_geometry`].
//!
//! Split out of `validate/geometry.rs` for the code-size gate; each helper is
//! the original match arm verbatim and recurses through the parent validator.

use cad_domain::*;

use crate::math::length;

use super::{degenerate, finite, MIN_GEOMETRY_EXTENT};

pub(crate) fn validate_dimension(dimension: &DimensionGeometry) -> CadResult<()> {
    // Definition points and the measurement must be finite; an empty
    // display is legal (a degenerate dimension that draws nothing).
    if !dimension.definition().is_consistent() {
        return Err(degenerate(
            "dimension definition is inconsistent or has a non-finite point",
        ));
    }
    if !dimension.measurement().is_finite() {
        return Err(degenerate("dimension measurement is non-finite"));
    }
    for child in dimension.display() {
        super::super::validate_geometry(child)?;
    }
    Ok(())
}

pub(crate) fn validate_multileader(multileader: &MultiLeaderGeometry) -> CadResult<()> {
    // The style snapshot, text, roots, lines and plane must be finite; a
    // leader line needs at least one vertex (a source line with fewer is
    // legal only because it draws nothing, so it is not rejected). The
    // derived display is validated like a compound (ADR 0019 C/G).
    let style = multileader.style();
    if !style.landing_distance.is_finite()
        || !style.landing_gap.is_finite()
        || !style.arrowhead_size.is_finite()
        || !style.text_height.is_finite()
        || !style.scale_factor.is_finite()
    {
        return Err(degenerate("multileader style snapshot is non-finite"));
    }
    let text = multileader.text();
    if !finite(text.location)
        || !text.rotation.is_finite()
        || !text.height.is_finite()
        || !text.width.is_finite()
    {
        return Err(degenerate("multileader text is non-finite"));
    }
    for root in multileader.roots() {
        if !finite(root.landing_point)
            || !finite(root.dogleg_vector)
            || !root.dogleg_length.is_finite()
        {
            return Err(degenerate("multileader root is non-finite"));
        }
    }
    for line in multileader.lines() {
        if !line.points.iter().all(|p| finite(*p)) || !line.arrowhead_size.is_finite() {
            return Err(degenerate("multileader leader line is non-finite"));
        }
    }
    let plane = multileader.plane();
    if !finite(plane.origin) || !finite(plane.u) || !finite(plane.v) {
        return Err(degenerate("multileader plane frame is non-finite"));
    }
    for child in multileader.display() {
        super::super::validate_geometry(child)?;
    }
    Ok(())
}

pub(crate) fn validate_table(table: &TableGeometry) -> CadResult<()> {
    // A table's plane frame must be usable, every stored length finite
    // and non-negative, every merge span inside the grid, and every
    // derived display child valid. The total extent must stay positive:
    // a zero-extent grid has nothing to draw and is not a meaningful
    // write target.
    let frame = table.frame();
    if !finite(frame.origin) || !finite(frame.horizontal) || !finite(frame.normal) {
        return Err(degenerate("table plane frame is non-finite"));
    }
    // The domain builders store unit directions; a stored non-unit frame
    // would make the derived vertical a different length than the grid
    // assumes, so require unit length here too.
    if (length(frame.horizontal) - 1.0).abs() > 1e-6 || (length(frame.normal) - 1.0).abs() > 1e-6 {
        return Err(degenerate(
            "table plane frame directions must be unit length",
        ));
    }
    if table.columns().is_empty() || table.rows().is_empty() {
        return Err(degenerate("table has no rows or columns"));
    }
    let mut total_width = 0.0;
    for column in table.columns() {
        if !column.width.is_finite() || column.width < 0.0 {
            return Err(degenerate(
                "table column width must be finite and non-negative",
            ));
        }
        total_width += column.width;
    }
    let mut total_height = 0.0;
    for row in table.rows() {
        if !row.height.is_finite() || row.height < 0.0 {
            return Err(degenerate(
                "table row height must be finite and non-negative",
            ));
        }
        total_height += row.height;
    }
    if total_width <= MIN_GEOMETRY_EXTENT || total_height <= MIN_GEOMETRY_EXTENT {
        return Err(degenerate("table has no positive extent"));
    }
    for (row_index, row) in table.rows().iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            if column_index >= table.columns().len()
                || column_index + cell.merge_width.max(1) as usize > table.columns().len()
                || row_index + cell.merge_height.max(1) as usize > table.rows().len()
            {
                return Err(degenerate("table cell or merge span lies outside the grid"));
            }
            if !cell.borders.top.double_spacing.is_finite()
                || !cell.borders.right.double_spacing.is_finite()
                || !cell.borders.bottom.double_spacing.is_finite()
                || !cell.borders.left.double_spacing.is_finite()
            {
                return Err(degenerate("table border spacing is non-finite"));
            }
            if cell.borders.top.double_spacing < 0.0
                || cell.borders.right.double_spacing < 0.0
                || cell.borders.bottom.double_spacing < 0.0
                || cell.borders.left.double_spacing < 0.0
            {
                return Err(degenerate(
                    "table border double-line spacing must be non-negative",
                ));
            }
            if !cell.text_height.is_finite() || cell.text_height <= 0.0 {
                return Err(degenerate(
                    "table cell text height must be positive and finite",
                ));
            }
            if !cell.rotation.is_finite() {
                return Err(degenerate("table cell text rotation must be finite"));
            }
        }
    }
    // A stored `GRIDFORMAT` margin override must address a real cell and
    // hold finite non-negative lengths: a negative inset cannot drive a
    // text anchor and could not be written to a `CELLMARGIN` block.
    for ((row, column), margins) in table.margin_overrides() {
        if table.cell(row, column).is_none() {
            return Err(degenerate("table margin override points outside the grid"));
        }
        if !margins.is_valid() {
            return Err(degenerate(
                "table cell margin must be finite and non-negative",
            ));
        }
    }
    // Merge coverage must be deterministic and non-overlapping. A cell
    // already inside an earlier anchor is a covered cell (skipped); an
    // anchor whose range reaches an already-covered cell is an overlap
    // and is rejected rather than silently given a precedence.
    let column_count = table.columns().len();
    let mut covered = vec![vec![false; column_count]; table.rows().len()];
    for (row_index, row) in table.rows().iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            if covered[row_index][column_index] {
                continue;
            }
            let span_w = cell.merge_width.max(1) as usize;
            let span_h = cell.merge_height.max(1) as usize;
            for dr in 0..span_h {
                for dc in 0..span_w {
                    let (r, c) = (row_index + dr, column_index + dc);
                    if covered[r][c] {
                        return Err(degenerate("table merge ranges overlap"));
                    }
                    covered[r][c] = true;
                }
            }
        }
    }
    if table.display().is_empty() {
        return Err(degenerate("table has no display geometry"));
    }
    for child in table.display() {
        super::super::validate_geometry(child)?;
    }
    Ok(())
}

pub(crate) fn validate_hatch(hatch: &HatchGeometry) -> CadResult<()> {
    // A hatch must have at least one loop with three finite vertices;
    // bulges and seeds are finite; the derived display is validated like
    // a compound. An empty display is legal only when every loop is
    // still drawn (the boundary loops are always part of it).
    let plane = hatch.plane();
    if !finite(plane.normal) || !plane.elevation.is_finite() {
        return Err(degenerate("hatch plane is non-finite"));
    }
    if hatch.loops().is_empty() {
        return Err(degenerate("hatch has no boundary loops"));
    }
    for loop_ in hatch.loops() {
        if loop_.points.len() < 3 {
            return Err(degenerate(
                "hatch boundary loop has fewer than three vertices",
            ));
        }
        if !loop_
            .points
            .iter()
            .all(|p| p[0].is_finite() && p[1].is_finite())
        {
            return Err(degenerate("hatch boundary loop has a non-finite point"));
        }
        if !loop_.bulges.iter().all(|b| b.is_finite()) {
            return Err(degenerate("hatch boundary loop has a non-finite bulge"));
        }
    }
    if !hatch
        .seeds()
        .iter()
        .all(|p| p[0].is_finite() && p[1].is_finite())
    {
        return Err(degenerate("hatch seed point is non-finite"));
    }
    for child in hatch.display() {
        super::super::validate_geometry(child)?;
    }
    Ok(())
}
