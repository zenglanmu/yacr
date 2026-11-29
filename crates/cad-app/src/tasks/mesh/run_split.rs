#![allow(unused_imports, unused_macros)]
use super::*;

/// Split the target by the union of the cutters into an outside and an inside
/// piece. Both pieces must be closed; an empty side is a named refusal.
pub(crate) fn run_split(
    plan: &MeshJobPlan,
    modeler: &dyn MeshModeler,
    stamp: &TaskStamp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    if plan.operands.len() < 2 {
        return Terminal::Failed(CadError::Invariant(
            "mesh.split_invalid_plan: a split needs a target and at least one cutter".into(),
        ));
    }
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    let Some(target) = plan.operands[0].mesh() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.split_invalid_plan: a frozen operand is no longer a mesh".into(),
        ));
    };
    // The cutters are one combined volume: union them first, so the inside piece
    // is `target ∩ (cutter ∪ …)` rather than `target ∩ cutter1 ∩ cutter2`.
    let mut cutters = plan.operands[1..].iter();
    let Some(first_cutter) = cutters.next() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.split_invalid_plan: a split needs a target and at least one cutter".into(),
        ));
    };
    let Some(mut union) = first_cutter.mesh() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.split_invalid_plan: a frozen operand is no longer a mesh".into(),
        ));
    };
    for cutter in cutters {
        if cancelled() {
            return Terminal::Failed(CadError::Cancelled);
        }
        let Some(mesh) = cutter.mesh() else {
            return Terminal::Failed(CadError::Invariant(
                "mesh.split_invalid_plan: a frozen operand is no longer a mesh".into(),
            ));
        };
        match boolean_product(
            modeler,
            MeshBooleanOp::Union,
            &union,
            &mesh,
            stamp,
            cancelled,
        ) {
            Ok((mesh, _)) => union = mesh,
            Err(error) => return Terminal::Failed(error),
        }
    }
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    let outside = match boolean_product(
        modeler,
        MeshBooleanOp::Subtract,
        &target,
        &union,
        stamp,
        cancelled,
    ) {
        Ok((mesh, _)) => mesh,
        Err(error) => return Terminal::Failed(error),
    };
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    let inside = match boolean_product(
        modeler,
        MeshBooleanOp::Intersect,
        &target,
        &union,
        stamp,
        cancelled,
    ) {
        Ok((mesh, _)) => mesh,
        Err(error) => return Terminal::Failed(error),
    };
    if inside.is_empty() {
        return Terminal::Failed(CadError::Unsupported(
            "splitsolid.no_intersection: the cutters do not intersect the target, so there is no              inside piece to split off"
                .into(),
        ));
    }
    if outside.is_empty() {
        return Terminal::Failed(CadError::Unsupported(
            "splitsolid.empty_piece: the cutters cover the whole target, so there is no outside              piece to keep"
                .into(),
        ));
    }
    finish_split(outside, inside, Vec::new())
}
/// Enforce the ADR-0061 product gate: the returned mesh must be closed.
pub(crate) fn finish_product(
    mesh: MeshData,
    repair: Option<MeshRepair>,
    diagnostics: Vec<Diagnostic>,
) -> Terminal {
    match closed_topology(&mesh) {
        Ok(topology) => Terminal::Product {
            mesh,
            topology,
            second: None,
            repair,
            diagnostics,
        },
        Err(error) => Terminal::Failed(error),
    }
}
/// The split product: an outside piece plus an inside piece, both closed.
pub(crate) fn finish_split(
    outside: MeshData,
    inside: MeshData,
    diagnostics: Vec<Diagnostic>,
) -> Terminal {
    let outside_topology = match closed_topology(&outside) {
        Ok(topology) => topology,
        Err(error) => return Terminal::Failed(error),
    };
    let inside_topology = match closed_topology(&inside) {
        Ok(topology) => topology,
        Err(error) => return Terminal::Failed(error),
    };
    Terminal::Product {
        mesh: outside,
        topology: outside_topology,
        second: Some(Box::new((inside, inside_topology))),
        repair: None,
        diagnostics,
    }
}
/// The closed-2-manifold gate every stored mesh product must pass.
pub(crate) fn closed_topology(mesh: &MeshData) -> Result<MeshTopologyReport, CadError> {
    let topology = cad_kernel_adapter::inspect_topology_welded(mesh);
    if topology.topology != MeshTopology::ClosedManifold {
        return Err(CadError::Unsupported(format!(
            "{}: the mesh job produced a {} mesh ({} boundary, {} non-manifold \
             edge(s)); a stored mesh product must be a closed 2-manifold",
            codes::MESH_NOT_CLOSED,
            topology.topology.as_str(),
            topology.boundary_edges,
            topology.non_manifold_edges
        )));
    }
    Ok(topology)
}
pub(crate) fn failure_message(diagnostics: &[Diagnostic]) -> String {
    diagnostics
        .first()
        .map(|diagnostic| diagnostic.message.clone())
        .unwrap_or_else(|| "the modeler produced no mesh".to_string())
}
