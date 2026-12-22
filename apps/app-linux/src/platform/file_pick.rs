//! The Linux local file chooser behind `cad_pick_file` (XREF Attach Browse and
//! other file-carrying dialogs).
//!
//! One call to [`portal_pick_file`] runs a **single-file** XDG desktop portal
//! chooser (`ashpd` `SelectedFiles::open_file()`) and returns the picked absolute
//! path, a cancellation, or an explicit failure.
//!
//! It is a blocking function on purpose: the shared picker
//! ([`cad_desktop_shell::file_pick::FilePicker`]) runs it on its own worker
//! thread, so the GTK main thread never blocks on the dialog.
//!
//! The request title is supplied by the caller (the dialog chrome localises it);
//! when absent or blank the shared catalogue title `linux.pick_file_title` is
//! used. The filter label comes from `linux.pick_file_filter` in the same
//! catalogue, selected through the host locale so the native dialog and the
//! WebView speak one language.

use cad_desktop_shell::file_pick::{FilePickOutcome, FilePickRequest};
use cad_ui_core::i18n::{host_locale_tag, MessageSource};

const KEY_TITLE: &str = "linux.pick_file_title";
const KEY_FILTER: &str = "linux.pick_file_filter";

/// The localized fallback title and filter label for this chooser.
fn labels() -> Result<(String, String), String> {
    let source = MessageSource::from_request(host_locale_tag());
    let catalog = source.catalog();
    let get = |key: &str| {
        catalog
            .get(key)
            .map(str::to_string)
            .ok_or_else(|| format!("i18n key missing: {key}"))
    };
    Ok((get(KEY_TITLE)?, get(KEY_FILTER)?))
}

/// Run the portal file chooser and classify the outcome.
///
/// A closed dialog (`ResponseError::Cancelled`) is [`FilePickOutcome::Cancelled`],
/// never a failure. A portal error, a non-local URI, an empty answer and a
/// relative path are [`FilePickOutcome::Failed`] with the reason relayed verbatim,
/// so the command can report `pick_file.failed: …` instead of pretending the
/// user cancelled. The extension filter is advisory (the portal offers those
/// globs; the later file read still validates the file type).
pub fn portal_pick_file(request: &FilePickRequest) -> FilePickOutcome {
    use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
    use ashpd::desktop::ResponseError;

    let (default_title, filter_label) = match labels() {
        Ok(labels) => labels,
        Err(error) => return FilePickOutcome::Failed(error),
    };
    let title = request
        .title
        .clone()
        .filter(|value| !value.is_empty())
        .unwrap_or(default_title);
    let filter = if request.extensions.is_empty() {
        None
    } else {
        let mut filter = FileFilter::new(filter_label.as_str());
        for extension in &request.extensions {
            filter = filter.glob(&super::case_insensitive_glob(extension));
        }
        Some(filter)
    };
    let result = pollster::block_on(async {
        let mut chooser = SelectedFiles::open_file()
            .title(title.as_str())
            .modal(true)
            // Single pick: one dialog is one chosen file.
            .multiple(false);
        if let Some(filter) = filter {
            chooser = chooser.filter(filter);
        }
        chooser.send().await?.response()
    });
    match result {
        Ok(files) => match files.uris().first() {
            Some(uri) => match uri.to_file_path() {
                Ok(path) if path.is_absolute() => {
                    FilePickOutcome::Path(path.to_string_lossy().into_owned())
                }
                Ok(path) => FilePickOutcome::Failed(format!(
                    "the portal returned a relative path: {}",
                    path.display()
                )),
                Err(_) => {
                    FilePickOutcome::Failed("the portal returned a non-local location".to_string())
                }
            },
            // A file-mode pick with no URI is not a cancel: nothing was chosen
            // and nothing said so.
            None => FilePickOutcome::Failed("the portal returned no file".to_string()),
        },
        Err(ashpd::Error::Response(ResponseError::Cancelled)) => FilePickOutcome::Cancelled,
        Err(error) => FilePickOutcome::Failed(error.to_string()),
    }
}
