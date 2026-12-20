use cad_domain::CadResult;

use crate::MM_PER_INCH;

use super::format::{number, pdf_components, validate_document};
use super::model::{VectorDocument, VectorPath};

// ---------------------------------------------------------------------------
// PDF writer
// ---------------------------------------------------------------------------

/// Serialise a document as a minimal single-page PDF (bytes).
///
/// Paths are stroked/filled at their resolved colour; the page is scaled so
/// user units are millimetres. There is no font or image resource and no
/// plot-style handling. Per-path opacity below 1 is applied through a PDF
/// ExtGState `/ca` (fill) and `/CA` (stroke) constant alpha, emitted before each
/// path with `gs` and reset to opaque again, so no other content is affected.
///
/// ## Optional-content layers
///
/// Paths collected with [`super::build_vector_document_with_layers`] carry a
/// layer name ([`VectorPath::layer`]). When any path carries one, the document
/// is written as PDF 1.5 with one Optional Content Group per distinct layer name
/// (in first-use order): each OCG is `<< /Type /OCG /Name (name) >>`, the
/// catalog exposes `/OCProperties` (`/OCGs`, `/D << /Order ... /ON ... >>`), the
/// page resources map `/Properties /L<n>` to the OCG, and the path's content is
/// wrapped in `/OC /L<n> BDC ... EMC`. A path without a layer name (including
/// every document from the layer-free collector) is written outside any BDC/EMC
/// wrapper, so the historical PDF byte output is unchanged when no layer
/// information is requested. SVG ignores the extra field.
pub fn render_pdf(document: &VectorDocument) -> CadResult<Vec<u8>> {
    validate_document(document)?;
    let points_per_mm = 72.0 / MM_PER_INCH;
    let width_pt = document.width_mm * points_per_mm;
    let height_pt = document.height_mm * points_per_mm;

    // One ExtGState per distinct alpha actually used, keyed on the quantised
    // value so the writer stays deterministic and does not emit unused objects.
    let mut alphas: Vec<f32> = Vec::new();
    // One Optional Content Group per distinct layer name, in first-use order.
    let mut layers: Vec<&str> = Vec::new();
    for path in &document.paths {
        let alpha = quantised_alpha(path.opacity);
        if alpha < 1.0 && !alphas.contains(&alpha) {
            alphas.push(alpha);
        }
        if let Some(layer) = path.layer.as_deref() {
            if !layers.contains(&layer) {
                layers.push(layer);
            }
        }
    }
    alphas.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    // Objects: 1 catalog, 2 pages, 3 page, 4 content, 5.. the ExtGStates (and
    // the opaque restore state when any alpha was used), then the OCGs.
    let opaque_object = 5 + alphas.len();
    let ocg_base = opaque_object + if alphas.is_empty() { 0 } else { 1 };

    let mut content: Vec<u8> = Vec::new();
    content.extend_from_slice(
        format!(
            "q\n{} 0 0 {} 0 0 cm\n",
            number(points_per_mm),
            number(points_per_mm)
        )
        .as_bytes(),
    );
    for path in &document.paths {
        match path.layer.as_deref() {
            Some(layer) => {
                let index = layers
                    .iter()
                    .position(|candidate| *candidate == layer)
                    .expect("layer collected during the pre-pass");
                content.extend_from_slice(format!("/OC /L{index} BDC\n").as_bytes());
                push_pdf_path(&mut content, path, &alphas);
                content.extend_from_slice(b"EMC\n");
            }
            None => push_pdf_path(&mut content, path, &alphas),
        }
    }
    content.extend_from_slice(b"Q\n");

    // Object 4 is the page content; objects 5.. are the ExtGState resources and
    // the OCGs. The page object references them through `/Resources`, so the
    // transparency and optional-content layers are real PDF resources rather
    // than ignored content operators.
    let ext_entries: Vec<String> = alphas
        .iter()
        .enumerate()
        .map(|(index, _alpha)| format!("/GS{index} {} 0 R", 5 + index))
        .collect();
    let mut resource_parts: Vec<String> = Vec::new();
    if !ext_entries.is_empty() {
        let mut entries = ext_entries.clone();
        entries.push(format!("/GS_opaque {opaque_object} 0 R"));
        resource_parts.push(format!("/ExtGState << {} >>", entries.join(" ")));
    }
    if !layers.is_empty() {
        let entries: Vec<String> = layers
            .iter()
            .enumerate()
            .map(|(index, _layer)| format!("/L{index} {} 0 R", ocg_base + index))
            .collect();
        resource_parts.push(format!("/Properties << {} >>", entries.join(" ")));
    }
    let resources = if resource_parts.is_empty() {
        "<< >>".to_string()
    } else {
        format!("<< {} >>", resource_parts.join(" "))
    };

    let ocg_refs: String = (0..layers.len())
        .map(|index| format!("{} 0 R", ocg_base + index))
        .collect::<Vec<_>>()
        .join(" ");
    let catalog = if layers.is_empty() {
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()
    } else {
        format!(
            "<< /Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [{ocg_refs}] \
             /D << /Order [{ocg_refs}] /ON [{ocg_refs}] >> >> >>"
        )
        .into_bytes()
    };
    let mut objects: Vec<Vec<u8>> = vec![
        catalog,
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
    ];
    objects.push(
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents 4 0 R /Resources {resources} >>",
            number(width_pt),
            number(height_pt)
        )
        .into_bytes(),
    );
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(&content);
    stream.extend_from_slice(b"endstream");
    objects.push(stream);
    for alpha in &alphas {
        objects.push(
            format!(
                "<< /Type /ExtGState /ca {} /CA {} >>",
                number(*alpha as f64),
                number(*alpha as f64)
            )
            .into_bytes(),
        );
    }
    if !alphas.is_empty() {
        // The final resource restores fully opaque alpha after a translucent path.
        objects.push(b"<< /Type /ExtGState /ca 1 /CA 1 >>".to_vec());
    }
    for layer in &layers {
        objects.push(
            format!("<< /Type /OCG /Name {} >>", pdf_text_string(layer)).into_bytes(),
        );
    }

    let mut buffer: Vec<u8> = Vec::new();
    // Optional content requires PDF 1.5; a layer-free document keeps 1.4 so its
    // bytes stay identical to the historical writer.
    let version = if layers.is_empty() { "1.4" } else { "1.5" };
    buffer.extend_from_slice(format!("%PDF-{version}\n").as_bytes());
    buffer.extend_from_slice(b"%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = Vec::with_capacity(objects.len());
    for (index, body) in objects.iter().enumerate() {
        offsets.push(buffer.len());
        buffer.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        buffer.extend_from_slice(body);
        buffer.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = buffer.len();
    let count = objects.len();
    buffer.extend_from_slice(format!("xref\n0 {}\n", count + 1).as_bytes());
    buffer.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        buffer.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    buffer.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            count + 1,
            xref_offset
        )
        .as_bytes(),
    );
    Ok(buffer)
}

