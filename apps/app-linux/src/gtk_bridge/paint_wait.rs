
/// Longest wait for the WebView to paint before the capture retries once.
const PAINT_WAIT_MS: u64 = 1200;
/// Longest wait for the retry (after the window was raised).
const PAINT_RETRY_MS: u64 = 1200;
/// Per-pixel channel tolerance when comparing two snapshots (out of 255).
const SETTLE_PIXEL_TOLERANCE: i32 = 2;
/// Largest fraction of differing pixels two consecutive snapshots may have for
/// the page to count as settled.
///
/// A floating window appearing or fading in changes several percent of the
/// image (the QuickCalc float is ~9 % of a 1920x1011 capture); a blinking
/// command-line caret or a status readout stays orders of magnitude below this.
const SETTLE_MAX_CHANGED_FRACTION: f64 = 0.001;
/// How many settle rounds (paint + snapshot + compare) one capture may run.
const SETTLE_ROUNDS: u32 = 8;
/// One settle round: how long the main loop runs between two forced paints, so
/// a CSS transition can actually advance (it needs frames, not just draws).
const SETTLE_STEP_MS: u64 = 120;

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
    let ui = snapshot_settled_ui()?;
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
    let ui = snapshot_settled_ui()?;
    let png = encode_png(&ui).map_err(|error| format!("fullCapture.encode_failed: {error}"))?;
    Ok((ui.width, ui.height, png))
}

/// The registered WebKitGTK WebView (or the stable `fullCapture.no_webview`).
fn registered_webview() -> Result<WebView, String> {
    let widget =
        super::WEBVIEW_WIDGET.with(|cell| cell.borrow().as_ref().and_then(|weak| weak.upgrade()));
    let Some(widget) = widget else {
        return Err("fullCapture.no_webview: the WebView widget is not registered".to_string());
    };
    widget.downcast::<WebView>().map_err(|_| {
        "fullCapture.no_webview: the registered widget is not a WebKitGTK WebView".to_string()
    })
}

