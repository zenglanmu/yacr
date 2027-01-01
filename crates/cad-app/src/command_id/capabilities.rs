//! Command-level authorization attributes.
//!
//! Split out of the command catalogue to keep `command_id.rs` inside the
//! code-size limit; the `impl` block applies to the same type, so the public path
//! ([`crate::CommandId::requires_work_mode`]) is unchanged.

use super::CommandId;

impl CommandId {
    pub fn requires_work_mode(self) -> bool {
        // The extended wrapper batch is session-only / read-only, but it owns
        // its own authorization so a future write-capable variant cannot ride
        // the `matches!` list below by accident.
        if let Self::Extended(ext) = self {
            return ext.requires_work_mode();
        }
        matches!(
            self,
            Self::Measure
                | Self::ConfirmMeasurement
                | Self::AreaObject
                | Self::Undo
                | Self::Redo
                | Self::CreateLine
                | Self::CreateCircle
                | Self::CreateCircle2P
                | Self::CreateCircle3P
                | Self::CreateCircleDiameter
                | Self::CreateCircleTtr
                | Self::CreateArc
                | Self::CreateArc2Point
                | Self::CreatePolyline
                | Self::Wipeout
                | Self::CreateRectangle
                | Self::CreateEllipse
                | Self::CreatePolygon
                | Self::CreatePolygonCircumscribed
                | Self::CreatePoint
                | Self::CreateSpline
                | Self::CreateText
                | Self::CreateMText
                | Self::CreateShape
                | Self::MLeader
                | Self::TextEdit
                | Self::DimLinear
                | Self::DimAligned
                | Self::DimRadius
                | Self::DimDiameter
                | Self::DimCenter
                | Self::DimAngular
                | Self::DimOrdinate
                | Self::DimBaseline
                | Self::DimContinue
                | Self::DimRotated
                | Self::DimSpace
                // The 2026-11-07 dimension-edit batch: these write entity rows.
                // R59: DIMREGEN rebuilds associated dimensions and
                // DIMDISASSOCIATE clears their records (both one transaction /
                // one undo step), so they are Work-only as well. R60:
                // DIMJOGLINE and DIMBREAK record line decorations on the
                // dimension entity (jog / break gaps), so they write too;
                // DIMSTYLE's read-only reports stay Viewer-legal.
                | Self::DimTextEdit
                | Self::DimEdit
                | Self::DimOverride
                | Self::DimRegen
                | Self::DimDisassociate
                | Self::DimJogLine
                | Self::DimBreak
                | Self::QDim
                // The 2026-11-07 annotation batch: the leader/text/hatch forms
                // write entity rows, and GROUP/UNGROUP/GROUPEDIT now write the
                // persisted `tables/groups.json` table (one revision, one undo
                // step). XDLIST is a read-only report, so it stays Viewer-legal.
                | Self::QLeader
                | Self::Leader
                | Self::TextFit
                | Self::HatchSetBoundary
                | Self::HatchSetOrigin
                | Self::Group
                | Self::Ungroup
                | Self::GroupEdit
                | Self::Hatch
                | Self::HatchPoint
                // BOUNDARY writes new polylines from the discovered loops.
                | Self::Boundary
                | Self::HatchGenerateBoundary
                | Self::HatchToBack
                | Self::Gradient
                | Self::HatchEdit
                | Self::MoveEntities
                | Self::MoveArray
                | Self::TrimEntity
                | Self::ExtendEntity
                | Self::Break
                // The single-curve edit pair (2026-11-01): both write entities.
                | Self::Divide
                // MEASURE writes a POINT entity per interval mark.
                | Self::MeasurePoints
                | Self::Lengthen
                | Self::ChamferLines
                | Self::FilletLines
                | Self::ChamferPolyline
                | Self::FilletPolyline
                | Self::RevisionCloud
                | Self::ArrayRectangular
                | Self::ArrayPolar
                | Self::ArrayPath
                | Self::AlignEntities
                | Self::StretchEntities
                | Self::EraseEntities
                | Self::Join
                | Self::ExplodeEntities
                | Self::CopyEntities
                | Self::RotateEntities
                | Self::ScaleEntities
                | Self::ScaleAxes
                | Self::MirrorEntities
                | Self::CutToClipboard
                // `COPYBASE` is deliberately **absent**: it is a read-only capture
                // (like `COPYCLIP`), so Viewer mode may use it. Its cutting sibling
                // and both pastes are work-only.
                | Self::CutToClipboardBase
                | Self::PasteFromClipboard
                | Self::PasteOriginalCoordinates
                // PASTEBLOCK writes the block table and inserts a reference.
                | Self::PasteBlock
                | Self::OffsetEntity
                | Self::SetActiveLayer
                | Self::CreateLayer
                | Self::RenameLayer
                | Self::DeleteLayer
                | Self::SetLayerProperty
                | Self::LayCur
                | Self::LayMCur
                | Self::LayFrz
                | Self::LayThw
                | Self::LayLck
                | Self::LayUlk
                | Self::SetByLayer
                // The 2026-11-07 layer batch: these write entity rows, the
                // layer table or the document header. `LAYERPMODE` persists in the
                // drawing (`document.json` variables), so it is work-only; LAYWALK
                // is a session view operation and stays Viewer-legal.
                | Self::LayMCh
                | Self::LayMrg
                | Self::LayDel
                | Self::LayerState
                | Self::LayerPmode
                | Self::SetLinetypeScale
                | Self::SetPointDisplayMode
                | Self::SetPointDisplaySize
                | Self::SetEntityProperty
                | Self::Param
                | Self::MatchProp
                | Self::GripStretch
                // INSERT writes one new block-reference entity; the block table
                // itself is read-only here (no BLOCK/WBLOCK).
                | Self::InsertBlock
                // MAKEUNIQUE clones a block definition and writes its members, so
                // it is a Work-only drawing/block-table write.
                | Self::MakeUnique
                | Self::InsertComponent
                | Self::ReplaceComponent
                | Self::ComponentPattern
                | Self::MirrorComponent
                | Self::Mate
                | Self::DelMate
                | Self::MateFlip
                | Self::DatumPlane
                | Self::DatumAxis
                | Self::Wall
                | Self::Level
                | Self::LevelEdit
                | Self::GridLine
                | Self::Room
                | Self::Elevation
                | Self::Door
                | Self::Window
                | Self::Opening
                | Self::Floor
                | Self::Roof
                | Self::Ceiling
                | Self::Beam
                | Self::Brace
                | Self::Column
                | Self::Stair
                | Self::Ramp
                | Self::Footing
                | Self::Duct
                | Self::CableTray
                | Self::Pipe
                | Self::Conduit
                | Self::BimArea
                | Self::BimSpace
                | Self::Railing
                | Self::Truss
                | Self::WallFoundation
                | Self::PileFoundation
                | Self::Rebar
                | Self::RebarSet
                | Self::MechanicalEquipment
                | Self::PlumbingFixture
                | Self::ElectricalEquipment
                | Self::LightingFixture
                | Self::DuctFitting
                | Self::PipeFitting
                | Self::Tag
                | Self::Symbol
                | Self::Callout
                | Self::DuplicateView
                | Self::Toposurface
                | Self::BuildingPad
                | Self::BimZone
                | Self::HvacZone
                | Self::Mass
                | Self::MaterialTag
                | Self::ColorFillLegend
                | Self::Plate
                | Self::Bolts
                | Self::Welds
                | Self::PrecastElement
                | Self::PrecastRebar
                | Self::PrecastConnection
                | Self::PrecastSegment
                | Self::SiteSplit
                | Self::RebarCover
                | Self::WallByFace
                | Self::RoofByFace
                // The round-7 BIM writes: phasing, curtain systems by face and
                // the steel member end modifiers all write the document.
                | Self::Phasing
                | Self::CurtainByFace
                | Self::Shorten
                | Self::Miter
                // The round-8 BIM writes: steel end cuts, connection plates,
                // steel automation, copy/monitor and the color scheme. The
                // read-only `COORDINATIONREVIEW` stays Viewer-legal.
                | Self::CornerCut
                | Self::Cope
                | Self::Connection
                | Self::ModifyConnection
                | Self::StructuralConnection
                | Self::SteelAutomation
                | Self::CopyMonitor
                | Self::ColorScheme
                // The round-9 BIM worksharing writes: worksets, local sync and
                // reload latest all write the document.
                | Self::Worksets
                | Self::Sync
                | Self::ReloadLatest
                // The round-10 BIM writes: non-rectangular and freestanding
                // openings plus the family type parameter edit.
                | Self::OpeningProfile
                | Self::OpeningFree
                | Self::FamilyTypeEdit
                // The round-11 BIM writes: non-rectangular slab openings, the
                // static schedule and the static legend.
                | Self::OpeningProfileSlab
                | Self::Schedule
                | Self::Legend
                // The round-13 BIM write: named view templates capture and
                // apply document display/scale state, so it is Work-only.
                | Self::ViewTemplate
                // The round-14 BIM writes: design options, the datum points and
                // the scope-box reference entity all write the document.
                | Self::DesignOptions
                | Self::ProjectBasePoint
                | Self::SurveyPoint
                | Self::ScopeBox
                // The round-15 BIM writes: view filters, the boundary/separator
                // reference lines, the property-line boundary and the keynote
                // annotation all write the document or the session hidden set.
                | Self::ViewFilter
                | Self::RoomSeparator
                | Self::AreaBoundary
                | Self::PropertyLine
                | Self::Keynote
                // The round-16 BIM writes: global parameters, the section-box
                // wireframe reference frame and the room-tag annotation write
                // the document. `SCOPECROP` is view state only, so it stays
                // Viewer-legal like `ViewRange`.
                | Self::GlobalParam
                | Self::SectionBox
                | Self::RoomTag
                // The round-20 BIM writes: the area-tag and space-tag
                // annotations write the document.
                | Self::AreaTag
                | Self::SpaceTag
                // The round-21 BIM write: refreshing a static schedule table
                // replaces its rows and BIM identity, so it is Work-only.
                | Self::ScheduleRefresh
                // The round-22 BIM write: refreshing a static legend table
                // replaces its rows and BIM identity, so it is Work-only.
                | Self::LegendRefresh
                // The round-23 BIM write: renaming or deleting a loaded family
                // type row changes the definition table, so it is Work-only.
                | Self::FamilyType
                // The round-25 BIM write: editing the document project
                // information changes the document, so it is Work-only.
                | Self::ProjectInfo
                // The round-26 BIM write: creating an assembly grouping
                // marker writes the document, so it is Work-only.
                | Self::Assembly
                // The round-27 BIM write: deleting an assembly marker removes
                // its TEXT row and BIM block, so it is Work-only.
                | Self::AssemblyDelete
                // The round-28 BIM write: renaming an assembly marker updates
                // its TEXT row and BIM block, so it is Work-only.
                | Self::AssemblyRename
                // The round-31 BIM write: creating a vertical mullion writes
                // one exact solid and its BIM element, so it is Work-only.
                | Self::Mullion
                // The round-36 BIM write: creating a horizontal mullion writes
                // one exact solid and its BIM element, so it is Work-only.
                | Self::MullionH
                // The round-45 BIM write: creating a curtain grid writes its
                // exact mullion solids and BIM elements, so it is Work-only.
                | Self::CurtainGrid
                // The round-52 BIM write: creating an assembly view writes the
                // document named-view table, so it is Work-only.
                | Self::AssemblyView
                // The round-17 BIM writes: the leadered keynote and the spot
                // elevation both write the document.
                | Self::KeynoteLeader
                | Self::SpotElevation
                // The round-18 BIM writes: the keynote library rows, the
                // type-selector switch and the spot-coordinate annotation.
                | Self::KeynoteKey
                | Self::SetType
                | Self::SpotCoordinate
                | Self::MakeDrawing
                | Self::Make2D
                | Self::FlatShot
                | Self::DrawTitle
                | Self::DrawDim
                | Self::DrawModelItems
                | Self::DrawSmartDim
                | Self::DrawBom
                | Self::WeldCutList
                | Self::SheetList
                | Self::MatList
                | Self::BimTable
                | Self::Revision
                | Self::RevisionTable
                | Self::FeatureEdit
                | Self::FeatureSuppress
                | Self::FeatureUnsuppress
                | Self::FeatureDelete
                | Self::FeatureReorder
                | Self::DrawView
                | Self::ViewBase
                | Self::ViewProjection
                | Self::ViewUpdate
                | Self::SectionView
                | Self::DetailView
                | Self::ViewDetail
                | Self::ViewSection
                | Self::DrawNote
                | Self::Balloon
                | Self::BalloonStack
                | Self::DatumFeature
                | Self::GeomTol
                | Self::SurfaceFinish
                | Self::HoleCallout
                | Self::NewSheet
                | Self::SheetFormat
                | Self::BomColumn
                | Self::Rollback
                | Self::RollForward
                | Self::BomRollup
                | Self::StructuralMember
                | Self::EndCap
                | Self::Gusset
                | Self::WeldBead
                | Self::WeldProfile
                | Self::BomDerived
                | Self::EndTrim
                | Self::WeldSymbol
                | Self::BomTemplateSave
                | Self::BomTemplateApply
                | Self::BomTemplateDelete
                | Self::BomSet
                | Self::BomDelete
                | Self::BomClear
                | Self::BomRenumber
                | Self::BomInsert
                | Self::BomCopy
                | Self::BomMoveUp
                | Self::BomMoveDown
                | Self::BomSort
                | Self::BomTemplate
                // SCALETEXT rewrites the selected text entities' glyph height.
                | Self::ScaleText
                // SOFTENEDGES writes per-entity display state (`render_attributes.soften`).
                | Self::SoftenEdges
                // CONSTRUCTION writes per-entity sketch metadata (`render_attributes.construction`).
                | Self::Construction
                | Self::Material
                // SHADOWS/FOG write the per-document display record.
                | Self::Shadows
                | Self::Fog
                // TEXT3D writes one extruded glyph mesh row.
                | Self::Text3d
                // OUTERSHELL replaces >=2 mesh bodies with one union mesh.
                | Self::OuterShell
                // TRIMSOLID replaces the target and keeps the cutters.
                | Self::TrimSolid
                // SPLITSOLID replaces the target with two pieces, keeping the cutters.
                | Self::SplitSolid
                // BLOCK writes the block table, moves the selected entities into
                // the new definition and inserts a reference.
                | Self::DefineBlock
                // XLINE/RAY write one finite clipped segment each.
                | Self::CreateXLine
                | Self::CreateRay
                | Self::Reverse
                | Self::Pedit
                | Self::Oops
                | Self::Overkill
                | Self::BreakAtPoint
                | Self::Torient
                | Self::TCase
                | Self::Txt2MText
                // The 2026-11-07 2D text batch: every one writes the drawing.
                | Self::JustifyText
                | Self::TextScale
                | Self::TextAlignEdges
                | Self::TextCount
                | Self::TextCircle
                | Self::TextMask
                | Self::TextUnmask
                // TEXTTOFRONT rewrites stored model-space draw order.
                | Self::TextToFront
                // FIND can replace text in one transaction, so the whole
                // selector is Work-only; the Viewer-legal report is the separate
                // `-FIND` selector. The selection/filter and hide-objects batch
                // is session state only, so it is absent too.
                | Self::FindReplace
                // The utility batch: PURGE/RENAME write named-object tables and
                // MREDO moves history; SETVAR/TIME/DBLIST/TREESTAT/MULTIPLE are
                // read-only or session-only and stay Viewer-legal.
                | Self::Purge
                | Self::Rename
                | Self::MRedo
                // The 2026-11-07 draw/modify batch. Every one writes drawing
                // entities except MLSTYLE, whose store is session state only.
                | Self::Donut
                | Self::Slot
                | Self::SketchFillet
                | Self::SketchChamfer
                | Self::Solid
                | Self::Helix
                | Self::Mline
                | Self::Trex
                | Self::Extrim
                | Self::Mpedit
                | Self::DrawOrder
                // The 2026-11-07 layout batch. `Layout` stays Viewer-legal for
                // LIST/SET; its write forms write the layout table. VPMAX/VPMIN
                // are session-only and also stay Viewer-legal.
                | Self::LayoutMerge
                | Self::LayoutWizard
                | Self::Vports
                | Self::VpClip
                | Self::VpScale
                | Self::LayVpi
                // The 2026-11-07 extras batch: SKETCH/TRACE create one polyline,
                // MOCORO/MSTRETCH write entity rows. VIEWRES/VSCURRENT are session
                // tokens (Viewer-legal); LINETYPE is Viewer-legal for LIST and its
                // SET half re-authorizes the work-only property write itself.
                | Self::Sketch
                | Self::Trace
                | Self::Mocoro
                | Self::MStretch
                // The bounded in-place block edit: REFEDIT extracts block members
                // into model space and REFCLOSE writes the block definition back,
                // so every one of the four is a Work-only drawing write.
                | Self::RefEdit
                | Self::DashRefEdit
                | Self::RefSet
                | Self::RefClose
                // The bounded block-definition editor: BEDIT copies the block
                // members into model space, BCLOSE SAVE writes the definition
                // back, so all three selectors are Work-only drawing writes.
                | Self::BlockEdit
                | Self::DashBlockEdit
                | Self::BlockEditorClose
        )
    }
}
