//! The late extended-command mapper: waves 14-24.
//!
//! Split out of [`super::dispatch_extended`] so that file stays well under the
//! line limit. Every arm here is the same inherent [`Application`] dispatch; the
//! early waves stay in the parent, which routes its remaining names here. The
//! caller has already authorized the command and checked the stale document.

use super::*;
use cad_kernel_adapter::{BooleanOp, MeshRepairMode, PrimitiveKind};

impl Application {
    /// Dispatch one of the late (`ExtendedCommandId` wave 14-24) names.
    pub(crate) fn dispatch_extended_late(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        let outcome = match ext {
            // Wave 14 / ADR-0036 phase C1: the seven primitive families create
            // one real exact `Body3d` (one transaction, one undo step) through
            // the carrier-injected `SolidModeler`; a carrier without one refuses
            // with `unsupported-runtime: solid-modeler`.
            ExtendedCommandId::Box => {
                self.create_solid_primitive(session, command, PrimitiveKind::Box)?
            }
            ExtendedCommandId::Cone => {
                self.create_solid_primitive(session, command, PrimitiveKind::Cone)?
            }
            ExtendedCommandId::Cylinder => {
                self.create_solid_primitive(session, command, PrimitiveKind::Cylinder)?
            }
            ExtendedCommandId::Sphere => {
                self.create_solid_primitive(session, command, PrimitiveKind::Sphere)?
            }
            ExtendedCommandId::Torus => {
                self.create_solid_primitive(session, command, PrimitiveKind::Torus)?
            }
            ExtendedCommandId::Wedge => {
                self.create_solid_primitive(session, command, PrimitiveKind::Wedge)?
            }
            ExtendedCommandId::Pyramid => {
                self.create_solid_primitive(session, command, PrimitiveKind::Pyramid)?
            }
            // ADR-0036 phase C2: the three booleans are real background jobs. The
            // command only validates/refuses and starts the worker; the host
            // commits the body when it polls a current, non-stale result.
            ExtendedCommandId::Union => self.boolean_solids(session, command, BooleanOp::Union)?,
            ExtendedCommandId::Subtract => {
                self.boolean_solids(session, command, BooleanOp::Subtract)?
            }
            ExtendedCommandId::Intersect => {
                self.boolean_solids(session, command, BooleanOp::Intersect)?
            }
            // ADR-0061 P-MESH-1b: mesh repair (orientation / winding rebuild) is
            // the same background slot as the mesh booleans.
            ExtendedCommandId::MeshRepair => {
                self.repair_mesh(session, command, MeshRepairMode::Orientation)?
            }
            ExtendedCommandId::MeshRebuild => {
                self.repair_mesh(session, command, MeshRepairMode::Rebuild)?
            }
            // ADR-0036 P2.0: CHAMFEREDGE cuts one edge of the selected exact
            // solid in place (one transaction / one undo step). The host builds
            // the body+seed payload from the one-pick capture.
            ExtendedCommandId::ChamferEdge => self.chamfer_solid_edge(session, command)?,
            // ADR-0036 P2.1c-2: FILLETEDGE rounds one edge of the selected exact
            // solid in place (same capture shape as CHAMFEREDGE; the radius is the
            // session typed channel).
            ExtendedCommandId::FilletEdge => self.fillet_solid_edge(session, command)?,
            // SHELL hollows one selected axis-aligned exact box in place. The
            // exact boolean path composes the kernel's box primitive with a
            // subtract; no mesh fill and no new kernel capability are claimed.
            ExtendedCommandId::Shell => self.shell_selected_box(session, command)?,
            ExtendedCommandId::GeomConstraint => self.apply_sketch_constraint(session, command)?,
            ExtendedCommandId::DimConstraint => self.apply_sketch_dimension(session, command)?,
            ExtendedCommandId::DelConstraint => self.delete_sketch_constraints(session, command)?,
            // EXTRUDECUT extrudes the selected closed profile through the selected
            // exact body and subtracts the cutter in place (one transaction).
            ExtendedCommandId::ExtrudeCut => self.extrude_cut_selected(session, command)?,
            // HOLE cuts one simple vertical cylinder from the selected body's top
            // display bound along world -Z in place (one transaction / one undo).
            ExtendedCommandId::Hole => self.hole_selected_body(session, command)?,
            // PRESSPULL moves one face of the selected exact solid in place
            // (same capture shape and in-place rewrite as CHAMFEREDGE; the
            // signed distance is the session typed channel).
            ExtendedCommandId::PressPull => self.press_pull_face(session, command)?,
            // EXTRUDE turns the selected closed planar profile into one new exact
            // solid (the "draw a shape, pull it up" command).
            ExtendedCommandId::Extrude => self.extrude_selected_profile(session, command)?,
            ExtendedCommandId::Revolve => self.revolve_selected_profile(session, command)?,
            // FOLLOWME sweeps the selected profile along the selected path into
            // one closed mesh body (kernel-free, one transaction / one undo).
            ExtendedCommandId::FollowMe => self.follow_me(session, command)?,
            // SketchUp construction shapes: one closed polyline each, from the
            // three captured points (kernel-free).
            ExtendedCommandId::RectangRotated => self.rotated_rectangle(session, command)?,
            ExtendedCommandId::Pie => self.pie(session, command)?,
            // SketchUp Paint Bucket: one material assigned to the selection (one
            // table write / one undo step), plus the read-only materials report.
            ExtendedCommandId::Paint => self.paint_selection(session, command)?,
            ExtendedCommandId::Materials => self.list_materials(command)?,
            // `MATBROWSEROPEN`/`MATEDITOROPEN`: the client opens the
            // chrome-local Materials Browser/Editor; over IPC both answer the
            // same read-only document-material report as `MATERIALS` (never a
            // write and never the old "no material/texture model" refusal).
            ExtendedCommandId::Matbrowseropen | ExtendedCommandId::Mateditoropen => {
                self.list_materials(command)?
            }
            // `XEDGES` extracts the selected bodies' stored display edges as
            // LINE rows (one transaction / one undo step; the body stays).
            ExtendedCommandId::Xedges => self.extract_body_edges(session, command)?,
            // Wave 11 aliases: `3DORBIT`/`3DPAN` are the **same** camera handlers
            // as `ORBIT`/`PAN` (typed payloads, identical refusals); there is no
            // interactive 3D navigation controller in this build.
            ExtendedCommandId::ThreeDOrbit => self.orbit(session, command)?,
            ExtendedCommandId::ThreeDPan => self.pan(session, command)?,
            ExtendedCommandId::ExplodeAssembly => self.explode_assembly(session, command)?,
            // `THICKEN`: one planar sheet body offset into a closed solid.
            ExtendedCommandId::Thicken => self.thicken(session, command)?,
            // `CONVTOMESH`: selected whole model-space bodies → one mesh row
            // each (source rows replaced; one transaction / one undo step).
            ExtendedCommandId::ConvertToMesh => self.convert_to_mesh(session, command)?,
            // `SWEEP`: a closed profile along one straight open path (exact solid).
            ExtendedCommandId::Sweep => self.sweep_selected_profile(session, command)?,
            // `LOFT`: two parallel closed profiles joined into an exact solid.
            ExtendedCommandId::Loft => self.loft_selected_profiles(session, command)?,
            // INTERFERE: pairwise exact interference report of the current
            // selection, optionally creating one intersection solid per pair.
            ExtendedCommandId::Interfere => self.interfere(session, command)?,
            // SLICE: cut one exact closed solid by the three-point payload plane
            // into its two exact halves (one transaction / one undo step).
            ExtendedCommandId::Slice => self.slice_selected_solid(session, command)?,
            // Wave 14: MIRROR3D/ROTATE3D are real world-axis transforms; the
            // remaining names are stable named refusals.
            // `3DALIGN` (Wave 11 graduated): three source/destination point
            // pairs define a rigid proper 3D transform applied in place (one
            // transaction / one undo step).
            ExtendedCommandId::ThreeDAlign => self.align3d_entities(session, command)?,
            ExtendedCommandId::Mirror3D => self.mirror3d_selection(session, command)?,
            ExtendedCommandId::Rotate3D => self.rotate3d_selection(session, command)?,
            ExtendedCommandId::PolySolid
            | ExtendedCommandId::Imprint
            | ExtendedCommandId::OffsetEdge
            | ExtendedCommandId::Edge => self.extended_w14_refusals(command, ext)?,
            // P-MESH-2/3: real mesh edits through the kernel-free shared layer.
            ExtendedCommandId::MeshRefine => self.refine_meshes(session, command)?,
            ExtendedCommandId::MeshSmooth => self.smooth_meshes(session, command)?,
            ExtendedCommandId::MeshCap => self.cap_mesh(session, command)?,
            // Wave 15: stable named refusals.
            ExtendedCommandId::SurfBlend
            | ExtendedCommandId::SurfExtend
            | ExtendedCommandId::SurfExtractCurve
            | ExtendedCommandId::SurfFillet
            | ExtendedCommandId::SurfNetwork
            | ExtendedCommandId::SurfOffset
            | ExtendedCommandId::SurfPatch
            | ExtendedCommandId::SurfSculpt
            | ExtendedCommandId::SurfTrim
            | ExtendedCommandId::SurfUntrim
            | ExtendedCommandId::MeshCreate
            | ExtendedCommandId::MeshCollapse
            | ExtendedCommandId::MeshCrease
            | ExtendedCommandId::MeshExtrude
            | ExtendedCommandId::MeshMerge
            | ExtendedCommandId::MeshOptions
            | ExtendedCommandId::MeshPrimitiveOptions
            | ExtendedCommandId::MeshSmoothLess
            | ExtendedCommandId::MeshSmoothMore
            | ExtendedCommandId::MeshSpin
            | ExtendedCommandId::MeshSplit
            | ExtendedCommandId::MeshUncrease => self.extended_w15_refusals(command, ext)?,
            // Wave 16: the raster-image report and its three real authoring
            // commands; the remaining names are stable refusals.
            ExtendedCommandId::Image | ExtendedCommandId::DashImage => {
                self.extended_w16_reports(session, command, ext)?
            }
            ExtendedCommandId::ImageAttach
            | ExtendedCommandId::ImageClip
            | ExtendedCommandId::ImageAdjust
            | ExtendedCommandId::DashImageAdjust => self.image_edit(session, command, ext)?,
            ExtendedCommandId::ImageQuality
            | ExtendedCommandId::ImageApp
            | ExtendedCommandId::ImageAsyncWait
            | ExtendedCommandId::ImageEdit
            | ExtendedCommandId::ClassicImage
            | ExtendedCommandId::PdfAttach
            | ExtendedCommandId::DashPdfAttach
            | ExtendedCommandId::PdfClip
            | ExtendedCommandId::PdfLayers
            | ExtendedCommandId::PdfAdjust
            | ExtendedCommandId::PdfImport
            | ExtendedCommandId::DashPdfImport
            | ExtendedCommandId::PdfShxText
            | ExtendedCommandId::DashPdfShxText
            | ExtendedCommandId::DgnAttach
            | ExtendedCommandId::DashDgnAttach
            | ExtendedCommandId::DgnClip
            | ExtendedCommandId::DgnLayers
            | ExtendedCommandId::DgnAdjust => self.extended_w16_refusals(command, ext)?,
            // XCLIP stores a display-only block-reference clip boundary on one
            // selected INSERT (Work-only, one transaction / one undo step).
            ExtendedCommandId::Xclip => self.xclip_edit(session, command)?,
            // Waves 17-24: the data-driven named refusals (see `RefusalId`).
            ExtendedCommandId::Refusal(name) => self.extended_refusal_named(command, name)?,
            other => {
                return Err(CadError::Invariant(format!(
                    "unhandled extended command {other:?}"
                )))
            }
        };
        Ok(outcome)
    }
}
