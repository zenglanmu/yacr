#![allow(unused_imports, unused_macros)]
use super::*;

impl CadSession {
    /// Build the session: create the host core, read startup config, install
    /// fonts/images, then open the configured drawing (or fit the demo).
    ///
    /// Every fallible step is propagated: a real resource or open failure is
    /// never turned into an empty success. Startup config diagnostics are
    /// retained on the core ([`HostCore::startup_diagnostics`]) and are not
    /// fatal.
    pub fn new(
        options: HostOptions,
        platform: HostPlatform,
        render: RenderSessionHandle,
    ) -> CadResult<Self> {
        let core = HostCore::new(options, platform, render)?;
        let _startup_diagnostics = core.load_startup();
        // Real resource installs through the platform strategy. A strategy that
        // cannot resolve refuses explicitly, so a failure here is genuine and
        // propagated rather than ignored.
        core.install_fonts()?;
        core.install_images()?;
        core.open_configured_drawing()?;
        Ok(Self::wrap(core))
    }
    /// Wrap an already-built host core: the one place the session bookkeeping is initialised.
    pub(crate) fn wrap(core: HostCore) -> Self {
        let session = Self {
            core,
            surface_mode: Cell::new(HostSurfaceMode::NativeBelow),
            error: RefCell::new(None),
            resource_error: RefCell::new(None),
            resource_guard: Cell::new(None),
            import_count: Cell::new(0),
            last_import: RefCell::new(None),
            pending: RefCell::new(VecDeque::new()),
            frames: Cell::new(0),
            press: RefCell::new(None),
            overrides: RefCell::new(CommandOverrides::default()),
            action_recorder: RefCell::new(action_recorder::ActionRecorderState::default()),
            api_outcomes: RefCell::new(Vec::new()),
            attribute_apply_existing: Cell::new(true),
        };
        session.seed_persisted_aliases();
        session
    }
    /// The host-owned render session the GPU lane attaches and draws through.
    pub fn render_session(&self) -> RenderSessionHandle {
        self.core.render.clone()
    }

    /// Install the carrier's surface mode (the `hostProfile.surfaceMode` the
    /// status publishes).
    ///
    /// `native-below` is the default; the `dom-canvas` carrier calls this once
    /// after construction so the session can refuse capabilities it does not
    /// have (currently `SHADOWS CAST ON`, which no wasm/WebGL shadow pass
    /// draws).
    pub fn set_surface_mode(&self, mode: HostSurfaceMode) {
        self.surface_mode.set(mode);
    }

