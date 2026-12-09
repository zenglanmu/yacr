#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable reason a per-host read answers before any CAD state exists.
///
/// Shared so the desktop (`cad_settings`/`cad_layers`/`cad_fonts` before the
/// first owner tick) and any other host answer the same word for "no snapshot
/// yet".
pub const CAD_WAITING: &str = "cad_waiting";
/// The stable refusal of a sink that has no plugin-API submit lane at all.
///
/// The default [`AdmissionTarget`] answers this, so every existing test sink and
/// every host that predates the mutating transport refuses by name instead of
/// pretending a request was queued.
pub const API_SUBMIT_UNAVAILABLE: &str = "unsupported-runtime: cad_api: no submit target";
/// The stable refusal when a host has no modal-popup seam registered.
///
/// The desktop reaches this when its `ShellPopupHost` is not installed; the
/// `dom-canvas` carriers reach it always, because an in-DOM popup overlay needs a
/// native host that they do not have. One string, one meaning.
pub const POPUP_HOST_UNAVAILABLE: &str =
    "popup.host_unavailable: no desktop popup host is registered";
/// The stable refusal of a sink with no selection-replacement lane.
/// The default [`AdmissionTarget::select_entities`] answers this, so a carrier
/// without the command refuses by name, never with an acknowledgement.
pub const SELECT_UNAVAILABLE: &str = "unsupported-runtime: cad_select_entities";
/// The **sink seam**: how one host stores or applies an already-admitted request.
///
/// The rules are *not* here. [`super::super::admission`] and
/// [`crate::shell::check_command`] own the gate order, the bounds and every
/// diagnostic; a `wire::*` function runs them and then calls exactly one method
/// below with the parsed value. Implementations therefore contain no policy:
///
/// * a queue sink pushes onto its bounded queue (the desktop, which cannot touch
///   the `!Send` session off the owner thread);
/// * a direct sink calls the matching `CadSession` method and returns the
///   session's own refusal verbatim (`dom-canvas`, single-threaded wasm).
///
/// Do not call these methods directly: they assume the shared gate already ran
/// (that is what [`AdmissionTarget::pending`] and the gate queries are for).
pub trait AdmissionTarget {
    /// Whether the CAD session path is enabled (`false` in probe mode).
    fn cad_mode(&self) -> bool;

    /// Whether a modal popup currently owns host input (`popup.modal_open`).
    fn modal_open(&self) -> bool;

    /// How many requests of `channel` the target still holds undrained.
    ///
    /// A queue sink reports its real length (that is what bounds the queue); a
    /// synchronous sink reports `0` because nothing is ever pending there.
    fn pending(&self, channel: Channel) -> usize;

    /// Store or apply one **already normalized** command line
    /// ([`crate::shell::check_command`] produced it: the canonical selector, or
    /// `"<SELECTOR> <argument>"`).
    fn command(&mut self, normalized: String) -> Result<(), String>;

