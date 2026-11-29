#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Pick the entity at target pixel `(x, y)`.
    ///
    /// `(0, 0)` is the top-left of the render target, matching the readback and
    /// the image convention. The pick runs the id pass with the **most recent
    /// color frame's** projection, so it always agrees with what is on screen;
    /// before any frame has been rendered it returns `None` (there is no view to
    /// pick against).
    ///
    /// `None` means the pixel is the cleared background or an unknown key. A hit
    /// whose key resolves to several sources comes back with `source: None` and
    /// the candidate list filled in — ambiguous, never silently narrowed.
    pub fn pick_at(&mut self, x: u32, y: u32) -> Result<Option<PickHit>, RenderError> {
        if self.state.device_lost {
            return Err(RenderError::DeviceLost(
                self.state
                    .last_device_lost
                    .clone()
                    .unwrap_or_else(|| "device lost; rebuild required".into()),
            ));
        }
        let (Some(projection), Some(camera_position)) =
            (self.state.last_projection, self.state.last_camera_position)
        else {
            return Ok(None);
        };
        let camera_matrix = self.state.last_camera_matrix;
        let (width, height) = self.targets.target_size;
        if x >= width || y >= height {
            return Ok(None);
        }
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("renderer not initialized".into()))?
            .clone();
        self.ensure_pick_target(&device)?;
        self.render_id_pass(projection, camera_position, camera_matrix)?;

        let key = self.read_pick_key(x, y)?;
        if key == PICK_KEY_NONE {
            return Ok(None);
        }
        Ok(self.state.pick_table.resolve(key).map(|resolved| PickHit {
            entity_key: key,
            source: resolved.source,
            candidates: resolved.sources,
            // The id pass cannot see a primitive index, so a face is never
            // claimed here; CPU refinement owns sub-elements.
            sub_element: None,
            reason: resolved.reason.or(Some(PICK_REASON_SUB_ELEMENT)),
            key_collision: resolved.collision,
        }))
    }

    /// Copy the single id-target texel at `(x, y)` back and decode its key.
    fn read_pick_key(&self, x: u32, y: u32) -> Result<u32, RenderError> {
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("no GPU device initialized".into()))?;
        let queue = self
            .gpu
            .queue
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("no GPU queue initialized".into()))?;
        let texture = self
            .targets
            .pick_target
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("no id target".into()))?;
        // One texel, one row: `bytes_per_row` still has to be copy-aligned, so the
        // buffer is one padded row and only the first four bytes are read.
        let bytes_per_row = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cad-pick-readback"),
            size: u64::from(bytes_per_row),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-pick-readback-encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(1),
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));

        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(self.state.poll_timeout),
            })
            .map_err(|e| RenderError::Frame(format!("id readback poll failed: {e}")))?;
        let key = {
            let view = slice
                .get_mapped_range()
                .map_err(|e| RenderError::Frame(format!("id readback map failed: {e}")))?;
            match self.targets.id_format {
                IdTargetFormat::R32Uint => u32::from_le_bytes([view[0], view[1], view[2], view[3]]),
                // Four unorm8 channels, low byte in `r`. `round` recovers the
                // exact byte for every value the shader wrote.
                IdTargetFormat::PackedRgba8 => {
                    let channel = |byte: u8| -> u32 {
                        (f32::from(byte) / 255.0 * 255.0).round() as u32 & 0xFF
                    };
                    channel(view[0])
                        | (channel(view[1]) << 8)
                        | (channel(view[2]) << 16)
                        | (channel(view[3]) << 24)
                }
            }
        };
        buffer.unmap();
        Ok(key)
    }
}
/// Owns the id-target color state so a pipeline descriptor can borrow it.
///
/// `FragmentState` borrows its target list, so the list cannot be a temporary of
/// the helper call; this keeps the array alive next to the descriptor.
pub(crate) struct IdFragment<'a> {
    module: &'a wgpu::ShaderModule,
    targets: [Option<wgpu::ColorTargetState>; 1],
}
impl<'a> IdFragment<'a> {
    pub(crate) fn new(module: &'a wgpu::ShaderModule, format: IdTargetFormat) -> Self {
        IdFragment {
            module,
            targets: [Some(wgpu::ColorTargetState {
                format: format.texture_format(),
                // No blending: the id target holds raw keys, and every id draw
                // writes depth so the front-most fragment replaces the others.
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }
    }

    pub(crate) fn state(&self) -> wgpu::FragmentState<'_> {
        wgpu::FragmentState {
            module: self.module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &self.targets,
        }
    }
}
pub(crate) fn mesh_primitive(front_face: wgpu::FrontFace) -> wgpu::PrimitiveState {
    wgpu::PrimitiveState {
        topology: wgpu::PrimitiveTopology::TriangleList,
        strip_index_format: None,
        front_face,
        cull_mode: Some(wgpu::Face::Back),
        unclipped_depth: false,
        polygon_mode: wgpu::PolygonMode::Fill,
        conservative: false,
    }
}
pub(crate) fn mesh_depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}
