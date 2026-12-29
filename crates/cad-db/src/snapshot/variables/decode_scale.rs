/// Decode the header's copy of the active Scale row and prove it is the row the
/// Scale table already holds.
///
/// The table is the authority (`DrawingDatabase::annotation_scale` resolves
/// through it); a header copy that disagrees, or that names a row the table does
/// not contain, is a malformed document. Nothing is inserted here: a row that
/// only the header knows about would also break the adopted id counters.
pub(crate) fn decode_scale(
    value: &Value,
    parent: &str,
    db: &DrawingDatabase,
) -> Result<Scale, SnapshotError> {
    let context = format!("{parent}.scale");
    let mut reader = Reader::new(value, &context)?;
    let raw = reader
        .take("id")?
        .as_i64()
        .ok_or_else(|| reader.error("id: expected a JSON integer identifier"))?;
    let id = PersistentId::from_raw(raw)
        .filter(|id| id.kind() == IdKind::Scale)
        .map(|id| ScaleId::from_seq(id.seq()))
        .ok_or_else(|| reader.error(format!("id: {raw} is not a Scale identifier")))?;
    let name = reader.string("name")?;
    let paper_units = reader.f64("paper_units")?;
    let drawing_units = reader.f64("drawing_units")?;
    reader.finish()?;
    let scale = Scale {
        id,
        name,
        paper_units,
        drawing_units,
    };
    match db.scales.get(&scale.id) {
        Some(stored) if stored == &scale => Ok(scale),
        Some(stored) => Err(SnapshotError::invalid(format!(
            "{context}: header copy of scale {} disagrees with tables/scales.json: \
             header {scale:?}, table {stored:?}",
            scale.id.0
        ))),
        None => Err(SnapshotError::invalid(format!(
            "{context}: scale {} is not in tables/scales.json; the header copy has no row to \
             resolve against",
            scale.id.0
        ))),
    }
}

/// Component-wise comparison of two stored direction vectors within the same
/// orthonormal tolerance `WorkPlane::validate` uses.
fn vectors_close(a: Point3, b: Point3) -> bool {
    let close = |x: f64, y: f64| x.is_finite() && y.is_finite() && (x - y).abs() <= 1e-6;
    close(a.x, b.x) && close(a.y, b.y) && close(a.z, b.z)
}