    /// The session's runtime `ALIASEDIT ADD` rows (`ALIAS` → canonical target).
    ///
    /// The shared gate consults these before the static tables so a user-defined
    /// alias is admitted and normalized instead of being refused as an unknown
    /// name. A synchronous sink reads the live session; the desktop queue sink
    /// reads its owner-tick mirror. The default (no runtime rows) is the honest
    /// answer for a target that has no session view.
    fn runtime_aliases(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// Store or apply one typed tool parameter.
    fn tool_parameter(&mut self, parameter: ToolParameter, value: ToolValue) -> Result<(), String>;

    /// Store or apply one typed tool input (an exact point or Close/Undo).
    ///
    /// The default refuses with [`TOOL_INPUT_UNAVAILABLE`], the honest answer
    /// for a sink whose carrier has no typed-input lane.
    fn tool_input(&mut self, _request: super::ToolInputRequest) -> Result<(), String> {
        Err(TOOL_INPUT_UNAVAILABLE.to_string())
    }

    /// Store or apply one terminal tool text.
    fn tool_text(&mut self, text: String) -> Result<(), String>;

    /// Store or apply one replacement text for the current single selection.
    fn selected_text(&mut self, text: String) -> Result<(), String>;

    /// Store or apply one property write for the current selection.
    fn selected_property(&mut self, key: String, value: String) -> Result<(), String>;

    /// Store or apply one typed standard view.
    fn standard_view(&mut self, view: StandardView) -> Result<(), String>;

    /// Store or apply one typed camera placement (`cad_set_view`).
    fn set_view(&mut self, placement: ViewPlacement) -> Result<(), String>;

    /// Store or apply one typed orbit delta.
    fn orbit(&mut self, delta: OrbitDelta) -> Result<(), String>;

    /// Store or apply one typed setting.
    fn setting(&mut self, key: CadSettingKey, value: CadSettingValue) -> Result<(), String>;

    /// Store or apply one document application-domain token (ADR-0053 D2).
    ///
    /// The token is validated and the document header rewritten on the owner
    /// thread; the default refuses with [`APPLICATION_DOMAIN_UNAVAILABLE`], the
    /// honest answer for a sink with no document lane.
    fn application_domain(&mut self, _token: String) -> Result<(), String> {
        Err(APPLICATION_DOMAIN_UNAVAILABLE.to_string())
    }

    /// Store or apply one typed layer write.
    fn layer_write(&mut self, write: CadLayerWrite) -> Result<(), String>;

    /// Replace the current selection with these entity ids.
    ///
    /// The ids are the wire's `u64` spelling of `cad_domain::EntityId`. The host
    /// resolves them against the **open document** and replaces the selection
    /// atomically; an unknown id refuses the whole request. The default refuses
    /// with [`SELECT_UNAVAILABLE`], the honest answer for a sink with no lane.
    fn select_entities(&mut self, _ids: Vec<EntityId>) -> Result<(), String> {
        Err(SELECT_UNAVAILABLE.to_string())
    }

    /// Queue (desktop) or apply (`dom-canvas`) one plugin-API mutation.
    ///
    /// The answer is **not** returned here: the caller polls
    /// [`Self::api_results`] for the outcome. The default refuses with
    /// [`API_SUBMIT_UNAVAILABLE`], the honest answer for a sink with no submit
    /// lane.
    fn api_submit(&mut self, _submission: CadApiSubmission) -> Result<(), String> {
        Err(API_SUBMIT_UNAVAILABLE.to_string())
    }

    /// Drain every completed plugin-API outcome (oldest first).
    ///
    /// An empty list is a valid answer. The default refuses with
    /// [`API_SUBMIT_UNAVAILABLE`].
    fn api_results(&mut self) -> Result<CadApiResults, String> {
        Err(API_SUBMIT_UNAVAILABLE.to_string())
    }
}
/// The **read seam** for the control-panel reads (`cad_settings`,
/// `cad_layers`, `cad_fonts`) and the plugin-API document read (`cad_api_call`).
///
/// These are not sink methods: they are projections, and each host serves them
/// from the only source it has.
///
/// * Desktop: the owner tick mirrors `CadSession::settings()`/`layers()`/
///   `fonts()`/`api_snapshot()` into `Shared`, because the session is `!Send` and
///   the IPC thread must never touch it. `None` before the first tick — the read
///   then answers [`CAD_WAITING`].
/// * `dom-canvas`: the session lives in the same thread as the caller, so the
///   answer is the session's own `settings()`/`layers()`/`fonts()`/
///   `api_snapshot()` call.
///
/// [`layers`] and [`fonts`] keep the desktop's existing `Option<Result<..>>`
/// shape: `None` means "no snapshot yet" ([`CAD_WAITING`]) while `Some(Err(..))`
/// relays the session's own projection refusal instead of serving stale rows.
pub trait ControlReads {
    /// The effective settings snapshot, or `None` before any exists.
    fn settings(&self) -> Option<CadSettings>;

    /// The layer projection, or `None` before any exists.
    fn layers(&self) -> Option<Result<CadLayers, String>>;

    /// The read-only font-registry projection, or `None` before any exists.
    fn fonts(&self) -> Option<Result<CadFonts, String>>;

    /// The reflected plugin-API snapshot, or `None` before any exists.
    ///
    /// A value (not a temporary): the caller only borrows it for the duration of
    /// one call, and every host stores it in its own reads struct.
    ///
    /// The two `None`s mean different things and must not be conflated:
    /// `None` here is "the host has **no snapshot yet**" ([`CAD_WAITING`]),
    /// while a snapshot whose `document` is `None` is the real answer "no
    /// document is open" (`{ "document": null }`). The trait default is the
    /// honest "no snapshot" for a target with no session view.
    fn api_snapshot(&self) -> Option<&CadApiSnapshot> {
        None
    }
}
/// The seam the two popup commands go through.
///
/// The popup **state machine** and the four-trigger lifecycle are
/// [`crate::popup`]; a host only supplies the platform half (the Linux/Windows
/// hosts marshal the open onto their main thread and derive the `textEdit`
/// payload there). A host without that half — every `dom-canvas` carrier — must
/// use [`NoPopups`], whose answer is the shared [`POPUP_HOST_UNAVAILABLE`], never
/// a fabricated acknowledgement.
pub trait PopupTarget {
    /// Open (or focus) the allowlisted popup for `kind`.
    fn open(&mut self, kind: &str) -> Result<PopupAck, String>;

