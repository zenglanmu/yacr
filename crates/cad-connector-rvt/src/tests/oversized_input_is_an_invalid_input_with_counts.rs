#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn oversized_input_is_an_invalid_input_with_counts() {
    let limits = ImportLimits {
        max_file_bytes: 8,
        ..ImportLimits::default()
    };
    let mut request = request(fixture("upstream-metadata-scaffold-2024-no-geometry.rvt"));
    request.limits = limits;
    let error = import_error(&request);
    match error {
        CadError::InvalidInput(message) => {
            assert!(message.contains("20480 bytes"), "{message}");
            assert!(message.contains("8 byte"), "{message}");
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

// ---- Status ceiling ------------------------------------------------------
#[test]
pub(crate) fn release_status_is_the_capability_ceiling() {
    assert_eq!(ceiling_for("verified"), SupportStatus::Verified);
    assert_eq!(ceiling_for("partial"), SupportStatus::Partial);
    assert_eq!(ceiling_for("experimental"), SupportStatus::Unverified);
    assert_eq!(ceiling_for("unknown"), SupportStatus::Unverified);
    assert_eq!(ceiling_for("unsupported"), SupportStatus::Unsupported);
    assert_eq!(ceiling_for("verified-ish"), SupportStatus::Unsupported);

    let mut capabilities = vec![EntityCapability {
        type_key: RVT_MESH_TYPE_KEY.into(),
        read: SupportStatus::Verified,
        semantic: SupportStatus::Partial,
        render: SupportStatus::Verified,
        pick: SupportStatus::Verified,
        measure: SupportStatus::Unsupported,
    }];
    apply_ceiling(&mut capabilities, SupportStatus::Partial);
    let capability = &capabilities[0];
    assert_eq!(capability.read, SupportStatus::Partial);
    assert_eq!(capability.semantic, SupportStatus::Partial);
    assert_eq!(capability.render, SupportStatus::Partial);
    assert_eq!(capability.pick, SupportStatus::Partial);
    assert_eq!(capability.measure, SupportStatus::Unsupported);

    apply_ceiling(&mut capabilities, SupportStatus::Unverified);
    assert_eq!(capabilities[0].read, SupportStatus::Unverified);
    assert_eq!(capabilities[0].render, SupportStatus::Unverified);
    assert_eq!(capabilities[0].pick, SupportStatus::Unverified);
    // Measure is never upgraded, even by an "experimental" ceiling.
    assert_eq!(capabilities[0].measure, SupportStatus::Unsupported);
}
#[test]
pub(crate) fn a_verified_ceiling_still_never_claims_measurability() {
    // The lane's only project fixture is a scaffold, so there is no successful
    // import to inspect. These are the two facts that make an empty success
    // impossible: the ceiling is applied row by row, and measure is fixed.
    let mut capabilities = vec![EntityCapability {
        type_key: RVT_MESH_TYPE_KEY.into(),
        read: SupportStatus::Verified,
        semantic: SupportStatus::Verified,
        render: SupportStatus::Verified,
        pick: SupportStatus::Verified,
        measure: SupportStatus::Verified,
    }];
    apply_ceiling(&mut capabilities, SupportStatus::Verified);
    assert_eq!(capabilities[0].read, SupportStatus::Verified);
    assert_eq!(capabilities[0].measure, SupportStatus::Unsupported);
}

// ---- Helpers -------------------------------------------------------------
/// Split a GLB into its JSON document and BIN chunk.
pub(crate) fn glb_parts(bytes: &[u8]) -> (Value, Vec<u8>) {
    assert!(bytes.starts_with(b"glTF"));
    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json_end = 20 + json_len;
    let json: Value = serde_json::from_slice(&bytes[20..json_end]).expect("fixture JSON");
    let bin_len = u32::from_le_bytes(bytes[json_end..json_end + 4].try_into().unwrap()) as usize;
    let bin_start = json_end + 8;
    (json, bytes[bin_start..bin_start + bin_len].to_vec())
}
pub(crate) fn rebuild_glb(json: &Value, bin: &[u8]) -> Vec<u8> {
    let mut json_bytes = serde_json::to_vec(json).unwrap();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    let mut bin_bytes = bin.to_vec();
    while !bin_bytes.len().is_multiple_of(4) {
        bin_bytes.push(0);
    }
    let total = 12 + 8 + json_bytes.len() + 8 + bin_bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bin_bytes);
    out
}
/// A CFB with a family-shaped `PartAtom` and no `ProjectInformation` stream.
///
/// The Atom XML is the shape `rvt`'s `PartAtom` parser reads:
/// `<A:part><A:title>Type</A:title>` per type plus parameter elements whose
/// text is the printed value and whose attributes are the parameter metadata.
/// It declares two named types, one unnamed type (which must be skipped, not
/// invented) and a category/taxonomy/OmniClass.
pub(crate) fn family_container() -> Vec<u8> {
    let atom = br#"<?xml version="1.0" encoding="utf-8"?>
<entry xmlns="http://www.w3.org/2005/Atom" xmlns:A="urn:schemas-autodesk-com:partatom">
  <title>synthetic family</title>
  <A:taxonomy><A:term>Synthetic</A:term><A:label>Test Family</A:label></A:taxonomy>
  <A:category scheme="Uniformat"><A:term>Doors</A:term></A:category>
  <A:category><A:term>23.40.20.14.17</A:term></A:category>
  <A:family>
    <A:part>
      <A:title>Type One</A:title>
      <A:Width displayName="Width (mm)" type="system" typeOfParameter="Length" units="mm">600.00</A:Width>
    </A:part>
    <A:part>
      <A:title>Type Two</A:title>
      <A:Width displayName="Width (mm)" type="system" typeOfParameter="Length" units="mm">900.00</A:Width>
      <A:Material displayName="Material" type="custom" typeOfParameter="Material">Steel</A:Material>
    </A:part>
    <A:part>
      <A:Height typeOfParameter="Length" units="mm">2400.00</A:Height>
    </A:part>
  </A:family>
</entry>"#;
    family_container_with_atom(atom)
}
/// A CFB carrying the given raw `PartAtom` bytes and no `ProjectInformation`.
pub(crate) fn family_container_with_atom(atom: &[u8]) -> Vec<u8> {
    cfb_with(&[
        ("BasicFileInfo", b""),
        ("Contents", b""),
        ("Formats/Latest", b""),
        ("Global/ContentDocuments", b""),
        ("Global/DocumentIncrementTable", b""),
        ("Global/ElemTable", b""),
        ("Global/History", b""),
        ("Global/Latest", b""),
        ("Global/PartitionTable", b""),
        ("PartAtom", atom),
        ("RevitPreview4.0", b""),
        ("TransmissionData", b""),
        ("Partitions/67", b""),
    ])
}
pub(crate) fn cfb_with(streams: &[(&str, &[u8])]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut compound = cfb::CompoundFile::create(&mut cursor).expect("create CFB");
        let mut created = std::collections::BTreeSet::new();
        for (name, _) in streams {
            let parts: Vec<&str> = name.split('/').collect();
            for depth in 1..parts.len() {
                let parent = format!("/{}", parts[..depth].join("/"));
                if created.insert(parent.clone()) {
                    compound.create_storage(&parent).expect("create storage");
                }
            }
        }
        for (name, data) in streams {
            let path = format!("/{name}");
            let mut stream = compound.create_stream(&path).expect("create stream");
            stream.write_all(data).expect("write stream");
        }
        compound.flush().expect("flush CFB");
    }
    cursor.into_inner()
}
