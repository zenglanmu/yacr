// Layer Properties Manager collapsible filter-list pane (AutoCAD 2024 anatomy):
// official predefined order, pending placeholders, toolbar buttons, invert,
// session user filter group, inline rename and the shared ContextMenu wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  LAYER_FILTER_KEYS,
  LAYER_PREDEFINED_FILTERS,
  LAYER_STATE_FILTER_KEYS,
  layerFilterLabelKey,
} from '../src/layers/layer-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the filter pane lists the official predefined filters first, then state and user groups', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('LAYER_PREDEFINED_FILTERS.map'));
  assert.ok(pane.includes('LAYER_STATE_FILTER_KEYS.map'));
  assert.ok(pane.includes('t(entry.labelKey)'));
  assert.ok(pane.includes('t(layerFilterLabelKey(key))'));
  assert.ok(pane.includes('data-filter={key}'));
  assert.ok(pane.includes('data-filter-pending={entry.id}'));
  assert.ok(pane.includes('data-pending-key={entry.pendingKey}'),
    'the pending predefined rows expose the sentence that explains them');
  assert.ok(pane.includes('aria-pressed={active}'));
  assert.ok(pane.includes('layers__filter-item--root'));
  assert.ok(pane.includes('layers__filter-item is-pending'));
  assert.ok(pane.includes('disabled'), 'the unmodelled predefined entries are disabled');
  assert.ok(pane.includes("t('layers.filters.state_group')"));
  assert.ok(pane.includes('className="layers__invert-box"'));
  assert.ok(pane.includes("t('layers.filter.invert')"));
  for (const entry of LAYER_PREDEFINED_FILTERS) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en ${entry.labelKey}`);
    if (entry.pendingKey) {
      assert.equal(typeof zh[entry.pendingKey], 'string', `zh-CN ${entry.pendingKey}`);
      assert.equal(typeof en[entry.pendingKey], 'string', `en ${entry.pendingKey}`);
    }
    if (entry.hintKey) {
      assert.equal(typeof zh[entry.hintKey], 'string', `zh-CN ${entry.hintKey}`);
      assert.equal(typeof en[entry.hintKey], 'string', `en ${entry.hintKey}`);
    }
  }
  for (const key of LAYER_FILTER_KEYS) {
    const labelKey = layerFilterLabelKey(key);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en ${labelKey}`);
  }
  assert.equal(zh['layers.filter.all'], '全部');
  assert.equal(en['layers.filter.all'], 'All');
  assert.equal(en['layers.filter.used'], 'All Used Layers');
  assert.ok(LAYER_STATE_FILTER_KEYS.length === 5);
  assert.ok(zh['layers.filters.title'].trim() && en['layers.filters.title'].trim());
  assert.ok(zh['layers.filters.toggle'].trim() && en['layers.filters.toggle'].trim());
  assert.ok(zh['layers.filters.state_group'].trim() && en['layers.filters.state_group'].trim());
  // The pane's visible copy stays short and free of development wording.
  const devTone = /auto\s*cad|2024|this build|not model|placeholder|pending|\bhost\b|本构建|宿主|未建模|待实现/i;
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('layers.filters.') && !key.startsWith('layers.filter.')) continue;
    assert.equal(devTone.test(value), false, `${key}: ${value}`);
    assert.ok(value.length <= 80, `${key} stays short`);
  }
  for (const [key, value] of Object.entries(zh)) {
    if (!key.startsWith('layers.filters.') && !key.startsWith('layers.filter.')) continue;
    assert.equal(devTone.test(value), false, `${key}: ${value}`);
    assert.ok(value.length <= 40, `${key} stays short`);
  }
});

