#![allow(unused_imports, unused_macros)]
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_domain::{CadError, CadResult};

use super::*;
use crate::block_on;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_prefer_the_binary_side_fonts_dir() {
        let exe = Path::new("/opt/yacr/bin/yacr-linux");
        let candidates = font_dir_candidates(exe);
        assert_eq!(candidates[0], PathBuf::from("/opt/yacr/bin/fonts"));
        assert_eq!(candidates[1], PathBuf::from("/opt/yacr/fonts"));
        // macOS `.app` layout: `Contents/MacOS/<exe>` -> `Contents/Resources/fonts`.
        let app_exe = Path::new("/opt/Yacr.app/Contents/MacOS/yacr-macos");
        let app_candidates = font_dir_candidates(app_exe);
        assert_eq!(
            app_candidates[0],
            PathBuf::from("/opt/Yacr.app/Contents/MacOS/fonts")
        );
        assert_eq!(
            app_candidates[1],
            PathBuf::from("/opt/Yacr.app/Contents/fonts")
        );
        assert_eq!(
            app_candidates[2],
            PathBuf::from("/opt/Yacr.app/Contents/Resources/fonts")
        );
    }

    #[test]
    fn explicit_missing_font_dir_is_an_error_not_a_silent_fallback() {
        let missing = Path::new("/definitely/not/a/font/dir");
        let result = resolve_font_dir(Some(missing), Path::new("/opt/yacr/bin/yacr-linux"));
        assert!(matches!(result, Err(CadError::InvalidInput(_))));
    }

    #[test]
    fn nothing_requested_and_no_explicit_fonts_installs_nothing() {
        let engine = load_engine(None, &[], false, &[], &[]).unwrap();
        assert!(engine.is_none());
    }

    #[test]
    fn text_with_no_named_font_installs_a_fallback_engine() {
        // A drawing can hold text whose style names no font. It still needs
        // shaping, so the default face must be installed instead of returning
        // `None`; the glyphs then come from the fallback chain.
        let engine = load_engine(None, &[], true, &[], &[Arc::from(synthetic_shx())])
            .unwrap()
            .expect("text without a named font installs an engine");
        assert_eq!(
            engine.fallback_keys().first().map(String::as_str),
            Some(DEFAULT_FALLBACK_KEY)
        );
    }

    #[test]
    fn text_without_a_named_font_loads_the_font_package_default() {
        // `--fonts-dir` (or the sibling package) alone must rescue text with
        // no named font: the catalog default is registered even though
        // `requested` is empty.
        let dir =
            std::env::temp_dir().join(format!("yacr-font-package-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("fonts.json"),
            br#"[{ "file": "osifont.shx", "name": ["osifont"], "type": "shx" }]"#,
        )
        .unwrap();
        std::fs::write(dir.join("osifont.shx"), synthetic_shx()).unwrap();
        let engine = load_engine(Some(&dir), &[], true, &[], &[])
            .unwrap()
            .expect("the package default installs an engine");
        assert!(engine.contains("osifont.shx"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explicit_font_is_registered_and_used_as_fallback() {
        let dir = std::env::temp_dir().join(format!("yacr-font-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("explicit.shx");
        std::fs::write(&path, synthetic_shx()).unwrap();
        let engine = load_engine(
            None,
            &["missing.shx".to_string()],
            false,
            &[("MyFont".to_string(), path.clone())],
            &[],
        )
        .unwrap()
        .expect("explicit font installs an engine");
        assert!(engine.contains("MyFont"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn system_default_becomes_the_first_fallback() {
        let engine = load_engine(
            None,
            &["missing.shx".to_string()],
            false,
            &[],
            &[Arc::from(synthetic_shx())],
        )
        .unwrap()
        .expect("a system default installs an engine");
        assert_eq!(
            engine.fallback_keys().first().map(String::as_str),
            Some(DEFAULT_FALLBACK_KEY)
        );
        assert!(engine.contains(DEFAULT_FALLBACK_KEY));
    }

    /// Minimal but parseable compiled SHX shape font bytes.
    fn synthetic_shx() -> Vec<u8> {
        let mut bytes = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
        let info = b"Synthetic\0\x15\x07\x02\0";
        for value in [0u16, 0, 1, 0, info.len() as u16] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(info);
        bytes
    }
}
mod dir_font_loader;
mod load_engine_report;
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
pub(crate) use dir_font_loader::fc_match;
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
pub use dir_font_loader::system_default_fonts;
#[cfg(target_os = "windows")]
pub use dir_font_loader::system_default_fonts;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub use dir_font_loader::system_default_fonts;
pub use dir_font_loader::{
    cached_system_default_candidates, cached_system_default_fonts, font_dir_candidates,
    load_engine, resolve_font_dir, system_default_candidates, DirFontLoader, SystemFontCandidate,
};
pub(crate) use dir_font_loader::{file_basename, kind_for_file, system_face_name};
pub use load_engine_report::load_engine_report;
