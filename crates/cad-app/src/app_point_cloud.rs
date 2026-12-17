//! `POINTCLOUDATTACH` / `-POINTCLOUDATTACH`: attach one point-cloud file as a
//! document resource plus one `AcDbPointCloud` entity.
//!
//! The command line grammar and the host file read live in `cad-ui-core`
//! (`session::pointcloud_attach_arguments`); the payload already carries the
//! host-read bytes and the extension-admitted format. This layer validates the
//! request, freezes the active UCS plane and drawing scene identity, and starts
//! one background decode job (`tasks::PointCloudAttachManager`). The worker never
//! touches `cad-db`: the host poll (`host::point_cloud`) embeds the resource and
//! creates the entity through the shared create funnel once the result settles
//! and is still current.

use super::*;
use crate::point_cloud::point_cloud_format_from_path;
use crate::tasks::{PointCloudAttachPlan, PointCloudAttachTake};

impl Application {
    /// `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`: validate, capture the
    /// active UCS plane and start the decode worker.
    pub(crate) fn point_cloud_attach_command(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::PointCloudAttach(payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "pointcloudattach.payload: POINTCLOUDATTACH needs a PointCloudAttach payload \
                 (path, format, bytes, origin, scale)"
                    .into(),
            ));
        };
        let path = payload.path.trim();
        if path.is_empty() {
            return Err(CadError::InvalidInput(
                "pointcloudattach.format: POINTCLOUDATTACH needs a point-cloud file path".into(),
            ));
        }
        let Some(format) = point_cloud_format_from_path(path) else {
            return Err(CadError::InvalidInput(format!(
                "pointcloudattach.format: `{path}` has no supported point-cloud extension \
                 (.las, .ply, .pcd, .xyz, .asc, .pts, .ptx, .csv)"
            )));
        };
        if format != payload.format {
            return Err(CadError::InvalidInput(format!(
                "pointcloudattach.format: `{path}` names {} but the payload carries {}",
                format.label(),
                payload.format.label()
            )));
        }
        if !payload.scale.is_finite() || payload.scale <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "pointcloudattach.invalid_scale: the point-cloud scale must be finite and > 0, \
                 got {}",
                payload.scale
            )));
        }
        if ![payload.origin.x, payload.origin.y, payload.origin.z]
            .into_iter()
            .all(f64::is_finite)
        {
            return Err(CadError::InvalidInput(
                "pointcloudattach.invalid_origin: the insertion origin must be finite".into(),
            ));
        }
        // The wasm/dom-canvas carrier has no attach path: refuse by name instead
        // of running the decode inline on the session thread.
        #[cfg(target_arch = "wasm32")]
        {
            return Err(CadError::Unsupported(
                "unsupported-runtime: pointcloudattach (this carrier has no point-cloud attach \
                 path)"
                    .into(),
            ));
        }
        let plane = self.command_work_plane(command);
        plane.validate().map_err(|error| {
            CadError::InvalidInput(format!(
                "pointcloudattach.invalid_ucs: the active UCS plane cannot place a point cloud: \
                 {error}"
            ))
        })?;
        let drawing = self.drawing(command.document)?;
        if drawing.layer(session.active_layer).is_none() {
            return Err(CadError::InvalidInput(format!(
                "pointcloudattach.no_layer: layer {} does not exist; nothing was attached",
                session.active_layer.0
            )));
        }
        let scene = drawing.scene_identity();
        let plan = PointCloudAttachPlan {
            document: command.document,
            scene,
            viewport: command.viewport,
            work_plane: plane,
            origin: payload.origin,
            scale: payload.scale,
            format,
            path: path.to_string(),
            bytes: Arc::clone(&payload.bytes),
        };
        self.start_point_cloud_attach_job(plan)?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "pointcloudattach.started".into(),
                message: format!(
                    "POINTCLOUDATTACH: decoding `{path}` as {} in the background; progress is \
                     reported by pointCloudAttachProgress and the AcDbPointCloud row is created \
                     when the decode settles",
                    format.label()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    pub(crate) fn start_point_cloud_attach_job(
        &mut self,
        plan: PointCloudAttachPlan,
    ) -> CadResult<()> {
        self.point_cloud_attach_jobs.start(plan).map(|_| ())
    }

    pub(crate) fn poll_point_cloud_attach_take(&mut self) -> PointCloudAttachTake {
        self.point_cloud_attach_jobs.poll()
    }

    pub fn point_cloud_attach_progress(&self) -> Option<crate::PointCloudAttachProgressSnapshot> {
        self.point_cloud_attach_jobs.progress()
    }

    /// Ask a running attach decode to stop; the slot is kept so the next poll
    /// reports `Cancelled`.
    pub(crate) fn cancel_point_cloud_attach(&mut self) {
        self.point_cloud_attach_jobs.request_cancel();
    }

    /// Cancel and release a running decode without a terminal report (document
    /// replaced or closed).
    pub(crate) fn abort_point_cloud_attach(&mut self) {
        self.point_cloud_attach_jobs.cancel();
    }
}