    /// The installed carrier surface mode.
    pub fn surface_mode(&self) -> HostSurfaceMode {
        self.surface_mode.get()
    }
    /// Inject (or clear) the carrier's solid modeler (ADR-0036 phase C1).
    ///
    /// The carrier owns the composition: `app-linux` passes its
    /// `SolidCoreModeler`; every other carrier passes `None` (and the seven
    /// primitive commands then refuse with
    /// `unsupported-runtime: solid-modeler`). `cad-ui-core` names only the
    /// trait, never a kernel.
    pub fn set_solid_modeler(&self, modeler: Option<Arc<dyn cad_kernel_adapter::SolidModeler>>) {
        self.core
            .controller
            .borrow_mut()
            .application
            .set_solid_modeler(modeler);
    }
    /// Inject (or clear) the carrier's display mesher (ADR-0036 P2.1c): the same
    /// carrier-owned, trait-only composition as [`Self::set_solid_modeler`].
    pub fn set_solid_tessellator(
        &self,
        tessellator: Option<Arc<dyn cad_kernel_adapter::SolidTessellator>>,
    ) {
        self.core
            .controller
            .borrow_mut()
            .application
            .set_solid_tessellator(tessellator);
    }
    /// Diagnostics from reading the startup config/preference files.
    pub fn startup_diagnostics(&self) -> Vec<String> {
        self.core.startup_diagnostics()
    }
    /// The owner-tick mirror the IPC-thread reads need: effective settings plus
    /// the runtime `ALIASEDIT ADD` rows.
    ///
    /// The session is `!Send`, so a native host's IPC thread cannot read it. One
    /// call keeps the two mirrors a single read (no second authority) and lets a
    /// host's tick mirror both in one statement; `dom-canvas` hosts read the
    /// session directly and never need this.
    pub fn owner_mirror(&self) -> (CadSettings, Vec<(String, String)>) {
        (self.settings(), self.runtime_command_aliases())
    }
    /// Apply validated canvas-local logical metrics (origin `[0, 0]`).
    pub fn set_canvas_metrics(&self, logical: [f64; 2], scale: f64) -> Result<(), String> {
        let metrics = CanvasMetrics::new([0.0; 2], logical, scale);
        self.core
            .set_canvas_metrics(metrics)
            .map_err(|error| cad_error_text(&error))
    }
    /// One owner-thread tick: host file/open/save/metrics/preparation pass,
    /// advance the engine request queue, consume terminal completions, observe
    /// import/resource transitions.
    ///
    /// The host `tick` already drives scene preparation
    /// ([`RenderSessionHandle::poll_preparation`]), so this never polls it a
    /// second time; no drawing is reparsed.
    pub fn tick(&self) -> Result<(), String> {
        self.core.tick().map_err(|error| cad_error_text(&error))?;
        let pump = self.pump();
        let completed = self.drain_completions();
        self.observe_import();
        self.guard_stale_resources();
        pump?;
        completed
    }
    /// Run one named CAD command through the host funnel.
    ///
    /// The full [`CommandId`] vocabulary is mapped by [`normalize_command`].
    /// The interactive tool commands are routed through the typed
    /// [`InteractionRequest`] path so the real host capture starts:
    ///
    /// | selector | request |
    /// | --- | --- |
    /// | `LINE`..`EXTEND` | `BeginDraw(<kind>)` |
    /// | `RECTANG` | `BeginDraw(Rectang)` |
    /// | `ELLIPSE` | `BeginDraw(Ellipse)` |
    /// | `POLYGON` | `BeginDraw(Polygon)` |
    /// | `POINT` | `BeginDraw(Point)` |
    /// | `SPLINE` | `BeginDraw(Spline)` |
    /// | `DIMLINEAR` / `DIMALIGNED` | `BeginDraw(DimLinear)` / `BeginDraw(DimAligned)` |
    /// | `DIMRADIUS` / `DIMDIAMETER` / `DIMCENTER` | `BeginDraw(DimRadius)` / `BeginDraw(DimDiameter)` / `BeginDraw(DimCenter)` |
    /// | `DIMANGULAR` / `DIMORDINATE` | `BeginDraw(DimAngular)` / `BeginDraw(DimOrdinate)` |
    /// | `DIMBASELINE` / `DIMCONTINUE` | `BeginDraw(DimBaseline)` / `BeginDraw(DimContinue)` |
    /// | `DIMROTATED` | `BeginDraw(DimRotated)` (angle = the `dimRotation` parameter) |
    /// | `ARRAYRECT` / `ARRAYPOLAR` | `BeginDraw(ArrayRect)` / `BeginDraw(ArrayPolar)` |
    /// | `HATCH` | `BeginDraw(Hatch)` (boundary = the current selection) |
    /// | `ALIGN` | `BeginDraw(Align)` |
    /// | `STRETCH` | `BeginDraw(Stretch)` |
    /// | `COPYBASE` / `CUTBASE` | `BeginDraw(CopyBase)` / `BeginDraw(CutBase)` |
    /// | `PASTECLIP` | `BeginDraw(PasteClip)` (one insertion point) |
    /// | `PASTEBLOCK` | `BeginDraw(PasteBlock)` (one insertion point) |
    /// | `PASTEORIG` | dispatched as a command (original coordinates) |
    /// | `MEASURE` / `DIST` | `BeginMeasurement(Distance)` |
    /// | `MEASUREPOLYLINE` | `BeginMeasurement(PolylineLength)` |
    /// | `MEASUREANGLE` | `BeginMeasurement(Angle)` |
    /// | `PROTRACTOR` | `BeginMeasurement(Protractor)` (vertex first) |
    /// | `AREA` | `BeginMeasurement(Area)` |
    /// | `PAN` | `BeginPan` (modal pan; never a zero-delta pan) |
    /// | `CONFIRM` | `Confirm` |
    /// | `CANCEL` | `Cancel` |
    ///
    /// The interaction-only selectors ([`MEASUREMENT_SELECTORS`],
    /// [`ZOOM_STEP_SELECTORS`]) carry no [`CommandId`] and are dispatched
    /// directly: a measurement selector starts its own
    /// [`MeasurementToolKind`] (so the four measurement buttons never collapse
    /// onto Distance), and `ZOOMIN`/`ZOOMOUT` synthesize a real
    /// [`CommandPayload::ZoomAt`] about the viewport centre — the deliberate
    /// behaviour of a cursor-less zoom button, not an invented no-op.
    ///
    /// `CANCEL` keeps the host-owned open-cancel behaviour (the same selector is
    /// the import-cancel affordance): it always submits the typed cancel, and
    /// forwards the ordinary command **only when no draw/measurement capture was
    /// active when the cancel was submitted** (see [`cancel_target`]) — an `Esc`
    /// that ended a tool must not also abort an unrelated in-flight import.
    ///
    /// Every other mapped command is dispatched as `core.command(CommandId,
    /// CommandPayload::None)`, exactly as before. A name that maps to no command
    /// is refused **before** the host is touched, with a stable reason. A variant
    /// that requires a payload is still dispatched through the same funnel and the
    /// application/host layer refuses it explicitly rather than fabricating a
    /// success; selection-requiring tools are **not** pre-rejected here.
    ///
    /// The typed selector argument forms are listed in [`ARGUMENT_SELECTORS`]
    /// (`ZOOM`, `SNAPUNIT`, `PDMODE`/`PDSIZE`, `SPACE`, `TORIENT`/`TCASE`, `PEDIT`,
    /// `HATCHEDIT`, `MEASUREGEOM`, `LAYERSTATE`, `LAYWALK`, `LTSCALE`, `IMAGEATTACH`,
    /// `IMAGECLIP`, `LAYERPMODE`, `COLOR`/`-COLOR`, `-LAYER`, `ELEV`, `FSMODE`,
    /// `MSTRETCH`, `ALIGNSPACE`). An argument outside
    /// a selector's grammar is refused with a stable reason, recorded for
    /// `cad_status.error`, and changes nothing; a selector with **no** argument
    /// keeps the name-only payload refusal below.
    /// The ordinary typed-command funnel; the public wrapper in
    /// `session::action_recorder` adds the recorder capture.
    pub(crate) fn command_inner(&self, text: &str) -> Result<(), String> {
        // Session-only vocabulary control (`UNDEFINE`/`REDEFINE`/`ALIASEDIT`)
        // comes first: it changes how names resolve for the rest of the session
        // and must never be routed through the static command table.
        if let Some(outcome) = self.vocabulary_command(text) {
            return outcome;
        }
        // The runtime override tables are consulted **before** the static ones:
        // a runtime alias shadows a built-in selector of the same spelling, and a
        // name disabled by `UNDEFINE` behaves as an unknown command (a stable
        // `command.undefined` refusal, no dispatch at all).
        let text: &str = match self.overrides.borrow().resolve(text) {
            RuntimeResolution::Alias(target) => target,
            RuntimeResolution::Undefined(name) => return self.refuse_undefined(&name),
            RuntimeResolution::Static => text,
        };
        // The five shell appearance/navigation selectors (`NAVBAR`, `NAVVCUBE`,
        // `NAVVCUBEDISPLAY`, `DISPLAYVIEWCUBEIN2D`, `DISPLAYVIEWCUBEIN3D`) are
        // real settings writes, not `CommandId` dispatches. They are resolved and
        // applied here, before the command table, so they need no `CommandId`
        // arm; a write goes through the host's validated/persisted settings
        // path and a refusal is a real error (never a fabricated success).
        if let Some(outcome) = self.shell_setting_command(text) {
            return outcome;
        }
        let Some(name) = canonical_command_name(text) else {
            // A typed **argument** on an argument-taking selector: not a new
            // command — `ZOOM` reuses the button step, `SNAPUNIT` sets the session
            // spacing, `PDMODE`/`PDSIZE` write the drawing header. The base name is
            // what gets admitted; `argument_command` validates the argument.
            if let Some((selector, argument)) = typed_command_argument(text) {
                if self.overrides.borrow().is_undefined(selector) {
                    return self.refuse_undefined(selector);
                }
                return self.argument_command(selector, argument, text);
            }
            // A typed line whose **base name** is a runtime alias: substitute the
            // target and keep the argument, exactly like the shell gate does for a
            // statically admitted selector.
            if let Some((alias, argument)) = runtime_alias_argument(text) {
                if let Some(target) = self.overrides.borrow().alias_target(alias) {
                    if self.overrides.borrow().is_undefined(target) {
                        return self.refuse_undefined(alias);
                    }
                    if alias_accepts_argument(target) {
                        return self.argument_command(target, argument, text);
                    }
                }
            }
            return Err(unsupported_command_reason(text));
        };
        // Bare selectors with a typed empty-argument form (`TAG`, `TOPOSURFACE`,
        // `MATERIALTAG` and `WORKPLANESHOW`) still carry their typed payload and
        // must not fall through to the payload-free `CommandPayload::None` path.
        if let Some(result) = self.bare_typed_argument(name, text) {
            return result;
        }
        // The router admitted a stable selector: echo it in the command log.
        // The host appends the `Result`/`Error` entry from the actual outcome;
        // this records only the selector name (never any typed text).
        self.core.record_command(name);
        // Grip-session options: pure state on the host's live session (no
        // CommandId, no transaction). Handled before the CommandId lookup, like
        // the measurement/zoom-step selectors below.
        if name == GRIP_COPY_SELECTOR || name == GRIP_BASE_SELECTOR {
            return self.grip_option_command(name);
        }
        // HATCH *Pick points* creation-time boundary options (Boundary Set /
        // Remove / Add): pure capture-state edits from the current selection,
        // no CommandId and no transaction.
        if HATCH_PICK_OPTION_SELECTORS.contains(&name) {
            return self.hatch_pick_option_command(name);
        }
        // Interaction-only selectors carry no `CommandId`: dispatch them through
        // the same typed funnel the other tools use, before the `CommandId` path.
        if let Some(kind) = measurement_selector_kind(name) {
            return self.submit_interactions(vec![InteractionRequest::BeginMeasurement(kind)]);
        }
        if let Some(factor) = zoom_step_factor(name) {
            return self.zoom_step(factor);
        }
        let Some(id) = normalize_command(name) else {
            // Unreachable for a name `canonical_command_name` admitted (an alias
            // always resolves to a `COMMAND_TABLE` selector); keep the explicit
            // refusal rather than fabricating a dispatch.
            return Err(unsupported_command_reason(text));
        };
        let interaction = commands::interaction_request_for(id);
        match interaction {
            Some(request) => {
                // Sample the capture state **before** the request is submitted:
                // the typed cancel resets the tool, so a post-submit sample
                // would always read "no capture" and forward the host cancel
                // unconditionally (including when an Esc only meant to end a
                // tool while an unrelated import was running).
                let was_capturing = self.capturing();
                self.submit_interactions(vec![request])?;
                match (id, cancel_target(was_capturing)) {
                    // `CANCEL` is also the host-owned open-cancel selector; only
                    // forward it when no draw/measurement capture consumed it.
                    (CommandId::CancelLoading, CancelTarget::ToolAndHost) => {
                        self.dispatch_command(id)
                    }
                    _ => Ok(()),
                }
            }
            None => self.dispatch_command(id),
        }
    }

