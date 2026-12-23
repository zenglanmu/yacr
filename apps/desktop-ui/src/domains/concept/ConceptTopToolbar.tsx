// The Getting Started top bar.
//
// It sits under the menubar and above the document tabs, and it is built from
// the very same `RibbonItem` rows the left Large Tool Set and the menus use:
// admission, refusal copy and dispatch are the shared helpers, so a button can
// never run something the rest of the chrome refuses. The leading Search row
// and the trailing Extension Manager row are the top-bar-only actions: they
// focus the shared InfoCenter field and open the real Plugins page. Zoom
// Window is the top-bar-only command row, reused verbatim from the View
// navigate panel and dispatched through the same shared command funnel.
// The 3D Warehouse, Extension Warehouse and Layout delivery rows between the
// navigation run and Extension Manager are disabled pending items with the
// neutral unavailable sentence: they hold the reference layout position and
// never dispatch. The layout row is the neutral external page handoff, not the
// drawing-sheet `LAYOUT` command.
//
// Visibility and sizing are the toolbar preferences (owned by
// `toolbar-prefs.ts`): hiding `gettingStarted` removes this bar, `largeIcons`
// swaps the glyph box, and `tooltips: false` drops the `title` attribute while
// keeping the accessible name.
import React, { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import { itemEnabled, runItem, unavailable } from '../../components/Ribbon.tsx';
import { currentDomain } from '../store.ts';
import {
  CONCEPT_SELECT_ID,
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
  CONCEPT_TOP_TOOLBAR,
  conceptItemActive,
  conceptToolTooltip,
} from './toolbar.ts';
import {
  activeShortcutForCommandIn,
  shortcutKeyLabel,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from './shortcut-overrides.ts';
import { ConceptVariantButton } from './ConceptToolVariantMenu.tsx';
import {
  conceptToolbarPrefsSnapshot,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';

/** One toolbar button, shared by the Getting Started bar and custom toolbars. */
export function TopToolButton({
  item,
  iconSize,
  tooltips,
}: {
  readonly item: RibbonItem;
  readonly iconSize: number;
  readonly tooltips: boolean;
}) {
  const { t } = useI18n();
  const shell = useShell();
  // The button re-renders on a shortcut edit so its tooltip tracks the live
  // default/custom binding without re-rendering the whole bar.
  const overrides = useSyncExternalStore(
    subscribeConceptShortcuts,
    shortcutOverridesSnapshot,
    shortcutOverridesSnapshot,
  );
  const select = item.id === CONCEPT_SELECT_ID;
  // Select is always operable: it is the idle state, or a request to cancel
  // the active capture. Every other item uses the shared gate.
  const enabled = select || itemEnabled(shell, item);
  // Select lights when no tool is active; every other row lights only when
  // its own real command maps to the host's reported active tool key.
  const active = conceptItemActive(item, shell.status?.tool);
  const label = itemLabel(t, item);
  const command = ('command' in item && typeof item.command === 'string') ? item.command : null;
  const shortcut = enabled && command !== null
    ? shortcutKeyLabel(activeShortcutForCommandIn(overrides, command))
    : null;
  const title = conceptToolTooltip(enabled ? label : unavailable(t, item, shell), shortcut);
  const hasVariants = Boolean(item.variants?.length);
  return (
    <div className="concept-topbar__slot">
      <button
        type="button"
        className={[
          'concept-topbar__button',
          active ? 'is-active' : '',
          enabled ? '' : 'is-disabled',
        ].filter(Boolean).join(' ')}
        title={tooltips ? title : undefined}
        aria-label={label}
        aria-pressed={active ? true : select ? false : undefined}
        aria-disabled={enabled ? undefined : 'true'}
        onClick={enabled ? () => runItem(shell, item) : undefined}
      >
        <Icon name={item.icon as IconName} size={iconSize} />
      </button>
      {hasVariants ? (
        <ConceptVariantButton item={item} className="concept-topbar__caret" iconSize={10} tooltips={tooltips} />
      ) : null}
    </div>
  );
}

export function ConceptTopToolbar() {
  const { t } = useI18n();
  const shell = useShell();
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  // The bar is a concept chrome surface; the menubar wrapper already owns the
  // desktop gate, and the domain check keeps a future menu-surface profile from
  // inheriting it.
  if (currentDomain(shell.status) !== 'concept') return null;
  if (prefs.hidden.includes('gettingStarted')) return null;
  const iconSize = prefs.largeIcons ? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX;
  return (
    <nav className="concept-topbar" aria-label={t('concept.toolbar.getting_started')}>
      {CONCEPT_TOP_TOOLBAR.map((group, index) => (
        <React.Fragment key={group.id}>
          {index > 0 ? <span className="concept-topbar__separator" aria-hidden="true" /> : null}
          <div className="concept-topbar__group">
            {group.items.map(item => (
              <TopToolButton key={item.id} item={item} iconSize={iconSize} tooltips={prefs.tooltips} />
            ))}
          </div>
        </React.Fragment>
      ))}
    </nav>
  );
}
