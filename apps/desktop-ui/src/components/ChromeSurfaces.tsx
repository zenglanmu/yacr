// The one renderer for the chrome-local surfaces.
//
// `App` mounts this after the shell regions; the surfaces store decides what is
// open. Keeping a single mount point means a typed word, a ribbon entry and a
// panel's own control all reach the same component (and the same focus rules)
// instead of each growing a second overlay.
import React from 'react';
import { useShell } from '../context.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { useChromeSurfaceState } from '../chrome/use-chrome-store.ts';
import { useInsertBlock } from '../classic/use-insert-block.ts';
import {
  closeClassicPanel,
  closeClassicXref,
  closePerformanceAnalyzer,
  closeFindReplace,
  closeNamedViews,
  closeQuickCalc,
  closeQuickSelect,
  closeSelectionFilter,
  closeDrawingProperties,
  closeDimensionStyle,
  closeMultileaderStyle,
  closeTextStyle,
  closePageSetup,
  closeUcsManager,
  closeScaleListDialog,
  closeMultilineStyleDialog,
  closeUnitsDialog,
  closeAliasEditor,
  closeSystemVariablesDialog,
  closeSystemVariableMonitor,
  closePointStyleDialog,
  closeTableStyleDialog,
  closeTableCellFormatDialog,
  closeInsertTable,
  closeBlockAttributeManager,
  closeEnhancedAttributeEditor,
  closeAttributeDefinition,
  closeDraftingSettings,
  closeImageAdjust,
  closeHatchEdit,
  closeField,
  closeDataExtraction,
  closeLayerWalk,
  closeMaterialsBrowser,
  closeMaterialsEditor,
  openMaterialsBrowser,
  closePurge,
  closePlot,
  closePlotStyleTable,
  closeSheetSet,
  closeExportPdf,
  closePublish,
  closeInputSearchOptions,
  closeQuickView,
  closeSqlConsole,
  closeToolPalettes,
  closeDesignCenter,
  closeWorkspaceSelector,
  closeWorkspaceSettings,
} from '../chrome/surfaces.ts';
import { QuickViewPanel } from './QuickViewPanel.tsx';
import { TextScreen } from './TextScreen.tsx';
import { CommandHistoryWindow } from './CommandHistoryWindow.tsx';
import { TraySettingsSurface } from './TraySettings.tsx';
import { ClassicXrefPanel } from './ClassicXrefPanel.tsx';
import { ClassicInsertPanel } from './ClassicInsertPanel.tsx';
import { ClassicGroupPanel } from './ClassicGroupPanel.tsx';
import { ClassicImagePanel } from './ClassicImagePanel.tsx';
import { ToolPalettesPanel } from './ToolPalettesPanel.tsx';
import { DesignCenterPanel } from './DesignCenterPanel.tsx';
import { PerformanceAnalyzerPanel } from './PerformanceAnalyzerPanel.tsx';
import { QuickCalcDialog } from './QuickCalcDialog.tsx';
import { QuickSelectDialog } from './QuickSelectDialog.tsx';
import { ObjectSelectionFiltersDialog } from './ObjectSelectionFiltersDialog.tsx';
import { DrawingPropertiesDialog } from './DrawingPropertiesDialog.tsx';
import { DimensionStyleDialog } from './DimensionStyleDialog.tsx';
import { MultileaderStyleDialog } from './MultileaderStyleDialog.tsx';
import { TextStyleDialog } from './TextStyleDialog.tsx';
import { PageSetupManagerDialog } from './PageSetupManagerDialog.tsx';
import { UcsManagerDialog } from './UcsManagerDialog.tsx';
import { ScaleListDialog } from './ScaleListDialog.tsx';
import { MultilineStyleDialog } from './MultilineStyleDialog.tsx';
import { UnitsDialog } from './UnitsDialog.tsx';
import { AliasEditorDialog } from './AliasEditorDialog.tsx';
import { SystemVariablesDialog } from './SystemVariablesDialog.tsx';
import { PointStyleDialog } from './PointStyleDialog.tsx';
import { TableStyleDialog } from './TableStyleDialog.tsx';
import { TableCellFormatDialog } from './TableCellFormatDialog.tsx';
import { InsertTableDialog } from './InsertTableDialog.tsx';
import { BlockAttributeManagerDialog } from './BlockAttributeManagerDialog.tsx';
import { EnhancedAttributeEditorDialog } from './EnhancedAttributeEditorDialog.tsx';
import { AttributeDefinitionDialog } from './AttributeDefinitionDialog.tsx';
import { DraftingSettingsDialog } from './DraftingSettingsDialog.tsx';
import { ImageAdjustDialog } from './ImageAdjustDialog.tsx';
import { HatchEditDialog } from './HatchEditDialog.tsx';
import { FieldDialog } from './FieldDialog.tsx';
import { DataExtractionDialog } from './DataExtractionDialog.tsx';
import { LayerWalkDialog } from './LayerWalkDialog.tsx';
import { MaterialsBrowserDialog } from './MaterialsBrowserDialog.tsx';
import { MaterialsEditorDialog } from './MaterialsEditorDialog.tsx';
import { PurgeDialog } from './PurgeDialog.tsx';
import { PlotDialog } from './PlotDialog.tsx';
import { PlotStyleTableDialog } from './PlotStyleTableDialog.tsx';
import { SheetSetInspectorDialog } from './SheetSetInspectorDialog.tsx';
import { ExportPdfDialog } from './ExportPdfDialog.tsx';
import { PublishDialog } from './PublishDialog.tsx';
import { InputSearchOptionsDialog } from './InputSearchOptionsDialog.tsx';
import { FindReplaceDialog } from './FindReplaceDialog.tsx';
import { NamedViewsDialog } from './NamedViewsDialog.tsx';
import { WorkspaceSelector, WorkspaceSettingsDialog } from './WorkspaceSurfaces.tsx';
import { SqlConsole } from '../sql/SqlConsole.tsx';
import {
  setInputSearchPreferences,
  useInputSearchPreferences,
} from '../commands/input-search-options.ts';

