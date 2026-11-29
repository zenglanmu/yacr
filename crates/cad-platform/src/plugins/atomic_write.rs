#![allow(unused_imports, unused_macros)]
use super::*;

/// Replace `path` atomically (temp file in the same directory + rename).
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| io_reason(parent, error))?;
    let temp = parent.join(format!(
        ".{}.tmp-{}-{}",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("plugins.json"),
        std::process::id(),
        TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let write = (|| -> Result<(), String> {
        let mut file = fs::File::create(&temp).map_err(|error| io_reason(&temp, error))?;
        use std::io::Write;
        file.write_all(bytes)
            .map_err(|error| io_reason(&temp, error))?;
        file.sync_all().map_err(|error| io_reason(&temp, error))?;
        fs::rename(&temp, path).map_err(|error| io_reason(path, error))
    })();
    if write.is_err() {
        let _ = fs::remove_file(&temp);
    }
    write
}
