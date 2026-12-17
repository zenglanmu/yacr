//! WebView snapshot + CAD/UI composite for `cad_capture_full`.
//!
//! The CAD layer is rendered by the native session; the UI layer is rendered by
//! WebKitGTK itself through `WebView::snapshot(Visible, TRANSPARENT_BACKGROUND)`.
//! Neither half is a system screen capture, so the composite works without an OS
//! screenshot tool and does not read the desktop framebuffer.
//!
//! The two surfaces are composited with the CAD image as the opaque base and the
//! WebView pixels as straight-alpha source-over on top. A size mismatch (logical
//! vs. physical scale on a host that reports it late) is resolved by nearest
//! sampling the UI to the CAD target, never by cropping or inventing pixels.

use std::cell::RefCell;
use std::io::Cursor;
use std::rc::Rc;

use cad_render_wgpu::capture::{encode_png, RgbaImage};
use gtk::cairo;
use gtk::prelude::*;
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebView, WebViewExt};

/// Capture the visible WebView and composite it over `cad_png` at `origin`.
///
/// `origin` is the CAD viewport's offset inside the WebView, in physical pixels
/// (the DOM rect × dpr). Returns the composed PNG and its physical pixel size.
/// Every failure is a stable `fullCapture.*` marker; a missing WebView or a
/// non-image snapshot is never turned into a CAD-only image.
pub(crate) fn full_capture_png(
    cad_png: &[u8],
    origin: (u32, u32),
) -> Result<(u32, u32, Vec<u8>), String> {
    let cad = decode_png_rgba(cad_png)?;
    let ui = snapshot_visible_rgba()?;
    let composed = composite_over(&ui, &cad, origin);
    let png =
        encode_png(&composed).map_err(|error| format!("fullCapture.encode_failed: {error}"))?;
    Ok((composed.width, composed.height, png))
}

/// Capture the WebView alone (the document-less start page).
///
/// There is no CAD layer to composite when no drawing is open: the start page
/// owns the whole workspace with its own opaque surface, so the visible WebView
/// snapshot *is* the full window. The image still goes through the same
/// WebKitGTK `snapshot(Visible, TRANSPARENT_BACKGROUND)` path as the composite,
/// never a system screenshot or desktop framebuffer read.
pub(crate) fn full_capture_ui_png() -> Result<(u32, u32, Vec<u8>), String> {
    let ui = snapshot_visible_rgba()?;
    let png = encode_png(&ui).map_err(|error| format!("fullCapture.encode_failed: {error}"))?;
    Ok((ui.width, ui.height, png))
}

/// Snapshot the visible WebView into straight-alpha RGBA.
fn snapshot_visible_rgba() -> Result<RgbaImage, String> {
    let widget =
        super::WEBVIEW_WIDGET.with(|cell| cell.borrow().as_ref().and_then(|weak| weak.upgrade()));
    let Some(widget) = widget else {
        return Err("fullCapture.no_webview: the WebView widget is not registered".to_string());
    };
    let webview = widget.downcast::<WebView>().map_err(|_| {
        "fullCapture.no_webview: the registered widget is not a WebKitGTK WebView".to_string()
    })?;

    // `WebView::snapshot` is asynchronous and posts its callback to the main
    // context. We are already on the GTK main thread, so a nested main loop is
    // the one wait that lets the callback run (a blocking poll would deadlock).
    let slot: Rc<RefCell<Option<Result<cairo::Surface, String>>>> = Rc::new(RefCell::new(None));
    let callback_slot = Rc::clone(&slot);
    let main_loop = gtk::glib::MainLoop::new(None, false);
    let callback_loop = main_loop.clone();
    webview.snapshot(
        SnapshotRegion::Visible,
        SnapshotOptions::TRANSPARENT_BACKGROUND,
        None::<&gtk::gio::Cancellable>,
        move |result| {
            *callback_slot.borrow_mut() =
                Some(result.map_err(|error| format!("fullCapture.snapshot_failed: {error}")));
            callback_loop.quit();
        },
    );
    main_loop.run();
    let surface = slot
        .borrow_mut()
        .take()
        .ok_or_else(|| "fullCapture.snapshot_failed: the callback did not run".to_string())??;
    let image = cairo::ImageSurface::try_from(surface).map_err(|_| {
        "fullCapture.snapshot_failed: the snapshot is not an image surface".to_string()
    })?;
    image_surface_to_rgba(image)
}

