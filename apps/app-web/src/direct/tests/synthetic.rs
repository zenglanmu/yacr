#![allow(unused_imports, unused_macros)]
use super::*;

/// The compiled-in synthetic fixture: four `LINE`s, no text and no raster image.
pub(crate) const SYNTHETIC: &[u8] =
    include_bytes!("../../../../../fixtures/dwg/synthetic-four-lines.dwg");
pub(crate) const SYNTHETIC_LABEL: &str = "synthetic-four-lines.dwg";
/// A monotonic millisecond clock (the host-target stand-in for
/// `performance.now()`), so the session's request pump sees a real progression.
pub(crate) fn monotonic_clock() -> RequestClock {
    let millis = Cell::new(0.0_f64);
    Rc::new(move || {
        let now = millis.get();
        millis.set(now + 0.05);
        now
    })
}
/// A fresh copy of the drawing the browser carrier opens.
///
/// Every case starts from this, so a mutating request cannot leak into the next
/// comparison.
pub(crate) fn session() -> CadSession {
    let platform = crate::platform::BrowserPlatform::new();
    let options = HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: false,
        drawing: None,
        // test fixture: the synthetic bytes are opened explicitly afterwards
        document_at_start: StartDocument::Demo,
        size: [800.0, 600.0],
    };
    // The carrier's surface must be reported before the session is built: the open
    // funnel validates canvas metrics against it, and an unmapped surface would
    // make every later host request an explicit `Cancelled` instead of the real
    // verdict this matrix compares.
    platform.surface().report([800.0, 600.0], 1.0);
    let session = CadSession::from_bytes(
        options,
        platform.host_platform(cad_platform::HostCapabilities::default()),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        cad_ui_core::session::BytesDocument::new(SYNTHETIC_LABEL, SYNTHETIC),
    )
    .expect("the synthetic fixture opens from bytes");
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");
    session
}

// ---------------------------------------------------------------------------
// The desktop-shaped sink: a `ShellState` command queue plus the bounded family
// ---------------------------------------------------------------------------
/// The host's bounded queue family, wired exactly as `Shared::queue_sink` wires it.
pub(crate) struct Queues {
    shell: ShellState,
    tool_parameters: Vec<(ToolParameter, ToolValue)>,
    tool_inputs: VecDeque<cad_ui_core::session::wire::ToolInputRequest>,
    tool_texts: Vec<String>,
    selected_texts: Vec<String>,
    selected_properties: Vec<(String, String)>,
    standard_views: VecDeque<StandardView>,
    set_views: VecDeque<ViewPlacement>,
    pub(crate) orbits: VecDeque<OrbitDelta>,
    setting_writes: VecDeque<(CadSettingKey, CadSettingValue)>,
    layer_writes: VecDeque<CadLayerWrite>,
    application_domains: VecDeque<String>,
    /// `cad_api_submit` — the plugin-API mutation queue (`Shared::cad_api_calls`).
    pub(crate) api_calls: VecDeque<CadApiSubmission>,
    /// `cad_api_poll` — completed outcomes (`Shared::cad_api_results`).
    api_results: Vec<CadApiOutcome>,
    /// `cad_select_entities` — queued selection replacements
    /// (`Shared::cad_selection_requests`).
    selection_requests: VecDeque<Vec<cad_ui_core::session::EntityId>>,
    cad_mode: bool,
    modal_open: bool,
}
impl Queues {
    pub(crate) fn new(cad_mode: bool, modal_open: bool) -> Self {
        Self {
            shell: ShellState::new(cad_mode),
            tool_parameters: Vec::new(),
            tool_inputs: VecDeque::new(),
            tool_texts: Vec::new(),
            selected_texts: Vec::new(),
            selected_properties: Vec::new(),
            standard_views: VecDeque::new(),
            set_views: VecDeque::new(),
            orbits: VecDeque::new(),
            setting_writes: VecDeque::new(),
            layer_writes: VecDeque::new(),
            application_domains: VecDeque::new(),
            api_calls: VecDeque::new(),
            api_results: Vec::new(),
            selection_requests: VecDeque::new(),
            cad_mode,
            modal_open,
        }
    }