    /// Close the open popup (idempotent) and clear the modal gate.
    fn close(&mut self) -> Result<(), String>;
}
/// The honest [`PopupTarget`] of a host that has no popup seam at all.
///
/// Both commands refuse with [`POPUP_HOST_UNAVAILABLE`]; the state machine is
/// never entered, so no gate is set and nothing is half-open.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoPopups;
impl PopupTarget for NoPopups {
    fn open(&mut self, _kind: &str) -> Result<PopupAck, String> {
        Err(POPUP_HOST_UNAVAILABLE.to_string())
    }

    fn close(&mut self) -> Result<(), String> {
        Err(POPUP_HOST_UNAVAILABLE.to_string())
    }
}
/// The stable refusal of a sink with no typed tool-input lane.
pub const TOOL_INPUT_UNAVAILABLE: &str = "unsupported-runtime: cad_tool_input";
/// The bounded-queue family of one desktop host, as the sink seam sees it.
///
/// A borrow of the host's own queues (no copy, no second authority). The desktop
/// `Shared` builds one of these per IPC call; see [`QueueSink::new`].
pub struct QueueFamily<'a> {
    /// `shell.cad_commands` — normalized command lines.
    pub commands: &'a mut Vec<String>,
    /// `cad_tool_parameters`.
    pub tool_parameters: &'a mut Vec<(ToolParameter, ToolValue)>,
    /// `cad_tool_point` / `cad_tool_option` requests.
    pub tool_inputs: &'a mut std::collections::VecDeque<super::ToolInputRequest>,
    /// `cad_tool_texts`.
    pub tool_texts: &'a mut Vec<String>,
    /// `cad_selected_texts`.
    pub selected_texts: &'a mut Vec<String>,
    /// `cad_selected_properties`.
    pub selected_properties: &'a mut Vec<(String, String)>,
    /// `cad_standard_views`.
    pub standard_views: &'a mut VecDeque<StandardView>,
    /// `cad_set_views` — typed absolute/fitted camera placements.
    pub set_views: &'a mut VecDeque<ViewPlacement>,
    /// `cad_orbits`.
    pub orbits: &'a mut VecDeque<OrbitDelta>,
    /// `cad_setting_writes`.
    pub setting_writes: &'a mut VecDeque<(CadSettingKey, CadSettingValue)>,
    /// `cad_layer_writes`.
    pub layer_writes: &'a mut VecDeque<CadLayerWrite>,
    /// `cad_api_submit` — queued plugin-API mutations (bounded).
    pub api_calls: &'a mut VecDeque<CadApiSubmission>,
    /// `cad_api_poll` — completed plugin-API outcomes, oldest first (bounded).
    pub api_results: &'a mut Vec<CadApiOutcome>,
    /// `cad_select_entities` — queued selection replacements (bounded).
    pub selection_requests: &'a mut VecDeque<Vec<EntityId>>,
    /// `cad_set_application_domain` — queued domain tokens (bounded, ordered).
    pub application_domains: &'a mut VecDeque<String>,
}
/// The **queue sink**: stores into a desktop host's bounded queue family.
///
/// It carries the host's gate inputs as values (read once when the sink is
/// built, exactly as each command used to read them under its own lock) and a
/// borrow of the queues, so admission and store happen in one uninterrupted
/// step. Every store is a plain `push`: the shared gate already ran.
pub struct QueueSink<'a> {
    cad_mode: bool,
    modal_open: bool,
    queues: QueueFamily<'a>,
    /// Owner-tick mirror of the session's runtime alias rows. Empty until the
    /// first tick (or on a host that never mirrors them); the static gate then
    /// answers, which is the pre-`ALIASEDIT` behaviour.
    runtime_aliases: &'a [(String, String)],
}
impl<'a> QueueSink<'a> {
    /// Sink over one host's queue family with its current gate inputs.
    pub fn new(cad_mode: bool, modal_open: bool, queues: QueueFamily<'a>) -> Self {
        Self {
            cad_mode,
            modal_open,
            queues,
            runtime_aliases: &[],
        }
    }

