#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_annotative_override(
    value: Value,
    path: String,
) -> Result<AnnotativeScaleOverride, SnapshotError> {
    let mut reader = Reader::new(&value, path)?;
    let scale = reader.string("scale")?;
    let placement_value = reader.take("placement")?;
    let placement = {
        let mut placement_reader = reader.child(&placement_value, "placement")?;
        let placement = AnnotativePlacement {
            position: placement_reader.point3("position")?,
            rotation: placement_reader.f64("rotation")?,
            height: placement_reader.opt_f64("height")?,
        };
        placement_reader.finish()?;
        placement
    };
    reader.finish()?;
    Ok(AnnotativeScaleOverride { scale, placement })
}