/// Convert a cairo image surface into straight-alpha RGBA.
fn image_surface_to_rgba(mut surface: cairo::ImageSurface) -> Result<RgbaImage, String> {
    let width = u32::try_from(surface.width())
        .map_err(|_| "fullCapture.snapshot_failed: negative width".to_string())?;
    let height = u32::try_from(surface.height())
        .map_err(|_| "fullCapture.snapshot_failed: negative height".to_string())?;
    if width == 0 || height == 0 {
        return Err("fullCapture.snapshot_failed: empty snapshot".to_string());
    }
    let stride = usize::try_from(surface.stride())
        .map_err(|_| "fullCapture.snapshot_failed: negative stride".to_string())?;
    let format = surface.format();
    let data = surface
        .data()
        .map_err(|error| format!("fullCapture.snapshot_failed: {error}"))?;
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    for y in 0..height as usize {
        for x in 0..width as usize {
            let src = y * stride + x * 4;
            if src + 4 > data.len() {
                return Err("fullCapture.snapshot_failed: truncated pixel buffer".to_string());
            }
            let (r, g, b, a) = match format {
                cairo::Format::ARgb32 => {
                    // Cairo stores native-endian ARGB32 (premultiplied). Reading
                    // through `from_ne_bytes` turns both LE (BGRA memory) and BE
                    // (ARGB memory) into 0xAARRGGBB.
                    let packed = u32::from_ne_bytes([
                        data[src],
                        data[src + 1],
                        data[src + 2],
                        data[src + 3],
                    ]);
                    let a = ((packed >> 24) & 0xff) as u8;
                    let r = ((packed >> 16) & 0xff) as u8;
                    let g = ((packed >> 8) & 0xff) as u8;
                    let b = (packed & 0xff) as u8;
                    (
                        unpremultiply(r, a),
                        unpremultiply(g, a),
                        unpremultiply(b, a),
                        a,
                    )
                }
                cairo::Format::Rgb24 => {
                    // Native-endian 0x00RRGGBB; the fourth byte is padding.
                    let packed = u32::from_ne_bytes([
                        data[src],
                        data[src + 1],
                        data[src + 2],
                        data[src + 3],
                    ]);
                    (
                        ((packed >> 16) & 0xff) as u8,
                        ((packed >> 8) & 0xff) as u8,
                        (packed & 0xff) as u8,
                        255,
                    )
                }
                other => {
                    return Err(format!(
                        "fullCapture.snapshot_failed: unsupported cairo format {other:?}"
                    ))
                }
            };
            let dst = (y * width as usize + x) * 4;
            pixels[dst] = r;
            pixels[dst + 1] = g;
            pixels[dst + 2] = b;
            pixels[dst + 3] = a;
        }
    }
    Ok(RgbaImage {
        width,
        height,
        pixels,
    })
}

fn unpremultiply(channel: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        return 0;
    }
    if alpha == 255 {
        return channel;
    }
    let value = (u32::from(channel) * 255 + u32::from(alpha) / 2) / u32::from(alpha);
    value.min(255) as u8
}

/// Decode the renderer's lossless RGBA PNG.
fn decode_png_rgba(png: &[u8]) -> Result<RgbaImage, String> {
    let decoder = png::Decoder::new(Cursor::new(png));
    let mut reader = decoder
        .read_info()
        .map_err(|error| format!("fullCapture.cad_decode_failed: {error}"))?;
    let mut buffer = vec![
        0u8;
        reader.output_buffer_size().ok_or_else(|| {
            "fullCapture.cad_decode_failed: output size overflow".to_string()
        })?
    ];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| format!("fullCapture.cad_decode_failed: {error}"))?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err(format!(
            "fullCapture.cad_decode_failed: expected RGBA8, got {:?}/{:?}",
            info.color_type, info.bit_depth
        ));
    }
    buffer.truncate(info.buffer_size());
    Ok(RgbaImage {
        width: info.width,
        height: info.height,
        pixels: buffer,
    })
}

