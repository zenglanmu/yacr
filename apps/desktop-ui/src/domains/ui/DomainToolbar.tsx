// The left tool-column slot.
//
// `concept` registers the SketchUp Large Tool Set here; a future domain can
// register its own groups without touching the tree. Every cell is the same
// `RibbonItem` the band/menu use, so admission, refusal copy and dispatch are
// the shared ones (`itemEnabled`/`unavailable`/`runItem`).
//
// The one domain-local control is **Select**. SketchUp's Select is the idle
// pointer state, not a router command: with no tool active it is already in
// effect, and with a tool active the honest action is the same `CANCEL` Escape
// sends. It therefore has no `command` token of its own (a `CANCEL` token would
// be a lie about what the button means) and is handled here.
import React, { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import type { RibbonItem, RibbonPanel } from '../../ribbon/ribbon-model.ts';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import { itemEnabled, runItem, unavailable } from '../../components/Ribbon.tsx';
import { currentDomain } from '../store.ts';
import { useDomainUi } from './use-ui-layout.ts';
import {
  CONCEPT_SELECT_ID,
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
  conceptToolbarGroupHidden,
} from '../concept/toolbar.ts';
import { ConceptVariantButton } from '../concept/ConceptToolVariantMenu.tsx';
import {
  conceptToolbarPrefsSnapshot,
  subscribeConceptToolbarPrefs,
} from '../concept/toolbar-prefs.ts';

export { CONCEPT_SELECT_ID };

function ToolCell({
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
  const select = item.id === CONCEPT_SELECT_ID;
  const toolActive = Boolean(shell.status?.tool);
  // Select is always operable: it is the idle state, or a request to cancel the
  // active capture. Every other item uses the shared gate.
  const enabled = select || itemEnabled(shell, item);
  const active = select && !toolActive;
  const title = enabled
    ? (item.hintKey ? t(item.hintKey) : itemLabel(t, item))
    : unavailable(t, item, shell);
  const onClick = () => runItem(shell, item);
  const hasVariants = Boolean(item.variants?.length);
  return (
    <div className="concept-tool__slot">
      <button
        type="button"
        className={['concept-tool', active ? 'is-active' : '', enabled ? '' : 'is-disabled'].filter(Boolean).join(' ')}
        title={tooltips ? title : undefined}
        aria-label={itemLabel(t, item)}
        aria-pressed={select ? active : undefined}
        aria-disabled={enabled ? undefined : 'true'}
        onClick={enabled ? onClick : undefined}
      >
        <Icon name={item.icon as IconName} size={iconSize} />
      </button>
      {hasVariants ? (
        <ConceptVariantButton item={item} className="concept-tool__caret" iconSize={8} tooltips={tooltips} />
      ) : null}
    </div>
  );
}

function Group({
  group,
  iconSize,
  tooltips,
}: {
  readonly group: RibbonPanel;
  readonly iconSize: number;
  readonly tooltips: boolean;
}) {
  const { t } = useI18n();
  return (
    <section className="concept-toolgroup" aria-label={group.title ?? t(group.titleKey)}>
      <h2 className="sr-only">{group.title ?? t(group.titleKey)}</h2>
      <div className="concept-toolgrid">
        {group.items.map(item => <ToolCell key={item.id} item={item} iconSize={iconSize} tooltips={tooltips} />)}
      </div>
    </section>
  );
}

/** The visual order is the registry's group order, top to bottom. */
export function DomainToolbar() {
  const { t } = useI18n();
  const { status } = useShell();
  const domain = currentDomain(status);
  const layout = useDomainUi(domain);
  // Toolbar visibility and sizing are presentation preferences local to the
  // concept profile. The store is read unconditionally so the hook order is
  // stable for every profile; other profiles keep the slot's original rules.
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const concept = domain === 'concept';
  if (!layout.toolbar || layout.toolbar.length === 0) return null;
  if (concept && prefs.hidden.includes('largeToolSet')) return null;
  const groups = concept
    ? layout.toolbar.filter(group => !conceptToolbarGroupHidden(group.id, prefs.hidden))
    : layout.toolbar;
  if (groups.length === 0) return null;
  const iconSize = concept
    ? (prefs.largeIcons ? CONCEPT_TOOL_ICON_PX_LARGE : CONCEPT_TOOL_ICON_PX)
    : 18;
  const tooltips = concept ? prefs.tooltips : true;
  return (
    <nav className="concept-toolbar" aria-label={t('domain.toolbar_label')}>
      {groups.map(group => <Group key={group.id} group={group} iconSize={iconSize} tooltips={tooltips} />)}
    </nav>
  );
}
