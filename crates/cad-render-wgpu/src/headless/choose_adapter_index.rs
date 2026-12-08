#![allow(unused_imports, unused_macros)]
use super::*;

/// Deterministic adapter choice shared by the headless device path and its
/// unit tests.
///
/// Restricts to the highest-priority backend that has at least one adapter
/// (`backend_priority`), then applies the [`GpuSelection`] preference inside
/// that backend. `Auto` and `HighPerformance` both prefer a discrete GPU
/// (dual-GPU default); `LowPower` prefers an integrated one. A requested kind
/// that does not exist falls back to the first adapter of that backend, never
/// to a different backend.
pub(crate) fn choose_adapter_index(
    infos: &[AdapterInfo],
    backend_priority: &[wgpu::Backend],
    gpu: GpuSelection,
) -> Option<usize> {
    for backend in backend_priority {
        let backend_name = backend.to_str();
        let indices: Vec<usize> = infos
            .iter()
            .enumerate()
            .filter(|(_, info)| info.backend == backend_name)
            .map(|(index, _)| index)
            .collect();
        if indices.is_empty() {
            continue;
        }
        let first = indices[0];
        return Some(match gpu {
            GpuSelection::Auto | GpuSelection::HighPerformance => indices
                .iter()
                .copied()
                .find(|&i| infos[i].device_type == "discrete_gpu")
                .unwrap_or(first),
            GpuSelection::LowPower => indices
                .iter()
                .copied()
                .find(|&i| infos[i].device_type == "integrated_gpu")
                .unwrap_or(first),
        });
    }
    None
}
