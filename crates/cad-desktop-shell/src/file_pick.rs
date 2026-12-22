//! The local **file picker** shell capability (`cad_pick_file`).
//!
//! A dialog that names a local file (XREF Attach Browse first) asks the host for
//! one local absolute path. The chooser is platform I/O (Linux: the XDG desktop
//! portal), so it is injected as a closure by each concrete host; this module
//! owns only the parts that must not be re-spelled per carrier:
//!
//! * **request normalisation** — the optional dialog title is flattened and
//!   bounded, and the optional extension list is trimmed, ASCII-lowercased,
//!   validated (`[a-z0-9]{1,16}`), de-duplicated and capped at 8 entries. An
//!   invalid list is refused by `pick_file.invalid_filter: …` before a worker
//!   starts;
//! * **single-flight admission** — one pick at a time, exactly like the folder
//!   picker in [`crate::directory`];
//! * the **pending slot** — a worker thread (`react-file-chooser`) runs the
//!   blocking portal call and publishes one terminal [`FilePickOutcome`] into a
//!   capacity-1 slot; the owner tick drains it ([`FilePicker::drain`]) and hands
//!   the answer to the waiting IPC call;
//! * the **answer vocabulary** — a cancelled dialog is `null`, a failed chooser
//!   is an explicit `pick_file.failed: …` error (never a silent `null`), and a
//!   carrier that installs no picker refuses with `unsupported-runtime: pick_file`
//!   before any thread starts.
//!
//! Which constant belongs to which case lives in `cad_ui_core::session::file_pick`,
//! so the TS transport, the web refusal and this host cannot drift.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use cad_ui_core::session::{
    pick_file_failed, pick_file_invalid_filter, PICK_FILE_BUSY, PICK_FILE_LOST,
    UNSUPPORTED_PICK_FILE,
};

/// The most extensions one chooser request may carry (after de-duplication).
pub const MAX_PICK_FILE_EXTENSIONS: usize = 8;

/// The longest accepted extension (after normalisation).
pub const MAX_PICK_FILE_EXTENSION_LEN: usize = 16;

/// The longest dialog title kept (in `char`s) after control characters are
/// removed.
pub const MAX_PICK_FILE_TITLE_CHARS: usize = 120;

/// One normalised file-pick request, as the chooser receives it.
///
/// `title` is `None` when the caller supplied nothing usable: the concrete host
/// then falls back to its own catalog title. `extensions` is empty when the
/// chooser should offer no extension filter (the user can pick any file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePickRequest {
    pub title: Option<String>,
    pub extensions: Vec<String>,
}

impl FilePickRequest {
    /// Validate and normalise a raw request from the IPC arguments.
    ///
    /// The title loses control characters and surrounding/duplicate whitespace
    /// and is bounded at [`MAX_PICK_FILE_TITLE_CHARS`]; a blank result is `None`.
    /// Each extension is trimmed, ASCII-lowercased and must match
    /// `[a-z0-9]{1,16}`; duplicates are dropped and at most
    /// [`MAX_PICK_FILE_EXTENSIONS`] distinct entries are kept. An invalid entry or
    /// an over-long list is refused with `pick_file.invalid_filter: …`.
    pub fn new(title: Option<String>, extensions: Option<Vec<String>>) -> Result<Self, String> {
        Ok(Self {
            title: clean_title(title),
            extensions: normalize_extensions(extensions)?,
        })
    }
}

fn clean_title(title: Option<String>) -> Option<String> {
    let raw = title?;
    let flattened: String = raw
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    let collapsed = flattened.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    let bounded: String = collapsed.chars().take(MAX_PICK_FILE_TITLE_CHARS).collect();
    let bounded = bounded.trim_end();
    if bounded.is_empty() {
        None
    } else {
        Some(bounded.to_string())
    }
}

