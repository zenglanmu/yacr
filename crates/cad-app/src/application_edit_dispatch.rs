//! Selection-, layer-, report-, view- and edit-phase routing for
//! [`crate::Application::execute`].
//!
//! The single dispatch entry point keeps its authorization, stale-document and
//! navigation-boundary checks in `application.rs`; each phase method here owns a
//! cohesive block of the command table and returns `None` when the id belongs to
//! another phase. Call order is preserved by the orchestrator, so the
//! predicate-guarded batch arms still run before the exact-id arms.

use super::*;

impl Application {
    pub(super) fn dispatch_edit_commands(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<Option<CommandOutcome>> {
        let result = match command.id {
            CommandId::CreateLine
            | CommandId::CreateCircle
            | CommandId::CreateCircle2P
            | CommandId::CreateCircle3P
            | CommandId::CreateCircleDiameter
            | CommandId::CreateCircleTtr
            | CommandId::CreateArc
            | CommandId::CreateArc2Point
            | CommandId::CreateXLine
            | CommandId::CreateRay
            | CommandId::CreatePolyline
            | CommandId::Wipeout
            | CommandId::CreateRectangle
            | CommandId::CreateEllipse
            | CommandId::CreatePolygon
            | CommandId::CreatePolygonCircumscribed
            | CommandId::CreatePoint
            | CommandId::CreateSpline
            | CommandId::DimLinear
            | CommandId::DimAligned
            | CommandId::DimRotated
            | CommandId::DimSpace
            | CommandId::DimTextEdit
            | CommandId::DimEdit
            | CommandId::DimOverride
            | CommandId::QDim
            | CommandId::DimJogLine
            | CommandId::DimBreak
            | CommandId::DimRadius
            | CommandId::DimDiameter
            | CommandId::DimCenter
            | CommandId::DimAngular
            | CommandId::DimOrdinate
            | CommandId::DimBaseline
            | CommandId::DimContinue
            | CommandId::Hatch
            | CommandId::HatchPoint
            | CommandId::Boundary
            | CommandId::HatchGenerateBoundary
            | CommandId::HatchToBack
            | CommandId::Gradient
            | CommandId::HatchEdit
            | CommandId::MoveEntities
            | CommandId::MoveArray
            | CommandId::TrimEntity
            | CommandId::ExtendEntity
            | CommandId::Break
            | CommandId::Divide
            | CommandId::MeasurePoints
            | CommandId::Lengthen
            | CommandId::ScaleText
            | CommandId::Torient
            | CommandId::TCase
            | CommandId::Txt2MText
            | CommandId::TextToFront
            | CommandId::JustifyText
            | CommandId::TextScale
            | CommandId::TextAlignEdges
            | CommandId::TextCount
            | CommandId::TextCircle
            | CommandId::TextMask
            | CommandId::TextUnmask
            | CommandId::ChamferLines
            | CommandId::FilletLines
            | CommandId::ChamferPolyline
            | CommandId::FilletPolyline
            | CommandId::RevisionCloud
            | CommandId::ArrayRectangular
            | CommandId::ArrayPolar
            | CommandId::ArrayPath
            | CommandId::AlignEntities
            | CommandId::StretchEntities
            | CommandId::EraseEntities
            | CommandId::Join
            | CommandId::ExplodeEntities
            | CommandId::CopyEntities
            | CommandId::RotateEntities
            | CommandId::ScaleEntities
            | CommandId::ScaleAxes
            | CommandId::MirrorEntities
            | CommandId::CopyToClipboard
            | CommandId::CutToClipboard
            | CommandId::PasteFromClipboard
            | CommandId::CopyToClipboardBase
            | CommandId::CutToClipboardBase
            | CommandId::PasteOriginalCoordinates
            | CommandId::PasteBlock
            | CommandId::OffsetEntity
            | CommandId::SetActiveLayer
            | CommandId::SetEntityProperty
            | CommandId::Param
            | CommandId::MatchProp
            | CommandId::GripStretch
            | CommandId::Reverse
            | CommandId::Pedit
            | CommandId::Oops
            | CommandId::Overkill
            | CommandId::BreakAtPoint
            | CommandId::CreateText
            | CommandId::CreateMText
            | CommandId::CreateShape
            | CommandId::MLeader
            | CommandId::TextEdit
            | CommandId::InsertBlock
            | CommandId::MakeUnique
            | CommandId::InsertComponent
            | CommandId::ReplaceComponent
            | CommandId::ComponentPattern
            | CommandId::MirrorComponent
            | CommandId::Mate
            | CommandId::DelMate
            | CommandId::MateFlip
            | CommandId::DatumPlane
            | CommandId::DatumAxis
            | CommandId::Wall
            | CommandId::Level
            | CommandId::LevelEdit
            | CommandId::GridLine
            | CommandId::Room
            | CommandId::Door
            | CommandId::Window
            | CommandId::Opening
            | CommandId::Floor
            | CommandId::Roof
            | CommandId::Ceiling
            | CommandId::Beam
            | CommandId::Brace
            | CommandId::Column
            | CommandId::Stair
            | CommandId::Ramp
            | CommandId::Footing
            | CommandId::Duct
            | CommandId::CableTray
            | CommandId::Pipe
            | CommandId::Conduit
            | CommandId::BimArea
            | CommandId::BimSpace
            | CommandId::Railing
            | CommandId::Truss
            | CommandId::WallFoundation
            | CommandId::PileFoundation
            | CommandId::Rebar
            | CommandId::RebarSet
            | CommandId::MechanicalEquipment
            | CommandId::PlumbingFixture
            | CommandId::ElectricalEquipment
            | CommandId::LightingFixture
            | CommandId::DuctFitting
            | CommandId::PipeFitting
            | CommandId::Tag
            | CommandId::Symbol
            | CommandId::Callout
            | CommandId::DuplicateView
            | CommandId::Toposurface
            | CommandId::BuildingPad
            | CommandId::BimZone
            | CommandId::HvacZone
            | CommandId::Mass
            | CommandId::MaterialTag
            | CommandId::ColorFillLegend
            | CommandId::Plate
            | CommandId::Bolts
            | CommandId::Welds
            | CommandId::PrecastElement
            | CommandId::PrecastRebar
            | CommandId::PrecastConnection
            | CommandId::PrecastSegment
            | CommandId::SiteSplit
            | CommandId::RebarCover
            | CommandId::WallByFace
            | CommandId::RoofByFace
            | CommandId::Phasing
            | CommandId::CurtainByFace
            | CommandId::Shorten
            | CommandId::Miter
            | CommandId::CornerCut
            | CommandId::Cope
            | CommandId::Connection
            | CommandId::ModifyConnection
            | CommandId::StructuralConnection
            | CommandId::SteelAutomation
            | CommandId::CopyMonitor
            | CommandId::ColorScheme
            | CommandId::Worksets
            | CommandId::Sync
            | CommandId::ReloadLatest
            | CommandId::OpeningProfile
            | CommandId::OpeningFree
            | CommandId::FamilyTypeEdit
            | CommandId::OpeningProfileSlab
            | CommandId::Schedule
            | CommandId::Legend
            | CommandId::ViewTemplate
            | CommandId::DesignOptions
            | CommandId::ProjectBasePoint
            | CommandId::SurveyPoint
            | CommandId::ScopeBox
            | CommandId::ViewFilter
            | CommandId::RoomSeparator
            | CommandId::AreaBoundary
            | CommandId::PropertyLine
            | CommandId::Keynote
            | CommandId::GlobalParam
            | CommandId::SectionBox
            | CommandId::RoomTag
            | CommandId::AreaTag
            | CommandId::SpaceTag
            | CommandId::ScheduleRefresh
            | CommandId::LegendRefresh
            | CommandId::FamilyType
            | CommandId::ProjectInfo
            | CommandId::Assembly
            | CommandId::AssemblyDelete
            | CommandId::AssemblyRename
            | CommandId::Mullion
            | CommandId::MullionH
            | CommandId::CurtainGrid
            | CommandId::AssemblyView
            | CommandId::KeynoteLeader
            | CommandId::SpotElevation
            | CommandId::KeynoteKey
            | CommandId::SetType
            | CommandId::SpotCoordinate
            | CommandId::MakeDrawing
            | CommandId::Make2D
            | CommandId::DrawTitle
            | CommandId::DrawDim
            | CommandId::DrawModelItems
            | CommandId::DrawSmartDim
            | CommandId::DrawBom
            | CommandId::WeldCutList
            | CommandId::SheetList
            | CommandId::MatList
            | CommandId::BimTable
            | CommandId::Revision
            | CommandId::RevisionTable
            | CommandId::FeatureEdit
            | CommandId::FeatureSuppress
            | CommandId::FeatureUnsuppress
            | CommandId::FeatureDelete
            | CommandId::FeatureReorder
            | CommandId::DrawView
            | CommandId::ViewBase
            | CommandId::ViewProjection
            | CommandId::ViewUpdate
            | CommandId::SectionView
            | CommandId::DetailView
            | CommandId::ViewDetail
            | CommandId::ViewSection
            | CommandId::DrawNote
            | CommandId::Balloon
            | CommandId::BalloonStack
            | CommandId::DatumFeature
            | CommandId::GeomTol
            | CommandId::SurfaceFinish
            | CommandId::HoleCallout
            | CommandId::NewSheet
            | CommandId::SheetFormat
            | CommandId::BomColumn
            | CommandId::Rollback
            | CommandId::RollForward
            | CommandId::BomRollup
            | CommandId::StructuralMember
            | CommandId::EndCap
            | CommandId::Gusset
            | CommandId::WeldBead
            | CommandId::WeldProfile
            | CommandId::BomDerived
            | CommandId::EndTrim
            | CommandId::WeldSymbol
            | CommandId::BomTemplateSave
            | CommandId::BomTemplateApply
            | CommandId::BomTemplateDelete
            | CommandId::BomSet
            | CommandId::BomDelete
            | CommandId::BomClear
            | CommandId::BomRenumber
            | CommandId::BomInsert
            | CommandId::BomCopy
            | CommandId::BomMoveUp
            | CommandId::BomMoveDown
            | CommandId::BomSort
            | CommandId::BomTemplate
            | CommandId::DefineBlock
            // The 2026-11-07 draw/modify batch.
            | CommandId::Donut
            | CommandId::Slot
            | CommandId::SketchFillet
            | CommandId::SketchChamfer
            | CommandId::Solid
            | CommandId::Helix
            | CommandId::Mline
            | CommandId::MlStyle
            | CommandId::Trex
            | CommandId::Extrim
            | CommandId::Mpedit
            | CommandId::DrawOrder => {
                // Every edit runs through one funnel so the session selection is
                // reconciled against the authoritative drawing afterwards: an
                // edit that removed entities (ERASE, a deleting TRIM, CUT) leaves
                // no dangling ref, and an edit that only adds or transforms
                // entities leaves a still-resolving selection unchanged.
                if crate::app_layout_viewport_frames::is_viewport_frame_edit_command(command.id)
                {
                    self.refuse_viewport_frame_edit(session, command)?;
                }
                let outcome = self.drawing_command(session, command)?;
                self.reconcile_selection(session);
                Ok(outcome)
            }
            _ => return Ok(None),
        };
        result.map(Some)
    }
}
