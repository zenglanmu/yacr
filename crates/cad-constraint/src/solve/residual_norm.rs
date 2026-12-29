pub(crate) fn residual_norm(
    state: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
) -> Result<f64, SolveError> {
    let rows = residuals(state, radii, constraints)?;
    if rows.is_empty() {
        return Ok(0.0);
    }
    let sum: f64 = rows.iter().map(|value| value * value).sum();
    Ok((sum / rows.len() as f64).sqrt())
}