export function ChromeSurfaces() {
  const state = useChromeSurfaceState();
  const shell = useShell();
  const inputSearch = useInputSearchPreferences();
  const insertBlock = useInsertBlock({
    submitCommand: shell.runCommand,
    // The context's wire records are intentionally loosely typed (`ShellRecord`);
    // the hook narrows only the two fields this flow reads.
    submitToolText: text => shell.submitToolText(text) as Promise<{ readonly kind: string }>,
    status: (shell.status ?? null) as CadStatus | null,
    reportError: shell.recordHistoryError,
  });
  return (
    <>
      {state.quickView !== null ? (
        <QuickViewPanel
          kind={state.quickView}
          revision={state.quickViewRevision}
          onClose={closeQuickView}
        />
      ) : null}
      {state.quickCalc ? <QuickCalcDialog onClose={closeQuickCalc} /> : null}
      {state.quickSelect ? <QuickSelectDialog onClose={closeQuickSelect} /> : null}
      {state.selectionFilter ? (
        <ObjectSelectionFiltersDialog onClose={closeSelectionFilter} />
      ) : null}
      {state.drawingProperties ? <DrawingPropertiesDialog onClose={closeDrawingProperties} /> : null}
      {state.dimensionStyle ? <DimensionStyleDialog onClose={closeDimensionStyle} /> : null}
      {state.multileaderStyle ? <MultileaderStyleDialog onClose={closeMultileaderStyle} /> : null}
      {state.textStyle ? <TextStyleDialog onClose={closeTextStyle} /> : null}
      {state.pageSetup ? <PageSetupManagerDialog onClose={closePageSetup} /> : null}
      {state.ucsManager ? <UcsManagerDialog onClose={closeUcsManager} /> : null}
      {state.scaleList ? <ScaleListDialog onClose={closeScaleListDialog} /> : null}
      {state.multilineStyle ? <MultilineStyleDialog onClose={closeMultilineStyleDialog} /> : null}
      {state.unitsDialog ? <UnitsDialog onClose={closeUnitsDialog} /> : null}
      {state.aliasEditor ? <AliasEditorDialog onClose={closeAliasEditor} /> : null}
      {state.systemVariables ? <SystemVariablesDialog onClose={closeSystemVariablesDialog} /> : null}
      {state.systemVariableMonitor ? <SystemVariablesDialog monitor onClose={closeSystemVariableMonitor} /> : null}
      {state.pointStyle ? <PointStyleDialog onClose={closePointStyleDialog} /> : null}
      {state.tableStyle ? <TableStyleDialog onClose={closeTableStyleDialog} /> : null}
      {state.tableCellFormat ? <TableCellFormatDialog onClose={closeTableCellFormatDialog} /> : null}
      {state.insertTable ? <InsertTableDialog onClose={closeInsertTable} /> : null}
      {state.blockAttributeManager ? (
        <BlockAttributeManagerDialog onClose={closeBlockAttributeManager} />
      ) : null}
      {state.enhancedAttributeEditor ? (
        <EnhancedAttributeEditorDialog onClose={closeEnhancedAttributeEditor} />
      ) : null}
      {state.attributeDefinition ? (
        <AttributeDefinitionDialog onClose={closeAttributeDefinition} />
      ) : null}
      {state.draftingSettings ? <DraftingSettingsDialog onClose={closeDraftingSettings} /> : null}
      {state.imageAdjust ? <ImageAdjustDialog onClose={closeImageAdjust} /> : null}
      {state.hatchEdit ? <HatchEditDialog onClose={closeHatchEdit} /> : null}
      {state.field ? <FieldDialog onClose={closeField} /> : null}
      {state.dataExtraction ? <DataExtractionDialog onClose={closeDataExtraction} /> : null}
      {state.layerWalk ? <LayerWalkDialog onClose={closeLayerWalk} /> : null}
      {state.purge ? <PurgeDialog onClose={closePurge} /> : null}
      {state.plot ? <PlotDialog onClose={closePlot} /> : null}
      {state.plotStyleTable !== null ? (
        <PlotStyleTableDialog
          initialPath={state.plotStyleTable}
          onClose={closePlotStyleTable}
        />
      ) : null}
      {state.sheetSet ? <SheetSetInspectorDialog onClose={closeSheetSet} /> : null}
      {state.exportPdf ? <ExportPdfDialog onClose={closeExportPdf} /> : null}
      {state.publish ? (
        <PublishDialog
          onClose={closePublish}
          preselected={state.publishPreselected}
        />
      ) : null}
      {state.inputSearchOptions ? (
        <InputSearchOptionsDialog
          preferences={inputSearch}
          onApply={next => {
            setInputSearchPreferences(next);
            closeInputSearchOptions();
          }}
          onClose={closeInputSearchOptions}
        />
      ) : null}
      {state.findReplace ? <FindReplaceDialog onClose={closeFindReplace} /> : null}
      {state.namedViews ? <NamedViewsDialog onClose={closeNamedViews} /> : null}
      {state.classicXref ? <ClassicXrefPanel onClose={closeClassicXref} /> : null}
      {state.classicPanel === 'insert' ? (
        <ClassicInsertPanel onClose={closeClassicPanel} onInsert={insertBlock} />
      ) : null}
      {state.classicPanel === 'group' ? (
        <ClassicGroupPanel onClose={closeClassicPanel} />
      ) : null}
      {state.classicPanel === 'image' ? (
        <ClassicImagePanel onClose={closeClassicPanel} />
      ) : null}
      {state.toolPalettes ? (
        <ToolPalettesPanel
          focusRevision={state.toolPalettesFocus}
          onClose={closeToolPalettes}
          onInsert={insertBlock}
        />
      ) : null}
      {state.designCenter ? (
        <DesignCenterPanel
          focusRevision={state.designCenterFocus}
          requestPath={state.designCenterPath}
          onClose={closeDesignCenter}
        />
      ) : null}
      {state.performanceAnalyzer ? (
        <PerformanceAnalyzerPanel onClose={closePerformanceAnalyzer} />
      ) : null}
      {state.workspaceSelector ? <WorkspaceSelector onClose={closeWorkspaceSelector} /> : null}
      {state.workspaceSettings !== null ? (
        <WorkspaceSettingsDialog
          mode={state.workspaceSettings}
          onClose={closeWorkspaceSettings}
        />
      ) : null}
      {state.sqlConsole ? <SqlConsole onClose={closeSqlConsole} /> : null}
      {state.materialsBrowser ? <MaterialsBrowserDialog onClose={closeMaterialsBrowser} /> : null}
      {state.materialsEditor !== null ? (
        <MaterialsEditorDialog
          request={state.materialsEditor}
          onClose={state.materialsEditor.fromBrowser ? openMaterialsBrowser : closeMaterialsEditor}
        />
      ) : null}
      {state.traySettings ? <TraySettingsSurface /> : null}
      {/* The text screen is opened by the **host** session flag, not by this
          store: one window, both spellings, and the close path is `GRAPHSCR`. */}
      <TextScreen />
      {/* F2's read-only command history window is chrome-local (`shell.
          commandHistoryOpen`), independent of TEXTSCR and of the command line's
          expanded panel; ChromeSurfaces stays the one mount point. */}
      {shell.commandHistoryOpen ? <CommandHistoryWindow /> : null}
    </>
  );
}
