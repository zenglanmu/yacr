// Selection breadcrumbs: the compact path over the graphics area's top-left.
//
// It is a read-only view of real host data: one selected object, the open
// document, and the already-read mechanical tree. Nothing here keeps a second
// document state or invents ancestors; when the tree has no matching row the
// trail falls back to `document -> type #id`.
//
// Display gate (the subset this build can decide from real state):
//   * rendered domain is `mechanical`;
//   * desktop layout, not the read-only viewer, with a visible document;
//   * exactly one selected object (empty and multi-selection show nothing);
//   * the active manager is not the PropertyManager;
//   * the selected object is not an annotation/dimension object.
//
// The `D` key placement is implemented: while the trail is visible, `D` moves
// it to the pointer and a second `D` returns it to the top-left slot
// (`usePointerPlacement`). A live popup blocks the toggle, and hiding the trail
// resets the transient placement.
//
// Not covered by this implementation: the reference also hides the breadcrumbs
// behind the "Show breadcrumbs on selection" / "Show breadcrumbs at mouse
// pointer" options. Those have no dedicated host flag in this build, so no
// guessed condition is applied here.
//
// Tree reads follow the live selection/document key: a late answer from an older
// selection or document is discarded instead of rewriting the current trail. A
// failed read leaves the tree `null`, and the trail keeps its honest no-tree
// form. Clicking a crumb with a real `selectId` goes through the existing
// `cad_select_entities` seam; a refusal is reported, never shown as success.
import { useEffect, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { renderedDomain } from '../store.ts';
import { mechanicalManagerSnapshot, subscribeMechanicalManager } from './manager-store.ts';
import { readMechanicalTree } from './tree.ts';
import type { MechanicalTreeAnswer } from './tree.ts';
import {
  breadcrumbSelectionIdentity,
  buildSelectionBreadcrumbs,
  isAnnotationDimensionSelection,
} from './selection-breadcrumb.ts';
import type { BreadcrumbSelectionSlice } from './selection-breadcrumb.ts';
import { usePointerPlacement } from './pointer-placement.ts';
import { SelectionContextToolbar } from './SelectionContextToolbar.tsx';
import './selection-breadcrumbs.css';

interface LoadedTree {
  readonly key: string;
  readonly tree: MechanicalTreeAnswer | null;
}

export function SelectionBreadcrumbs() {
  const { t } = useI18n();
  const shell = useShell();
  // The active manager is chrome state read from the shared manager store. The
  // hook is unconditional and runs before any early return.
  const manager = useSyncExternalStore(
    subscribeMechanicalManager,
    mechanicalManagerSnapshot,
    mechanicalManagerSnapshot,
  );
  const documentLabel = shell.documentLabel ?? shell.status?.documentLabel ?? null;
  const selection = (shell.status?.selection ?? null) as BreadcrumbSelectionSlice | null;
  const active = renderedDomain(shell.status) === 'mechanical'
    && !shell.mobile
    && !shell.viewerMode
    && shell.documentVisible
    && documentLabel !== null
    && selectionCount(selection) === 1
    && manager.active !== 'mechanical.properties'
    && !isAnnotationDimensionSelection(selection);
  const identity = breadcrumbSelectionIdentity(selection);
  // The identity key keeps late tree answers tied to the selection they were
  // requested for. The document label is part of the key, so switching
  // documents can never reuse a read started for the previous document.
  const requestKey = active && identity !== null
    ? `${documentLabel}\u0000${identity.id ?? ''}\u0000${identity.type ?? ''}`
    : null;
  const [loaded, setLoaded] = useState<LoadedTree | null>(null);

  useEffect(() => {
    if (requestKey === null) return undefined;
    const key = requestKey;
    let live = true;
    readMechanicalTree(invoke).then(tree => {
      if (live) setLoaded({ key, tree });
    }).catch(() => {
      // No tree is an honest result: the trail keeps the no-tree fallback.
      if (live) setLoaded({ key, tree: null });
    });
    return () => { live = false; };
  }, [requestKey]);

  // A result is usable only for the exact live key; an old answer is dropped
  // on read as well as by the effect's cleanup.
  const tree = loaded !== null && loaded.key === requestKey ? loaded.tree : null;
  const trail = active ? buildSelectionBreadcrumbs(selection, documentLabel, tree, t) : null;
  // The D-key placement must run unconditionally before the early return; no
  // trail means the hook is disabled and its transient state resets.
  const placement = usePointerPlacement<HTMLElement>({
    enabled: active && trail !== null,
    blocked: shell.popupOpen,
  });

  const selectCrumb = async (selectId: number) => {
    try {
      const answer = await invoke('cad_select_entities', { entityIds: [selectId] });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        shell.reportError(t('mechanical.tree.select_failed'));
      }
    } catch (reason: unknown) {
      shell.reportError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  if (!active || trail === null) return null;
  return (
    <nav
      ref={placement.ref}
      style={placement.style}
      className="sw-breadcrumbs"
      aria-label={t('mechanical.breadcrumbs.label')}
      data-selection-breadcrumbs=""
    >
      <ol className="sw-breadcrumbs__trail">
        {trail.segments.map((segment, index) => {
          const current = index === trail.segments.length - 1;
          const selectId = index > 0 ? segment.selectId : undefined;
          const className = [
            'sw-breadcrumbs__crumb',
            current ? 'is-current' : 'is-prior',
            selectId !== undefined ? 'is-selectable' : '',
          ].filter(Boolean).join(' ');
          const content = selectId !== undefined ? (
            <button
              type="button"
              className={className}
              title={segment.label}
              aria-current={current ? 'true' : undefined}
              onClick={() => { void selectCrumb(selectId); }}
            >
              {segment.label}
            </button>
          ) : (
            <span
              className={className}
              title={segment.label}
              aria-current={current ? 'true' : undefined}
            >
              {segment.label}
            </span>
          );
          return <li key={segment.key} className="sw-breadcrumbs__item">{content}</li>;
        })}
      </ol>
      <SelectionContextToolbar active={active} />
    </nav>
  );
}