test('New Property Filter opens the Layer Filter Properties dialog while New Group Filter stays pending', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('layers__filters-tools'));
  assert.ok(pane.includes('role="toolbar"'));
  assert.ok(pane.includes("t('layers.filters.toolbar')"));
  assert.ok(pane.includes("t('layers.filters.new_property_filter')"));
  assert.ok(pane.includes("t('layers.filters.new_group_filter')"));
  assert.ok(pane.includes('layers__filter-tool'));
  assert.ok(pane.includes('data-pending-key="layers.filters.pending.filter_model"'));
  assert.ok(pane.includes('title={toolPending}'));
  assert.ok(pane.includes("const toolPending = t('layers.filters.pending.filter_model');"));
  // The first toolbar button really opens the dialog; the second stays a
  // disabled pending control with no handler (group filters are unmodelled).
  const toolsStart = pane.indexOf('className="layers__filters-tools"');
  const toolsEnd = pane.indexOf('<ul', toolsStart);
  const toolbar = pane.slice(toolsStart, toolsEnd);
  const toolButtons = toolbar.split('className="layers__filter-tool"').slice(1);
  assert.equal(toolButtons.length, 2, 'two official toolbar buttons');
  const propertyButton = toolButtons[0].slice(0, toolButtons[0].indexOf('</button>'));
  assert.equal(propertyButton.includes('disabled'), false, 'New Property Filter is live');
  assert.equal(propertyButton.includes('data-pending-key'), false, 'the trigger is not pending');
  assert.ok(propertyButton.includes('aria-haspopup="dialog"'));
  assert.ok(propertyButton.includes('aria-expanded={propertiesOpen}'));
  assert.ok(propertyButton.includes("onClick={event => openPropertiesDialog(event.currentTarget)}"));
  assert.ok(propertyButton.includes("t('layers.filter_props.open_tooltip')"));
  const groupButton = toolButtons[1].slice(0, toolButtons[1].indexOf('</button>'));
  assert.ok(groupButton.includes('disabled'), 'New Group Filter stays disabled');
  assert.equal(groupButton.includes('onClick'), false, 'a pending toolbar button has no fake handler');
  assert.ok(groupButton.includes('data-pending-key="layers.filters.pending.filter_model"'));
  for (const key of ['layers.filters.new_property_filter', 'layers.filters.new_group_filter',
    'layers.filters.toolbar', 'layers.filters.pending.filter_model',
    'layers.filter_props.open_tooltip']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  assert.equal(en['layers.filters.new_property_filter'], 'New Property Filter');
  assert.equal(en['layers.filters.new_group_filter'], 'New Group Filter');
});

test('the pane portals the dialog on toolbar/menu entry and returns focus on close', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes("import { LayerFilterPropertiesDialog } from './LayerFilterPropertiesDialog.tsx';"));
  assert.ok(pane.includes('const [propertiesOpen, setPropertiesOpen] = useState(false);'));
  assert.ok(pane.includes('const [propertiesFilterId, setPropertiesFilterId] = useState<string | null>(null);'));
  assert.ok(pane.includes('const dialogTriggerRef = useRef<HTMLElement | null>(null);'));
  assert.ok(pane.includes('const openPropertiesDialog = (trigger: HTMLElement | null, filterId: string | null = null) => {'));
  assert.ok(pane.includes('const closePropertiesDialog = () => {'));
  assert.ok(pane.includes('setPropertiesFilterId(filterId);'));
  assert.ok(pane.includes('setPropertiesOpen(true)'));
  assert.ok(pane.includes('setPropertiesOpen(false)'));
  assert.ok(pane.includes('dialogTriggerRef.current = trigger;'));
  assert.ok(pane.includes('trigger.focus?.({ preventScroll: true });'));
  assert.ok(pane.includes('restoreFilterFocus();'));
  assert.ok(pane.includes('openPropertiesDialog: filterId => openPropertiesDialog(null, filterId),'));
  assert.ok(pane.includes('{propertiesOpen ? ('));
  assert.ok(pane.includes('initialFilterId={propertiesFilterId}'));
  assert.ok(pane.includes('onClose={closePropertiesDialog}'));
  assert.ok(pane.includes('onSaved={filter => onUserFilter?.(filter.id)}'));
});

