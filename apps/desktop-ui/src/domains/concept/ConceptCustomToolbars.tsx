// User-defined toolbars for the concept profile.
//
// Each visible custom toolbar is one compact row under the Getting Started bar.
// Buttons reuse the shared top-bar cell (`TopToolButton`), so admission,
// refusal copy and dispatch stay on the one item gate. The row shows its name
// even when the toolbar is empty, which keeps a newly created empty toolbar
// visible and selectable in the Toolbars window.
import React, { useSyncExternalStore } from 'react';
import { useShell } from '../../context.ts';
import { currentDomain } from '../store.ts';
import {
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
} from './toolbar.ts';
import {
  customToolbarToolItem,
  customToolbarsSnapshot,
  subscribeCustomToolbars,
} from './custom-toolbars.ts';
import {
  conceptToolbarPrefsSnapshot,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';
import { TopToolButton } from './ConceptTopToolbar.tsx';

export function ConceptCustomToolbars() {
  const shell = useShell();
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const custom = useSyncExternalStore(
    subscribeCustomToolbars,
    customToolbarsSnapshot,
    customToolbarsSnapshot,
  );
  if (currentDomain(shell.status) !== 'concept') return null;
  const visible = custom.toolbars.filter(toolbar => !custom.hidden.includes(toolbar.id));
  if (visible.length === 0) return null;
  const iconSize = prefs.largeIcons ? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX;
  return (
    <div className="concept-custom-toolbars">
      {visible.map(toolbar => (
        <nav
          key={toolbar.id}
          className="concept-topbar concept-custom-toolbar"
          aria-label={toolbar.name}
        >
          <span
            className="concept-custom-toolbar__name"
            title={prefs.tooltips ? toolbar.name : undefined}
          >
            {toolbar.name}
          </span>
          <div className="concept-topbar__group">
            {toolbar.tools.map(id => {
              const item = customToolbarToolItem(id);
              if (!item) return null;
              return (
                <TopToolButton
                  key={id}
                  item={item}
                  iconSize={iconSize}
                  tooltips={prefs.tooltips}
                />
              );
            })}
          </div>
        </nav>
      ))}
    </div>
  );
}
