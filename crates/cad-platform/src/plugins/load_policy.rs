impl PluginStore for FsPluginStore {
    fn load_policy(&self) -> Result<Option<String>, String> {
        let path = self.policy_path();
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io_reason(&path, error)),
        }
    }

    fn save_policy(&self, policy_json: &str) -> Result<(), String> {
        let path = self.policy_path();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|error| io_reason(parent, error))?;
            }
        }
        atomic_write(&path, policy_json.as_bytes())
    }

    fn scan(&self) -> PluginScan {
        let mut scan = PluginScan::default();
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return scan,
            Err(error) => {
                scan.diagnostics.push(format!(
                    "{PLUGIN_SCAN_FAILED_REASON}: {}: {error}",
                    self.root.display()
                ));
                return scan;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    scan.diagnostics.push(format!(
                        "{PLUGIN_SCAN_FAILED_REASON}: {}: {error}",
                        self.root.display()
                    ));
                    continue;
                }
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                scan.diagnostics.push(format!(
                    "{PLUGIN_SCAN_FAILED_REASON}: non-UTF-8 entry under {}",
                    self.root.display()
                ));
                continue;
            };
            // Internal temp directories are not plugins.
            if name.starts_with('.') {
                continue;
            }
            if !is_safe_plugin_id(name) {
                scan.diagnostics
                    .push(format!("{PLUGIN_INVALID_ID_REASON}: {name}"));
                continue;
            }
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(error) => {
                    let path = entry.path();
                    scan.diagnostics.push(io_reason(&path, error));
                    continue;
                }
            };
            if file_type.is_symlink() {
                scan.diagnostics.push(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    entry.path().display()
                ));
                continue;
            }
            if !file_type.is_dir() {
                scan.diagnostics.push(format!(
                    "{PLUGIN_SCAN_FAILED_REASON}: {} is not a directory",
                    entry.path().display()
                ));
                continue;
            }
            let manifest_path = entry.path().join(PLUGIN_MANIFEST_FILE);
            match fs::symlink_metadata(&manifest_path) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    scan.diagnostics.push(format!(
                        "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                        manifest_path.display()
                    ));
                    continue;
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    // A directory that holds only `config.json` is a bundled
                    // plugin's config directory, not an installed decoder.
                    let entry_path = entry.path().join(PLUGIN_ENTRY_FILE);
                    let config_path = entry.path().join(PLUGIN_CONFIG_FILE);
                    if !entry_path.exists() && config_path.is_file() {
                        continue;
                    }
                    scan.diagnostics
                        .push(format!("{PLUGIN_MANIFEST_MISSING_REASON}: {name}"));
                    scan.plugins.push(InstalledPluginRecord {
                        id: name.to_string(),
                        manifest: None,
                    });
                    continue;
                }
                Err(error) => {
                    scan.diagnostics.push(io_reason(&manifest_path, error));
                    continue;
                }
            }
            match fs::read_to_string(&manifest_path) {
                Ok(manifest) => scan.plugins.push(InstalledPluginRecord {
                    id: name.to_string(),
                    manifest: Some(manifest),
                }),
                Err(error) => {
                    scan.diagnostics.push(io_reason(&manifest_path, error));
                    scan.plugins.push(InstalledPluginRecord {
                        id: name.to_string(),
                        manifest: None,
                    });
                }
            }
        }
        scan.plugins.sort_by(|left, right| left.id.cmp(&right.id));
        scan
    }

    fn read_entry(&self, id: &str) -> Result<Vec<u8>, String> {
        let dir = self.plugin_dir(id)?;
        Self::refuse_symlink(&dir)?;
        let path = dir.join(PLUGIN_ENTRY_FILE);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    path.display()
                ));
            }
            Ok(metadata) if metadata.len() > MAX_PLUGIN_BYTES as u64 => {
                return Err(PLUGIN_PAYLOAD_TOO_LARGE_REASON.to_string());
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(format!("{PLUGIN_ENTRY_MISSING_REASON}: {id}"));
            }
            Err(error) => return Err(io_reason(&path, error)),
        }
        let bytes = fs::read(&path).map_err(|error| io_reason(&path, error))?;
        if bytes.len() > MAX_PLUGIN_BYTES {
            return Err(PLUGIN_PAYLOAD_TOO_LARGE_REASON.to_string());
        }
        Ok(bytes)
    }

    fn read_config(&self, id: &str) -> Result<Option<String>, String> {
        let dir = self.plugin_dir(id)?;
        match fs::symlink_metadata(&dir) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    dir.display()
                ));
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(format!(
                    "{PLUGIN_IO_REASON}: {} is not a directory",
                    dir.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_reason(&dir, error)),
        }
        let path = dir.join(PLUGIN_CONFIG_FILE);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    path.display()
                ));
            }
            Ok(metadata) if metadata.len() > MAX_PLUGIN_CONFIG_BYTES as u64 => {
                return Err(PLUGIN_CONFIG_TOO_LARGE_REASON.to_string());
            }
            Ok(metadata) if !metadata.is_file() => {
                return Err(format!(
                    "{PLUGIN_IO_REASON}: {} is not a file",
                    path.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_reason(&path, error)),
        }
        let bytes = fs::read(&path).map_err(|error| io_reason(&path, error))?;
        if bytes.len() > MAX_PLUGIN_CONFIG_BYTES {
            return Err(PLUGIN_CONFIG_TOO_LARGE_REASON.to_string());
        }
        let text = String::from_utf8(bytes)
            .map_err(|error| format!("{PLUGIN_IO_REASON}: {}: {error}", path.display()))?;
        Ok(Some(text))
    }

    fn write_config(&self, id: &str, config_json: &str) -> Result<(), String> {
        let dir = self.plugin_dir(id)?;
        if config_json.len() > MAX_PLUGIN_CONFIG_BYTES {
            return Err(PLUGIN_CONFIG_TOO_LARGE_REASON.to_string());
        }
        fs::create_dir_all(&self.root).map_err(|error| io_reason(&self.root, error))?;
        match fs::symlink_metadata(&dir) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    dir.display()
                ));
            }
            Ok(metadata) if !metadata.is_dir() => {
                return Err(format!(
                    "{PLUGIN_IO_REASON}: {} is not a directory",
                    dir.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&dir).map_err(|error| io_reason(&dir, error))?;
            }
            Err(error) => return Err(io_reason(&dir, error)),
        }
        let path = dir.join(PLUGIN_CONFIG_FILE);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                    path.display()
                ));
            }
            Ok(metadata) if !metadata.is_file() => {
                return Err(format!(
                    "{PLUGIN_IO_REASON}: {} is not a file",
                    path.display()
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_reason(&path, error)),
        }
        atomic_write_private(&path, config_json.as_bytes())
    }

    fn write_plugin(&self, id: &str, manifest_json: &str, entry: &[u8]) -> Result<(), String> {
        let dir = self.plugin_dir(id)?;
        if entry.len() > MAX_PLUGIN_BYTES {
            return Err(PLUGIN_PAYLOAD_TOO_LARGE_REASON.to_string());
        }
        fs::create_dir_all(&self.root).map_err(|error| io_reason(&self.root, error))?;
        if fs::symlink_metadata(&dir).is_ok() {
            return Err(format!("{PLUGIN_ALREADY_INSTALLED_REASON}: {id}"));
        }
        // Same filesystem as the destination so the rename is atomic.
        let temp = self.root.join(format!(
            ".tmp-{id}-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&temp).map_err(|error| io_reason(&temp, error))?;
        let write = (|| -> Result<(), String> {
            let entry_path = temp.join(PLUGIN_ENTRY_FILE);
            let mut file =
                fs::File::create(&entry_path).map_err(|error| io_reason(&entry_path, error))?;
            use std::io::Write;
            file.write_all(entry)
                .map_err(|error| io_reason(&entry_path, error))?;
            file.sync_all()
                .map_err(|error| io_reason(&entry_path, error))?;
            let manifest_path = temp.join(PLUGIN_MANIFEST_FILE);
            fs::write(&manifest_path, manifest_json)
                .map_err(|error| io_reason(&manifest_path, error))?;
            fs::rename(&temp, &dir).map_err(|error| io_reason(&dir, error))
        })();
        if write.is_err() {
            let _ = fs::remove_dir_all(&temp);
        }
        write
    }

    fn remove_plugin(&self, id: &str) -> Result<(), String> {
        let dir = self.plugin_dir(id)?;
        match fs::symlink_metadata(&dir) {
            Ok(metadata) if metadata.file_type().is_symlink() => Err(format!(
                "{PLUGIN_UNSAFE_PATH_REASON}: {} is a symlink",
                dir.display()
            )),
            Ok(metadata) if metadata.is_dir() => {
                fs::remove_dir_all(&dir).map_err(|error| io_reason(&dir, error))
            }
            Ok(_) => Err(format!("{PLUGIN_NOT_INSTALLED_REASON}: {id}")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Err(format!("{PLUGIN_NOT_INSTALLED_REASON}: {id}"))
            }
            Err(error) => Err(io_reason(&dir, error)),
        }
    }
}
/// Monotonic suffix so two concurrent writes never share a temp path.
pub(crate) static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
