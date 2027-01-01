// The tray's one body dispatcher, split out of `DomainTray.tsx` so that file
// stays under the code-file ceiling: one switch over `TrayPanel.kind` naming the
// built-in body, with the mechanical (design tree, mates, drawings) bodies and
// the four concept panels registered by their own modules.
import React from 'react';
import type { TrayPanel } from './slots.ts';
import { MechanicalTreeBody } from '../mechanical/MechanicalTree.tsx';
import { MechanicalPropertyManager } from '../mechanical/MechanicalPropertyManager.tsx';
import { AssemblyMatesBody } from '../assembly/MateList.tsx';
import { ReplaceComponentPanel } from '../assembly/ReplaceComponentPanel.tsx';
import { ComponentPatternPanel } from '../mechanical/ComponentPatternPanel.tsx';
import { MirrorComponentPanel } from '../mechanical/MirrorComponentPanel.tsx';
import { ExtrudeCutPanel } from '../mechanical/ExtrudeCutPanel.tsx';
import { InsertComponentPanel } from '../mechanical/InsertComponentPanel.tsx';
import { WeldmentPanel } from '../mechanical/WeldmentPanel.tsx';
import { ConfigurationManagerBody } from '../mechanical/ConfigurationManager.tsx';
import { MechanicalDisplayManager } from '../mechanical/MechanicalDisplayManager.tsx';
import { SketchSlotPanel } from '../mechanical/SketchSlotPanel.tsx';
import { SketchFilletPanel } from '../mechanical/SketchFilletPanel.tsx';
import { SketchChamferPanel } from '../mechanical/SketchChamferPanel.tsx';
import { HolePanel } from '../mechanical/HolePanel.tsx';
import { Transform3DPanel } from '../mechanical/Transform3DPanel.tsx';
import { FeatureOpsPanel } from '../mechanical/FeatureOpsPanel.tsx';
import { DrawingSheetsBody } from '../drawing/SheetList.tsx';
import { DrawingFieldsBody } from '../drawing/DrawingFields.tsx';
import { DrawingSectionBody } from '../drawing/SectionPanel.tsx';
import { DrawingDetailBody } from '../drawing/DetailPanel.tsx';
import { DrawingNoteBody } from '../drawing/NotePanel.tsx';
import { SymbolsPanelBody } from '../drawing/SymbolsPanel.tsx';
import { DrawingBomBody } from '../drawing/BomPanel.tsx';
import { ViewPaletteBody } from '../drawing/ViewPalette.tsx';
import { DrawingModelViewsBody } from '../drawing/ModelViewPanel.tsx';
import { DrawingTablesPanel } from '../drawing/DrawingTablesPanel.tsx';
import { Make2dBody } from '../concept/Make2dPanel.tsx';
import { ConceptTagsPanel } from '../concept/ConceptTagsPanel.tsx';
import { MatchPhotoBody, MaterialsBody, OutlinerBody, OverlaysBody } from './tray-panels.tsx';
import {
  BimQueryBody,
  ComponentsBody,
  EntityInfoBody,
  InstructorBody,
  PendingBody,
  StylesBody,
  TagsBody,
} from './tray-bodies.tsx';
import { DisplayBody, ScenesBody, SoftenBody } from './tray-display-bodies.tsx';
import { BimBrowserBody, BimPropertiesBody } from '../bim/BimDock.tsx';
import { BimScheduleBody } from '../bim/BimSchedule.tsx';
import { BimLevelsBody } from '../bim/BimLevels.tsx';
import { BimFamiliesBody } from '../bim/BimFamilies.tsx';
import { BimViewRangeBody } from '../bim/BimViewRange.tsx';
import { BimSystemBrowserBody } from '../bim/BimSystemBrowser.tsx';
import { BimAddinsBody } from '../bim/BimAddins.tsx';
import { BimCoverBody } from '../bim/BimCover.tsx';
import { BimPhasingBody } from '../bim/BimPhasing.tsx';
import { BimProjectInfoBody } from '../bim/BimProjectInfo.tsx';
import { BimColorSchemeBody } from '../bim/BimColorScheme.tsx';
import { BimLoadFamilyBody } from '../bim/BimLoadFamily.tsx';
import { BimLinkBody } from '../bim/BimLink.tsx';
import { BimWorksetsBody } from '../bim/BimWorksets.tsx';
import { BimViewTemplatesBody } from '../bim/BimViewTemplates.tsx';
import { BimDesignOptionsBody } from '../bim/BimDesignOptions.tsx';
import { BimViewFiltersBody } from '../bim/BimViewFilters.tsx';
import { BimOpeningToolsBody } from '../bim/BimOpeningTools.tsx';
import { BimPlacementTablesBody } from '../bim/BimPlacementTables.tsx';
import { BimAssemblyToolsBody } from '../bim/BimAssemblyTools.tsx';
import { BimGlobalParametersBody } from '../bim/BimGlobalParameters.tsx';
import { BimAnnotationToolsBody } from '../bim/BimAnnotationTools.tsx';
import { BimKeynoteLibraryBody } from '../bim/BimKeynoteLibrary.tsx';
import { BimDatumToolsBody } from '../bim/BimDatumTools.tsx';
import { BimMullionToolsBody } from '../bim/BimMullionTools.tsx';
import { BimCurtainGridToolsBody } from '../bim/BimCurtainGridTools.tsx';
import { BimCurtainByFaceToolsBody } from '../bim/BimCurtainByFaceTools.tsx';

