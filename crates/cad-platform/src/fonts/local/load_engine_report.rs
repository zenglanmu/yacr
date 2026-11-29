#![allow(unused_imports, unused_macros)]
use super::*;

/// Like [`load_engine`], but for a document whose text locale is known, and
/// with the load report (locale gap included) returned to the caller.
///
/// A locale with no preferred face available still installs the Latin chain
/// and reports the gap; it never fails the open and never silently pretends
/// the locale was satisfied.
pub fn load_engine_report(
    font_dir: Option<&Path>,
    requested: &[String],
    text_needed: bool,
    explicit: &[(String, PathBuf)],
    system_default: &[Arc<[u8]>],
    locale: TextLocale,
) -> CadResult<(Option<Arc<FontEngine>>, FontLoadReport)> {
    let mut report = FontLoadReport {
        locale,
        ..FontLoadReport::default()
    };
    if requested.is_empty() && explicit.is_empty() && !text_needed {
        return Ok((None, report));
    }
    let mut engine = match font_dir {
        Some(dir) => {
            let base = dir.to_string_lossy().to_string();
            let loader = DirFontLoader::new(dir.to_path_buf());
            let (loaded, loaded_report) = block_on(load_font_engine_for_locale(
                &loader,
                requested,
                text_needed,
                &base,
                locale,
            ))?;
            report = loaded_report;
            // `load_font_engine_for_locale` returns a uniquely owned engine;
            // unwrapping it lets the explicit/system registrations below
            // extend the same set.
            Arc::try_unwrap(loaded)
                .map_err(|_| CadError::Invariant("font engine unexpectedly shared".into()))?
        }
        None => {
            // No package to resolve the locale's faces from: the gap is
            // known here rather than after a fetch attempt.
            if locale != TextLocale::Latin && text_needed {
                report.locale_missing = Some(LocaleFallbackGap {
                    locale,
                    candidates: locale
                        .preferred_faces()
                        .iter()
                        .map(|name| (*name).to_string())
                        .collect(),
                });
            }
            FontEngine::new()
        }
    };
    let mut fallback = engine.fallback_keys().to_vec();
    for (name, path) in explicit {
        let kind = kind_for_file(path);
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string());
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) => {
                report.push_face(FontFaceRecord {
                    key: name.clone(),
                    file: file.clone(),
                    kind: kind.clone(),
                    source: FontFaceSource::Explicit,
                    status: FontFaceStatus::Failed,
                    detail: Some(e.to_string()),
                });
                return Err(CadError::InvalidInput(format!(
                    "font '{}': {e}",
                    path.display()
                )));
            }
        };
        if let Err(e) = engine.register(name, Arc::from(bytes.into_boxed_slice())) {
            report.push_face(FontFaceRecord {
                key: name.clone(),
                file,
                kind,
                source: FontFaceSource::Explicit,
                status: FontFaceStatus::Failed,
                detail: Some(e.to_string()),
            });
            return Err(e);
        }
        report.push_face(FontFaceRecord {
            key: name.clone(),
            file,
            kind,
            source: FontFaceSource::Explicit,
            status: FontFaceStatus::Loaded,
            detail: None,
        });
        if !fallback.iter().any(|key| key == name) {
            fallback.push(name.clone());
        }
    }
    engine.set_fallback(fallback);
    // The first parseable system face becomes the preferred default; a `.ttc`
    // that the engine rejects is simply skipped.
    for bytes in system_default {
        if register_default_face(&mut engine, bytes.clone()).is_ok() {
            report.push_face(FontFaceRecord {
                key: DEFAULT_FALLBACK_KEY.to_string(),
                file: system_face_name(bytes),
                kind: "system".to_string(),
                source: FontFaceSource::System,
                status: FontFaceStatus::Loaded,
                detail: None,
            });
            break;
        }
    }
    if engine.is_empty() {
        return Ok((None, report));
    }
    engine.set_locale_tag(locale.as_str());
    // An explicit/`--font` CJK face also satisfies the locale; the gap is
    // only real when the engine truly has none of the preferred faces.
    if report.locale_missing.is_some() && locale_gap(&engine, locale, text_needed).is_none() {
        report.locale_missing = None;
    }
    Ok((Some(Arc::new(engine)), report))
}