    /// Apply one grip-session option selector (`GRIPCOPY` / `GRIPBASE`).
    fn grip_option_command(&self, selector: &str) -> Result<(), String> {
        let result = if selector == GRIP_COPY_SELECTOR {
            self.core.toggle_grip_copy().map(|_| ())
        } else if selector == GRIP_BASE_SELECTOR {
            self.core.grip_base_point_option()
        } else {
            return Err(unsupported_command_reason(selector));
        };
        match result {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Set one session tool parameter (ADR 0016 decision A) through the single
    /// typed interaction path.
    ///
    /// The value travels as [`InteractionRequest::SetToolParameter`] — the same
    /// engine queue, admission and completion discipline every other interaction
    /// uses — so this session never writes the authoritative parameter itself: the
    /// host (`cad-app`) owns it, exactly one path in. The host validates the
    /// parameter's own kind and range (e.g. `PolygonSides`
    /// `cad_app::draw_tool::MIN_POLYGON_SIDES`..=`MAX_POLYGON_SIDES`, 3..=1024, an
    /// integer) and refuses a bad value **explicitly** (never a silent clamp), and
    /// it refuses in **Viewer** mode because the parameter channel authorizes
    /// Work-only create/edit commands. Either refusal is returned here as the real
    /// completion error, never a silent no-op; on success the value is visible
    /// through [`CadToolParams::sides`] while POLYGON is active.
    pub fn set_tool_parameter(
        &self,
        parameter: ToolParameter,
        value: ToolValue,
    ) -> Result<(), String> {
        self.submit_interactions(vec![InteractionRequest::SetToolParameter {
            parameter,
            value,
        }])
    }

    /// Submit the **terminal** text of a text tool (ADR 0019 decision A.1).
    ///
    /// This is the single string entrance, reached from the dedicated
    /// `cad_set_tool_text` IPC — never from `cad_command` (which accepts a command
    /// name only; parsing a payload out of command-line text was rejected).
    ///
    /// The request is terminal: the host stores the text and, because the point
    /// complement is already complete, **completes the command immediately** in
    /// the same queue pass — there is no second `Confirm`. A refusal
    /// (`tool.text_not_awaiting`, `tool.text_points_incomplete`,
    /// `tool.text_empty`, `tool.text_too_long`) is returned as the real completion
    /// error and opens no transaction.
    pub fn set_tool_text(&self, text: &str) -> Result<(), String> {
        self.submit_interactions(vec![InteractionRequest::SetToolText {
            text: text.to_string(),
        }])
    }

    /// Replace the text of the **current single selection** (ADR 0020 amendment
    /// B), reached from the dedicated `cad_set_selected_text` IPC.
    ///
    /// No entity id travels: the host resolves its own current selection and
    /// validates it at apply time (exactly one directly addressable `Text`
    /// entity; nothing selected, a multi-selection and a non-text selection are
    /// named refusals). The edit is one transaction / one undo step, and the next
    /// `cad_status` carries the new `selection.text`.
    pub fn set_selected_text(&self, text: &str) -> Result<(), String> {
        self.submit_interactions(vec![InteractionRequest::SetSelectedText {
            text: text.to_string(),
        }])
    }

    /// Change one property on **every** entity of the current selection,
    /// reached from the dedicated `cad_set_selected_property` IPC.
    ///
    /// No entity id travels: the host applies the write to its own selection.
    /// `key` is one of
    /// [`cad_app::property_value::SUPPORTED_KEYS`] (`layer`, `color`,
    /// `linetype`, `lineweight`, `transparency`) with `value` in its grammar,
    /// both validated by the host write path; a refusal returns the real error
    /// text. A successful edit is one transaction / one undo step.
    ///
    /// A dynamic BIM PSet row key (`bim.pset.{set}.{property}`) is the same call
    /// and command: `cad-app` dispatches it to the stored BIM value instead of
    /// [`cad_app::property_value`], so it is **not** in `SUPPORTED_KEYS`; its own
    /// refusals are `property.bim_conflict` / `property.bim_too_long`.
    pub fn set_selected_property(&self, key: &str, value: &str) -> Result<(), String> {
        self.submit_interactions(vec![InteractionRequest::SetSelectedProperty {
            key: key.to_string(),
            value: value.to_string(),
        }])
    }

    /// The host-derived target of the popup text editor (ADR-0021 D4).
    ///
    /// `Some((raw string, multiline))` only when the current selection is exactly
    /// one directly addressable TEXT / MTEXT / MULTILEADER text; every other
    /// selection, and a host without a document, report `None` (the popup host
    /// turns that into its own `popup.no_text_selection` refusal). The string is
    /// the stored raw value — `\P` is not interpreted here.
    pub fn selected_text_edit(&self) -> Result<Option<(String, bool)>, String> {
        self.core
            .controller
            .borrow()
            .selected_text_edit()
            .map_err(|error| cad_error_text(&error))
    }

    /// Acknowledge the first `Esc`'s text-focus dismissal.
    ///
    /// The tool stays active and still awaits text, so this is not a cancel; the
    /// second `Esc` is the ordinary `CANCEL` selector (the same `Cancel` request
    /// every other tool uses). Refused explicitly when no text prompt is open.
    pub fn dismiss_text_focus(&self) -> Result<(), String> {
        self.submit_interactions(vec![InteractionRequest::DismissTextFocus])
    }

    /// Apply one named standard view through the ordinary host funnel.
    ///
    /// The view travels as the typed [`CommandPayload::StandardView`] payload —
    /// reached from the dedicated `cad_standard_view` IPC, never parsed out of
    /// the name-only `cad_command` funnel. The host application performs the real
    /// camera transition (the plan view restores 2D orthographic; every other
    /// view is a perspective 3D observation framed on first entry). A refusal
    /// (no active viewport, a non-finite camera, …) is returned as the real
    /// completion error and recorded for `cad_status.error`; it is never turned
    /// into an empty success.
    pub fn standard_view(&self, view: StandardView) -> Result<(), String> {
        // This typed entry bypasses the text selector funnel; echo the same
        // stable selector name the router uses for `STANDARDVIEW`.
        if let Some(name) = command_name(CommandId::StandardView) {
            self.core.record_command(name);
        }
        self.dispatch_payload(CommandId::StandardView, CommandPayload::StandardView(view))
    }

    /// Orbit the current view by a `(yaw, pitch)` radian delta.
    ///
    /// The delta travels as the typed [`CommandPayload::Orbit`] payload — reached
    /// from the dedicated `cad_orbit` IPC (the WebView ViewCube), never parsed out
    /// of the name-only `cad_command` funnel. The host application rotates the eye
    /// about the target (preserving the eye–target distance) and refuses outside
    /// the three-dimensional view, so a 2D orbit is the host's **real** refusal: it
    /// is returned here and recorded for `cad_status.error`, with the camera left
    /// unchanged.
    pub fn orbit(&self, yaw: f64, pitch: f64) -> Result<(), String> {
        // Same stable selector echo the router uses for `ORBIT` (its only non-pointer route).
        if let Some(name) = command_name(CommandId::Orbit) {
            self.core.record_command(name);
        }
        let pole = self.core.orbit_pole_mode();
        self.dispatch_payload(CommandId::Orbit, CommandPayload::Orbit { yaw, pitch, pole })
    }

    /// Apply one typed reference orbit frame, honouring its gesture phase.
    ///
    /// This is the single rule both carriers' sinks use: `Begin`/`Update` rotate
    /// exactly as [`Self::orbit`] does today, while `End` **never rotates** — it
    /// closes the continuous navigation run so the next drag records a fresh
    /// `VIEWBACK`/`VIEWFORWARD` step. An `End` with no open run is an idempotent
    /// no-op (no phantom camera move, no history entry).
    ///
    /// The ViewCube/typed `cad_orbit` channel and the frontend pinch stream
    /// (`probe_input` kind `pinch` with `phase`) both carry a boundary. A pinch
    /// without `phase` and the native toolkit trackpad pinch intake keep the
    /// legacy stateless rule (no history step).
    pub fn apply_orbit(&self, delta: OrbitDelta) -> Result<(), String> {
        if delta.phase == OrbitPhase::End {
            self.end_orbit_gesture();
            Ok(())
        } else {
            self.orbit(delta.yaw, delta.pitch)
        }
    }

    /// Close the typed orbit gesture (the ViewCube's `cad_orbit` `End` frame).
    ///
    /// Ends the continuous pan/orbit navigation step. This only clears the session
    /// marker: it never touches the camera, the document, or the view history.
    pub fn end_orbit_gesture(&self) {
        self.core.controller.borrow_mut().end_navigation_gesture();
    }
}