export function Body({ panel }: { readonly panel: TrayPanel }) {
  switch (panel.kind) {
    case 'entityInfo': return <EntityInfoBody />;
    case 'components': return <ComponentsBody />;
    case 'styles': return <StylesBody />;
    case 'tags': return <TagsBody />;
    case 'conceptTags': return <ConceptTagsPanel />;
    case 'instructor': return <InstructorBody />;
    case 'bimQuery': return <BimQueryBody />;
    case 'bimProperties': return <BimPropertiesBody />;
    case 'bimBrowser': return <BimBrowserBody />;
    case 'bimSchedule': return <BimScheduleBody />;
    case 'bimSystemBrowser': return <BimSystemBrowserBody />;
    case 'bimAddins': return <BimAddinsBody />;
    case 'bimCover': return <BimCoverBody />;
    case 'bimPhasing': return <BimPhasingBody />;
    case 'bimProjectInfo': return <BimProjectInfoBody />;
    case 'bimColorScheme': return <BimColorSchemeBody />;
    case 'bimLoadFamily': return <BimLoadFamilyBody />;
    case 'bimLink': return <BimLinkBody />;
    case 'bimWorksets': return <BimWorksetsBody />;
    case 'bimLevels': return <BimLevelsBody />;
    case 'bimFamilies': return <BimFamiliesBody />;
    case 'bimViewRange': return <BimViewRangeBody />;
    case 'bimViewTemplates': return <BimViewTemplatesBody />;
    case 'bimDesignOptions': return <BimDesignOptionsBody />;
    case 'bimViewFilters': return <BimViewFiltersBody />;
    case 'bimGlobalParameters': return <BimGlobalParametersBody />;
    case 'bimAnnotationTools': return <BimAnnotationToolsBody />;
    case 'bimKeynoteLibrary': return <BimKeynoteLibraryBody />;
    case 'bimDatumTools': return <BimDatumToolsBody />;
    case 'bimOpeningTools': return <BimOpeningToolsBody />;
    case 'bimMullion': return <BimMullionToolsBody />;
    case 'bimCurtainGrid': return <BimCurtainGridToolsBody />;
    case 'bimCurtainByFace': return <BimCurtainByFaceToolsBody />;
    case 'bimPlacementTables': return <BimPlacementTablesBody />;
    case 'bimAssembly': return <BimAssemblyToolsBody />;
    case 'mechanicalTree': return <MechanicalTreeBody />;
    case 'mechanicalProperty': return <MechanicalPropertyManager />;
    case 'mechanicalDisplay': return <MechanicalDisplayManager />;
    case 'assemblyMates': return <AssemblyMatesBody />;
    case 'assemblyReplace': return <ReplaceComponentPanel />;
    case 'componentPattern': return <ComponentPatternPanel />;
    case 'mirrorComponent': return <MirrorComponentPanel />;
    case 'extrudeCut': return <ExtrudeCutPanel />;
    case 'assemblyInsert': return <InsertComponentPanel />;
    case 'weldmentPanel': return <WeldmentPanel />;
    case 'configurations': return <ConfigurationManagerBody />;
    case 'sketchSlot': return <SketchSlotPanel />;
    case 'sketchFillet': return <SketchFilletPanel />;
    case 'sketchChamfer': return <SketchChamferPanel />;
    case 'hole': return <HolePanel />;
    case 'transform3d': return <Transform3DPanel />;
    case 'featureOps': return <FeatureOpsPanel />;
    case 'drawingSheets': return <DrawingSheetsBody />;
    case 'drawingFields': return <DrawingFieldsBody />;
    case 'drawingSection': return <DrawingSectionBody />;
    case 'drawingDetail': return <DrawingDetailBody />;
    case 'drawingNote': return <DrawingNoteBody />;
    case 'drawingSymbols': return <SymbolsPanelBody />;
    case 'drawingBom': return <DrawingBomBody />;
    case 'drawingViewPalette': return <ViewPaletteBody />;
    case 'drawingModelViews': return <DrawingModelViewsBody />;
    case 'drawingTables': return <DrawingTablesPanel />;
    case 'make2d': return <Make2dBody />;
    // The BIM dock mounts the shared Materials body directly in its More slot;
    // the shipped concept stylesheet is scoped to `.concept-tray--default
    // .concept-tray__body`, so only the BIM tray entry supplies those two
    // ancestors (the concept Default Tray already provides them itself, and
    // the mechanical managers render MaterialsBody directly with their own
    // wrapper).
    case 'materials': return panel.id === 'bim.materials'
      ? (
        <div className="concept-tray--default bim-materials-tray">
          <div className="concept-tray__body"><MaterialsBody /></div>
        </div>
      )
      : <MaterialsBody />;
    case 'scenes': return <ScenesBody />;
    case 'soften': return <SoftenBody />;
    case 'shadows': return <DisplayBody part="shadows" />;
    case 'fog': return <DisplayBody part="fog" />;
    case 'outliner': return <OutlinerBody />;
    case 'matchPhoto': return <MatchPhotoBody />;
    case 'overlays': return <OverlaysBody />;
    case 'pending':
    default: return <PendingBody panel={panel} />;
  }
}
