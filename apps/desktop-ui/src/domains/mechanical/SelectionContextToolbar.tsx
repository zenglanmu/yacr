// The mechanical selection context toolbar: one compact horizontal row of real
// actions beside the selection breadcrumbs.
//
// It renders only while the breadcrumbs are active (`active` is the gate the
// breadcrumb nav already computed) and the persisted preference
// `showOnSelection` (context-toolbar-store) is true; hiding the row leaves the
// breadcrumbs trail itself rendered. The same component also renders at the top
// of the CAD shortcut menu, where the `showInShortcutMenu` preference is its
// gate instead, so both surfaces stay one toolbar with one command set. The
// seven rows hold no state of their own:
// no selection copy, no document copy, no "already ran" flag and no popup. The
// trailing Quick Configurations and Quick Mates controls are separate children
// that own their own state and menus. The row is mounted inside the
// breadcrumbs' nav, so the
// existing D-key placement moves the trail and the row together and a click
// never closes the trail.
//
// Labels come from the shared catalogs (`title` and `aria-label` use the same
// key), glyphs from the shared icon set, and admission from the shared shell:
// router commands go through `runCommand`, the properties action through
// `runAction`. The seven rows name no new command, IPC or storage key.
import { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import {
  SELECTION_CONTEXT_TOOLBAR_ENTRIES,
  selectionContextToolbarEnabled,
} from './selection-context-toolbar.ts';
import {
  contextToolbarSnapshot,
  subscribeContextToolbar,
} from './context-toolbar-store.ts';
import { SelectionQuickConfigurations } from './SelectionQuickConfigurations.tsx';
import { SelectionQuickMates } from './SelectionQuickMates.tsx';
import './selection-breadcrumbs.css';

export interface SelectionContextToolbarProps {
  /** Whether the breadcrumbs (and therefore this row) are on screen. */
  readonly active: boolean;
  /**
   * Which persisted preference gates the row: the breadcrumb mount uses
   * `showOnSelection`, the shortcut-menu header uses `showInShortcutMenu`.
   */
  readonly surface?: 'breadcrumbs' | 'shortcut-menu';
}

export function SelectionContextToolbar({ active, surface = 'breadcrumbs' }: SelectionContextToolbarProps) {
  const { t } = useI18n();
  const shell = useShell();
  const { showOnSelection, showInShortcutMenu } = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  if (!active) return null;
  if (surface === 'shortcut-menu') {
    if (!showInShortcutMenu) return null;
  } else {
    if (!showOnSelection) return null;
  }
  return (
    <div
      className="sw-breadcrumbs__toolbar"
      role="toolbar"
      aria-orientation="horizontal"
      aria-label={t('mechanical.selection_toolbar.label')}
      data-selection-context-toolbar=""
    >
      {SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => {
        const label = t(entry.labelKey);
        const enabled = selectionContextToolbarEnabled(entry, shell);
        return (
          <button
            key={entry.id}
            type="button"
            className="sw-breadcrumbs__tool"
            data-selection-toolbar-entry={entry.id}
            title={label}
            aria-label={label}
            disabled={!enabled}
            onClick={() => {
              if (entry.command !== undefined) shell.runCommand(entry.command);
              else if (entry.action !== undefined) shell.runAction(entry.action);
            }}
          >
            <Icon name={entry.icon} size={16} />
          </button>
        );
      })}
      <SelectionQuickConfigurations />
      <SelectionQuickMates />
    </div>
  );
}