    /// The sink view over these queues (the desktop's `Shared::queue_sink`).
    pub(crate) fn sink(&mut self) -> QueueSink<'_> {
        QueueSink::new(
            self.cad_mode,
            self.modal_open,
            QueueFamily {
                commands: &mut self.shell.cad_commands,
                tool_parameters: &mut self.tool_parameters,
                tool_inputs: &mut self.tool_inputs,
                tool_texts: &mut self.tool_texts,
                selected_texts: &mut self.selected_texts,
                selected_properties: &mut self.selected_properties,
                standard_views: &mut self.standard_views,
                set_views: &mut self.set_views,
                orbits: &mut self.orbits,
                setting_writes: &mut self.setting_writes,
                layer_writes: &mut self.layer_writes,
                application_domains: &mut self.application_domains,
                api_calls: &mut self.api_calls,
                api_results: &mut self.api_results,
                selection_requests: &mut self.selection_requests,
            },
        )
    }

    /// Whether anything at all was queued (i.e. the gate admitted the request).
    fn is_empty(&self) -> bool {
        self.shell.cad_commands.is_empty()
            && self.tool_parameters.is_empty()
            && self.tool_texts.is_empty()
            && self.selected_texts.is_empty()
            && self.selected_properties.is_empty()
            && self.standard_views.is_empty()
            && self.set_views.is_empty()
            && self.orbits.is_empty()
            && self.setting_writes.is_empty()
            && self.layer_writes.is_empty()
            && self.application_domains.is_empty()
            && self.selection_requests.is_empty()
            && self.api_calls.is_empty()
    }

    /// The **owner tick**: apply everything queued, in admission order, through the
    /// same `CadSession` funnels the desktop tick uses.
    ///
    /// Returns the first refusal (a real one is never swallowed).
    pub(crate) fn drain(&mut self, session: &CadSession) -> Result<(), String> {
        for command in &self.shell.cad_commands {
            session.command(command)?;
        }
        for (parameter, value) in &self.tool_parameters {
            session.set_tool_parameter(*parameter, *value)?;
        }
        for text in &self.tool_texts {
            session.set_tool_text(text)?;
        }
        for text in &self.selected_texts {
            session.set_selected_text(text)?;
        }
        for (key, value) in &self.selected_properties {
            session.set_selected_property(key, value)?;
        }
        for ids in &self.selection_requests {
            session.select_entities(ids)?;
        }
        for view in &self.standard_views {
            session.standard_view(*view)?;
        }
        for placement in &self.set_views {
            session.set_view(*placement)?;
        }
        for delta in std::mem::take(&mut self.orbits) {
            session.apply_orbit(delta)?;
        }
        for (key, value) in &self.setting_writes {
            session.apply_setting(*key, value.clone())?;
        }
        for write in &self.layer_writes {
            write.apply(session)?;
        }
        // The plugin-API lane: answered by the session on this thread exactly as
        // the owner tick's `drain_api_calls` does, then published for the poll.
        for call in std::mem::take(&mut self.api_calls) {
            if let Some(outcome) = session.submit_api_call(call) {
                cad_ui_core::session::push_api_result(&mut self.api_results, outcome);
            }
        }
        for outcome in session.api_prompt_results() {
            cad_ui_core::session::push_api_result(&mut self.api_results, outcome);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// The comparison
// ---------------------------------------------------------------------------
/// Whether the shared gate admitted the request, and if not, why.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Admission {
    /// Refused before (or while decoding, i.e. before) the sink: nothing stored.
    Refused(String),
    /// The gate admitted it; the sink was reached.
    Admitted,
}
/// One path's answer for one request.
#[derive(Debug, PartialEq)]
pub(crate) struct Run {
    pub(crate) admission: Admission,
    /// The wire answer, when the call returned one.
    ack: Option<Value>,
    /// What applying the request produced (the session's own verdict).
    pub(crate) applied: Result<(), String>,
}
impl Run {
    /// Compare two runs, allowing the acknowledged-vs-refused timing difference
    /// only in the case it is inherent to.
    fn assert_same(&self, other: &Run, case: &str) {
        assert_eq!(
            self.admission, other.admission,
            "admission verdict differs for {case}"
        );
        assert_eq!(
            self.applied, other.applied,
            "session verdict differs for {case}"
        );
        if self.applied.is_ok() {
            assert_eq!(self.ack, other.ack, "wire answer differs for {case}");
        }
    }
}
/// The **queue** path: dispatch into [`Queues`], then drain like the owner tick.
///
/// The read seam is populated **before** the dispatch, exactly as an owner tick
/// leaves the desktop's mirror: the same session's own projections stand in for
/// `Shared::cad_settings`/`cad_layers`/`cad_fonts`/`cad_api_snapshot`. Without
/// that, a reads command could only ever be compared as `cad_waiting` on this
/// path and the comparison would prove nothing about the answer.
pub(crate) fn via_queue(name: &str, args: &str, gates: (bool, bool)) -> Run {
    let session = session();
    let mut queues = Queues::new(gates.0, gates.1);
    let settings = session.settings();
    let layers = session.layers();
    let fonts = session.fonts();
    let api_snapshot = session.api_snapshot();
    let reads = QueueReads::new(
        Some(&settings),
        Some(&layers),
        Some(&fonts),
        Some(&api_snapshot),
    );
    let mut popups = NoPopups;
    let result = {
        let mut sink = queues.sink();
        dispatch(name, args, &mut sink, &reads, &mut popups)
    };
    match result {
        Ok(ack) => Run {
            admission: Admission::Admitted,
            ack: Some(ack),
            applied: queues.drain(&session),
        },
        Err(error) => {
            assert!(
                queues.is_empty(),
                "{case} was refused but something was queued",
                case = name
            );
            Run {
                admission: Admission::Refused(error),
                ack: None,
                applied: Ok(()),
            }
        }
    }
}
/// The **direct** path: dispatch into a [`DirectSink`] over a live session.
pub(crate) fn via_direct(name: &str, args: &str, gates: (bool, bool)) -> Run {
    let session = session();
    let mut sink = DirectSink::with_gates(&session, gates.0, gates.1);
    let mut popups = NoPopups;
    let result = dispatch(
        name,
        args,
        &mut sink,
        &DirectReads::new(&session),
        &mut popups,
    );
    match result {
        Ok(ack) => Run {
            admission: Admission::Admitted,
            ack: Some(ack),
            applied: Ok(()),
        },
        Err(error) => {
            // The sink records what an *apply* produced, so a refusal it did not
            // produce must have come from the shared gate.
            match sink.take_refusal() {
                Some(refusal) => {
                    assert_eq!(
                        refusal, error,
                        "the direct sink's refusal must be the returned one ({name})"
                    );
                    Run {
                        admission: Admission::Admitted,
                        ack: None,
                        applied: Err(error),
                    }
                }
                None => Run {
                    admission: Admission::Refused(error),
                    ack: None,
                    applied: Ok(()),
                },
            }
        }
    }
}
/// One request, driven through both paths and compared.
///
/// Returns the two runs so the matrix can assert it really covered every outcome
/// shape (a suite that only ever saw one bucket would prove nothing).
pub(crate) fn compare(case: &str, name: &str, args: &str, gates: (bool, bool)) -> (Run, Run) {
    let desktop = via_queue(name, args, gates);
    let canvas = via_direct(name, args, gates);
    desktop.assert_same(&canvas, &format!("{case} [{name} {args}]"));
    (desktop, canvas)
}
#[test]
pub(crate) fn the_envelope_is_one_shape_for_success_and_refusal() {
    let ok: Value = serde_json::from_str(&envelope(Ok(serde_json::json!({"accepted": true}))))
        .expect("valid JSON");
    assert_eq!(ok["ok"], Value::Bool(true));
    assert_eq!(ok["value"]["accepted"], Value::Bool(true));
    assert!(ok.get("error").is_none());

    let refused: Value =
        serde_json::from_str(&envelope(Err("popup.modal_open".to_string()))).expect("valid JSON");
    assert_eq!(refused["ok"], Value::Bool(false));
    assert_eq!(refused["error"], Value::String("popup.modal_open".into()));
    assert!(refused.get("value").is_none());
}
#[test]
pub(crate) fn the_native_entry_refuses_a_session_command_and_answers_the_vocabulary() {
    let unknown: Value = serde_json::from_str(&invoke("cad_floop", "{}")).expect("valid JSON");
    assert_eq!(unknown["ok"], Value::Bool(false));
    assert_eq!(
        unknown["error"],
        Value::String(unsupported_runtime("cad_floop"))
    );

    // A known command with no session in this build: an explicit refusal, never a
    // fabricated acceptance.
    let no_session: Value =
        serde_json::from_str(&invoke("cad_command", r#"{"command":"LINE"}"#)).expect("valid JSON");
    assert_eq!(no_session["ok"], Value::Bool(false));
    let error = no_session["error"].as_str().expect("a reason");
    assert!(
        error.starts_with(UNSUPPORTED_RUNTIME)
            && error.contains("cad_command")
            && error.contains(NO_SESSION),
        "a session-backed command must refuse explicitly: {error}"
    );

    // The vocabulary is pure, so it is served even here — and it is the desktop's.
    for (name, expected) in [
        (
            "cad_commands",
            serde_json::json!(cad_ui_core::session::admissible_names()),
        ),
        (
            "cad_command_aliases",
            serde_json::json!(cad_ui_core::session::alias_pairs()
                .into_iter()
                .map(|(alias, command)| serde_json::json!({"alias": alias, "command": command}))
                .collect::<Vec<_>>()),
        ),
    ] {
        let answer: Value = serde_json::from_str(&invoke(name, "{}")).expect("valid JSON");
        assert_eq!(answer["ok"], Value::Bool(true), "{name}: {answer}");
        assert_eq!(answer["value"], expected, "{name}");
    }
}
/// The crate version is served identically with and without a live session: it is
/// a compile-time constant, so a read before the canvas session starts must not
/// become a false `NO_SESSION`.
#[test]
pub(crate) fn the_crate_version_is_served_with_and_without_a_live_session() {
    let expected = serde_json::json!(cad_ui_core::app_version());

    // No session: the native/wasm-pre-start answer, as `invoke` serves it.
    let without = without_session("cad_app_version").expect("served without a session");
    assert_eq!(without, expected);
    assert!(cad_ui_core::session::WIRE_COMMAND_NAMES.contains(&"cad_app_version"));

    // Live session: the generated dispatch arm answers the same value.
    let session = session();
    let mut sink = DirectSink::new(&session);
    let reads = DirectReads::new(&session);
    let mut popups = NoPopups;
    let with = dispatch("cad_app_version", "{}", &mut sink, &reads, &mut popups)
        .expect("served by a live session");
    assert_eq!(with, expected);
    assert_eq!(with, without);

    // And through the native entry with no page session.
    let invoked: Value =
        serde_json::from_str(&invoke("cad_app_version", "{}")).expect("valid JSON");
    assert_eq!(invoked["ok"], Value::Bool(true));
    assert_eq!(invoked["value"], expected);
}