fn normalize_extensions(extensions: Option<Vec<String>>) -> Result<Vec<String>, String> {
    let Some(extensions) = extensions else {
        return Ok(Vec::new());
    };
    let mut normalized: Vec<String> = Vec::new();
    for raw in extensions {
        let candidate = raw.trim().to_ascii_lowercase();
        let valid = !candidate.is_empty()
            && candidate.len() <= MAX_PICK_FILE_EXTENSION_LEN
            && candidate
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
        if !valid {
            return Err(pick_file_invalid_filter(&format!(
                "extension {raw:?} must be 1-{MAX_PICK_FILE_EXTENSION_LEN} ASCII letters or digits"
            )));
        }
        if normalized.iter().any(|existing| existing == &candidate) {
            continue;
        }
        if normalized.len() >= MAX_PICK_FILE_EXTENSIONS {
            return Err(pick_file_invalid_filter(&format!(
                "at most {MAX_PICK_FILE_EXTENSIONS} extensions are allowed"
            )));
        }
        normalized.push(candidate);
    }
    Ok(normalized)
}

/// One finished file pick, before it is mapped to the command's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilePickOutcome {
    /// The user chose this absolute path.
    Path(String),
    /// The user closed the dialog: a real answer (`null`), not a failure.
    Cancelled,
    /// The chooser ran and failed; the reason is the host's technical text.
    Failed(String),
}

/// What the waiting command receives: `Ok(Some(path))`, `Ok(None)` (cancelled) or
/// an explicit `pick_file.failed: …` error.
pub type FilePickAnswer = Result<Option<String>, String>;

/// The receiving end of one admitted pick, resolved by the owner tick.
pub type FilePickReceiver = Receiver<FilePickAnswer>;

/// The blocking chooser a concrete host injects (`Send + Sync` so the worker
/// thread can own a clone).
pub type FilePickChooser = Arc<dyn Fn(&FilePickRequest) -> FilePickOutcome + Send + Sync>;

/// Single-flight + pending-slot state, guarded by one mutex so admission and the
/// terminal hand-off cannot interleave.
///
/// `busy` covers admission until the owner tick takes the terminal; a worker
/// publishes the outcome but never touches `busy`, so a stale worker cannot
/// unlock a newer request.
#[derive(Default)]
struct PickState {
    busy: bool,
    /// The one accepted terminal awaiting the tick (capacity 1).
    terminal: Option<FilePickOutcome>,
    /// The admitted call's channel; `None` when no request is in flight.
    waiter: Option<Sender<FilePickAnswer>>,
}

/// A native file picker over one injected chooser.
pub struct FilePicker {
    chooser: FilePickChooser,
    state: Arc<Mutex<PickState>>,
}

impl FilePicker {
    /// A picker whose worker runs `chooser` on its own thread.
    pub fn new(chooser: FilePickChooser) -> Arc<Self> {
        Arc::new(Self {
            chooser,
            state: Arc::new(Mutex::new(PickState::default())),
        })
    }

    /// Admit one pick and start its worker; the returned receiver resolves when
    /// the owner tick drains the terminal.
    ///
    /// A refusal (another pick in flight, or a thread that could not start) is
    /// explicit and leaves no half-admitted state behind.
    pub fn begin(&self, request: FilePickRequest) -> Result<FilePickReceiver, String> {
        let (sender, receiver) = channel();
        {
            let mut state = self
                .state
                .lock()
                .map_err(|_| pick_file_failed("the picker lock is poisoned"))?;
            if state.busy {
                return Err(PICK_FILE_BUSY.to_string());
            }
            state.busy = true;
            state.waiter = Some(sender);
        }
        let chooser = self.chooser.clone();
        let state = self.state.clone();
        let spawned = std::thread::Builder::new()
            .name("react-file-chooser".into())
            .spawn(move || {
                let outcome = chooser(&request);
                // Publish only; `busy` stays set until the tick drains it.
                if let Ok(mut state) = state.lock() {
                    state.terminal = Some(outcome);
                }
            });
        if let Err(error) = spawned {
            // The worker never started, so no terminal can arrive: release the
            // admission this call just took.
            if let Ok(mut state) = self.state.lock() {
                state.busy = false;
                state.waiter = None;
            }
            return Err(pick_file_failed(&format!(
                "the chooser thread could not start: {error}"
            )));
        }
        Ok(receiver)
    }