test('the pane portals the shared ContextMenu for the filter list and writes real flag actions', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes("import { createPortal } from 'react-dom';"));
  assert.ok(pane.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(pane.includes("import { filterListContextMenu, runLayerFilterMenuAction } from '../layers/layer-filter-menu.ts';"));
  assert.ok(pane.includes('onContextMenu={openFilterMenu}'));
  assert.ok(pane.includes('onKeyDown={onFilterListKeyDown}'));
  assert.ok(pane.includes('event.preventDefault();'));
  assert.ok(pane.includes('event.clientX'));
  assert.ok(pane.includes('event.clientY'));
  assert.ok(pane.includes("event.key !== 'ContextMenu'"));
  assert.ok(pane.includes("event.shiftKey && event.key === 'F10'"));
  assert.ok(pane.includes('filterListContextMenu({'));
  assert.ok(pane.includes('busy: layersState.busy,'));
  assert.ok(pane.includes('layerCount: matchedCount,'));
  assert.ok(pane.includes('userFilterId: activeUserFilter ? activeUserFilter.id : null,'));
  assert.ok(pane.includes('createPortal('));
  assert.ok(pane.includes('document.body'));
  assert.ok(pane.includes('onRun={runFilterMenu}'));
  assert.ok(pane.includes('onDismiss={options => dismissFilterMenu(options.restoreFocus === true)}'));
  assert.ok(pane.includes('runLayerFilterMenuAction(item.id, {'));
  assert.ok(pane.includes('setFlag: (flag, value) => { void writeFilterFlag(names, flag, value); },'));
  assert.ok(pane.includes('deleteUserFilter: removeUserFilter,'));
  assert.ok(pane.includes('renameUserFilter: beginRenameUserFilter,'));
  assert.ok(pane.includes('}, { userFilterId: selectedUserFilterId });'));
  assert.ok(pane.includes('store.setProperty(name, flag, payload)'));
  assert.ok(pane.includes('sharedLayersStore()'));
  assert.ok(pane.includes('useSyncExternalStore(store.subscribe, store.getState)'));
  assert.ok(pane.includes('filterLayersByState(store.getState().layers, filter)'));
  assert.ok(pane.includes('filterLayersByUserFilter(store.getState().layers, activeUserFilter)'));
});

test('the pane tells the menu which kind of filter is selected and isolates for real', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  const model = await readModule('layers/layer-filter-menu.ts');
  const filterModel = await readModule('layers/layer-filter.ts');
  // The selected row's kind: a user filter is stored data, a predefined entry is
  // built in, everything else is this build's own state group.
  assert.ok(filterModel.includes('export function isPredefinedFilterKey(key: LayerFilterKey): boolean'));
  assert.ok(pane.includes('isPredefinedFilterKey(filter)'));
  assert.ok(pane.includes("? 'user'"));
  assert.ok(pane.includes(": (isPredefinedFilterKey(filter) ? 'predefined' : 'state')"));
  assert.ok(pane.includes('filterKind,'));
  // Isolate Group: the counts the menu gates on, and the real write path.
  assert.ok(pane.includes('isolate: isolateCounts,'));
  assert.ok(pane.includes('isolate: isolateOutsideFilter,'));
  assert.ok(pane.includes('const isolateOutsideFilter = (flag: LayerFilterIsolateFlag) => {'));
  assert.ok(pane.includes('!matched.has(row.name) && !row.current'));
  assert.ok(pane.includes("flag === 'frozen' ? row.frozen !== true : row.off !== true"));
  assert.ok(pane.includes('if (names.length > 0) void writeFilterFlag(names, flag, true);'));
  // The isolate write is the same stored-flag write the Visibility cascade uses.
  assert.equal(pane.includes('cad_isolate'), false, 'isolate is the stored off/frozen flag, not a new command');
  assert.equal(model.includes('cad_isolate'), false);
  assert.ok(model.includes('export const LAYER_FILTER_MENU_ISOLATE_ACTIONS'));
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-columns.ts')), false);
});

