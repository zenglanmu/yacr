#![allow(unused_imports, unused_macros)]
use super::*;

/// Like [`load_font_engine`], but builds the fallback chain for `locale`.
///
/// The drawing's own faces are registered first. A non-Latin locale then
/// registers its first available preferred face (see
/// [`TextLocale::preferred_faces`]) and reorders the chain so that face comes
/// before the Latin defaults. When no preferred face can be registered, the
/// load still succeeds with the Latin chain and records a
/// [`LocaleFallbackGap`], surfaced as a `font.locale_fallback_missing`
/// diagnostic — a missing CJK face is never silently treated as Latin.
pub fn load_font_engine_for_locale<'a>(
    loader: &'a dyn FontLoader,
    requested: &'a [String],
    text_needed: bool,
    base: &'a str,
    locale: TextLocale,
) -> HostFuture<'a, (Arc<FontEngine>, FontLoadReport)> {
    Box::pin(async move {
        let catalog_bytes = loader.load_catalog(&catalog_url(base)).await?;
        let catalog_json = std::str::from_utf8(&catalog_bytes)
            .map_err(|e| CadError::InvalidInput(format!("font catalog is not UTF-8: {e}")))?;
        let catalog = FontCatalog::from_json(catalog_json)?;

        let resolution = plan_fonts_report(&catalog, requested, base);
        let mut plan = resolution.planned;
        if !resolution.unresolved.is_empty() || !resolution.unsupported.is_empty() {
            // Explicit, bounded fallbacks, never aliases masquerading as the original font.
            for fallback in plan_fonts(&catalog, &["arial".into(), "simplex".into()], base) {
                if !plan.iter().any(|font| font.file == fallback.file) {
                    plan.push(fallback);
                }
            }
        }
        let mut engine = FontEngine::new();
        let mut report = FontLoadReport {
            catalog_entries: catalog.len(),
            requested: requested.to_vec(),
            unresolved: resolution.unresolved,
            failed: resolution
                .unsupported
                .iter()
                .map(|key| format!("{key}: unsupported font technology"))
                .collect(),
            locale,
            ..FontLoadReport::default()
        };
        // Every requested name is accounted for in `faces`, including the two
        // cases the key lists only summarise.
        for key in report.unresolved.clone() {
            report.push_face(FontFaceRecord {
                key: key.clone(),
                file: None,
                kind: "unknown".to_string(),
                source: FontFaceSource::Package,
                status: FontFaceStatus::Unresolved,
                detail: None,
            });
        }
        for name in &resolution.unsupported {
            let face = catalog.get(name);
            report.push_face(FontFaceRecord {
                key: name.clone(),
                file: face.map(|face| face.file.clone()),
                kind: face
                    .map(|face| kind_label(&face.kind))
                    .unwrap_or_else(|| "unknown".to_string()),
                source: FontFaceSource::Package,
                status: FontFaceStatus::Unsupported,
                detail: Some("unsupported font technology".to_string()),
            });
        }
        for font in &plan {
            report.planned.push(font.file.clone());
            match loader.load_font(&font.url).await {
                Ok(bytes) => {
                    match engine.register_with_encoding(&font.file, bytes, font.encoding.as_deref())
                    {
                        Ok(()) => {
                            report.registered.push(font.file.clone());
                            report.push_face(FontFaceRecord {
                                key: font.request.clone(),
                                file: Some(font.file.clone()),
                                kind: kind_label(&font.kind),
                                source: FontFaceSource::Package,
                                status: FontFaceStatus::Loaded,
                                detail: None,
                            });
                        }
                        Err(e) => {
                            report.failed.push(format!("{}: {e}", font.file));
                            report.push_face(FontFaceRecord {
                                key: font.request.clone(),
                                file: Some(font.file.clone()),
                                kind: kind_label(&font.kind),
                                source: FontFaceSource::Package,
                                status: FontFaceStatus::Failed,
                                detail: Some(e.to_string()),
                            });
                        }
                    }
                }
                Err(e) => {
                    report.failed.push(format!("{}: {e}", font.file));
                    report.push_face(FontFaceRecord {
                        key: font.request.clone(),
                        file: Some(font.file.clone()),
                        kind: kind_label(&font.kind),
                        source: FontFaceSource::Package,
                        status: FontFaceStatus::Failed,
                        detail: Some(e.to_string()),
                    });
                }
            }
        }
        // Guarantee a default outline face whenever a requested font could not
        // be resolved or fetched: the first catalogue name that resolves is
        // registered once (never re-fetching a file already attempted) and
        // reported. This is what lets a missing drawing font shape with a
        // default instead of being dropped.
        let attempted: HashSet<&String> = plan.iter().map(|font| &font.file).collect();
        // The default face is needed when something the drawing named could not
        // be resolved, or when the drawing has text but names no font at all
        // (`registered` is empty in that case). A drawing whose named fonts all
        // registered pays no extra multi-MB default fetch.
        let needs_default = (text_needed && report.registered.is_empty())
            || !report.unresolved.is_empty()
            || !report.failed.is_empty();
        if needs_default {
            for name in DEFAULT_FALLBACK_NAMES {
                let Some(face) = catalog.get(name) else {
                    continue;
                };
                if report.registered.iter().any(|file| file == &face.file) {
                    report.default_face = Some(face.file.clone());
                    report.push_face(FontFaceRecord {
                        key: (*name).to_string(),
                        file: Some(face.file.clone()),
                        kind: kind_label(&face.kind),
                        source: FontFaceSource::Package,
                        status: FontFaceStatus::Loaded,
                        detail: None,
                    });
                    break;
                }
                if attempted.contains(&face.file) {
                    // Already planned (and either registered above or reported as
                    // failed); never fetch it a second time.
                    continue;
                }
                match loader.load_font(&face_url(base, face)).await {
                    Ok(bytes) => {
                        match engine.register_with_encoding(
                            &face.file,
                            bytes,
                            face.encoding.as_deref(),
                        ) {
                            Ok(()) => {
                                report.registered.push(face.file.clone());
                                report.default_face = Some(face.file.clone());
                                report.push_face(FontFaceRecord {
                                    key: (*name).to_string(),
                                    file: Some(face.file.clone()),
                                    kind: kind_label(&face.kind),
                                    source: FontFaceSource::Package,
                                    status: FontFaceStatus::Loaded,
                                    detail: None,
                                });
                                break;
                            }
                            Err(e) => {
                                report.failed.push(format!("{}: {e}", face.file));
                                report.push_face(FontFaceRecord {
                                    key: (*name).to_string(),
                                    file: Some(face.file.clone()),
                                    kind: kind_label(&face.kind),
                                    source: FontFaceSource::Package,
                                    status: FontFaceStatus::Failed,
                                    detail: Some(e.to_string()),
                                });
                            }
                        }
                    }
                    Err(e) => {
                        report.failed.push(format!("{}: {e}", face.file));
                        report.push_face(FontFaceRecord {
                            key: (*name).to_string(),
                            file: Some(face.file.clone()),
                            kind: kind_label(&face.kind),
                            source: FontFaceSource::Package,
                            status: FontFaceStatus::Failed,
                            detail: Some(e.to_string()),
                        });
                    }
                }
            }
        }
        // Locale-preferred faces: the drawing's own style fonts may all be Latin
        // even though its text is Chinese. Try the locale's candidates in order,
        // filtered by what the catalog/package actually offers, and stop at the
        // first one that registers (so a full CJK package is not fetched whole).
        // A locale with nothing available is recorded as a named gap.
        if locale != TextLocale::Latin && text_needed {
            // A preferred face may already be registered: the default pass now
            // tries Noto first, and Noto covers every CJK locale. Reuse it
            // instead of fetching the earlier candidates, so a lazy package that
            // carries only the requested + default faces does not report the
            // available-but-unfetched locale faces as failures.
            let already_preferred = locale.preferred_faces().iter().find_map(|name| {
                let face = catalog.get(name)?;
                report
                    .registered
                    .iter()
                    .any(|file| file.as_str() == face.file)
                    .then_some((*name, &face.file, &face.kind))
            });
            if let Some((name, file, kind)) = already_preferred {
                report.locale_faces.push(file.clone());
                report.push_face(FontFaceRecord {
                    key: name.to_string(),
                    file: Some(file.clone()),
                    kind: kind_label(kind),
                    source: FontFaceSource::Package,
                    status: FontFaceStatus::Loaded,
                    detail: None,
                });
            } else {
                let mut tried = Vec::new();
                for name in locale.preferred_faces() {
                    tried.push((*name).to_string());
                    let Some(face) = catalog.get(name) else {
                        continue;
                    };
                    if let Some(registered) = report
                        .registered
                        .iter()
                        .find(|file| file.as_str() == face.file)
                        .map(|file| (*file).clone())
                    {
                        report.locale_faces.push(registered);
                        report.push_face(FontFaceRecord {
                            key: (*name).to_string(),
                            file: Some(face.file.clone()),
                            kind: kind_label(&face.kind),
                            source: FontFaceSource::Package,
                            status: FontFaceStatus::Loaded,
                            detail: None,
                        });
                        break;
                    }
                    if attempted.contains(&face.file) {
                        // Already planned and either registered above (handled by the
                        // find) or reported as failed; never fetch it twice.
                        continue;
                    }
                    match loader.load_font(&face_url(base, face)).await {
                        Ok(bytes) => {
                            match engine.register_with_encoding(
                                &face.file,
                                bytes,
                                face.encoding.as_deref(),
                            ) {
                                Ok(()) => {
                                    report.registered.push(face.file.clone());
                                    report.locale_faces.push(face.file.clone());
                                    report.push_face(FontFaceRecord {
                                        key: (*name).to_string(),
                                        file: Some(face.file.clone()),
                                        kind: kind_label(&face.kind),
                                        source: FontFaceSource::Package,
                                        status: FontFaceStatus::Loaded,
                                        detail: None,
                                    });
                                    break;
                                }
                                Err(e) => {
                                    report.failed.push(format!("{}: {e}", face.file));
                                    report.push_face(FontFaceRecord {
                                        key: (*name).to_string(),
                                        file: Some(face.file.clone()),
                                        kind: kind_label(&face.kind),
                                        source: FontFaceSource::Package,
                                        status: FontFaceStatus::Failed,
                                        detail: Some(e.to_string()),
                                    });
                                }
                            }
                        }
                        Err(e) => {
                            report.failed.push(format!("{}: {e}", face.file));
                            report.push_face(FontFaceRecord {
                                key: (*name).to_string(),
                                file: Some(face.file.clone()),
                                kind: kind_label(&face.kind),
                                source: FontFaceSource::Package,
                                status: FontFaceStatus::Failed,
                                detail: Some(e.to_string()),
                            });
                        }
                    }
                }
                if report.locale_faces.is_empty() {
                    report.locale_missing = Some(LocaleFallbackGap {
                        locale,
                        candidates: tried,
                    });
                }
            }
        }
        // A registered face stands in for any missing one so text is not
        // silently dropped. A non-Latin locale moves its preferred face ahead of
        // the Latin defaults; Latin keeps the loader's order unchanged.
        engine.set_fallback(locale.ordered_fallback(&report.registered));
        engine.set_locale_tag(locale.as_str());
        Ok((Arc::new(engine), report))
    })
}
/// Register a host-supplied default face and make it the **first** fallback.
///
/// Desktop hosts use this to prefer a system font over the drawing/catalog
/// fallbacks when a requested font is missing. The bytes must parse exactly as
/// in [`FontEngine::register`]; a host that cannot obtain a system font simply
/// does not call this and the catalog default is used instead.
pub fn register_default_face(engine: &mut FontEngine, bytes: Arc<[u8]>) -> CadResult<()> {
    engine.register(DEFAULT_FALLBACK_KEY, bytes)?;
    let mut keys = vec![DEFAULT_FALLBACK_KEY.to_string()];
    for key in engine.fallback_keys() {
        if key != DEFAULT_FALLBACK_KEY {
            keys.push(key.clone());
        }
    }
    engine.set_fallback(keys);
    Ok(())
}