    /// Drain a finished pick (owner tick). Returns whether an answer was handed
    /// over; a second call for the same pick returns `false` (capacity 1).
    pub fn drain(&self) -> bool {
        let (answer, waiter) = {
            let Ok(mut state) = self.state.lock() else {
                return false;
            };
            let Some(outcome) = state.terminal.take() else {
                return false;
            };
            state.busy = false;
            (answer_for(outcome), state.waiter.take())
        };
        match waiter {
            Some(waiter) => {
                // The admitted call may already be gone (the frontend closed):
                // a dropped receiver is not an error here.
                let _ = waiter.send(answer);
                true
            }
            None => false,
        }
    }

    /// The refusal a carrier without a picker answers with. Kept next to the
    /// picker so a host that installs none has one spelling for it.
    pub fn unsupported() -> String {
        UNSUPPORTED_PICK_FILE.to_string()
    }

    /// The answer when the admitted call's channel is gone before the tick ran.
    pub fn lost() -> String {
        PICK_FILE_LOST.to_string()
    }
}

/// Map one terminal outcome onto the command's answer.
///
/// The mapping is the whole "cancel is not a failure" contract, so it is one
/// function (and is unit-tested directly).
pub fn answer_for(outcome: FilePickOutcome) -> FilePickAnswer {
    match outcome {
        FilePickOutcome::Path(path) => Ok(Some(path)),
        FilePickOutcome::Cancelled => Ok(None),
        FilePickOutcome::Failed(reason) => Err(pick_file_failed(&reason)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Run `picker.drain()` until the worker's terminal lands (bounded), so a
    /// fast unit test cannot race the worker thread.
    fn drain_until_ready(picker: &FilePicker) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if picker.drain() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("the chooser worker never published a terminal");
    }

    fn picker(outcome: FilePickOutcome) -> Arc<FilePicker> {
        FilePicker::new(Arc::new(move |_| outcome.clone()))
    }

    fn request() -> FilePickRequest {
        FilePickRequest::new(
            Some("Attach Reference".to_string()),
            Some(vec!["dwg".to_string()]),
        )
        .expect("the request is valid")
    }

    #[test]
    fn a_cancelled_dialog_answers_null_and_not_an_error() {
        let picker = picker(FilePickOutcome::Cancelled);
        let receiver = picker.begin(request()).expect("admitted");
        drain_until_ready(&picker);
        let answer = receiver.recv().expect("the tick delivered the answer");
        assert_eq!(answer, Ok(None), "cancel is a real `null`, not a failure");
    }

    #[test]
    fn a_chosen_file_answers_its_absolute_path() {
        let picker = picker(FilePickOutcome::Path("/projects/refs/base.dwg".to_string()));
        let receiver = picker.begin(request()).expect("admitted");
        drain_until_ready(&picker);
        assert_eq!(
            receiver.recv().expect("delivered"),
            Ok(Some("/projects/refs/base.dwg".to_string()))
        );
    }

    #[test]
    fn a_portal_failure_is_an_explicit_error_never_a_null() {
        let picker = picker(FilePickOutcome::Failed("portal unavailable".to_string()));
        let receiver = picker.begin(request()).expect("admitted");
        drain_until_ready(&picker);
        let answer = receiver.recv().expect("delivered");
        let error = answer.expect_err("a failure is not `Ok`, so it cannot read as cancel");
        assert_eq!(error, "pick_file.failed: portal unavailable");
        assert_ne!(error, UNSUPPORTED_PICK_FILE);
    }

    #[test]
    fn one_pick_at_a_time_and_the_slot_drains_once() {
        let picker = picker(FilePickOutcome::Path("/tmp/x.dwg".to_string()));
        let receiver = picker.begin(request()).expect("first admitted");
        let busy = picker
            .begin(request())
            .expect_err("a second pick must be refused");
        assert_eq!(busy, PICK_FILE_BUSY);

        drain_until_ready(&picker);
        assert!(!picker.drain(), "the slot drains exactly once");
        assert_eq!(
            receiver.recv().expect("delivered"),
            Ok(Some("/tmp/x.dwg".into()))
        );

        // The admission is free again after the tick took the terminal.
        let next = picker.begin(request()).expect("a new pick is admitted");
        drain_until_ready(&picker);
        assert_eq!(
            next.recv().expect("delivered"),
            Ok(Some("/tmp/x.dwg".into()))
        );
    }

    #[test]
    fn a_worker_that_never_published_is_not_reported_as_cancel() {
        // The command maps a dropped channel to the lost marker, never `Ok(None)`.
        assert_eq!(
            FilePicker::lost(),
            "pick_file.lost: the chooser stopped without an answer"
        );
        assert!(!FilePicker::lost().contains("cancelled"));
    }

    #[test]
    fn a_carrier_without_a_picker_refuses_by_marker() {
        assert_eq!(FilePicker::unsupported(), "unsupported-runtime: pick_file");
    }

    #[test]
    fn the_chooser_receives_the_normalised_request() {
        let seen = Arc::new(Mutex::new(None));
        let recorded = seen.clone();
        let picker = FilePicker::new(Arc::new(move |request| {
            *recorded.lock().unwrap() = Some(request.clone());
            FilePickOutcome::Cancelled
        }));
        let receiver = picker
            .begin(
                FilePickRequest::new(
                    Some("  Select\n\tfile  ".to_string()),
                    Some(vec![
                        " DWG ".to_string(),
                        "dxf".to_string(),
                        "dwg".to_string(),
                    ]),
                )
                .expect("valid"),
            )
            .expect("admitted");
        drain_until_ready(&picker);
        let _ = receiver.recv().expect("delivered");
        let seen = seen.lock().unwrap().clone().expect("the chooser ran");
        assert_eq!(seen.title.as_deref(), Some("Select file"));
        assert_eq!(seen.extensions, vec!["dwg".to_string(), "dxf".to_string()]);
    }

    #[test]
    fn a_request_sanitises_its_title_and_rejects_bad_extensions() {
        let blank = FilePickRequest::new(Some(" \n\t\u{0007} ".to_string()), None).unwrap();
        assert_eq!(blank.title, None, "a blank title means the catalog default");
        assert!(blank.extensions.is_empty());

        let long = FilePickRequest::new(Some("a".repeat(200)), None).unwrap();
        assert_eq!(
            long.title.as_deref().map(str::len),
            Some(MAX_PICK_FILE_TITLE_CHARS)
        );

        let normalised = FilePickRequest::new(
            None,
            Some(vec![
                " DWG ".to_string(),
                "dxf".to_string(),
                "dwg".to_string(),
                "A1".to_string(),
            ]),
        )
        .unwrap();
        assert_eq!(
            normalised.extensions,
            vec!["dwg".to_string(), "dxf".to_string(), "a1".to_string()],
            "trimmed, ASCII-lowercased and de-duplicated in first-seen order"
        );

        for bad in [
            "",
            "   ",
            ".dwg",
            "dw-g",
            "dw_g",
            "dwg/",
            "toolongextension17",
            "é",
        ] {
            let error = FilePickRequest::new(None, Some(vec![bad.to_string()]))
                .expect_err("the extension must be refused");
            assert!(
                error.starts_with("pick_file.invalid_filter: "),
                "{bad:?} -> {error}"
            );
        }

        let nine: Vec<String> = (0..9).map(|index| format!("e{index}")).collect();
        let error = FilePickRequest::new(None, Some(nine))
            .expect_err("at most eight extensions are accepted");
        assert!(error.starts_with("pick_file.invalid_filter: "), "{error}");

        let eight: Vec<String> = (0..8).map(|index| format!("e{index}")).collect();
        let accepted = FilePickRequest::new(None, Some(eight)).expect("eight is the cap");
        assert_eq!(accepted.extensions.len(), MAX_PICK_FILE_EXTENSIONS);
    }
}
