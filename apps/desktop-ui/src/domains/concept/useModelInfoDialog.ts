// Shared state, store subscriptions, focus/keyboard wiring, host status reads
// and command actions for the Model Info window.
//
// This hook owns the open flag and active category subscriptions, the tab
// refs, the focus-into-window/Escape effect, the category keyboard navigation,
// the resolved Credits/Rendering/Statistics/File views and the Purge/Audit
// actions. The window module renders the overlay, sidebar, pages and the
// editable Units state from this single state owner; the page modules stay
// display-only and never reach the shell, a command funnel, IPC or storage.
import { useEffect, useRef, useSyncExternalStore } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  closeConceptModelInfoDialog,
  conceptModelInfoDialogCategory,
  conceptModelInfoDialogOpen,
  selectConceptModelInfoCategory,
  subscribeConceptModelInfoDialog,
} from './model-info-dialog.ts';
import {
  CONCEPT_MODEL_INFO_CATEGORIES,
  modelInfoStatistics,
} from './model-info.ts';
import type {
  ConceptModelInfoCategoryId,
  ModelInfoFileSource,
  ModelInfoStatRow,
  ModelInfoStatusSource,
} from './model-info.ts';
import { modelInfoCredits } from './model-info-credits.ts';
import type { ModelInfoCreditsView } from './model-info-credits.ts';
import { modelInfoRendering } from './model-info-rendering.ts';
import type { ModelInfoRenderingView } from './model-info-rendering.ts';

export interface ModelInfoPageInputs {
  readonly t: Translator;
  readonly status: ModelInfoStatusSource | null;
  readonly fileSource: ModelInfoFileSource | null;
  readonly credits: ModelInfoCreditsView;
  readonly rendering: ModelInfoRenderingView;
  readonly statisticsRows: readonly ModelInfoStatRow[];
  readonly purgeAdmitted: boolean;
  readonly purgeTitle: string;
  readonly auditAdmitted: boolean;
  readonly auditTitle: string;
  readonly runPurge: () => void;
  readonly runAudit: () => void;
}

const EMPTY_TAB_REFS: Record<ConceptModelInfoCategoryId, HTMLButtonElement | null> = {
  animation: null,
  classifications: null,
  components: null,
  credits: null,
  dimensions: null,
  file: null,
  'geo-location': null,
  rendering: null,
  statistics: null,
  text: null,
  units: null,
};

export function useModelInfoDialog() {
  const { t } = useI18n();
  const shell = useShell();
  const open = useSyncExternalStore(
    subscribeConceptModelInfoDialog,
    conceptModelInfoDialogOpen,
    conceptModelInfoDialogOpen,
  );
  // The store owns the selected category as well as the open flag: a deep link
  // from the status bar changes it before/while the window is open, and a tab
  // click writes it back, so there is one source and no stale local copy.
  const active = useSyncExternalStore(
    subscribeConceptModelInfoDialog,
    conceptModelInfoDialogCategory,
    conceptModelInfoDialogCategory,
  );
  const activeRef = useRef<ConceptModelInfoCategoryId>(active);
  activeRef.current = active;
  const tabRefs = useRef<Record<ConceptModelInfoCategoryId, HTMLButtonElement | null>>({
    ...EMPTY_TAB_REFS,
  });

  // Move focus into the window when it opens; Escape closes it and the opener
  // gets focus back when the window closes again.
  useEffect(() => {
    if (!open) return;
    const previous = document.activeElement;
    tabRefs.current[activeRef.current]?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptModelInfoDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, [open]);

  function focusCategory(index: number): void {
    const count = CONCEPT_MODEL_INFO_CATEGORIES.length;
    const next = CONCEPT_MODEL_INFO_CATEGORIES[(index + count) % count];
    selectConceptModelInfoCategory(next.id);
    tabRefs.current[next.id]?.focus();
  }

  function onCategoryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      focusCategory(index + 1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      focusCategory(index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCategory(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCategory(CONCEPT_MODEL_INFO_CATEGORIES.length - 1);
    }
  }

  function registerTab(id: ConceptModelInfoCategoryId, node: HTMLButtonElement | null): void {
    tabRefs.current[id] = node;
  }

  const status = shell.status as unknown as ModelInfoStatusSource | null;
  const fileSource: ModelInfoFileSource = {
    documentLabel: shell.documentLabel ?? status?.documentLabel ?? null,
    documentProperties: status?.documentProperties ?? null,
  };
  // The window reads the host status and owns the command actions; the
  // extracted pages only receive resolved views and callbacks as props.
  const credits = modelInfoCredits({
    documentLabel: shell.status?.documentLabel ?? null,
    loading: shell.status?.loading === true,
    documentProperties: shell.status?.documentProperties ?? null,
  });
  const rendering = modelInfoRendering({
    documentLabel: shell.status?.documentLabel ?? null,
    loading: shell.status?.loading === true,
    visualStyle: shell.status?.visualStyle,
    bodyEdges: shell.status?.bodyEdges,
    bodyEdgeColor: shell.status?.bodyEdgeColor,
    guideStyle: shell.status?.guideStyle,
    msaaMode: shell.status?.msaaMode,
  });
  const statisticsRows = modelInfoStatistics(status);
  const purgeAdmitted = shell.canCommand('PURGE');
  const purgeTitle = purgeAdmitted
    ? t('concept.model_info.statistics.purge_hint')
    : t(
      shell.status?.documentLabel
        ? 'concept.model_info.unavailable'
        : 'units_dialog.no_document',
    );
  function runPurge(): void {
    if (!shell.canCommand('PURGE')) return;
    // The Purge dialog is its own chrome surface. Closing this window first
    // leaves the real dialog unobstructed instead of stacking two overlays.
    closeConceptModelInfoDialog();
    shell.runCommand('PURGE');
  }
  const auditAdmitted = shell.canCommand('AUDIT');
  const auditTitle = auditAdmitted
    ? t('concept.model_info.statistics.audit_hint')
    : t(
      shell.status?.documentLabel
        ? 'concept.model_info.unavailable'
        : 'units_dialog.no_document',
    );
  function runAudit(): void {
    if (!shell.canCommand('AUDIT')) return;
    // The audit report is presented by the shared chrome. Closing this window
    // first keeps that feedback visible instead of stacking two overlays.
    closeConceptModelInfoDialog();
    shell.runCommand('AUDIT');
  }

  return {
    t,
    open,
    active,
    registerTab,
    onCategoryKeyDown,
    status,
    fileSource,
    credits,
    rendering,
    statisticsRows,
    purgeAdmitted,
    purgeTitle,
    runPurge,
    auditAdmitted,
    auditTitle,
    runAudit,
  };
}
