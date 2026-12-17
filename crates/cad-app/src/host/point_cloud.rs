//! Host-side settlement of the background `POINTCLOUDATTACH` decode job.
//!
//! The command half (`app_point_cloud`) validates the request, freezes the
//! active UCS plane and drawing scene identity, and starts one worker. This
//! module is the other half: poll the application once, re-check the document
//! and scene identity, embed the content-addressed resource, and create the
//! `AcDbPointCloud` entity through the shared create funnel (one transaction /
//! one undo record) only when the result is still current.

use super::*;
use crate::host::resources::BundledResource;
use crate::point_cloud::POINT_CLOUD_TYPE_KEY;
use crate::tasks::{PointCloudAttachPlan, PointCloudAttachProduct, PointCloudAttachTake};
use crate::{CommandId, CommandPayload, ExtendedCommandId};

/// The outcome of polling the background point-cloud attach job once.
#[derive(Debug)]
pub enum PointCloudAttachPoll {
    /// No point-cloud attach job is current.
    Idle,
    /// The worker is still running; progress rides
    /// `cad_status.pointCloudAttachProgress`.
    Running,
    /// The resource was embedded and one entity was committed in one
    /// transaction.
    Done {
        object: ObjectId,
        format: String,
        points: u64,
        resource_key: String,
        diagnostics: Vec<Diagnostic>,
    },
    /// The host cancelled the job; nothing was published.
    Cancelled,
    /// The result was discarded because the drawing changed while it decoded.
    Stale,
    /// The job genuinely failed (corrupt/empty/limit/format/scale); the drawing
    /// is untouched.
    Failed { error: CadError },
}

impl HostController {
    /// Poll the background point-cloud attach job and commit a current,
    /// non-stale result.
    ///
    /// The drawing is never modified unless `Done` is returned.
    pub fn poll_point_cloud_attach(&mut self) -> PointCloudAttachPoll {
        match self.application.poll_point_cloud_attach_take() {
            PointCloudAttachTake::Idle => PointCloudAttachPoll::Idle,
            PointCloudAttachTake::Running => PointCloudAttachPoll::Running,
            PointCloudAttachTake::Cancelled => PointCloudAttachPoll::Cancelled,
            PointCloudAttachTake::Stale => PointCloudAttachPoll::Stale,
            PointCloudAttachTake::Failed(error) => PointCloudAttachPoll::Failed { error },
            PointCloudAttachTake::Done { plan, product } => {
                match self.commit_point_cloud_attach(&plan, &product) {
                    Ok((object, format, points, resource_key, diagnostics)) => {
                        PointCloudAttachPoll::Done {
                            object,
                            format,
                            points,
                            resource_key,
                            diagnostics,
                        }
                    }
                    Err(CadError::StaleResult) => PointCloudAttachPoll::Stale,
                    Err(error) => PointCloudAttachPoll::Failed { error },
                }
            }
        }
    }

    /// Live `POINTCLOUDATTACH` progress, or `None` when no job is current.
    pub fn point_cloud_attach_progress(&self) -> Option<crate::PointCloudAttachProgressSnapshot> {
        self.application.point_cloud_attach_progress()
    }

    /// Ask the running attach decode to stop; the slot is kept so the next poll
    /// reports [`PointCloudAttachPoll::Cancelled`]; nothing is published.
    pub fn cancel_point_cloud_attach(&mut self) {
        self.application.cancel_point_cloud_attach();
    }

    /// Embed the resource and create the entity in one transaction.
    ///
    /// The stale guard runs **before** the resource insert so a discarded job
    /// cannot leave an orphan content-addressed entry behind.
    fn commit_point_cloud_attach(
        &mut self,
        plan: &PointCloudAttachPlan,
        product: &PointCloudAttachProduct,
    ) -> CadResult<(ObjectId, String, u64, String, Vec<Diagnostic>)> {
        if plan.document != self.document_id {
            return Err(CadError::StaleResult);
        }
        {
            let document = self
                .application
                .workspace
                .documents
                .get(&self.document_id)
                .ok_or(CadError::StaleResult)?;
            if document.drawing.scene_identity() != plan.scene {
                return Err(CadError::StaleResult);
            }
            if document.drawing.layer(self.session.active_layer).is_none() {
                return Err(CadError::InvalidInput(format!(
                    "pointcloudattach.no_layer: layer {} does not exist; nothing was attached",
                    self.session.active_layer.0
                )));
            }
        }
        let resource = BundledResource {
            kind: BundledKind::PointCloud,
            key: product.prepared.resource_key.clone(),
            name: product.prepared.resource_key.clone(),
            source: Some(plan.path.clone()),
            bytes: Arc::clone(&product.prepared.bytes),
        };
        self.insert_bundled_resources(&[resource])?;
        let command = Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::PointCloudAttach),
            document: self.document_id,
            viewport: plan.viewport,
            payload: CommandPayload::None,
        };
        let mut outcome = self.application.commit_new_entity_typed(
            &self.session,
            &command,
            product.geometry.clone(),
            POINT_CLOUD_TYPE_KEY,
            "attach point cloud",
        )?;
        if let Some(changes) = &outcome.changes {
            self.dirty_scope.merge(&changes.scope);
        }
        let object = outcome.objects.first().copied().ok_or_else(|| {
            CadError::Invariant(
                "pointcloudattach.created_missing: the create funnel returned no object id".into(),
            )
        })?;
        let (transform, point_count, resource_key) = match &product.geometry {
            SemanticGeometry::PointCloud {
                transform,
                point_count,
                resource,
                ..
            } => (
                *transform,
                *point_count,
                resource.clone().unwrap_or_default(),
            ),
            _ => {
                return Err(CadError::Invariant(
                    "pointcloudattach.created_type: the product is not a PointCloud geometry"
                        .into(),
                ))
            }
        };
        let format_label = product.prepared.format.label().to_string();
        outcome.diagnostics.push(Diagnostic {
            object: Some(object),
            code: "pointcloudattach.created".into(),
            message: format!(
                "POINTCLOUDATTACH: created one AcDbPointCloud in model space; format={format_label} \
                 points={point_count} resource_key={resource_key} ucs_origin=({}, {}, {}) \
                 scale={} ucs_plane_origin=({}, {}, {}) ucs_u=({}, {}, {}) ucs_v=({}, {}, {}) \
                 transform={:?}",
                plan.origin.x,
                plan.origin.y,
                plan.origin.z,
                plan.scale,
                plan.work_plane.origin.x,
                plan.work_plane.origin.y,
                plan.work_plane.origin.z,
                plan.work_plane.u.x,
                plan.work_plane.u.y,
                plan.work_plane.u.z,
                plan.work_plane.v.x,
                plan.work_plane.v.y,
                plan.work_plane.v.z,
                transform.matrix
            ),
        });
        Ok((
            object,
            format_label,
            point_count,
            resource_key,
            outcome.diagnostics,
        ))
    }
}
