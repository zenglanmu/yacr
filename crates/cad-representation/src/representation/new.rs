#![allow(unused_imports, unused_macros)]
use super::*;

impl RepresentationContext {
    pub fn new(document: DocumentId, tolerance: TolerancePolicy, stamp: TaskStamp) -> Self {
        RepresentationContext {
            document,
            tolerance,
            stamp,
            fonts: None,
            images: None,
            point_clouds: None,
            annotation_scale: None,
            packed_line_segments: false,
            conic_stats: None,
            force_chord_conics: false,
            wipeout_frames: false,
            // No image boundary frame unless a caller asks for one: a textured
            // image keeps the pre-`TFRAMES` draw.
            image_frames: false,
            // AutoCAD's documented `FILLMODE`/`QTEXT` initial values: filled
            // areas on, quick text off.
            fill: true,
            qtext: false,
            // `ATTDISP` starts at Normal: visible values draw, invisible ones do
            // not (a constant definition still draws in every mode).
            attdisp: AttributeDisplay::Normal,
            // `None` keeps the build's own tessellation budget, so a caller
            // that never received a `VIEWRES` value builds exactly the scene it
            // built before the token was consumed.
            curve_segments: None,
            // `false` keeps the filled-mesh + stored-edge body display, which is
            // the pre-`VSCURRENT` scene (the session default is `SHADED`).
            body_wireframe: false,
            // `false` keeps the opaque filled-mesh + stored-edge display; X-Ray
            // only turns on when `VSCURRENT XRAY` asks for it.
            body_xray: false,
            body_edges: true,
            edge_color: None,
        }
    }

    /// Attach a font set so text can be outlined into drawable polylines.
    pub fn with_fonts(mut self, fonts: Arc<FontEngine>) -> Self {
        self.fonts = Some(fonts);
        self
    }

    /// Attach decoded raster images so an `Image` can become a texture
    /// primitive instead of an outline-only frame.
    pub fn with_images(mut self, images: Arc<DecodedImageCache>) -> Self {
        self.images = Some(images);
        self
    }

    /// Attach decoded point clouds so a `PointCloud` entity becomes display
    /// point fragments instead of an unresolved diagnostic.
    pub fn with_point_clouds(mut self, point_clouds: Arc<DecodedPointCloudCache>) -> Self {
        self.point_clouds = Some(point_clouds);
        self
    }

    pub fn with_packed_line_segments(mut self) -> Self {
        self.packed_line_segments = true;
        self
    }

    /// Attach Conic plumbing counters so a caller can observe how many conics
    /// were produced and how many are SDF-eligible.
    pub fn with_conic_stats(mut self, stats: Arc<ConicStats>) -> Self {
        self.conic_stats = Some(stats);
        self
    }

    /// Force every conic through the chord path (the SDF soft-revert lever).
    pub fn with_force_chord_conics(mut self) -> Self {
        self.force_chord_conics = true;
        self
    }

    /// Apply the drawing's active annotation scale while building.
    pub fn with_annotation_scale(mut self, scale: AnnotationScaleRef) -> Self {
        self.annotation_scale = Some(scale);
        self
    }

    /// Emit a drawable boundary frame on every WIPEOUT mask (`WIPEOUTFRAME`
    /// 1/2). The display build sets this for `ON` and `DisplayNotPlot`; the
    /// vector-plot build sets it only for `ON`, which keeps `DisplayNotPlot`
    /// out of the plot without a second flag.
    pub fn with_wipeout_frames(mut self, enabled: bool) -> Self {
        self.wipeout_frames = enabled;
        self
    }

    /// Emit a drawable boundary frame on every raster image (`TFRAMES` ON).
    ///
    /// The default is `false`, which keeps the pre-`TFRAMES` draw: a textured
    /// image contributes its quad only. Setting this adds the closed outline
    /// (`DisplayPrimitive::Lines`) of the placed image rectangle, with the same
    /// `image.*` diagnostics for an image that cannot become a texture.
    pub fn with_image_frames(mut self, enabled: bool) -> Self {
        self.image_frames = enabled;
        self
    }

    /// Draw filled areas filled (`true`) or outline-only (`false`): `FILL`.
    ///
    /// The default is `true`; a caller passes the session `FILL` token straight
    /// through, so `FILL OFF` reaches the provider as this one flag.
    pub fn with_fill(mut self, enabled: bool) -> Self {
        self.fill = enabled;
        self
    }

    /// Draw text as its placeholder rectangle: `QTEXT`.
    ///
    /// The default is `false` (glyphs as usual). A caller passes the session
    /// `QTEXT` token straight through.
    pub fn with_qtext(mut self, enabled: bool) -> Self {
        self.qtext = enabled;
        self
    }

    /// Set the `ATTDISP` display state for block-attribute values.
    ///
    /// The default is [`AttributeDisplay::Normal`]; a caller passes the session
    /// token straight through. The plot path always uses `Normal`, so a screen
    /// `ATTDISP OFF` cannot hide plotted attribute text.
    pub fn with_attdisp(mut self, mode: AttributeDisplay) -> Self {
        self.attdisp = mode;
        self
    }

    /// Cap chord segments per curve: `VIEWRES`.
    ///
    /// `None` (the default) keeps the build's own tessellation budget; a value
    /// is the session `VIEWRES` percentage turned into a segment ceiling by
    /// [`crate::provider::viewres_segment_ceiling`]. Only chord-tessellated
    /// curves are affected — see [`Self::curve_segments`].
    pub fn with_curve_segments(mut self, ceiling: Option<usize>) -> Self {
        self.curve_segments = ceiling;
        self
    }

    /// Draw 3D bodies as edges only: `VSCURRENT WIREFRAME`.
    ///
    /// The default is `false` (`SHADED`, the pre-`VSCURRENT` filled display). A
    /// caller passes the session visual-style token through as this one flag;
    /// it affects `Body3d` fragments only — see [`Self::body_wireframe`].
    pub fn with_body_wireframe(mut self, enabled: bool) -> Self {
        self.body_wireframe = enabled;
        self
    }

    /// Draw 3D bodies translucent with an opaque edge overlay: `VSCURRENT
    /// XRAY` / `X-RAY`.
    ///
    /// The default is `false` (`SHADED`). The fill fragment carries
    /// [`crate::XRAY_BODY_ALPHA`] and the edge overlay stays opaque; this flag
    /// affects `Body3d` fragments only — see [`Self::body_xray`]. A wireframe
    /// request (`body_wireframe`) takes precedence when both are set.
    pub fn with_body_xray(mut self, enabled: bool) -> Self {
        self.body_xray = enabled;
        self
    }

    /// Show or hide a shaded body's edge overlay (`EDGES`).
    ///
    /// `false` keeps the fill but drops stored/topology edges; a wire-only body
    /// (no triangles) also draws nothing because edges are its only geometry.
    pub fn with_body_edges(mut self, enabled: bool) -> Self {
        self.body_edges = enabled;
        self
    }

    /// Set the session edge colour for the 3D body edge overlay.
    pub fn with_edge_color(mut self, color: Option<[u8; 3]>) -> Self {
        self.edge_color = color;
        self
    }
}
