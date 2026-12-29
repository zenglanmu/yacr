impl Renderer {
    /// Commit the frame's view/light bookkeeping and ensure the frame-constant
    /// tables exist. Returns the effective (sun/fog/background-flag) light.
    pub(super) fn prepare_render_frame(
        &mut self,
        projection: FrameProjection,
        camera_matrix: [f32; 16],
        camera_position: [f32; 3],
        light: [f32; 4],
        target: &RenderTarget,
    ) -> Result<[f32; 4], RenderError> {
        if self.state.device_lost {
            return Err(RenderError::DeviceLost(
                self.state
                    .last_device_lost
                    .clone()
                    .unwrap_or_else(|| "device lost; rebuild required".into()),
            ));
        }
        // SketchUp "Shadows": the document sun replaces the camera key light.
        // `light.a` = light-background ink flag; `rgb` stays the light direction.
        let light = self
            .state
            .sun
            .map_or(light, |sun| [sun[0], sun[1], sun[2], light[3]]);
        let light = light_with_background_flag(light, target.clear_color());
        // Remember the view this frame used: `pick_at` re-runs the same
        // projection for the id pass, so a pick always matches the frame the user
        // is looking at.
        self.state.last_projection = Some(projection);
        self.state.last_camera_matrix = camera_matrix;
        self.state.last_camera_position = Some(camera_position);
        // The id pass re-uses the frame's light (the pick shaders ignore it).
        self.state.last_light = light;
        self.ensure_target(target)?;
        // The renderer-owned transient cursor's fixed-size instance buffer: create
        // it lazily and write it only while dirty (a move) or after a recreation
        // (device loss/rebuild). It is never a scene batch, so this sits outside
        // the upload/commit/pacing/plan paths.
        self.sync_cursor_transient_buffer();
        // The selection-flags table must cover the live key space before the
        // shaders address it by key. It only ever grows, so this is a no-op on a
        // steady scene.
        {
            let device = self.gpu.device.as_ref().expect("device").clone();
            let queue = self.gpu.queue.as_ref().expect("queue").clone();
            let needed = self.state.pick_table.max_key() + 1;
            self.ensure_flags(&device, &queue, needed);
        }
        // Inverted WIPEOUT masks fill the complement of their boundary, which
        // needs a ring covering this frame's visible world rect (ADR 0022 C2).
        // The ring is built from the frame's own projection and cached until the
        // view leaves it, so a steady camera or a small pan never re-tessellates.
        self.ensure_inverted_mask_fill(masks::mask_view_coverage(
            projection,
            self.targets.target_size,
            camera_position,
        ));
        Ok(light)
    }
}