/// Snapshot the visible WebView into straight-alpha RGBA.
fn snapshot_visible_rgba(webview: &WebView) -> Result<RgbaImage, String> {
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

/// Snapshot the visible WebView once its page has **painted and settled**.
///
/// Two staleness modes are ruled out, both from real signals:
///
/// 1. **No paint at all.** The widget's own `draw` is the only in-process signal
///    that WebKit painted the page; `snapshot` re-renders from WebKit's paint
///    state, so a window the compositor is not rendering (no frame clock, hence
///    no draw) yields an arbitrarily old image. Raising the app's own window once
///    (`present`) asks the compositor to render it again — a real window
///    operation, not a pixel fix-up.
/// 2. **A paint that is one frame too early.** The chrome reveals a floating
///    window from a frame-driven update (a class applied from
///    `requestAnimationFrame` plus a short CSS transition), so the *first*
///    forced paint can still show the window at `opacity: 0` while its
///    `getBoundingClientRect` is already correct. Measured on this host: exactly
///    that state shipped a composite with the QuickCalc float missing while the
///    DOM read reported `present: true` and the right x/y/w/h.
///
/// The settle test is the page's own pixels: force a paint, snapshot, and accept
/// the image only once two consecutive snapshots differ in at most
/// [`SETTLE_MAX_CHANGED_FRACTION`] of their pixels. A reveal in progress (or a
/// page one frame behind) changes far more than that, so the capture keeps going
/// until the image stops moving. A page that never stops changing within
/// [`SETTLE_ROUNDS`] fails with the stable `fullCapture.snapshot_stalled`
/// marker: hiding a floating window is worse evidence than an honest refusal.
fn snapshot_settled_ui() -> Result<RgbaImage, String> {
    let webview = registered_webview()?;
    if !wait_for_paint(&webview, PAINT_WAIT_MS) {
        // One recovery attempt for the "no paint at all" mode.
        if let Some(window) = webview
            .toplevel()
            .and_then(|widget| widget.downcast::<gtk::Window>().ok())
        {
            window.present();
        }
        if !wait_for_paint(&webview, PAINT_RETRY_MS) {
            return Err(format!(
                "fullCapture.snapshot_stalled: the WebView painted no frame within {} ms \
                 ({PAINT_WAIT_MS} ms + {PAINT_RETRY_MS} ms after raising the window); a snapshot \
                 now could omit DOM overlays (floating windows) that are mounted and measured, \
                 so no image is written",
                PAINT_WAIT_MS + PAINT_RETRY_MS,
            ));
        }
    }
    let mut previous = snapshot_visible_rgba(&webview)?;
    for round in 1..=SETTLE_ROUNDS {
        // Let time pass (a CSS transition advances on frames, not on draws) and
        // then force the next paint, which also drains pending frame-driven DOM
        // updates such as a class added from `requestAnimationFrame`.
        pump_main_loop(SETTLE_STEP_MS);
        if !wait_for_paint(&webview, PAINT_WAIT_MS) {
            return Err(
                "fullCapture.snapshot_stalled: the WebView stopped painting while the page was \
                 settling; no image is written"
                    .to_string(),
            );
        }
        let next = snapshot_visible_rgba(&webview)?;
        let changed = changed_fraction(&previous, &next);
        if changed <= SETTLE_MAX_CHANGED_FRACTION {
            eprintln!(
                "[probe] full capture: settled rounds={round} changed_fraction={changed:.6} \
                 tolerance={SETTLE_MAX_CHANGED_FRACTION}"
            );
            return Ok(next);
        }
        previous = next;
    }
    Err(format!(
        "fullCapture.snapshot_stalled: the page was still repainting after {SETTLE_ROUNDS} \
         settle rounds of {SETTLE_STEP_MS} ms; a snapshot now could capture a floating window \
         mid-reveal, so no image is written"
    ))
}

/// Fraction of pixels that differ between two snapshots.
///
/// A size change counts as a full difference (the capture must settle at a
/// stable size too). Channels are compared with a small tolerance so
/// re-encoding jitter cannot make an otherwise identical frame look changed.
fn changed_fraction(previous: &RgbaImage, next: &RgbaImage) -> f64 {
    if previous.width != next.width || previous.height != next.height {
        return 1.0;
    }
    let pixels = previous.pixels.len() / 4;
    if pixels == 0 {
        return 0.0;
    }
    let mut changed = 0_usize;
    for index in 0..pixels {
        let offset = index * 4;
        let differs = (0..4).any(|channel| {
            let left = i32::from(previous.pixels[offset + channel]);
            let right = i32::from(next.pixels[offset + channel]);
            (left - right).abs() > SETTLE_PIXEL_TOLERANCE
        });
        if differs {
            changed += 1;
        }
    }
    changed as f64 / pixels as f64
}

/// Run the main loop for `ms` without blocking frame delivery.
fn pump_main_loop(ms: u64) {
    let main_loop = gtk::glib::MainLoop::new(None, false);
    // The source is owned by the default main context; dropping the handle at
    // `Break` is correct (it removed itself).
    gtk::glib::timeout_add_local(Duration::from_millis(ms), {
        let main_loop = main_loop.clone();
        move || {
            main_loop.quit();
            // `Break` removes the source itself, so there is nothing left to drop.
            gtk::glib::ControlFlow::Break
        }
    });
    main_loop.run();
}

/// Ask GTK to draw `webview` and wait (bounded) for its `draw` to be dispatched.
///
/// The one-shot handler quits the nested loop from inside the emission, so a
/// `true` return means the whole draw (including WebKit's default handler) ran,
/// not merely that it was queued.
fn wait_for_paint(webview: &WebView, budget_ms: u64) -> bool {
    let painted = Rc::new(Cell::new(false));
    let main_loop = gtk::glib::MainLoop::new(None, false);
    let handler = webview.connect_draw({
        let painted = Rc::clone(&painted);
        let main_loop = main_loop.clone();
        move |_, _| {
            painted.set(true);
            main_loop.quit();
            gtk::glib::Propagation::Proceed
        }
    });
    let expired = Rc::new(Cell::new(false));
    let timeout = gtk::glib::timeout_add_local(Duration::from_millis(budget_ms), {
        let main_loop = main_loop.clone();
        let expired = Rc::clone(&expired);
        move || {
            expired.set(true);
            main_loop.quit();
            gtk::glib::ControlFlow::Break
        }
    });
    webview.queue_draw();
    main_loop.run();
    // Always drop the one-shot handler and the timeout source, whichever fired.
    // `SourceId::remove` is a programmer error once the source removed itself.
    webview.disconnect(handler);
    if !expired.get() {
        timeout.remove();
    }
    painted.get()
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
