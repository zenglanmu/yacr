#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn two_writes_of_one_snapshot_are_byte_identical() {
    let snapshot = snapshot();
    let first = archive_bytes(&snapshot);
    let second = archive_bytes(&snapshot);
    assert_eq!(first, second);

    // …and the same holds through a load → save cycle, which is where a clock or
    // an insertion-ordered map would show up.
    let loaded = read_archive(&first).expect("read");
    let mut store = ZipDocumentStore::new();
    let mut source = MemorySource::new(first.clone());
    let loaded_via_store = store.read(&mut source).expect("read again");
    assert_eq!(loaded_via_store.snapshot, loaded.snapshot);
    assert_eq!(archive_bytes(&loaded.snapshot), first);
}
#[test]
pub(crate) fn a_budget_below_the_archive_size_aborts_the_sink() {
    let snapshot = snapshot();
    let reference = archive_bytes(&snapshot);
    let mut sink = MemorySink::new();
    let mut store = ZipDocumentStore::new().with_max_bytes(Some(32));
    let error = store
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("budget");
    assert_eq!(error.marker, markers::PERSISTENCE_TOO_LARGE, "{error}");
    assert!(sink.was_aborted());
    assert_eq!(sink.committed_bytes(), None);
    assert!(
        sink.buffered().is_empty(),
        "abort leaves no partial archive"
    );
    assert!(reference.len() as u64 > 32);

    // A budget above the archive size still succeeds: the cap is not a target.
    let mut sink = MemorySink::new();
    let mut store = ZipDocumentStore::new().with_max_bytes(Some(1 << 20));
    store
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect("within budget");
    assert!(!sink.was_aborted());
    assert!(sink.committed_bytes().is_some());
}
#[test]
pub(crate) fn the_manifest_pins_the_document_and_the_import_baseline() {
    let snapshot = snapshot();
    let mut store = ZipDocumentStore::new()
        .with_document_uuid(Some("8f0c1a9e-1d4a-4f9b-8f1e-6d3a1c2b3c4d".to_string()))
        .with_open_revision(Some(4))
        .with_saved_at(Some("2026-11-18T00:00:00Z".to_string()));
    let (bytes, _) = write_snapshot(&mut store, &snapshot);
    let (_, manifest) = explode(&bytes);
    assert_eq!(
        manifest["document_uuid"],
        "8f0c1a9e-1d4a-4f9b-8f1e-6d3a1c2b3c4d"
    );
    assert_eq!(manifest["open_revision"], Value::from(4));
    assert_eq!(manifest["saved_revision"], Value::from(12));
    assert_eq!(manifest["saved_at"], "2026-11-18T00:00:00Z");
    assert_eq!(
        manifest["format"]["read"],
        Value::from(2),
        "this build reads only v2 zstd-frame archives"
    );
    assert_eq!(manifest["format"]["write"], Value::from(2));
    assert_eq!(
        manifest["format"]["minor"],
        Value::from(4),
        "a document that packs nothing stays a minor-4 archive (ADR-0040 D12)"
    );
    assert_eq!(
        cad_domain::ymodel::FORMAT_MINOR,
        132,
        "ADR-0043: P1 expressions/configurations moved the tier to 9, P2 features to 10 and \
         P3 relations to 11; ADR-0030 D7 vendor semantics moved it to 12; ADR-0053 D2 \
         application_domain moved it to 13; ADR-0055 block attributes moved it to 14; \
         Text.mirrored (15) and GROUP (17) followed while 16 stayed unused; persisted \
        named views moved the top tier to 18; document materials to 19; scenes to 20; soften to 21; display settings to 22; scene visible-tag snapshots to 23; scene Shadows/Fog snapshots to 24; per-face material paints to 25; construction guides to 26; guide point markers to 27; scene soften snapshots to 28; soften-clear lists to 29; guide styling to 30; scene hidden snapshots to 31; section planes to 32; persisted 2D constraints to 33; axis/coordinate dimensions to 34; end-point coordinates to 35; POINT coordinates to 36; assembly mates to 37; applied feature history to 38; editable drawing BOM to 39; the BOM column template to 40; extra BOM columns to 41; the rollback marker to 42; the BOM roll-up to 43; weldment members to 44; weldment end caps to 45; weldment gussets to 46; weld beads to 47; weldment profiles to 48; the weldment cut list to 49; derived BOM columns to 50; weldment end trims to 51; multi-target rollback markers to 52; weld symbols to 53; named BOM templates to 54; material textures to 55; cast shadows to 56; the kernel-record sidecar to 57; imported source views to 58; derived source-view cameras to 59; a named-view/scene plan range to 60; named-view hidden snapshots to 61; point clouds to 62; layout viewport frames to 63; HATCH associations to 64; table cell format/state to 65; stored plot device/style names to 66; layout viewport on/off and the drawing-header MAXACTVP to 67; attribute text backwards/upside-down generation flags to 68; table style direction and row-level data format to 69; extended MLEADERSTYLE fields to 70; DimStyle Batch A1 stored-only fields to 71; dynamic text field hosts to 72; DimStyle Batch A2 stored-only fields to 73; multi-line attribute definitions/values to 74; DimStyle Batch A3 stored-only fields to 75; Layer Settings to 76; mate alignment and lock rotation to 77; the concentric mate kind to 78; the tangent mate kind to 79; drawing revision rows to 80; construction geometry to 81; configuration descriptions to 82; the symmetric mate kind to 83; the revision date/approved details to 84; the applied feature `symmetric` flag to 85; the 2D constraint `tangent` kind to 86; the 2D constraint `midpoint`/`symmetric` kinds to 87; the 2D constraint `fix` kind to 88; the 2D constraint `pierce` kind to 89; the 2D constraint `tangent` stored side to 90; the 2D constraint `pierce` on an ELLIPSE kind to 91; the 2D constraint `symmetric` over two LINEs and an axis LINE to 92; the 2D constraint `symmetric` over two CIRCLE/ARC entities and an axis LINE to 93; the 2D constraint `tangent` on an ELLIPSE to 94; the 2D constraint `midpoint` on an ARC to 95; the 2D constraint `pierce` on an ARC (sweep clamped) to 96; the 2D constraint `pierce` on an ELLIPSE (sweep clamped) to 97; the applied feature-history shell `opening` face to 98; persisted DRAWVIEW rotation records to 99; the applied feature-history loft `loft_closed` flag to 100; the applied feature-history sweep `sweep_twist`/`sweep_twist_law` settings to 101; rebar cover settings to 102; project phase settings to 103; area color scheme settings to 104; project worksets settings to 105; view templates to 106; design options to 107; view filters to 108; global parameters to 109; view-filter parameter conditions to 110; keynote library to 111; view-template detail levels to 112; view-template active filters to 113; project information to 114; table row text angle and border linetype to 115; attribute single-line value to 116; georeference to 117; current plot style header block to 118; read-only dynamic-block parameter list to 119; field rows hosted by a TABLE cell or INSERT attribute value to 120; arc-length / jogged large-radius dimension kinds to 121; per-INSERT read-only dynamic-block parameters to 122; the per-dimension text-format snapshot (style.text_format) to 123; bounded associative-dimension records (`cad:Dimension.assoc`) to 124; nested child fields of a field row (`children`) to 125; the dimension text-format layout keys (`tolerance_vertical`/`fraction_format` for DIMTOLJ/DIMFRAC) to 126; dimension jog/break decoration records (`jog`/`breaks` on a `cad:Dimension`) to 127; persisted model-document source-view records (`tables/drawing-view-records.json`) to 128; model-document detail/section view records (`VIEWDETAIL`/`VIEWSECTION` `kind`/`detail`/`section` keys) to 129; resolved field object references (`object_refs` on a `tables/fields.json` field object) to 130; associative DIMBREAK gap sources (`sources` on a `cad:Dimension` `breaks` row) to 131; retained XLINE/RAY construct-line records (`construct` on a `cad:Element` payload) to 132"
    );

    let loaded = read_archive(&bytes).expect("read");
    assert_eq!(loaded.manifest.open_revision, Revision(4));
    assert_eq!(
        loaded.manifest.document_uuid,
        "8f0c1a9e-1d4a-4f9b-8f1e-6d3a1c2b3c4d"
    );

    // Without a pinned baseline the store refuses to claim one (never the
    // snapshot's own revision: that is the L0 passthrough bug).
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    let (_, manifest) = explode(&bytes);
    assert_eq!(manifest["open_revision"], Value::from(u64::MAX));
    assert_ne!(manifest["open_revision"], manifest["saved_revision"]);
}
#[test]
pub(crate) fn every_modelled_entry_is_in_the_manifest_and_the_shard_map_agrees() {
    let snapshot = snapshot();
    let bytes = archive_bytes(&snapshot);
    let (entries, manifest) = explode(&bytes);
    let paths: Vec<&str> = manifest["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|record| record["path"].as_str().expect("path"))
        .collect();
    for (name, _) in &entries {
        assert!(paths.contains(&name.as_str()), "{name} is not listed");
    }
    for expected in [
        DOCUMENT_ENTRY,
        CLASSES_ENTRY,
        MODELS_ENTRY,
        "tables/layers.json",
        "tables/styles.json",
        "tables/blocks.json",
    ] {
        assert!(paths.contains(&expected), "{expected} is missing");
    }
    // `entries` is sorted by path, and no hash is missing.
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted);
    for record in manifest["entries"].as_array().expect("entries") {
        assert_eq!(
            record["sha256"].as_str().map(str::len),
            Some(64),
            "a modelled entry records the logical digest: {record}"
        );
        assert_eq!(
            record["sha256_c"].as_str().map(str::len),
            Some(64),
            "a modelled entry records the stored-payload digest: {record}"
        );
        assert_eq!(
            record["codec"],
            Value::String("zstd".to_string()),
            "every entry of this snapshot is a modelled JSON entry: {record}"
        );
    }

    let model_space = ModelKey::ModelSpace.persistent().raw().to_string();
    let paper = ModelKey::Paper(LayoutId(1)).persistent().raw().to_string();
    assert_eq!(
        manifest["shard_map"][model_space.as_str()],
        serde_json::json!(["elements/".to_string() + &model_space + "-0.json"])
    );
    assert_eq!(
        manifest["shard_map"][paper.as_str()],
        serde_json::json!(["elements/".to_string() + &paper + "-0.json"])
    );
}
#[test]
pub(crate) fn elements_are_sorted_by_id_and_a_duplicate_is_refused() {
    let mut snapshot = snapshot();
    snapshot.shards[0].elements.reverse();
    let bytes = archive_bytes(&snapshot);
    let loaded = read_archive(&bytes).expect("read");
    let ids: Vec<u128> = loaded.snapshot.shards[0]
        .elements
        .iter()
        .map(|element| element.id.0)
        .collect();
    assert_eq!(ids, [1, 2], "the entry is written in id order");

    // A payload whose id repeats inside one shard is an invalid document.
    let (entries, manifest) = explode(&bytes);
    let shard_path = format!(
        "elements/{}-0.json",
        ModelKey::ModelSpace.persistent().raw()
    );
    let shard = entries
        .iter()
        .find(|(name, _)| *name == shard_path)
        .expect("shard");
    let mut rows: Value = serde_json::from_slice(&shard.1).expect("rows");
    let first = rows[0].clone();
    rows.as_array_mut().expect("array").push(first);
    let entries: Vec<(String, Vec<u8>)> = entries
        .into_iter()
        .map(|(name, body)| {
            if name == shard_path {
                (name, serde_json::to_vec(&rows).expect("encode"))
            } else {
                (name, body)
            }
        })
        .collect();
    // The manifest record would no longer describe the re-framed payload, so
    // rebuild it for this entry only: the duplicate must be caught by the
    // decoder, not by a stale hash.
    let mut manifest = manifest;
    let body = serde_json::to_vec(&rows).expect("encode");
    let record = v2_record(&shard_path, "zstd", &frame(&body), Some(&body));
    for entry in manifest["entries"].as_array_mut().expect("entries") {
        if entry["path"] == shard_path.as_str() {
            *entry = record.clone();
        }
    }
    let duplicate = assemble(&entries, &manifest);
    let error = read_archive(&duplicate).expect_err("duplicate id");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
#[test]
pub(crate) fn a_shard_map_that_disagrees_with_the_entries_is_refused() {
    let bytes = archive_bytes(&snapshot());
    let archive = patch_manifest(&bytes, |manifest| {
        manifest["shard_map"] = serde_json::json!({});
    });
    let error = read_archive(&archive).expect_err("shard_map mismatch");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
#[test]
pub(crate) fn an_archive_without_a_manifest_is_refused() {
    let (entries, _) = explode(&archive_bytes(&snapshot()));
    let entries: Vec<(String, Vec<u8>, CompressionMethod)> = entries
        .into_iter()
        .map(|(name, body)| (name, body, CompressionMethod::Deflated))
        .collect();
    // No manifest at all: the entries alone are not an archive.
    let bytes = write_entries_without_manifest(&entries);
    let error = read_archive(&bytes).expect_err("no manifest");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");

    // And bytes that are not a zip at all are the same failure, not a panic.
    let error = read_archive(b"definitely not a zip").expect_err("not a zip");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
#[test]
pub(crate) fn a_listed_entry_this_build_does_not_model_is_refused_not_dropped() {
    let base = archive_bytes(&snapshot());
    // Listed, non-foreign, and unknown to this build: a newer writer's entry.
    let (mut entries, mut manifest) = explode(&base);
    let body = b"{}".to_vec();
    entries.push(("raw/source-99.bin".to_string(), body.clone()));
    // A complete, non-foreign v2 record: the refusal must be "this build does
    // not model the path", not a hash or version error.
    manifest["entries"]
        .as_array_mut()
        .expect("entries")
        .push(v2_record("raw/source-99.bin", "raw", &body, Some(&body)));
    let archive = assemble(&entries, &manifest);
    let error = read_archive(&archive).expect_err("unmodelled entry");
    assert_eq!(error.marker, markers::UNSUPPORTED_MINOR, "{error}");
}
#[test]
pub(crate) fn a_foreign_entry_cannot_overwrite_a_live_one() {
    let snapshot = snapshot();
    // The previous archive claims `tables/layers.json` is foreign; the save writes
    // it from the snapshot, and the collision must fail instead of losing either.
    let base = archive_bytes(&snapshot);
    let previous = patch_manifest(&base, |manifest| {
        for record in manifest["entries"].as_array_mut().expect("entries") {
            if record["path"] == table_entry(TableKind::Layers) {
                record["foreign"] = Value::Bool(true);
            }
        }
    });
    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let mut sink = MemorySink::new();
    let error = store
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("collision");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    assert!(sink.committed_bytes().is_none());
}
#[test]
pub(crate) fn a_previous_archive_that_cannot_be_read_fails_the_save() {
    let snapshot = snapshot();
    let mut store = ZipDocumentStore::new().with_previous(Some(b"truncated".to_vec()));
    let mut sink = MemorySink::new();
    let error = store
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("unreadable previous");
    assert_eq!(error.marker, markers::FOREIGN_ENTRIES_UNREADABLE, "{error}");
    assert!(sink.committed_bytes().is_none());
}
#[test]
pub(crate) fn deleting_a_table_or_shard_from_the_snapshot_drops_its_entry() {
    let full = snapshot();
    let bytes = archive_bytes(&full);
    let mut smaller = full.clone();
    smaller.tables.rows.remove(&TableKind::Blocks);
    smaller.shards.pop();
    let second = archive_bytes(&smaller);
    let (entries, manifest) = explode(&second);
    let paths: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert!(!paths.contains(&"tables/blocks.json"));
    let paper = ModelKey::Paper(LayoutId(1)).persistent().raw().to_string();
    assert!(!paths.contains(&format!("elements/{paper}-0.json").as_str()));
    // No stale shard_map row survives the deletion either.
    assert_eq!(manifest["shard_map"].as_object().expect("map").len(), 1);
    assert!(read_archive(&bytes).is_ok());
}
#[test]
pub(crate) fn host_metadata_tables_round_trip_as_opaque_rows() {
    // ADR-0037 D11/D14: import provenance and compatibility reports live in
    // `tables/sources.json` / `tables/compat.json`. The store never interprets
    // them, so a decoded `Value` is the contract (the bytes may be re-encoded).
    let mut full = snapshot();
    let compat = serde_json::json!({
        "connector": "dxf",
        "direction": "import",
        "level": "L1",
        "counts": null,
        "completeness": {"kind": "partial", "reasons": ["spline flags dropped"]},
        "capabilities": [{
            "type_key": "AcDbSpline",
            "read": "verified",
            "semantic": "partial",
            "render": "verified",
            "pick": "verified",
            "measure": "unsupported",
        }],
        "entries": [{
            "object": 7,
            "type_key": null,
            "status": "unverified",
            "code": "import.spline.flags_dropped",
            "message": "flags dropped",
        }],
    });
    let source = serde_json::json!({
        "source_id": "0123456789abcdef",
        "identifier": "plan.dxf",
        "kind": "drawing",
        "checksum": "0123456789abcdef",
        "retained": false,
        "connector": "dxf",
        "open_revision": null,
    });
    full.tables.set(TableKind::Compat, vec![compat.clone()]);
    full.tables.set(TableKind::Sources, vec![source.clone()]);

    let bytes = archive_bytes(&full);
    let (entries, _) = explode(&bytes);
    for path in ["tables/compat.json", "tables/sources.json"] {
        assert!(
            entries.iter().any(|(name, _)| name == path),
            "{path} must be a live entry"
        );
    }

    let loaded = read_archive(&bytes).expect("read");
    assert_eq!(
        loaded.snapshot.tables.get(TableKind::Compat),
        Some(&[compat][..])
    );
    assert_eq!(
        loaded.snapshot.tables.get(TableKind::Sources),
        Some(&[source][..])
    );
    // A second write of the decoded snapshot produces the same table rows.
    let again = read_archive(&archive_bytes(&loaded.snapshot)).expect("re-read");
    assert_eq!(
        again.snapshot.tables.get(TableKind::Compat),
        loaded.snapshot.tables.get(TableKind::Compat)
    );
    assert_eq!(
        again.snapshot.tables.get(TableKind::Sources),
        loaded.snapshot.tables.get(TableKind::Sources)
    );
}
