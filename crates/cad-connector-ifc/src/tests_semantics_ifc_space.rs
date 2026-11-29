#![allow(unused_imports, unused_macros)]
use super::*;

/// One `IfcSpace` with a single tessellated triangle: a spatial element is an
/// ordinary drawable product, not a storey, and its category is its own class.
pub(crate) const IFC_SPACE: &str = r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('synthetic-space.ifc','2026-11-21T00:00:00',('yacr'),('yacr'),'yacr synthetic fixture','yacr','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('2O2Fr$t4X7Zf8NOew3FLSA',$,'Space project',$,$,$,$,(#2),#9);
#2=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#3,$);
#3=IFCAXIS2PLACEMENT3D(#4,#5,#6);
#4=IFCCARTESIANPOINT((0.,0.,0.));
#5=IFCDIRECTION((0.,0.,1.));
#6=IFCDIRECTION((1.,0.,0.));
#7=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#8=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);
#9=IFCUNITASSIGNMENT((#7,#8));
#10=IFCCARTESIANPOINTLIST3D(((0.,0.,0.),(1.,0.,0.),(0.,1.,0.)),$);
#11=IFCTRIANGULATEDFACESET(#10,$,.T.,((1,2,3)),$);
#12=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#11));
#13=IFCPRODUCTDEFINITIONSHAPE($,$,(#12));
#14=IFCLOCALPLACEMENT($,#15);
#15=IFCAXIS2PLACEMENT3D(#4,$,$);
#16=IFCSPACE('2O2Fr$t4X7Zf8NOew3FLSB',$,'Room',$,$,#14,#13,$,.ELEMENT.,.INTERNAL.,$);
ENDSEC;
END-ISO-10303-21;
"#;
#[test]
pub(crate) fn an_ifc_space_is_an_ordinary_element_with_its_category() {
    let drawing = import_bytes(IFC_SPACE.as_bytes().to_vec());
    assert_eq!(drawing.database.entity_count(), 1);
    let bim = drawing
        .database
        .bim_elements()
        .values()
        .next()
        .expect("the space has a BIM block");
    assert_eq!(bim.category.as_deref(), Some("IfcSpace"));
    assert_eq!(bim.source.id.as_deref(), Some("2O2Fr$t4X7Zf8NOew3FLSB"));
    assert_eq!(bim.name.as_deref(), Some("Room"));
    assert_eq!(
        bim.source.native_id, None,
        "IfcSpace is not an IfcElement, so attribute 7 is LongName, not Tag"
    );
    assert!(bim.level.is_none());
    assert!(bim.element_type.is_none());
    assert!(bim.material.is_none());
    assert!(bim.psets.is_empty());
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn import_without_bim_relations_stays_unchanged() {
    // The pre-ADR fixtures declare no spatial/type/material/property relations.
    // They gain the product's own source/category/name and nothing else, and
    // their existing completeness verdict is untouched.
    for name in [
        "synthetic-wall-opening.ifc",
        "synthetic-two-walls-ifc2x3.ifc",
    ] {
        let drawing = import_fixture(name);
        assert!(
            drawing.database.bim_definitions().is_empty(),
            "{name} declares no shared BIM definition"
        );
        assert!(!drawing.database.bim_elements().is_empty());
        for bim in drawing.database.bim_elements().values() {
            assert!(bim.level.is_none(), "{name}");
            assert!(bim.element_type.is_none(), "{name}");
            assert!(bim.material.is_none(), "{name}");
            assert!(bim.psets.is_empty(), "{name}");
            assert_eq!(bim.evidence, BimEvidence::Declared, "{name}");
        }
        assert!(
            !diagnostic_codes(&drawing)
                .iter()
                .any(|code| code.starts_with("import.ifc.bim.")),
            "{name} must not gain a BIM diagnostic: {:?}",
            drawing.report.diagnostics
        );
    }

    let clean = import_fixture("synthetic-wall.ifc");
    assert_eq!(
        clean.report.completeness,
        Completeness::Complete,
        "a geometry-only wall stays Complete: diagnostics: {:?}",
        clean.report.diagnostics
    );
}
