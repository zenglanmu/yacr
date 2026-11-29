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
/// A tightly packed RGBA8 image (`pixels.len() == width * height * 4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}
impl RgbaImage {
    /// The pixel at `(x, y)`, with `(0, 0)` at the top-left of the image.
    ///
    /// Out-of-bounds coordinates return transparent black rather than panicking.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }

    /// Number of pixels whose RGBA differs from `background` by more than
    /// `tolerance` on any channel.
    pub fn count_differing_from(&self, background: [u8; 4], tolerance: u8) -> usize {
        self.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| {
                (0..4).any(|channel| pixel[channel].abs_diff(background[channel]) > tolerance)
            })
            .count()
    }

    /// Number of distinct RGBA colors in the image.
    pub fn distinct_colors(&self) -> usize {
        self.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
            .collect::<HashSet<_>>()
            .len()
    }
}
/// Encode a tightly packed RGBA8 image as lossless PNG bytes.
///
/// The bytes are already the sRGB-encoded target values; this performs no
/// further color conversion, so readback → PNG → decode round-trips exactly.
/// `Err` is a human-readable message and never a panic.
pub fn encode_png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let expected = image.width as usize * image.height as usize * 4;
    if image.pixels.len() != expected {
        return Err(format!(
            "RGBA buffer has {} bytes but {}x{} needs {}",
            image.pixels.len(),
            image.width,
            image.height,
            expected
        ));
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG header encode failed: {e}"))?;
        writer
            .write_image_data(&image.pixels)
            .map_err(|e| format!("PNG pixel encode failed: {e}"))?;
    }
    Ok(out)
}
/// Row stride for `copy_texture_to_buffer`: `width * 4` rounded up to wgpu's
/// 256-byte `COPY_BYTES_PER_ROW_ALIGNMENT`.
pub(crate) fn aligned_bytes_per_row(width: u32) -> u32 {
    let row = width * 4;
    row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}
impl Renderer {
    /// Copy the current **presented** overlay target (`frame_texture`: the base
    /// copy plus the transient overlay) to a buffer and return a tightly packed
    /// RGBA8 image.
    ///
    /// Returns [`RenderError::NotInitialized`] when no frame has been rendered
    /// yet (the target texture only exists after the first `render`/`render_3d`).
    /// This is the one GPU→CPU readback permitted on the headless evidence path;
    /// it is never part of production composition.
    pub fn read_target_rgba(&self) -> Result<RgbaImage, RenderError> {
        let Some(device) = self.gpu.device.as_ref() else {
            return Err(RenderError::NotInitialized(
                "no GPU device initialized".into(),
            ));
        };
        let Some(queue) = self.gpu.queue.as_ref() else {
            return Err(RenderError::NotInitialized(
                "no GPU queue initialized".into(),
            ));
        };
        let Some(texture) = self.targets.overlay_target.as_ref() else {
            return Err(RenderError::NotInitialized(
                "no rendered frame to read back".into(),
            ));
        };

        let (width, height) = self.targets.target_size;
        let bytes_per_row = aligned_bytes_per_row(width);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cad-readback"),
            size: u64::from(bytes_per_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-readback-encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));

        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_result| {});
        // Block until the copy has completed and the mapping callback has run.
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|e| RenderError::Frame(format!("readback poll failed: {e}")))?;

        let pixels = {
            let view = slice
                .get_mapped_range()
                .map_err(|e| RenderError::Frame(format!("readback map failed: {e}")))?;
            let row_bytes = width as usize * 4;
            let mut pixels = vec![0u8; row_bytes * height as usize];
            for row in 0..height as usize {
                let src = row * bytes_per_row as usize;
                pixels[row * row_bytes..(row + 1) * row_bytes]
                    .copy_from_slice(&view[src..src + row_bytes]);
            }
            pixels
        };
        // Never leave the buffer mapped.
        buffer.unmap();

        Ok(RgbaImage {
            width,
            height,
            pixels,
        })
    }
}