/// Encode one layer name as a PDF text string.
///
/// Printable ASCII becomes an escaped literal string (`(WALLS)`); any other
/// character (including non-ASCII layer names) becomes a UTF-16BE hex string
/// with a BOM (`<FEFF...>`), the PDF 1.5 text-string form that keeps the name
/// exact without depending on the document's encoding.
fn pdf_text_string(text: &str) -> String {
    if text.chars().all(|ch| (0x20..=0x7e).contains(&(ch as u32))) {
        let mut literal = String::from("(");
        for ch in text.chars() {
            match ch {
                '\\' => literal.push_str("\\\\"),
                '(' => literal.push_str("\\("),
                ')' => literal.push_str("\\)"),
                other => literal.push(other),
            }
        }
        literal.push(')');
        literal
    } else {
        let mut hex = String::from("<FEFF");
        for unit in text.encode_utf16() {
            hex.push_str(&format!("{unit:04X}"));
        }
        hex.push('>');
        hex
    }
}

/// Clamp opacity into `[0, 1]` and quantise it so identical alphas share one
/// resource; a non-finite value is validated away before this point.
fn quantised_alpha(opacity: f32) -> f32 {
    let clamped = opacity.clamp(0.0, 1.0);
    (clamped * 1000.0).round() / 1000.0
}

/// Emit one `m`/`l` subpath in millimetres, closing it with `h` when asked.
fn push_pdf_ring(content: &mut Vec<u8>, ring: &[[f64; 2]], closed: bool) {
    let Some(first) = ring.first() else {
        return;
    };
    content.extend_from_slice(format!("{} {} m\n", number(first[0]), number(first[1])).as_bytes());
    for point in &ring[1..] {
        content
            .extend_from_slice(format!("{} {} l\n", number(point[0]), number(point[1])).as_bytes());
    }
    if closed {
        content.extend_from_slice(b"h\n");
    }
}

fn push_pdf_path(content: &mut Vec<u8>, path: &VectorPath, alphas: &[f32]) {
    let alpha = quantised_alpha(path.opacity);
    if alpha < 1.0 {
        // The page resources are emitted by index in ascending alpha order.
        let index = alphas
            .iter()
            .position(|candidate| *candidate == alpha)
            .expect("alpha collected during the pre-pass");
        content.extend_from_slice(format!("/GS{index} gs\n").as_bytes());
    }
    if let Some(stroke) = path.stroke {
        content.extend_from_slice(format!("{} RG\n", pdf_components(stroke)).as_bytes());
        content.extend_from_slice(format!("{} w\n", number(path.stroke_width_mm)).as_bytes());
    }
    if let Some(fill) = path.fill {
        content.extend_from_slice(format!("{} rg\n", pdf_components(fill)).as_bytes());
    }
    push_pdf_ring(content, &path.points, path.closed);
    // Every extra ring is the next subpath of the same path object, so the
    // even-odd operator below turns a ring inside another one into a hole (an
    // inverted WIPEOUT's page rectangle minus its boundary). PDF paints all
    // subpaths of one path with one fill call.
    for ring in &path.extra_rings {
        push_pdf_ring(content, ring, true);
    }
    let operator = match (path.fill.is_some(), path.stroke.is_some()) {
        // `f*`/`B*` are the even-odd variants, matching the raster HATCH and
        // WIPEOUT fill rule (a self-intersecting ring is filled as drawn).
        (true, true) => "B*",
        (true, false) => "f*",
        (false, true) => "S",
        (false, false) => "n",
    };
    content.extend_from_slice(format!("{operator}\n").as_bytes());
    if alpha < 1.0 {
        // Restore opaque graphics state for whatever follows.
        content.extend_from_slice(b"/GS_opaque gs\n");
    }
}
