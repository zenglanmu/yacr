
#[test]
pub(crate) fn runtime_reload_xref_override_switches_members_between_by_layer_and_explicit() {
    let mut layer_rows = Vec::new();
    for enabled in [false, true] {
        let outcome = plan_reload(enabled);
        assert_merged_members(&outcome, enabled);
        let target = outcome
            .target_block_rows
            .first()
            .expect("target block updated");
        assert_eq!(target.0, BlockId(1));
        assert!(
            target.2.definition.entities.len() >= 3,
            "target members kept"
        );
        assert!(outcome.block_rows.iter().any(|(_, _, row)| {
            row.metadata
                .as_ref()
                .is_some_and(|metadata| metadata.name == "SITE$0$NEST")
        }));
        layer_rows.push(
            outcome
                .new_layers
                .iter()
                .map(|row| (row.layer.name.clone(), row.attributes.clone()))
                .collect::<Vec<_>>(),
        );
        layer_rows.last_mut().unwrap().sort_by(|a, b| a.0.cmp(&b.0));
    }
    assert_eq!(
        layer_rows[0], layer_rows[1],
        "xref layer rows are independent of XREFOVERRIDE"
    );
}

#[test]
pub(crate) fn runtime_attach_xref_override_switches_members_between_by_layer_and_explicit() {
    let mut layer_rows = Vec::new();
    for enabled in [false, true] {
        let outcome = plan_attach(enabled);
        assert_merged_members(&outcome, enabled);
        // The new target xref block owns the merged members, including the
        // nested xref member in its own namespaced block.
        let target = outcome
            .block_rows
            .iter()
            .find(|(_, before, row)| {
                before.is_none()
                    && row
                        .metadata
                        .as_ref()
                        .is_some_and(|metadata| metadata.name == "SITE")
            })
            .expect("new target block row");
        assert!(target.2.definition.entities.len() >= 3);
        assert!(outcome.xref_rows.iter().any(|(name, before, row)| {
            name.as_str() == "SITE"
                && before.is_none()
                && row.block == Some(target.0)
                && row.status == ExternalReferenceStatus::Loaded
        }));
        // The host placement INSERT is not an imported member and keeps the
        // default ByLayer attributes.
        let placement = outcome
            .entity_rows
            .iter()
            .find(|candidate| {
                candidate.space == SpaceId::Model
                    && matches!(&candidate.geometry, SemanticGeometry::Insert { .. })
            })
            .expect("placement INSERT");
        assert_eq!(placement.space, SpaceId::Model);
        assert_eq!(placement.layer, LayerId(0));
        assert_eq!(
            outcome_attributes(&outcome, placement.id),
            EntityRenderAttributes::default()
        );
        layer_rows.push(
            outcome
                .new_layers
                .iter()
                .map(|row| (row.layer.name.clone(), row.attributes.clone()))
                .collect::<Vec<_>>(),
        );
        layer_rows.last_mut().unwrap().sort_by(|a, b| a.0.cmp(&b.0));
    }
    assert_eq!(
        layer_rows[0], layer_rows[1],
        "xref layer rows are independent of XREFOVERRIDE"
    );
}
