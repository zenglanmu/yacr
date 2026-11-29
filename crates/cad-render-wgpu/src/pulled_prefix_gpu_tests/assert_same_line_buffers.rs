#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn assert_same_line_buffers(renderer: &Renderer, expected: &[wgpu::Buffer], what: &str) {
    let now = base_line_buffers(renderer, expected.len());
    for (index, (retained, before)) in now.iter().zip(expected).enumerate() {
        assert!(
            retained == before,
            "{what}: retained base line segment {index} is a different wgpu::Buffer — the base geometry was re-uploaded instead of reused"
        );
    }
}
pub(crate) fn assert_same_mesh_buffers(
    renderer: &Renderer,
    expected: &[(wgpu::Buffer, wgpu::Buffer)],
    what: &str,
) {
    let now = base_mesh_buffers(renderer, expected.len());
    for (index, ((v_now, i_now), (v_before, i_before))) in now.iter().zip(expected).enumerate() {
        assert!(
            v_now == v_before,
            "{what}: retained base mesh segment {index} vertex buffer is a different wgpu::Buffer"
        );
        assert!(
            i_now == i_before,
            "{what}: retained base mesh segment {index} index buffer is a different wgpu::Buffer"
        );
    }
}
/// `true` when no buffer in `left` is handle-identical to any buffer in `right`.
pub(crate) fn all_distinct<T: PartialEq>(left: &[T], right: &[T]) -> bool {
    left.iter().all(|a| right.iter().all(|b| a != b))
}
