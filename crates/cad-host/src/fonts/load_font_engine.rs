#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(not(target_arch = "wasm32"))]
impl HostCore {
    /// The desktop font engine for the current drawing, plus its load report.
    ///
    /// `text_needed` keeps the optimisation honest: a drawing with no text and
    /// no named font installs nothing, while a text-bearing drawing with no
    /// font-bearing style still gets the fallback engine.
    ///
    /// The fallback chain follows the drawing's **own** text locale (derived
    /// from its code page). The installed engine is host-wide, so when it was
    /// built for a different locale the chain is retargeted instead of being
    /// ignored: parsed faces are reused when the new locale's face is already
    /// loaded, otherwise the faces are (re)loaded for the new locale.
    pub(crate) fn load_font_engine(
        &self,
        requested: &[String],
        text_needed: bool,
    ) -> CadResult<(
        Option<Arc<cad_representation::FontEngine>>,
        cad_platform::fonts::FontLoadReport,
    )> {
        use cad_platform::fonts::TextLocale;
        let locale = self
            .controller
            .borrow()
            .drawing()
            .map(|drawing| TextLocale::from_code_page(drawing.code_page()))
            .unwrap_or(TextLocale::Latin);
        // A drawing that needs no shaping at all has no face rows to report. The
        // installed engine (if any) is left untouched — it is host-wide — but the
        // document's report is the explicit empty one, mirroring the empty-request
        // image install and the platform loader's own early return. An explicit
        // `--font` registration still loads (it is host configuration, not a
        // drawing reference), so it falls through.
        if requested.is_empty() && self.options.fonts.is_empty() && !text_needed {
            let report = cad_platform::fonts::FontLoadReport {
                locale,
                ..cad_platform::fonts::FontLoadReport::default()
            };
            self.set_last_font_report(report.clone());
            return Ok((self.render.fonts(), report));
        }
        // Same locale and every named face already parsed: reuse the installed
        // engine instead of re-reading the package for every document.
        if let Some(existing) = self.render.fonts() {
            let covers = requested.iter().all(|key| existing.contains(key));
            // Reuse only when the installed chain already satisfies this
            // document's locale. A locale gap falls through to a reload so the
            // package is actually (re)tried for a document that needs text —
            // otherwise a text-less first open could freeze a CJK-less chain.
            if existing.locale_tag() == Some(locale.as_str())
                && covers
                && cad_platform::fonts::locale_gap(&existing, locale, text_needed).is_none()
            {
                let report = self.reused_font_report(locale, &existing, text_needed);
                self.set_last_font_report(report.clone());
                return Ok((Some(existing), report));
            }
            // The locale changed, but the new locale's preferred face is already
            // parsed: retarget the fallback order in place (faces are shared)
            // instead of rebuilding the engine. A Latin target is only
            // retargeted from an already-Latin chain: the loader's registration
            // order is not retained, so a Chinese chain cannot be restored to
            // the original Latin order without reloading.
            let retargetable = covers
                && match locale {
                    TextLocale::Latin => existing.locale_tag() == Some(TextLocale::Latin.as_str()),
                    _ => locale
                        .preferred_faces()
                        .iter()
                        .any(|name| existing.contains(name)),
                };
            if retargetable {
                let mut retargeted =
                    existing.with_fallback(locale.ordered_fallback(existing.fallback_keys()));
                retargeted.set_locale_tag(locale.as_str());
                let report = self.reused_font_report(locale, &retargeted, text_needed);
                self.set_last_font_report(report.clone());
                return Ok((Some(Arc::new(retargeted)), report));
            }
        }
        let exe = std::env::current_exe().unwrap_or_default();
        // `--fonts-dir` keeps its hard-error semantics (a missing directory
        // refuses the load). A persisted `ui.paths.fontsDir` is only handed over
        // while it still names a directory: a stale one falls through to
        // discovery here instead of failing every open (the preference itself is
        // kept and diagnosed at startup — see `settings::paths`).
        let font_dir = cad_platform::fonts::local::resolve_font_dir(
            self.explicit_font_dir().as_deref(),
            &exe,
        )?;
        let system_default = cad_platform::fonts::local::cached_system_default_candidates();
        let loaded = cad_platform::fonts::local::load_engine_report(
            font_dir.as_deref(),
            requested,
            text_needed,
            &self.options.fonts,
            system_default,
            locale,
        );
        if let Ok((_, report)) = &loaded {
            self.set_engine_font_report(report.clone());
            self.set_last_font_report(report.clone());
        }
        loaded
    }

    /// The report a **reused/retargeted** engine publishes.
    ///
    /// The installed chain was not reloaded, so the real per-face rows are the
    /// ones the host stored when it built it. Only the document-specific facts are
    /// refreshed: the locale the chain now serves and the locale gap for *this*
    /// document's text (a reused CJK-less chain still reports the missing face).
    fn reused_font_report(
        &self,
        locale: cad_platform::fonts::TextLocale,
        engine: &cad_representation::FontEngine,
        text_needed: bool,
    ) -> cad_platform::fonts::FontLoadReport {
        // The engine-scoped copy is the real load that built the installed
        // chain; the document-scoped copy is the fallback for a host that only
        // published a report (for example the browser carrier).
        let mut report = self
            .engine_font_report
            .borrow()
            .clone()
            .or_else(|| self.last_font_report())
            .unwrap_or_default();
        report.locale = locale;
        report.locale_missing = cad_platform::fonts::locale_gap(engine, locale, text_needed);
        report
    }

    /// Surface font-load diagnostics on the document's diagnostic list.
    ///
    /// Existing import diagnostics are never removed; the same code+payload is
    /// only added once, so a post-commit `ensure_fonts_for_text` cannot turn one
    /// missing-locale-face report into a per-entity flood.
    pub(crate) fn record_font_diagnostics(&self, report: &cad_platform::fonts::FontLoadReport) {
        let diagnostics = report.diagnostics();
        if diagnostics.is_empty() {
            return;
        }
        let mut controller = self.controller.borrow_mut();
        let Some(import) = controller.last_import_report.as_mut() else {
            return;
        };
        for diagnostic in diagnostics {
            let duplicate = import.diagnostics.iter().any(|existing| {
                existing.code == diagnostic.code && existing.message == diagnostic.message
            });
            if !duplicate {
                import.diagnostics.push(diagnostic);
            }
        }
    }

    /// The plot font engine (the same desktop shaping engine).
    pub(crate) fn load_plot_fonts(
        &self,
        requested: &[String],
        text_needed: bool,
    ) -> CadResult<Option<Arc<cad_representation::FontEngine>>> {
        Ok(self.load_font_engine(requested, text_needed)?.0)
    }
}
#[cfg(target_arch = "wasm32")]
impl HostCore {
    /// The browser shaping engine already installed on the view.
    ///
    /// The web host fetches and registers fonts asynchronously (`browser::fonts`
    /// → `view.set_fonts`) after an open; plotting reuses that exact engine so
    /// text is shaped the same way the canvas shapes it, rather than re-fetching.
    /// A drawing that references text fonts before they are installed is an
    /// explicit refusal, never a plot with missing glyphs.
    pub(crate) fn load_plot_fonts(
        &self,
        requested: &[String],
        text_needed: bool,
    ) -> CadResult<Option<Arc<cad_representation::FontEngine>>> {
        if requested.is_empty() && !text_needed {
            return Ok(None);
        }
        match self.render.fonts() {
            Some(engine) => Ok(Some(engine)),
            None => Err(CadError::Unsupported(
                self.message("web.fonts_unavailable", &[]),
            )),
        }
    }
}