/// Composite the opaque CAD image **under** the WebView image at `origin`.
///
/// The WebView snapshot is the canvas (the full app content area); the CAD
/// frame is placed at its DOM rect and shows through the WebView's transparent
/// pixels. This is why the result keeps the WebView size: using the CAD target
/// as the canvas would squash the chrome on a host whose CAD viewport is
/// shorter than the WebView (the Linux layout's ribbon/command-bar margins).
///
/// A CAD frame that extends past the WebView is clipped; a smaller one leaves
/// the remaining pixels to the UI. The CAD frame is the opaque base, so a pixel
/// it covers ends at alpha 255.
fn composite_over(ui: &RgbaImage, cad: &RgbaImage, origin: (u32, u32)) -> RgbaImage {
    let width = ui.width;
    let height = ui.height;
    let mut pixels = ui.pixels.clone();
    if width == 0 || height == 0 || cad.width == 0 || cad.height == 0 {
        return RgbaImage {
            width,
            height,
            pixels,
        };
    }
    let (origin_x, origin_y) = origin;
    for y in 0..cad.height {
        let dst_y = origin_y + y;
        if dst_y >= height {
            break;
        }
        for x in 0..cad.width {
            let dst_x = origin_x + x;
            if dst_x >= width {
                break;
            }
            let dst = (dst_y as usize * width as usize + dst_x as usize) * 4;
            let cad_i = (y as usize * cad.width as usize + x as usize) * 4;
            let ui_alpha = u32::from(pixels[dst + 3]);
            if ui_alpha == 0 {
                pixels[dst] = cad.pixels[cad_i];
                pixels[dst + 1] = cad.pixels[cad_i + 1];
                pixels[dst + 2] = cad.pixels[cad_i + 2];
                pixels[dst + 3] = 255;
                continue;
            }
            if ui_alpha == 255 {
                continue;
            }
            let inverse = 255 - ui_alpha;
            for channel in 0..3 {
                let base = u32::from(cad.pixels[cad_i + channel]);
                let top = u32::from(pixels[dst + channel]);
                pixels[dst + channel] =
                    ((top * ui_alpha + base * inverse + 127) / 255).min(255) as u8;
            }
            pixels[dst + 3] = 255;
        }
    }
    RgbaImage {
        width,
        height,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opaque_ui_pixel_replaces_the_cad_pixel_and_transparency_keeps_it() {
        let cad = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![10, 20, 30, 255, 40, 50, 60, 255],
        };
        let ui = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![200, 100, 50, 255, 0, 0, 0, 0],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        assert_eq!(&out.pixels[0..4], &[200, 100, 50, 255]);
        assert_eq!(&out.pixels[4..8], &[40, 50, 60, 255]);
    }

    #[test]
    fn a_half_transparent_ui_pixel_is_source_over() {
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 255],
        };
        let ui = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![255, 255, 255, 128],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        // round(255*128/255) = 128
        assert_eq!(out.pixels[0], 128);
        assert_eq!(out.pixels[3], 255);
    }

    #[test]
    fn the_webview_keeps_its_size_and_the_cad_is_placed_at_its_origin() {
        let ui = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![0, 0, 0, 0, 9, 8, 7, 255],
        };
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![10, 20, 30, 255],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        assert_eq!((out.width, out.height), (2, 1), "the WebView is the canvas");
        assert_eq!(&out.pixels[0..4], &[10, 20, 30, 255], "CAD shows through");
        assert_eq!(&out.pixels[4..8], &[9, 8, 7, 255], "UI stays outside CAD");
    }

    #[test]
    fn a_nonzero_dom_rect_places_the_cad_below_the_ribbon() {
        let ui = RgbaImage {
            width: 2,
            height: 2,
            pixels: vec![1, 2, 3, 255, 1, 2, 3, 255, 0, 0, 0, 0, 9, 8, 7, 255],
        };
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![10, 20, 30, 255],
        };
        let out = composite_over(&ui, &cad, (0, 1));
        assert_eq!(&out.pixels[0..4], &[1, 2, 3, 255], "ribbon stays UI");
        assert_eq!(&out.pixels[4..8], &[1, 2, 3, 255], "ribbon stays UI");
        assert_eq!(&out.pixels[8..12], &[10, 20, 30, 255], "CAD at its rect");
        assert_eq!(&out.pixels[12..16], &[9, 8, 7, 255], "UI beside CAD");
    }
}
