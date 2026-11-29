#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn weaker(a: SupportStatus, b: SupportStatus) -> SupportStatus {
    let rank = |s: &SupportStatus| match s {
        SupportStatus::Verified => 4,
        SupportStatus::Partial => 3,
        SupportStatus::Unverified => 2,
        SupportStatus::Unsupported => 1,
        SupportStatus::NotImplemented => 0,
    };
    match (rank(&a), rank(&b)) {
        (x, y) if x <= y => a,
        _ => b,
    }
}
pub(crate) fn entity_class_name(e: &EntityType) -> String {
    match e {
        EntityType::Line(_) => "AcDbLine",
        EntityType::Circle(_) => "AcDbCircle",
        EntityType::Arc(_) => "AcDbArc",
        EntityType::Ellipse(_) => "AcDbEllipse",
        EntityType::Point(_) => "AcDbPoint",
        EntityType::LwPolyline(_) => "AcDbPolyline",
        EntityType::Polyline2D(_) => "AcDb2dPolyline",
        EntityType::Polyline3D(_) => "AcDb3dPolyline",
        EntityType::Text(_) => "AcDbText",
        EntityType::MText(_) => "AcDbMText",
        EntityType::Spline(_) => "AcDbSpline",
        EntityType::Solid(s) => {
            // acadrust models SOLID and TRACE with one geometry struct and keeps
            // the class in `is_trace`. The two are different DXF entities (a
            // TRACE plots as a filled outline, a SOLID fills), so the class must
            // survive into the domain type key: collapsing both into
            // `AcDbTrace` made a re-saved SOLID come out as a polyface mesh.
            if s.is_trace {
                "AcDbTrace"
            } else {
                "AcDbSolid"
            }
        }
        EntityType::Face3D(_) => "AcDbFace",
        EntityType::Insert(_) => "AcDbBlockReference",
        EntityType::Solid3D(_) => "AcDb3dSolid",
        EntityType::Region(_) => "AcDbRegion",
        EntityType::Body(_) => "AcDbBody",
        EntityType::Surface(_) => "AcDbSurface",
        EntityType::Hatch(_) => "AcDbHatch",
        EntityType::Dimension(_) => "AcDbDimension",
        EntityType::Leader(_) => "AcDbLeader",
        EntityType::MultiLeader(_) => "AcDbMultiLeader",
        EntityType::Polyline(_) => "AcDbPolyline",
        EntityType::AttributeDefinition(_) => "AcDbAttributeDefinition",
        EntityType::AttributeEntity(_) => "AcDbAttribute",
        EntityType::Mesh(_) => "AcDbSubDMesh",
        EntityType::PolyfaceMesh(_) => "AcDbPolyFaceMesh",
        EntityType::PolygonMesh(_) => "AcDbPolygonMesh",
        EntityType::Wipeout(_) => "AcDbWipeout",
        EntityType::Helix(_) => "AcDbHelix",
        EntityType::Ray(_) => "AcDbRay",
        EntityType::XLine(_) => "AcDbXline",
        EntityType::Viewport(_) => "AcDbViewport",
        EntityType::Tolerance(_) => "AcDbFcf",
        EntityType::MLine(_) => "AcDbMline",
        EntityType::Shape(_) => "AcDbShape",
        EntityType::Table(_) => "AcDbTable",
        EntityType::RasterImage(_) => "AcDbRasterImage",
        EntityType::Ole2Frame(_) => "AcDbOle2Frame",
        EntityType::ViewBorder(_) => "AcDbViewBorder",
        EntityType::SectionSymbol(_) => "AcDbSectionSymbol",
        EntityType::Underlay(_) => "AcDbUnderlayReference",
        EntityType::Light(_) => "AcDbLight",
        EntityType::Unknown(u) => return u.dxf_name.clone(),
        EntityType::Extended(x) => return x.class_name().to_string(),
        other => {
            return format!("{other:?}")
                .split('(')
                .next()
                .unwrap_or("Unknown")
                .to_string()
        }
    }
    .to_string()
}
/// A DWG file starts with an `AC10xx` version signature.
pub(crate) fn looks_like_dwg(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && &bytes[0..2] == b"AC" && bytes[2..6].iter().all(|b| b.is_ascii_digit())
}
/// True for the model/paper space records rather than a user block.
///
/// DWG version differences use mixed case (`*Model_Space`) and upper case
/// (`*MODEL_SPACE`, `*PAPER_SPACE`); matching only one casing imports the model
/// space twice (audit: R14 files).
pub(crate) fn is_space_block_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper == "*MODEL_SPACE" || upper.starts_with("*PAPER_SPACE")
}
pub(crate) fn is_paper_space_name(name: &str) -> bool {
    name.to_ascii_uppercase().starts_with("*PAPER_SPACE")
}
pub(crate) trait HandleExt {
    fn null_or_value_zero(&self) -> bool;
}
impl HandleExt for acadrust::Handle {
    fn null_or_value_zero(&self) -> bool {
        self.value() == 0
    }
}