test('the pane lists session user filters, applies them and offers inline rename/delete', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('sharedUserFilterStore()'));
  assert.ok(pane.includes('useSyncExternalStore(userStore.subscribe, userStore.getState)'));
  assert.ok(pane.includes('const activeUserFilter = userFilterId === null'));
  assert.ok(pane.includes('filterLayersByUserFilter(layersState.layers, activeUserFilter).length'));
  assert.ok(pane.includes("t('layers.filters.user_group')"));
  assert.ok(pane.includes('data-user-filter-group="true"'));
  assert.ok(pane.includes("t('layers.filters.user_group_empty')"));
  assert.ok(pane.includes('data-user-filter-empty="true"'));
  assert.ok(pane.includes('userState.filters.map(entry => {'));
  assert.ok(pane.includes('data-user-filter={entry.id}'));
  assert.ok(pane.includes('aria-pressed={active}'));
  assert.ok(pane.includes('onClick={() => onUserFilter?.(entry.id)}'));
  assert.ok(pane.includes('const active = activeUserFilter?.id === entry.id;'));
  assert.ok(pane.includes('const active = !userFilterActive && key === filter;'),
    'state/predefined highlighting clears while a user filter is active');
  assert.ok(pane.includes('const userFilterActive = activeUserFilter !== null;'));
  // Rename is a real inline input committed through the session store.
  assert.ok(pane.includes('data-filter-rename={rename.id}'));
  assert.ok(pane.includes('const result = userStore.rename(rename.id, rename.draft);'));
  assert.ok(pane.includes('userFilterErrorKey(rename.error)'));
  assert.ok(pane.includes('onClick={commitRename}'));
  assert.ok(pane.includes('onClick={cancelRename}'));
  assert.ok(pane.includes('onKeyDown={onRenameKeyDown}'));
  // Delete removes only the session filter and clears it if it was active.
  assert.ok(pane.includes('userStore.remove(id);'));
  assert.ok(pane.includes("if (activeUserFilter !== null && activeUserFilter.id === id) onUserFilter?.(null);"));
  for (const key of [
    'layers.filters.user_group',
    'layers.filters.user_group_empty',
    'layers.filters.user_filter_hint',
    'layers.filter_menu.pending.no_user_filter',
    'layers.filter_props.error.name_empty',
    'layers.filter_props.error.name_duplicate',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
});

test('the palette renders the pane beside the table and the toolbar toggles it', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const css = await readCss();
  assert.ok(palette.includes('const [filtersOpen, setFiltersOpen] = useState(true);'));
  assert.ok(palette.includes('<div className="layers__split">'));
  assert.ok(palette.includes('{filtersOpen ? ('));
  assert.ok(palette.includes('<LayersFilterPane'));
  assert.ok(tools.includes('pressed={filtersOpen}'));
  assert.ok(tools.includes('onClick={onToggleFilters}'));
  assert.equal(tools.includes('layers__filter-select'), false, 'the compact select moved into the pane');
  assert.ok(css.includes('.layers__split'));
  assert.ok(css.includes('.layers__filters'));
  assert.ok(css.includes('flex: 0 0 150px'));
  assert.ok(css.includes('.layers__filter-item.is-active'));
  assert.ok(css.includes('.layers__filters-tools'));
  assert.ok(css.includes('.layers__filter-tool'));
  assert.ok(css.includes('.layers__filter-group'));
  assert.ok(css.includes('.layers__filter-item.is-pending'));
  assert.ok(css.includes('cad-context-item-layer_filter.visibility.'));
});

test('the filter pane, models and dialog carry no hardcoded CJK', async () => {
  const cjk = /[\u3400-\u9fff]/;
  assert.equal(cjk.test(await readModule('components/LayersFilterPane.tsx')), false);
  assert.equal(cjk.test(await readModule('components/LayerFilterPropertiesDialog.tsx')), false);
  assert.equal(cjk.test(await readModule('layers/layer-filter.ts')), false);
  assert.equal(cjk.test(await readModule('layers/layer-filter-menu.ts')), false);
  assert.equal(cjk.test(await readModule('layers/layer-user-filter.ts')), false);
  assert.equal(cjk.test(await readModule('layers/use-layer-view-filters.ts')), false);
});
