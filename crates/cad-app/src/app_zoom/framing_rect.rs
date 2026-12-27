#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// The plan-view centre and orthographic scale that frame the world
    /// rectangle `[min, max]` in a viewport of `logical_size`.
    ///
    /// The one rect → (centre, scale) rule of this module (see the module docs
    /// for the formula and the margin choice). A degenerate extent is floored at
    /// `1e-6` and the scale at [`camera::MIN_ORTHO_SCALE`], so the result is
    /// always a renderable camera.
    pub(crate) fn framing_rect(
        min: Point3,
        max: Point3,
        logical_size: [f64; 2],
        margin: f64,
    ) -> ([f64; 2], f64) {
        let cx = (min.x + max.x) * 0.5;
        let cy = (min.y + max.y) * 0.5;
        let ex = (max.x - min.x).max(1e-6);
        let ey = (max.y - min.y).max(1e-6);
        let w = logical_size[0].max(1.0);
        let h = logical_size[1].max(1.0);
        let scale = ((ex / w).max(ey / h) * margin).max(camera::MIN_ORTHO_SCALE);
        ([cx, cy], scale)
    }

    /// The 2D plan camera centred on `centre` with `scale`, keeping the given
    /// eye height (a plan fit never changes how far above the plane the eye sits).
    pub(crate) fn plan_camera(centre: [f64; 2], scale: f64, eye_z: f64) -> Camera {
        Camera {
            eye: Point3 {
                x: centre[0],
                y: centre[1],
                z: eye_z,
            },
            target: Point3 {
                x: centre[0],
                y: centre[1],
                z: 0.0,
            },
            up: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            projection: Projection::Orthographic { scale },
        }
    }

    /// The rectangle the session's **active space** should frame.
    ///
    /// Model space frames the model geometry. A paper layout frames its sheet
    /// entities plus its viewport paper rectangles; when that is empty it falls
    /// back to the layout's plot paper size (`plot_settings_for`, including its
    /// documented A4 default page). Only when even that size is unusable does
    /// the paper case report `EmptyLayout` — never a fabricated view.
    fn active_space_frame(&self, session: &SessionState) -> CadResult<ActiveSpaceFrame> {
        let document = self
            .workspace
            .documents
            .get(&session.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        match session.active_space {
            SpaceId::Model => Ok(match document.drawing.bounds() {
                Some((min, max)) => ActiveSpaceFrame::Rect { min, max },
                None => ActiveSpaceFrame::EmptyModel,
            }),
            SpaceId::Paper(layout) => {
                if document.drawing.layout(layout).is_none() {
                    return Ok(ActiveSpaceFrame::EmptyLayout(layout));
                }
                if let Some((min, max)) = paper_layout_bounds(&document.drawing, layout) {
                    return Ok(ActiveSpaceFrame::Rect { min, max });
                }
                // A sheet with no drawable geometry is still sized by its plot
                // configuration. The default page is explicit, not a guess.
                let (width, height) = document.drawing.plot_settings_for(layout).rotated_size();
                if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
                    Ok(ActiveSpaceFrame::Rect {
                        min: Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        max: Point3 {
                            x: width,
                            y: height,
                            z: 0.0,
                        },
                    })
                } else {
                    Ok(ActiveSpaceFrame::EmptyLayout(layout))
                }
            }
            // `SwitchSpace` refuses block-definition space (it is only reached
            // through an INSERT); a session that carries it anyway has no
            // observation rectangle to frame.
            SpaceId::Block(_) => Ok(ActiveSpaceFrame::EmptyModel),
        }
    }

    /// The active space's world rectangle, or `None` when it has no extent.
    ///
    /// The `cad_set_view` presets frame the same space `FIT` frames (model bounds
    /// in model space, the sheet in paper space). This exposes that one source to
    /// the preset path instead of re-deriving bounds and letting the two drift.
    pub(crate) fn active_space_rect(
        &self,
        session: &SessionState,
    ) -> CadResult<Option<(Point3, Point3)>> {
        Ok(match self.active_space_frame(session)? {
            ActiveSpaceFrame::Rect { min, max } => Some((min, max)),
            ActiveSpaceFrame::EmptyModel | ActiveSpaceFrame::EmptyLayout(_) => None,
        })
    }

    /// Fit the active space, optionally recording a `ZOOM PREVIOUS` step.
    ///
    /// `record_history` is the one difference between the `FIT` command (a
    /// discrete view change, so the pre-fit view is recorded) and the automatic
    /// fit after a space switch (which must not burn a zoom step: the switch
    /// itself is the user action).
    ///
    /// The active space and the observation mode decide what "fit" means:
    ///
    /// * **Paper space** is a 2D sheet: its fit is always the plan fit
    ///   ([`Self::framing_rect`] → [`Self::plan_camera`]) and the viewport is
    ///   (re)set to the 2D mode with that camera as its saved snapshot, even
    ///   when the viewport still carried a 3D observation (after `MAKEDRAWING`,
    ///   `NEWSHEET`, a `SPACE`/`LAYOUT` switch or `LAYOUTMERGE` from a 3D
    ///   part). A sheet is never fitted as a perspective observation. When the
    ///   viewport was in 3D, the plan eye height is the saved 2D camera's: a
    ///   Front/Left 3D eye has `z = 0`, which would make the plan camera
    ///   degenerate.
    /// * **Model space in 2D** is the historic plan fit: the same rect →
    ///   camera rule and 2D mode update.
    /// * **Model space in 3D** only re-frames: [`Camera::enter_3d`] keeps the
    ///   current eye direction and `up`, targets the bounds centre (`z`
    ///   included) and rescales the eye distance with
    ///   [`camera::FIT_3D_MARGIN`]. The mode and its saved 2D camera are
    ///   untouched, so `FIT` never silently drops the user out of 3D in model
    ///   space.
    pub(crate) fn fit_active_space(
        &mut self,
        session: &mut SessionState,
        viewport_id: &ViewportId,
        record_history: bool,
    ) -> CadResult<FitResult> {
        let frame = self.active_space_frame(session)?;
        let (min, max) = match frame {
            ActiveSpaceFrame::Rect { min, max } => (min, max),
            ActiveSpaceFrame::EmptyModel => return Ok(FitResult::EmptyModel),
            ActiveSpaceFrame::EmptyLayout(layout) => return Ok(FitResult::EmptyLayout(layout)),
        };
        let paper_space = matches!(&session.active_space, SpaceId::Paper(_));
        let viewport = self
            .workspace
            .viewports
            .get_mut(viewport_id)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let camera = match viewport.view_mode {
            ViewMode2d3d::TwoD { .. } => {
                let (centre, scale) =
                    Self::framing_rect(min, max, viewport.logical_size, FIT_MARGIN);
                Self::plan_camera(centre, scale, viewport.camera.eye.z)
            }
            // Paper space is a flat sheet: enter (or return to) the 2D plan
            // instead of re-framing the 3D part that happened to be on screen.
            ViewMode2d3d::ThreeD { saved_2d } if paper_space => {
                let saved_z = saved_2d.eye.z;
                let eye_z = if saved_z.is_finite() && saved_z > 1e-6 {
                    saved_z
                } else {
                    // A side/front 3D eye sits on the sheet plane (`z = 0`);
                    // the canonical plan height keeps the camera non-degenerate.
                    Camera::top_view_2d().eye.z
                };
                let (centre, scale) =
                    Self::framing_rect(min, max, viewport.logical_size, FIT_MARGIN);
                Self::plan_camera(centre, scale, eye_z)
            }
            ViewMode2d3d::ThreeD { .. } => {
                // Re-frame at the FOV the observation already uses; a viewport
                // still carrying an orthographic projection (an inconsistent
                // mode) uses the documented 3D default instead of deriving an
                // angle from the orthographic scale — `enter_3d` would reject a
                // non-perspective FOV and a silent 2D fallback is not an option.
                let fov = match viewport.camera.projection {
                    Projection::Perspective {
                        vertical_fov_radians,
                    } => vertical_fov_radians,
                    Projection::Orthographic { .. } => camera::DEFAULT_PERSPECTIVE_FOV_RADIANS,
                };
                viewport.camera.enter_3d(Some((min, max)), fov)?
            }
        };
        if record_history {
            viewport.push_view_snapshot();
        }
        viewport.camera = camera;
        if paper_space || viewport.view_mode.kind() == ProjectionKind::TwoD {
            viewport.view_mode = ViewMode2d3d::TwoD { saved: camera };
        }
        session.generation += 1;
        Ok(FitResult::Framed)
    }

    /// Fit a viewport to the current **active space**. Hosts call this after an
    /// import so the first frame is usable without a synthetic command.
    ///
    /// In 2D the fit is a deterministic reset-and-frame of the plan view (audit
    /// F13). In model space 3D it only re-frames — same direction, same `up`,
    /// target moved to the bounds centre and the distance rescaled — so it stays
    /// a 3D observation. In model space it frames the model bounds; in paper
    /// space it always lands in the 2D plan and frames the sheet (its entities
    /// plus viewport paper rectangles, or the plot paper size when the sheet has
    /// no content).
    ///
    /// Returns `false` when the active space has no measurable extent: the
    /// camera is left untouched and nothing is framed, so a caller can report
    /// that explicitly instead of claiming success.
    ///
    /// A real fit is a **discrete** view change, so the pre-fit view is recorded
    /// as one `ZOOM PREVIOUS` step first ([`crate::zoom_history`]); a fit that
    /// frames nothing records no step at all.
    pub fn fit_viewport(
        &mut self,
        session: &mut SessionState,
        viewport_id: &ViewportId,
    ) -> CadResult<bool> {
        Ok(self.fit_active_space(session, viewport_id, true)?.framed())
    }

    /// `PLAN`: display the orthographic view of the XY plane.
    ///
    /// v1 is the **top/plan 2D view and nothing else**. This build has no UCS
    /// model at all, so AutoCAD's `PLAN` orientation options (UCS / World /
    /// Current) are **NOT IMPLEMENTED** and the command carries no payload field
    /// for them. It is deliberately the same observation as
    /// [`crate::StandardView::Top`] — [`Application::apply_standard_view`] is the
    /// one implementation — so `PLAN` can never drift from the Top
    /// standard-view button.
    ///
    /// A `PLAN` **from a 3D view** is a discrete view change, so the pre-view
    /// state is recorded first (one `ZOOM PREVIOUS` step, exactly like the
    /// standard-view path). While the viewport is already in the 2D plan the
    /// plan camera is the camera on screen: that is the documented no-op and
    /// records no step. No database write, no revision bump, no `cad-history`
    /// entry and no `ChangeSet`, so Viewer mode allows it.
    /// `ZOOM WINDOW`: frame the picked two-corner rectangle **exactly**.
    ///
    /// Two-corner capture semantics: the payload carries the two opposite
    /// corners in **canvas logical pixels** (the same convention as
    /// [`CommandPayload::BoxSelect`] and [`CommandPayload::ZoomAt`]), so no
    /// drafting constraint (object snap, grid snap, `ORTHO`) can distort the
    /// rectangle, and the corners are canonicalised to `[min, max]` here — the
    /// command is the single validation point, whatever produced the payload.
    ///
    /// **2D orthographic only.** A window is a statement about a plan
    /// rectangle, which has no meaning in a perspective observation, so a 3D
    /// view is refused **by name** (`zoom.window.requires_2d`) instead of being
    /// turned into a perspective fit the user did not ask for. `view_mode` stays
    /// whatever the 2D mode was (`TwoD`, with its saved camera tracking the new
    /// one, exactly like [`Application::zoom_at`]).
    ///
    /// A real window records one `ZOOM PREVIOUS` step first
    /// ([`crate::zoom_history`]); a refused or degenerate rectangle records
    /// nothing and moves nothing. No database write, no revision bump, no
    /// `cad-history` entry, and `session.generation` is **not** bumped: that
    /// stamp is for document/task work, and a plain zoom is not one.
    pub(crate) fn zoom_window(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::ZoomWindow { rect_logical } = &command.payload else {
            return Err(CadError::InvalidInput(
                "ZoomWindow needs a { rect_logical } payload".into(),
            ));
        };
        let rect = canonical_logical_rect(*rect_logical)?;
        let viewport = self.viewport_mut(command)?;
        if viewport.view_mode.kind() != ProjectionKind::TwoD
            || !viewport.camera.projection.is_orthographic()
        {
            return Err(CadError::InvalidInput(
                "zoom.window.requires_2d: ZOOM WINDOW is only defined in the 2D plan view; a \
                 perspective view has no window to fit (switch back to 2D first)"
                    .into(),
            ));
        }
        let size = viewport.logical_size;
        let camera = viewport.camera;
        // The screen-to-plan mapping is the one measurement picks and the box
        // rubber band use, so the window is the rectangle the user dragged.
        let first = camera.screen_to_plan_world(rect[0], size).ok_or_else(|| {
            CadError::InvalidInput(
                "zoom.window.degenerate_rect: the first corner cannot be mapped to the plan".into(),
            )
        })?;
        let second = camera.screen_to_plan_world(rect[1], size).ok_or_else(|| {
            CadError::InvalidInput(
                "zoom.window.degenerate_rect: the second corner cannot be mapped to the plan"
                    .into(),
            )
        })?;
        let min = Point3 {
            x: first.x.min(second.x),
            y: first.y.min(second.y),
            z: first.z,
        };
        let max = Point3 {
            x: first.x.max(second.x),
            y: first.y.max(second.y),
            z: first.z,
        };
        if max.x <= min.x || max.y <= min.y {
            return Err(CadError::InvalidInput(
                "zoom.window.degenerate_rect: the ZOOM WINDOW rectangle must have an extent on \
                 both axes"
                    .into(),
            ));
        }
        let (centre, scale) = Self::framing_rect(min, max, size, WINDOW_MARGIN);
        let framed = Self::plan_camera(centre, scale, camera.eye.z);
        viewport.push_view_snapshot();
        viewport.camera = framed;
        viewport.view_mode = ViewMode2d3d::TwoD { saved: framed };
        Ok(CommandOutcome::none())
    }
}
