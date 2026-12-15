#![allow(unused_imports, unused_macros)]
use super::*;

/// A [`FontLoader`] rooted at a font directory.
///
/// The base handed to [`load_font_engine`] is the directory itself, so the
/// catalog and face URLs `cad-resources` builds are already paths under it.
pub struct DirFontLoader {
    root: PathBuf,
}
impl DirFontLoader {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn path_for(&self, url: &str) -> CadResult<PathBuf> {
        let root = self.root.to_string_lossy();
        // `face_url` percent-encodes, but catalog parsing guarantees a bare
        // file name; the prefix check is defence in depth against a caller
        // passing a URL that points outside the granted directory.
        if !url.starts_with(root.as_ref()) {
            return Err(CadError::InvalidInput(format!(
                "font path escapes the font directory: {url}"
            )));
        }
        Ok(PathBuf::from(url))
    }
}
impl FontLoader for DirFontLoader {
    fn load_font(&self, url: &str) -> HostFuture<'_, Arc<[u8]>> {
        let path = self.path_for(url);
        Box::pin(async move {
            let path = path?;
            std::fs::read(&path)
                .map(|bytes| Arc::from(bytes.into_boxed_slice()))
                .map_err(|e| {
                    CadError::ResourceMissing(format!(
                        "font read failed for {}: {e}",
                        path.display()
                    ))
                })
        })
    }
}
/// Candidate `fonts/` directories for an executable path, most specific
/// first: next to the binary, next to its `bin/` parent, under a macOS
/// `.app` bundle's `Contents/Resources/`, then the working directory.
pub fn font_dir_candidates(exe: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(dir) = exe.parent() {
        out.push(dir.join("fonts"));
        if let Some(parent) = dir.parent() {
            out.push(parent.join("fonts"));
            // macOS `.app` layout: `Contents/MacOS/<exe>` with the font
            // package at `Contents/Resources/fonts`. Harmless on other
            // platforms (the path simply does not exist).
            out.push(parent.join("Resources").join("fonts"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.join("fonts"));
    }
    out
}
/// Resolve the font directory to use.
///
/// An explicit path must exist (a typo is an error, not a silent fallback);
/// otherwise the first existing candidate for `exe` is used, or `None`.
pub fn resolve_font_dir(explicit: Option<&Path>, exe: &Path) -> CadResult<Option<PathBuf>> {
    match explicit {
        Some(dir) => {
            if dir.is_dir() {
                Ok(Some(dir.to_path_buf()))
            } else {
                Err(CadError::InvalidInput(format!(
                    "font directory does not exist: {}",
                    dir.display()
                )))
            }
        }
        None => Ok(font_dir_candidates(exe)
            .into_iter()
            .find(|dir| dir.is_dir())),
    }
}
/// Ask fontconfig for the file backing `family`; `None` when fontconfig is
/// absent or the family resolves to nothing.
///
/// Unix (and Android) only: Windows and macOS resolve their own system fonts
/// from the font directories instead of `fc-match`.
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
pub(crate) fn fc_match(family: &str) -> Option<String> {
    let output = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", family])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8(output.stdout).ok()?;
    let path = path.trim();
    (!path.is_empty()).then(|| path.to_string())
}
/// One system default face candidate: its bare file name and bytes.
///
/// The name is what [`FontLoadReport::faces`] reports as the system default
/// row's `file`; the bytes are what the engine registers.
#[derive(Clone)]
pub struct SystemFontCandidate {
    pub name: String,
    pub bytes: Arc<[u8]>,
}
/// The final path segment of `path` (either separator).
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub(crate) fn file_basename(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}
/// The font technology an explicit file name suggests, for the face report.
pub(crate) fn kind_for_file(path: &Path) -> String {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("shx") => "shx".to_string(),
        Some("ttf" | "otf" | "woff") => "mesh".to_string(),
        _ => "unknown".to_string(),
    }
}
/// Best-effort system default faces, most specific first.
///
/// Entries the shaping engine cannot parse (for example a `.ttc` collection)
/// are skipped by the caller; this only collects candidates. Duplicate
/// `fc-match` answers for different families are collapsed.
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
pub fn system_default_fonts() -> Vec<SystemFontCandidate> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |path: &str| {
        if !seen.insert(path.to_string()) {
            return;
        }
        if let Ok(bytes) = std::fs::read(path) {
            out.push(SystemFontCandidate {
                name: file_basename(path),
                bytes: Arc::from(bytes.into_boxed_slice()),
            });
        }
    };
    for family in [
        "sans-serif",
        "DejaVu Sans",
        "Liberation Sans",
        "Noto Sans",
        "Arial",
    ] {
        if let Some(path) = fc_match(family) {
            push(&path);
        }
    }
    for path in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ] {
        push(path);
    }
    out
}
/// Windows: read the usual UI faces from the system font directory.
///
/// There is no `fc-match`; `%WINDIR%\Fonts` is the machine-wide directory and
/// `%LOCALAPPDATA%\Microsoft\Windows\Fonts` holds per-user installs. The
/// shaping engine skips anything it cannot parse (for example a `.ttc`
/// collection); this only collects candidates plus their file names.
#[cfg(target_os = "windows")]
pub fn system_default_fonts() -> Vec<SystemFontCandidate> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |path: &Path| {
        let shown = path.to_string_lossy();
        if !seen.insert(shown.to_string()) {
            return;
        }
        if let Ok(bytes) = std::fs::read(path) {
            out.push(SystemFontCandidate {
                name: file_basename(&shown),
                bytes: Arc::from(bytes.into_boxed_slice()),
            });
        }
    };
    let mut dirs = Vec::new();
    if let Some(windir) = std::env::var_os("WINDIR") {
        dirs.push(PathBuf::from(windir).join("Fonts"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(
            PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    for dir in dirs {
        for name in [
            "segoeui.ttf",
            "arial.ttf",
            "calibri.ttf",
            "tahoma.ttf",
            "verdana.ttf",
            "consola.ttf",
        ] {
            push(&dir.join(name));
        }
    }
    out
}
/// macOS: read the usual UI faces from the system font directories.
///
/// There is no `fc-match`; the machine-wide faces live in
/// `/System/Library/Fonts` (with supplemental faces under
/// `Supplemental/`) and the administrator-installed faces in `/Library/Fonts`.
/// The shaping engine skips anything it cannot parse (for example the many
/// `.ttc` collections and the variable-axis `SFNS.ttf`); this only collects
/// candidates plus their file names. System Integrity Protection guarantees
/// these paths exist and are readable on a stock install.
#[cfg(target_os = "macos")]
pub fn system_default_fonts() -> Vec<SystemFontCandidate> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |path: &str| {
        if !seen.insert(path.to_string()) {
            return;
        }
        if let Ok(bytes) = std::fs::read(path) {
            out.push(SystemFontCandidate {
                name: file_basename(path),
                bytes: Arc::from(bytes.into_boxed_slice()),
            });
        }
    };
    for path in [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/System/Library/Fonts/Helvetica.ttf",
        "/System/Library/Fonts/Geneva.ttf",
        "/System/Library/Fonts/Supplemental/Verdana.ttf",
        "/Library/Fonts/Arial.ttf",
    ] {
        push(path);
    }
    out
}
/// iOS: no host font directories are scanned.
///
/// The iOS carrier ships the staged CAD font package (`bundle.resources`) and
/// surfaces it through `HostOptions.fonts_dir`; sandbox access to system font
/// directories is not assumed. An empty candidate list is the honest answer and
/// the bundled package stays the fallback chain.
#[cfg(target_os = "ios")]
pub fn system_default_fonts() -> Vec<SystemFontCandidate> {
    Vec::new()
}
/// Cached, file-name-carrying [`system_default_fonts`] for the process.
///
/// Reading a large system collection (`NotoSansCJK.ttc` is ~19 MiB) on every
/// document open would be wasteful, so the candidates are materialised once.
pub fn cached_system_default_fonts() -> &'static Vec<SystemFontCandidate> {
    static CACHE: std::sync::OnceLock<Vec<SystemFontCandidate>> = std::sync::OnceLock::new();
    CACHE.get_or_init(system_default_fonts)
}
/// Best-effort system default face bytes, most specific first.
///
/// The bytes are clones of [`cached_system_default_fonts`], so a caller that
/// later passes them to [`load_engine_report`] keeps the file name.
pub fn system_default_candidates() -> Vec<Arc<[u8]>> {
    cached_system_default_fonts()
        .iter()
        .map(|candidate| Arc::clone(&candidate.bytes))
        .collect()
}
/// Cached [`system_default_candidates`] for the process.
pub fn cached_system_default_candidates() -> &'static Vec<Arc<[u8]>> {
    static CACHE: std::sync::OnceLock<Vec<Arc<[u8]>>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        cached_system_default_fonts()
            .iter()
            .map(|candidate| Arc::clone(&candidate.bytes))
            .collect()
    })
}
/// The bare file name of a cached system candidate, when `bytes` came from
/// [`system_default_candidates`]/[`cached_system_default_candidates`].
///
/// Identity is by `Arc` pointer, which is exact for the cached clones; a
/// caller passing unrelated bytes simply gets `None` (the report keeps the
/// row with `file: None` rather than inventing a name).
pub(crate) fn system_face_name(bytes: &Arc<[u8]>) -> Option<String> {
    cached_system_default_fonts()
        .iter()
        .find(|candidate| Arc::ptr_eq(&candidate.bytes, bytes))
        .map(|candidate| candidate.name.clone())
}
/// Build a shaping engine from the `fonts/` package, explicit entries and a
/// system default, or `None` when nothing is needed.
///
/// `requested` are the drawing's font keys, `text_needed` whether the drawing
/// contains text that must be shaped even though it names no font, `explicit`
/// the `--font` entries and `system_default` the ordered default-face
/// candidates. A drawing with neither text nor a named font installs nothing;
/// a text-bearing drawing always gets an engine so its glyphs resolve through
/// the fallback chain instead of being silently dropped.
///
/// This variant assumes [`TextLocale::Latin`]; use [`load_engine_report`]
/// with the locale derived from the drawing's code page.
pub fn load_engine(
    font_dir: Option<&Path>,
    requested: &[String],
    text_needed: bool,
    explicit: &[(String, PathBuf)],
    system_default: &[Arc<[u8]>],
) -> CadResult<Option<Arc<FontEngine>>> {
    Ok(load_engine_report(
        font_dir,
        requested,
        text_needed,
        explicit,
        system_default,
        TextLocale::Latin,
    )?
    .0)
}
