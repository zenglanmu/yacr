#![allow(unused_imports, unused_macros)]
use super::*;

/// The image authoring/editing commands (Work-only).
impl Application {
    /// Dispatch one raster-image edit command.
    pub(crate) fn image_edit(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::ImageAttach => self.image_attach(session, command),
            ExtendedCommandId::ImageClip => self.image_clip(session, command),
            ExtendedCommandId::ImageAdjust | ExtendedCommandId::DashImageAdjust => {
                self.image_adjust(session, command)
            }
            other => Err(CadError::Invariant(format!(
                "not a raster-image edit command: {other:?}"
            ))),
        }
    }

    /// `IMAGEATTACH <file> <x> <y> <width_px> <height_px> <units_per_pixel>
    /// [<rotation_deg>]`.
    ///
    /// Builds one `SemanticGeometry::Image`: `origin` is the typed point,
    /// `u`/`v` are the per-pixel edge vectors rotated by the optional degrees
    /// (counter-clockwise about `+Z`; omitted = axis-aligned `(upp, 0, 0)` /
    /// `(0, upp, 0)`), `pixels` is the typed `(width, height)` in pixels, `file`
    /// is the **normalised** logical key and the clip starts empty with the
    /// image visible.
    ///
    /// The target is the session's active space. Model space goes through the
    /// shared create funnel; a paper layout is inserted on that layout's own
    /// draw-order sequence. A block definition is the named
    /// `imageattach.block_space` refusal, and a stale layout id is
    /// `imageattach.unknown_layout`. Every named refusal is checked before the
    /// transaction.
    fn image_attach(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ImageAttach(payload) = &command.payload else {
            return Err(image_refusal(
                "imageattach.payload",
                "IMAGEATTACH needs an ImageAttach payload (file, x, y, width_px, \
                 height_px, units_per_pixel)",
            ));
        };
        let ImageAttachCommand {
            file,
            origin,
            pixels,
            units_per_pixel,
            rotation,
        } = payload.as_ref();
        let Some(key) = cad_resources::image_resource_key(file) else {
            return Err(image_refusal(
                "imageattach.unsafe_reference",
                format!(
                    "`{}` is not a safe relative resource key (absolute paths, `..` \
                     traversal and URLs are refused)",
                    file.trim()
                ),
            ));
        };
        if !is_finite_point(*origin) {
            return Err(image_refusal(
                "imageattach.invalid_origin",
                format!("the image origin {origin:?} is not finite"),
            ));
        }
        if !pixels[0].is_finite() || !pixels[1].is_finite() || pixels[0] <= 0.0 || pixels[1] <= 0.0
        {
            return Err(image_refusal(
                "imageattach.invalid_pixels",
                format!(
                    "the pixel dimensions must be positive and finite, got {} x {}",
                    pixels[0], pixels[1]
                ),
            ));
        }
        if !units_per_pixel.is_finite() || *units_per_pixel <= 0.0 {
            return Err(image_refusal(
                "imageattach.invalid_units_per_pixel",
                format!(
                    "units per pixel must be finite and strictly positive, got \
                     {units_per_pixel}"
                ),
            ));
        }
        if !rotation.is_finite() {
            return Err(image_refusal(
                "imageattach.invalid_rotation",
                format!("the image rotation must be finite, got {rotation} degrees"),
            ));
        }
        // The world-space extent is `pixels * units_per_pixel`; both products
        // must stay finite or the frame/basis has no representable extent.
        let width = pixels[0] * units_per_pixel;
        let height = pixels[1] * units_per_pixel;
        if !width.is_finite() || !height.is_finite() {
            return Err(image_refusal(
                "imageattach.invalid_extent",
                format!(
                    "the world-space extent {} x {} (pixels x units_per_pixel) is not \
                     finite; reduce the pixel size or units per pixel",
                    pixels[0], pixels[1]
                ),
            ));
        }
        let stored_key = key.0;
        // The target is the session's active space: model space is the default,
        // a paper layout is the real layout entity write path, and a block
        // definition is refused by name (an image placed inside a block would be
        // shared by every reference, which this placement model cannot express).
        let space = match &session.active_space {
            SpaceId::Model => SpaceId::Model,
            SpaceId::Paper(layout) => {
                let document = self
                    .workspace
                    .documents
                    .get(&command.document)
                    .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
                if document.drawing.layout(*layout).is_none() {
                    return Err(image_refusal(
                        "imageattach.unknown_layout",
                        format!(
                            "the active space names layout {} but this drawing has no such \
                             layout; nothing was written",
                            layout.0
                        ),
                    ));
                }
                SpaceId::Paper(*layout)
            }
            SpaceId::Block(block) => {
                return Err(CadError::Unsupported(format!(
                    "imageattach.block_space: the active space is block definition {}; an image \
                     attach targets model space or a paper layout, and a block definition would \
                     share one placement across every reference",
                    block.0
                )))
            }
        };
        let (u, v) = image_basis(*units_per_pixel, *rotation);
        let geometry = SemanticGeometry::Image {
            origin: *origin,
            u,
            v,
            pixels: *pixels,
            file: Some(stored_key.clone()),
            clip: None,
            visible: true,
            adjust: ImageAdjust::default(),
        };
        let mut outcome = match &space {
            SpaceId::Paper(layout) => {
                self.commit_new_layout_entity(session, command, geometry, *layout, "attach image")?
            }
            _ => self.commit_new_entity(session, command, geometry, "attach image")?,
        };
        let target = match &space {
            SpaceId::Paper(layout) => format!("paper layout {}", layout.0),
            _ => "model space".to_string(),
        };
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "imageattach.created".into(),
            message: format!(
                "IMAGEATTACH: attached `{stored_key}` as {} x {} px at ({}, {}, {}) in {target}; \
                 extent {} x {} world units ({} per pixel), rotation {rotation} degrees; the \
                 texture is resolved from the drawing directory by the host, which reloads image \
                 resources after this command (unresolved keys appear in the host image report)",
                pixels[0], pixels[1], origin.x, origin.y, origin.z, width, height, units_per_pixel
            ),
        });
        Ok(outcome)
    }

    /// `IMAGECLIP <minx> <miny> <maxx> <maxy>` / `IMAGECLIP POLY …` / `IMAGECLIP OFF`.
    ///
    /// Pre-selection command: exactly one selected, directly addressable `Image`
    /// entity. Two boundary forms are stored, both with `inside: true`:
    ///
    /// * [`ImageClipCommand::Rect`] — the rectangle is in the image's **pixel
    ///   coordinate space** and is stored as its two opposite corners (the
    ///   renderer reads two vertices as a rectangle).
    /// * [`ImageClipCommand::Polygon`] — three or more **world-space** points.
    ///   Every point must lie on the image plane (the named
    ///   `imageclip.polygon_non_coplanar` refusal otherwise); each is mapped into
    ///   pixel space with the image's own `u`/`v` basis and stored as the N-gon.
    ///   Fewer than three distinct points is `imageclip.polygon_points`, an
    ///   edge-crossing boundary is `imageclip.polygon_self_intersection`, and a
    ///   degenerate image basis is `imageclip.degenerate_plane`.
    ///
    /// `OFF` clears the clip. An identical clip is `imageclip.unchanged` and opens
    /// no transaction.
    fn image_clip(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ImageClip(payload) = &command.payload else {
            return Err(image_refusal(
                "imageclip.payload",
                "IMAGECLIP needs an ImageClip payload (`<minx> <miny> <maxx> <maxy>`, `POLY <x1> \
                 <y1> <x2> <y2> <x3> <y3> …` or `OFF`)",
            ));
        };
        let (document_id, candidate, before) =
            self.one_selected_image(session, command, "IMAGECLIP", "imageclip")?;
        self.write_image_clip(document_id, candidate, before, payload.as_ref())
    }

    /// The validated write half of [`Self::image_clip`]: one transaction / one
    /// undo step on one already-resolved image row.
    ///
    /// Split out so `CLIP`/`CLIPIT` (which use their own selection rules and may
    /// select boundary entities too) reuse this exact validation and write path
    /// instead of a second clip model. Every refusal here happens before the
    /// transaction, so a refused request writes nothing.
    pub(crate) fn write_image_clip(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        before: DbEntity,
        request: &ImageClipCommand,
    ) -> CadResult<CommandOutcome> {
        let SemanticGeometry::Image {
            origin, u, v, clip, ..
        } = &before.geometry
        else {
            return Err(image_refusal(
                "imageclip.not_image",
                format!(
                    "entity {} is a {}, not a raster image",
                    before.id.0,
                    class_name(&before.geometry)
                ),
            ));
        };
        let new_clip = match request {
            ImageClipCommand::Off => None,
            ImageClipCommand::Rect([minx, miny, maxx, maxy]) => {
                if ![minx, miny, maxx, maxy]
                    .iter()
                    .all(|value| value.is_finite())
                    || minx >= maxx
                    || miny >= maxy
                {
                    return Err(image_refusal(
                        "imageclip.invalid_rect",
                        format!(
                            "the pixel-space rectangle must be finite with minx < maxx and \
                             miny < maxy, got [{minx}, {miny}] .. [{maxx}, {maxy}]"
                        ),
                    ));
                }
                Some(ImageClip {
                    vertices: vec![[*minx, *miny], [*maxx, *maxy]],
                    inside: true,
                })
            }
            ImageClipCommand::Polygon(points) => Some(polygon_clip(points, *origin, *u, *v)?),
        };
        let object = Some(ObjectId(before.id.0));
        if *clip == new_clip {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object,
                    code: "imageclip.unchanged".into(),
                    message: format!(
                        "IMAGECLIP: image entity {} already has this pixel-space clip; \
                         nothing was written",
                        before.id.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut after = before.clone();
        if let SemanticGeometry::Image { clip: slot, .. } = &mut after.geometry {
            *slot = new_clip.clone();
        }
        let label = if new_clip.is_some() {
            "image clip"
        } else {
            "image clip off"
        };
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            staged.update_entity(after.clone())?;
            staged.commit()?
        };
        let stored = candidate.entity(after.id).cloned().ok_or_else(|| {
            CadError::Invariant("IMAGECLIP: the image vanished after commit".into())
        })?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
                patches: vec![drawing_patch(before.id, Some(before.clone()), Some(stored))],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        let (code, message) = match &new_clip {
            Some(clip) if clip.vertices.len() == 2 => (
                "imageclip.applied",
                format!(
                    "IMAGECLIP: set a pixel-space clip on image entity {} from ({}, {}) to \
                     ({}, {}); 2-vertex rectangle (inside)",
                    before.id.0,
                    clip.vertices[0][0],
                    clip.vertices[0][1],
                    clip.vertices[1][0],
                    clip.vertices[1][1]
                ),
            ),
            Some(clip) => (
                "imageclip.applied",
                format!(
                    "IMAGECLIP: set a pixel-space {}-vertex polygon clip on image entity {} \
                     (inside)",
                    clip.vertices.len(),
                    before.id.0
                ),
            ),
            None => (
                "imageclip.removed",
                format!(
                    "IMAGECLIP OFF: cleared the pixel-space clip on image entity {}",
                    before.id.0
                ),
            ),
        };
        Ok(CommandOutcome {
            objects: vec![ObjectId(before.id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object,
                code: code.into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