    /// Attach the owner-tick mirror of the session's runtime alias rows.
    pub fn with_runtime_aliases(mut self, aliases: &'a [(String, String)]) -> Self {
        self.runtime_aliases = aliases;
        self
    }
}
impl AdmissionTarget for QueueSink<'_> {
    fn cad_mode(&self) -> bool {
        self.cad_mode
    }

    fn modal_open(&self) -> bool {
        self.modal_open
    }

    fn pending(&self, channel: Channel) -> usize {
        match channel {
            Channel::Command => self.queues.commands.len(),
            Channel::ToolParameter => self.queues.tool_parameters.len(),
            Channel::ToolInput => self.queues.tool_inputs.len(),
            Channel::ToolText => self.queues.tool_texts.len(),
            Channel::SelectedText => self.queues.selected_texts.len(),
            Channel::SelectedProperty => self.queues.selected_properties.len(),
            Channel::StandardView => self.queues.standard_views.len(),
            Channel::SetView => self.queues.set_views.len(),
            Channel::Orbit => self.queues.orbits.len(),
            Channel::Setting => self.queues.setting_writes.len(),
            Channel::LayerWrite => self.queues.layer_writes.len(),
            Channel::Selection => self.queues.selection_requests.len(),
            Channel::ApplicationDomain => self.queues.application_domains.len(),
        }
    }

    fn command(&mut self, normalized: String) -> Result<(), String> {
        self.queues.commands.push(normalized);
        Ok(())
    }

    fn runtime_aliases(&self) -> Vec<(String, String)> {
        self.runtime_aliases.to_vec()
    }

    fn tool_parameter(&mut self, parameter: ToolParameter, value: ToolValue) -> Result<(), String> {
        self.queues.tool_parameters.push((parameter, value));
        Ok(())
    }

    fn tool_input(&mut self, request: super::ToolInputRequest) -> Result<(), String> {
        self.queues.tool_inputs.push_back(request);
        Ok(())
    }

    fn tool_text(&mut self, text: String) -> Result<(), String> {
        self.queues.tool_texts.push(text);
        Ok(())
    }

    fn selected_text(&mut self, text: String) -> Result<(), String> {
        self.queues.selected_texts.push(text);
        Ok(())
    }

    fn selected_property(&mut self, key: String, value: String) -> Result<(), String> {
        self.queues.selected_properties.push((key, value));
        Ok(())
    }

    fn standard_view(&mut self, view: StandardView) -> Result<(), String> {
        self.queues.standard_views.push_back(view);
        Ok(())
    }

    fn set_view(&mut self, placement: ViewPlacement) -> Result<(), String> {
        self.queues.set_views.push_back(placement);
        Ok(())
    }

    fn orbit(&mut self, delta: OrbitDelta) -> Result<(), String> {
        self.queues.orbits.push_back(delta);
        Ok(())
    }

    fn setting(&mut self, key: CadSettingKey, value: CadSettingValue) -> Result<(), String> {
        self.queues.setting_writes.push_back((key, value));
        Ok(())
    }

    fn application_domain(&mut self, token: String) -> Result<(), String> {
        self.queues.application_domains.push_back(token);
        Ok(())
    }

    fn layer_write(&mut self, write: CadLayerWrite) -> Result<(), String> {
        self.queues.layer_writes.push_back(write);
        Ok(())
    }

    fn select_entities(&mut self, ids: Vec<EntityId>) -> Result<(), String> {
        self.queues.selection_requests.push_back(ids);
        Ok(())
    }

    fn api_submit(&mut self, submission: CadApiSubmission) -> Result<(), String> {
        // The grammar is the shared rule (`dom-canvas` refuses it too), so a bad
        // id never enters the owner-tick queue.
        validate_request_id(&submission.request_id)?;
        // A repeated id is a caller error regardless of capacity, so it is named
        // first; the cap then answers "try again after the next tick".
        if self
            .queues
            .api_calls
            .iter()
            .any(|queued| queued.request_id == submission.request_id)
        {
            return Err(API_SUBMIT_DUPLICATE.to_string());
        }
        if self.queues.api_calls.len() >= CAD_API_SUBMIT_CAP {
            return Err(API_SUBMIT_QUEUE_FULL.to_string());
        }
        self.queues.api_calls.push_back(submission);
        Ok(())
    }

    fn api_results(&mut self) -> Result<CadApiResults, String> {
        Ok(super::super::api_submit::take_results(
            self.queues.api_results,
        ))
    }
}
/// The [`ControlReads`] of a desktop host: the owner-tick mirror.
#[derive(Debug, Clone, Copy, Default)]
pub struct QueueReads<'a> {
    /// `Shared::cad_settings`.
    pub settings: Option<&'a CadSettings>,
    /// `Shared::cad_layers`.
    pub layers: Option<&'a Result<CadLayers, String>>,
    /// `Shared::cad_fonts`.
    pub fonts: Option<&'a Result<CadFonts, String>>,
    /// `Shared::cad_api_snapshot`.
    pub api_snapshot: Option<&'a CadApiSnapshot>,
    /// `Shared::host_read_host`: the request-carrying read lane (absent = the
    /// kind's named refusal; `unsupported-runtime: bimQuery` for a BIM query).
    pub host_read: crate::host_read::HostReadSeam<'a>,
}
