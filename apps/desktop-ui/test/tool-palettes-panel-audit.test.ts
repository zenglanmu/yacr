// Tool Palettes panel and shared dialog shell hardening audit.
//
// The suite reads the panel, the shared shell, the pure model, the focus hooks
// and the stylesheets as text and exercises the pure model exports. It pins:
//
//   * the real one-tab Blocks palette: rows come from `cad_status.blocks`, no
//     invented grouping, search/filter or command tools; selecting and Insert
//     follow the same admission rule as the shared list;
//   * the palette menu: model entries, disabled pending rows, the three real
//     dialogs, right-click/header opening, keyboard navigation, Escape and Tab
//     ownership, outside dismissal and focus handoff to the dialog shell;
//   * the empty / no-document / loading / error states: loading keeps its busy
//     admission reason and its own existing catalog sentence, a session with no
//     drawing says so, and the panel never fabricates an error or writes status;
//   * long names: ellipsis plus a full-text `title`, button labels/aria/disabled,
//     the non-modal root, menu roles and live selection strip;
//   * keyboard/focus: initial tab focus, repeat-open focus, Escape, menu focus
//     return, shell trap/capture-Escape/IME/backdrop/restore, and the shell's
//     single close callback (so a dialog's busy guard stays authoritative);
//   * only existing catalog keys (no new key, no total count), no CJK or product
//     copy, no extra I/O or `shell.status` writes;
//   * stylesheet scope, narrow-window scrolling, and >=22px touch targets.
//
// Source and pure-model assertions only: this suite mounts no DOM and runs no
// compile/test command.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TOOL_PALETTES_EMPTY_KEYS,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_MENU,
  TOOL_PALETTES_VIEW_STYLES,
  selectedBlockRow,
  toolAdmission,
  toolPalettesEmptyState,
  toolPalettesEmptyStateKey,
  toolPalettesIconPx,
  toolPalettesMenuRealEntries,
  toolPalettesTileMinWidthPx,
} from '../src/tools/tool-palettes.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const FILES = {
  panel: 'components/ToolPalettesPanel.tsx',
  shell: 'components/ToolPalettesDialogShell.tsx',
  model: 'tools/tool-palettes.ts',
  prefs: 'tools/tool-palettes-prefs.ts',
  css: 'components/tool-palettes.css',
  focus: 'components/confirm-focus.ts',
  surfaceFocus: 'components/surface-focus.ts',
  primitives: 'components/primitives.tsx',
  style: 'style.css',
};

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function placeholders(text) {
  return [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
}

function staticKeys(source) {
  const keys = new Set();
  for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
    const key = match[1];
    if (key.startsWith('toolpalettes.') || key.startsWith('classicinsert.') || key === 'field.loading') {
      keys.add(key);
    }
  }
  return keys;
}

test('the palette is the real one-tab Blocks list, with no invented grouping, search or command tools', async () => {
  const panel = await readModule(FILES.panel);
  const model = await readModule(FILES.model);
  const code = stripComments(panel);

  // Authoritative rows, in host order, through the shared BlockList.
  assert.ok(panel.includes('const rows = blockRows(shell.status);'));
  assert.ok(panel.includes('<BlockList'));
  assert.ok(panel.includes('rows={rows}'));
  assert.ok(panel.includes('onInsert={onInsert}'));
  assert.ok(panel.includes('rows.map((row, index) =>'));
  assert.equal((panel.match(/role="tab"/g) ?? []).length, 1, 'one honest tab');
  assert.ok(panel.includes('{t(\'toolpalettes.tab.blocks\')}'));
  assert.equal(model.includes('TOOL_PALETTES_PALETTE_COUNT = 1'), true);
  assert.equal(/palette library|paletteLibrary|toolImport|second tab/i.test(code), false);

  // No search/filter/group model exists for this palette and none is invented.
  assert.equal(/<input\b|type="search"|placeholder=|rows\.filter\(|searchText|filterText|\bquery\b/.test(code), false,
    'no invented search/filter control');
  assert.equal(/groupBy|category|folders|TOOL_PALETTES_GROUPS/.test(code), false,
    'no invented grouping model');

  // Tile view mounts exactly the three real dialogs, never a fake fourth.
  assert.ok(panel.includes('<ToolPalettesViewOptionsDialog'));
  assert.ok(panel.includes('<ToolPalettesToolPropertiesDialog'));
  assert.ok(panel.includes('<ToolPalettesFlyoutOptionsDialog'));
  assert.equal((panel.match(/<ToolPalettes[A-Za-z]+Dialog\b/g) ?? []).length, 3);
  assert.equal(/submitCommand|sendCadCommand|stepToolParameter|runCommand|runAction/.test(code), false,
    'the panel dispatches no command itself');

  // The selection model only ever names one real row.
  const rows = [
    { name: 'Widget', memberCount: 2, basePoint: [1, 2, 3], insertable: true },
    { name: null, memberCount: 0, basePoint: null, insertable: false },
  ];
  assert.equal(selectedBlockRow(rows, 'Widget')?.name, 'Widget');
  assert.equal(selectedBlockRow(rows, 'Gone'), null);
  assert.equal(selectedBlockRow(rows, null), null);
});

test('empty, no-document and loading states are distinct, and loading keeps its busy admission reason', async () => {
  const panel = await readModule(FILES.panel);

  // Pure model: loading wins, then no drawing, then an empty drawing.
  assert.equal(toolPalettesEmptyState({ documentOpen: true, loading: true }), 'loading');
  assert.equal(toolPalettesEmptyState({ documentOpen: false, loading: true }), 'loading');
  assert.equal(toolPalettesEmptyState({ documentOpen: false, loading: false }), 'noDocument');
  assert.equal(toolPalettesEmptyState({ documentOpen: true, loading: false }), 'empty');
  assert.equal(toolPalettesEmptyStateKey({ documentOpen: true, loading: true }), 'field.loading');
  assert.equal(
    toolPalettesEmptyStateKey({ documentOpen: false, loading: false }),
    'toolpalettes.tool_properties.no_document',
  );
  assert.equal(toolPalettesEmptyStateKey({ documentOpen: true, loading: false }), 'toolpalettes.empty');
  assert.deepEqual(
    Object.values(TOOL_PALETTES_EMPTY_KEYS).sort(),
    ['field.loading', 'toolpalettes.empty', 'toolpalettes.tool_properties.no_document'],
  );
  for (const key of Object.values(TOOL_PALETTES_EMPTY_KEYS)) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
  }

  // Loading is its own admission reason; it is not folded into "no document".
  const base = { documentOpen: true, loading: false, toolActive: false, insertable: true };
  assert.deepEqual(toolAdmission({ ...base, loading: true }),
    { enabled: false, reasonKey: 'classicinsert.refusal.busy' });
  assert.deepEqual(toolAdmission({ ...base, documentOpen: false, loading: true }),
    { enabled: false, reasonKey: 'classicinsert.refusal.no_document' });
  assert.ok(panel.includes('const loading = Boolean(shell.status?.loading);'));
  assert.ok(panel.includes('const documentOpen = Boolean(shell.status?.documentLabel);'));
  assert.equal(panel.includes('Boolean(shell.status?.documentLabel) && !loading'), false,
    'loading is not folded into documentOpen');
  // Both the tile admission and the shared list receive the two facts separately.
  assert.ok(panel.includes('documentOpen,\n      loading,'));
  assert.ok(panel.includes('documentOpen={documentOpen}'));
  assert.ok(panel.includes('loading={loading}'));
  assert.ok(panel.includes('const emptyKey = toolPalettesEmptyStateKey({ documentOpen, loading });'));
  assert.ok(panel.includes('<p className="quick-view__empty" role="status">{t(emptyKey)}</p>'));

  // Error state: the host error is read for the View Options write confirmation,
  // never written or replaced by a local error/alert in the palette itself.
  assert.ok(panel.includes('const error = shell.status?.error;'));
  assert.ok(panel.includes('statusErrorRef.current = typeof error === \'string\' && error.length > 0 ? error : null;'));
  assert.ok(panel.includes('hostError: () => statusErrorRef.current'));
  assert.equal(/\bsetError\b|role="alert"|aria-busy|setPending/.test(stripComments(panel)), false,
    'no fabricated error/busy state in the palette');
  assert.equal(STATUS_WRITE.test(stripComments(panel)), false);
});

test('tile selection, double-click and the action-bar Insert follow the same gated flow', async () => {
  const panel = await readModule(FILES.panel);

  // Selecting a named tile names it; an unnamed row cannot clear a real selection.
  assert.ok(panel.includes('const selected = row.name !== null && row.name === selectedName;'));
  assert.ok(panel.includes('if (row.name !== null) setSelectedName(row.name);'));
  assert.ok(panel.includes('const name = index >= 0 ? rows[index]?.name ?? null : null;'));
  assert.ok(panel.includes('if (name !== null) setSelectedName(name);'));

  // Double-click and the action-bar button share the same admission and guards.
  assert.ok(panel.includes('const rowAdmission = toolAdmission({'));
  assert.ok(panel.includes('if (rowAdmission.enabled) insertRow(row);'));
  assert.ok(panel.includes('if (row === null || row.name === null || !row.insertable) return;'));
  assert.ok(panel.includes('onInsert(row.name);'));
  assert.ok(panel.includes('disabled={!admission.enabled}'));
  assert.ok(panel.includes('onClick={() => insertRow(selectedRow)}'));
  assert.ok(panel.includes('title={insertReason}'));
  assert.ok(panel.includes('{t(\'classicinsert.action.insert\')}'));

  // The Insert tooltip is the stable reason sentence, or the real action name.
  assert.ok(panel.includes('admission.reasonKey !== null'));
  assert.ok(panel.includes('t(admission.reasonKey)'));
  assert.ok(panel.includes('t(\'toolpalettes.tools.none_selected\')'));
  assert.ok(panel.includes('t(\'classicinsert.action.insert\')'));

  // The block list rows keep their own disabled Insert with the same reason.
  const blockList = await readModule('components/BlockList.tsx');
  assert.ok(blockList.includes('disabled={reason !== null}'));
  assert.ok(blockList.includes('title={reason ?? t(\'classicinsert.action.insert\')}'));
  assert.ok(panel.includes('toolActive={toolActive}'));
});

test('the palette menu uses the real model, gates pending entries and hands focus to the shell', async () => {
  const panel = await readModule(FILES.panel);
  const code = stripComments(panel);

  const pending = TOOL_PALETTES_MENU.filter(item => item.opens === null);
  assert.equal(pending.length, 6);
  assert.deepEqual(TOOL_PALETTES_MENU.map(item => item.id), [
    'allowDocking', 'autoHide', 'transparency',
    'viewOptions', 'toolProperties', 'flyoutOptions',
    'sortBy', 'customizeCommands', 'customizePalettes',
  ]);
  assert.deepEqual(toolPalettesMenuRealEntries().map(item => item.opens), [
    'viewOptions', 'toolProperties', 'flyoutOptions',
  ]);
  for (const item of TOOL_PALETTES_MENU) {
    for (const catalog of [en, zh]) {
      assert.equal(typeof catalog[item.labelKey], 'string', item.labelKey);
      assert.ok(catalog[item.labelKey].trim().length > 0, item.labelKey);
    }
  }

  // Right-click opens the palette menu; the header button opens the same list.
  assert.ok(panel.includes('onContextMenu={event => {'));
  assert.ok(panel.includes('event.preventDefault();'));
  assert.ok(panel.includes('setMenuOpen(true);'));
  assert.ok(panel.includes('aria-haspopup="menu"'));
  assert.ok(panel.includes('aria-expanded={menuOpen}'));
  assert.ok(panel.includes('onClick={() => setMenuOpen(open => !open)}'));
  assert.ok(panel.includes('role="menu"'));
  assert.ok(panel.includes('aria-label={t(\'toolpalettes.menu.label\')}'));
  assert.ok(panel.includes('TOOL_PALETTES_MENU.map(item =>'));
  assert.ok(panel.includes('role="menuitem"'));
  assert.ok(panel.includes('disabled={item.opens === null}'));
  assert.ok(panel.includes('title={item.opens === null ? pendingTitle : t(item.labelKey)}'));
  assert.ok(panel.includes('onClick={() => runMenuItem(item)}'));

  // Pending rows are a no-op; real rows close the menu and open their dialog.
  assert.ok(panel.includes('if (item.opens === null) return;'));
  assert.ok(panel.includes('menuButtonRef.current?.focus({ preventScroll: true });'));
  assert.ok(panel.includes('setMenuOpen(false);'));
  assert.ok(panel.includes("void openViewOptions();"));
  assert.ok(panel.includes('setDialog(item.opens);'));
  assert.ok(panel.includes("dialog === 'viewOptions'"));
  assert.ok(panel.includes("dialog === 'toolProperties'"));
  assert.ok(panel.includes("dialog === 'flyoutOptions'"));
  assert.ok(panel.includes('toolName={selectedRow?.name ?? null}'));
  assert.ok(panel.includes('onClose={() => setDialog(null)}'));
  assert.ok(panel.includes('applied={view}'));
  assert.ok(panel.includes('hostPersists={hostPersists}'));
  assert.ok(panel.includes('onOk={commitViewOptions}'));

  // Keyboard: open focuses the first enabled item; Escape closes the menu only
  // and returns focus; Tab leaves the menu without stranding focus; arrows work.
  assert.ok(panel.includes("'button[role=\"menuitem\"]:not([disabled])'"));
  assert.ok(panel.includes('first?.focus({ preventScroll: true });'));
  assert.ok(panel.includes("if (event.key === 'Escape')"));
  assert.ok(panel.includes('event.stopPropagation();'));
  assert.ok(panel.includes('menuButtonRef.current?.focus({ preventScroll: true });'));
  assert.ok(panel.includes("if (event.key === 'Tab')"));
  assert.ok(panel.includes('(event.shiftKey ? menuButtonRef.current : tabRef.current)?.focus({ preventScroll: true });'));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End']) {
    assert.ok(panel.includes(`'${key}'`), key);
  }
  assert.ok(panel.includes('window.addEventListener(\'pointerdown\', onPointerDown, true);'));
  assert.ok(panel.includes('window.removeEventListener(\'pointerdown\', onPointerDown, true);'));
  assert.ok(panel.includes('if (menuRef.current?.contains(target) === true) return;'));
  assert.ok(panel.includes('if (menuButtonRef.current?.contains(target) === true) return;'));

  // The View Options host read precedes opening; an unmounted panel opens nothing.
  assert.ok(panel.indexOf('readToolPalettesViewPreference', panel.indexOf('async function openViewOptions'))
    < panel.indexOf("setDialog('viewOptions')"));
  assert.ok(panel.includes('if (!mountedRef.current) return;'));
  assert.ok(panel.includes('if (commit.kind === \'failed\') return { ok: false, error: commit.error };'));
  assert.ok(panel.indexOf('if (commit.kind === \'failed\')')
    < panel.indexOf('setToolPalettesView(commit.view);'));
  assert.equal(/setToolPalettesView\([^)]*failed/i.test(code), false);
});

test('long names keep ellipsis with full titles, and every control carries its label and state', async () => {
  const panel = await readModule(FILES.panel);
  const shell = await readModule(FILES.shell);
  const css = await readModule(FILES.css);
  const primitives = await readModule(FILES.primitives);

  // Root: a non-modal palette float with an accessible name and no scrim/trap.
  assert.ok(panel.includes('className="quick-view tool-palettes"'));
  assert.ok(panel.includes('ref={panelRef}'));
  assert.ok(panel.includes('tabIndex={-1}'));
  assert.ok(panel.includes('role="dialog"'));
  assert.ok(panel.includes('aria-label={t(\'toolpalettes.title\')}'));
  assert.equal(panel.includes('aria-modal'), false, 'the palette is non-modal');
  assert.equal(/className="[^"]*backdrop/.test(panel), false);

  // Header: icon buttons use the primitive label as title + accessible name.
  assert.ok(panel.includes('label={t(\'toolpalettes.view_options\')}'));
  assert.ok(panel.includes('label={t(\'toolpalettes.menu.label\')}'));
  assert.ok(panel.includes('label={t(\'toolpalettes.close\')}'));
  assert.ok(panel.includes('title={t(\'toolpalettes.tpstate_pending\')}'));
  assert.ok(panel.includes('<span className="tool-palettes__title-text" title={t(\'toolpalettes.title\')}>'));
  assert.ok(primitives.includes('title={label}'));
  assert.ok(primitives.includes('aria-label={label}'));

  // Tab strip and tile group carry real role/name/state.
  assert.ok(panel.includes('role="tablist" aria-label={t(\'toolpalettes.title\')}'));
  assert.ok(panel.includes('role="tab"'));
  assert.ok(panel.includes('aria-selected'));
  assert.ok(panel.includes('title={t(\'toolpalettes.tab.only_blocks\')}'));
  assert.ok(panel.includes('role="group" aria-label={t(\'toolpalettes.tab.blocks\')}'));

  // Tiles: full name in aria-label + title, pressed state only for named rows,
  // unnamed rows explain the missing metadata and are not announced as pressed.
  assert.ok(panel.includes('const label = row.name ?? t(\'classicinsert.unnamed\');'));
  assert.ok(panel.includes('aria-label={label}'));
  assert.ok(panel.includes('aria-pressed={row.name === null ? undefined : selected}'));
  assert.ok(panel.includes('title={row.name === null ? t(\'classicinsert.refusal.no_metadata\') : label}'));
  assert.ok(panel.includes('{showsText ? <span className="tool-palettes__tile-label">{label}</span> : null}'));

  // Selected strip: visible text and the full tooltip share the same value.
  assert.ok(panel.includes('title={selectedLabel}'));
  assert.ok(panel.includes('title={selectedMeta}'));
  assert.ok(panel.includes('aria-live="polite"'));
  assert.ok(panel.includes('formatToolPoint(selectedRow.basePoint) ?? t(\'toolpalettes.view.none\')'));

  // Dialog shell: titled heading with an ellipsized span, labelled dialog, close label.
  assert.ok(shell.includes('role="dialog"'));
  assert.ok(shell.includes('aria-modal="true"'));
  assert.ok(shell.includes('aria-labelledby={headingId}'));
  assert.ok(shell.includes('<h2 id={headingId} title={title}>'));
  assert.ok(shell.includes('<span className="tool-palettes-dialog__title">{title}</span>'));
  assert.ok(shell.includes("label={t('toolpalettes.close')}"));

  // Ellipsis styles for every long-name surface.
  for (const selector of [
    '.tool-palettes__tile',
    '.tool-palettes__tile-label',
    '.tool-palettes__title-text',
    '.tool-palettes__selected-name',
    '.tool-palettes__selected-meta',
  ]) {
    const declaration = declarationsFor(css, selector);
    if (selector === '.tool-palettes__tile') {
      assert.equal(declaration['min-width'], 'var(--tp-tile-min)', 'tile min width follows the size stop');
      continue;
    }
    assert.equal(declaration['min-width'], '0', `${selector} min-width`);
    assert.equal(declaration.overflow, 'hidden', `${selector} overflow`);
    assert.equal(declaration['text-overflow'], 'ellipsis', `${selector} text-overflow`);
    assert.equal(declaration['white-space'], 'nowrap', `${selector} white-space`);
  }
  assert.equal(declarationsFor(css, '.tool-palettes .quick-view__title .icon')['flex'], '0 0 auto');
});

test('keyboard, focus, Escape and busy-close semantics stay in the shared panel and dialog shell', async () => {
  const panel = await readModule(FILES.panel);
  const shell = await readModule(FILES.shell);
  const focus = await readModule(FILES.focus);
  const surfaceFocus = await readModule(FILES.surfaceFocus);
  const code = stripComments(panel);

  // Non-modal palette: shared focus/Escape hook; tab takes focus on each open
  // request; no local focus trap or backdrop.
  assert.ok(panel.includes('useSurfacePanelFocus(onClose)'));
  assert.ok(panel.includes('tabRef.current?.focus({ preventScroll: true });'));
  assert.ok(panel.includes('}, [focusRevision]);'));
  assert.ok(panel.includes('viewOptionsButtonRef.current?.focus({ preventScroll: true });'));
  assert.equal(/focusTrap|aria-modal|className="[^"]*backdrop/.test(code), false);

  // The shared surface hook: initial focus, Escape (IME/defaultPrevented guarded),
  // and restoration of the opener on unmount.
  assert.ok(surfaceFocus.includes('export function useSurfacePanelFocus'));
  assert.ok(surfaceFocus.includes('const first = panelRef.current?.querySelector<HTMLElement>(FOCUSABLE);'));
  assert.ok(surfaceFocus.includes('first.focus({ preventScroll: true });'));
  assert.ok(surfaceFocus.includes('const previous = document.activeElement;'));
  assert.ok(surfaceFocus.includes('if (target && document.contains(target) && typeof target.focus === \'function\')'));
  assert.ok(surfaceFocus.includes('target.focus({ preventScroll: true });'));
  assert.ok(surfaceFocus.includes("if (event.isComposing || event.keyCode === 229) return;"));
  assert.ok(surfaceFocus.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"));
  assert.ok(surfaceFocus.includes('window.addEventListener(\'keydown\', onKeyDown);'));
  assert.ok(surfaceFocus.includes('window.removeEventListener(\'keydown\', onKeyDown);'));

  // Shared modal shell: trap, initial control, restore, capture-phase Escape that
  // consumes the press before the palette behind it, IME guard, backdrop close.
  assert.ok(shell.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(shell.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialFocus }, onClose);'));
  assert.ok(shell.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("if (event.isComposing || event.keyCode === 229) return;"));
  assert.ok(shell.includes("if (event.key !== 'Escape') return;"));
  assert.ok(shell.includes('event.preventDefault();'));
  assert.ok(shell.includes('event.stopPropagation();'));
  assert.ok(shell.includes('onClose();'));
  assert.ok(shell.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(shell.includes('createPortal('));
  assert.ok(shell.includes('document.body'));
  assert.ok(shell.includes('data-testid={testId}'));
  assert.ok(shell.includes('ref={dialogRef}'));

  // Every close path (title-bar close, backdrop, Escape) funnels into the caller's
  // `onClose`, so a dialog's busy guard governs all of them; the shell never
  // disables or bypasses close on its own.
  assert.equal((shell.match(/onClose\b/g) ?? []).length >= 3, true);
  assert.ok(shell.includes("<IconButton icon=\"close\" size=\"xs\" label={t('toolpalettes.close')} onClick={onClose} />"));
  assert.equal(/disabled=/.test(stripComments(shell)), false, 'the shell leaves busy close to the caller');

  // Focus hook: containment and restore mechanics the shell relies on.
  assert.ok(focus.includes('export function useConfirmDialogFocus'));
  assert.ok(focus.includes('initial.current?.focus({ preventScroll: true });'));
  assert.ok(focus.includes('const target = restoreRef.current;'));
  assert.ok(focus.includes('document.contains(target)'));
  assert.ok(focus.includes('if (event.key === \'Escape\')'));
  assert.ok(focus.includes('if (event.defaultPrevented) return;'));
  assert.ok(focus.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(focus.includes("if (event.key !== 'Tab' || !node) return;"));
  assert.ok(focus.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(focus.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(focus.includes("window.addEventListener('keydown', onKeyDown);"));
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const panel = await readModule(FILES.panel);
  const shell = await readModule(FILES.shell);
  const model = await readModule(FILES.model);
  const prefs = await readModule(FILES.prefs);
  const css = await readModule(FILES.css);

  for (const [name, source] of [
    [FILES.panel, panel],
    [FILES.shell, shell],
    [FILES.model, model],
    [FILES.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
  }
  for (const [name, source] of [
    [FILES.panel, panel],
    [FILES.shell, shell],
    [FILES.model, model],
    [FILES.prefs, prefs],
  ]) {
    const code = stripComments(source);
    assert.equal(DEV_NOTE.test(code), false, `${name}: no development notes`);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }

  // The panel's only host touch is the existing settings preference helpers; it
  // never reaches the settings or command channels itself.
  assert.ok(panel.includes("import { invoke } from '../host/invoke.ts';"));
  assert.ok(panel.includes('readToolPalettesViewPreference(invoke,'));
  assert.ok(panel.includes('applyToolPalettesViewPreference(invoke,'));
  assert.equal(stripComments(panel).includes('readSettings('), false);
  assert.equal(stripComments(panel).includes('writeSetting('), false);
  assert.equal(stripComments(panel).includes('cad_status'), false);

  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);

  // Static keys the panel and shell reference are exactly the existing ones.
  const panelShellKeys = new Set([
    ...staticKeys(panel),
    ...staticKeys(shell),
  ]);
  assert.deepEqual([...panelShellKeys].sort(), [
    'classicinsert.action.insert',
    'classicinsert.basePoint',
    'classicinsert.memberCount',
    'classicinsert.refusal.no_metadata',
    'classicinsert.unnamed',
    'toolpalettes.close',
    'toolpalettes.menu.label',
    'toolpalettes.menu.pending',
    'toolpalettes.tab.blocks',
    'toolpalettes.tab.only_blocks',
    'toolpalettes.title',
    'toolpalettes.tools.none_selected',
    'toolpalettes.tpstate_pending',
    'toolpalettes.view.none',
    'toolpalettes.view_options',
  ].sort());
  // Dynamic keys (menu entries and the empty-state map) are existing keys too.
  const dynamicKeys = new Set([
    ...TOOL_PALETTES_MENU.map(item => item.labelKey),
    ...Object.values(TOOL_PALETTES_EMPTY_KEYS),
  ]);
  for (const key of new Set([...staticKeys(model), ...panelShellKeys, ...dynamicKeys])) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // The model's empty-state keys are the existing ones, not new catalog rows.
  assert.deepEqual(Object.keys(TOOL_PALETTES_EMPTY_KEYS).sort(), ['empty', 'loading', 'noDocument']);
});

test('the palette stylesheet is scoped, scrolls in narrow/short windows and keeps >=22px touch targets', async () => {
  const panel = await readModule(FILES.panel);
  const css = await readModule(FILES.css);
  const style = await readModule(FILES.style);

  assert.ok(panel.includes("import './tool-palettes.css'"));
  assert.ok(panel.includes('className="quick-view tool-palettes"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.tool-palettes'), `scoped selector ${selector}`);
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');
  assert.equal(DEV_NOTE.test(stripComments(css)), false, 'no development notes in the stylesheet');

  // The float itself is viewport-bounded; its body owns scrolling.
  const base = declarationsFor(style, '.quick-view');
  assert.equal(base.position, 'fixed');
  assert.equal(base.width, 'min(560px, calc(100vw - 32px))');
  assert.equal(base['min-width'], '0');
  assert.equal(base['min-height'], '0');
  assert.equal(base.overflow, 'hidden');
  assert.equal(base['flex-direction'], 'column');

  // Tiles and list scroll inside the float instead of pushing it wider/taller.
  const tiles = declarationsFor(css, '.tool-palettes__tiles');
  assert.equal(tiles['min-width'], '0');
  assert.equal(tiles['min-height'], '0');
  assert.equal(tiles['overflow-y'], 'auto');
  assert.equal(tiles['overscroll-behavior'], 'contain');
  const list = declarationsFor(css, '.tool-palettes__list');
  assert.equal(list['min-width'], '0');
  assert.equal(list['min-height'], '0');
  assert.equal(list['overflow-y'], 'auto');
  assert.equal(list['overscroll-behavior'], 'contain');
  const tabs = declarationsFor(css, '.tool-palettes .quick-view__tabs');
  assert.equal(tabs['flex'], '0 0 auto');
  assert.equal(tabs['min-width'], '0');
  const actionbar = declarationsFor(css, '.tool-palettes__actionbar');
  assert.equal(actionbar['flex'], '0 0 auto');
  assert.equal(actionbar['flex-wrap'], 'wrap');
  assert.equal(actionbar['min-width'], '0');
  assert.equal(declarationsFor(css, '.tool-palettes__selected')['flex'], '1 1 auto');

  // The menu stays inside the panel and scrolls on a short window.
  const menu = declarationsFor(css, '.tool-palettes__menu');
  assert.equal(menu['max-width'], 'calc(100% - 12px)');
  assert.equal(menu['max-height'], 'calc(100% - 34px)');
  assert.equal(menu['overflow-y'], 'auto');
  assert.equal(menu['overscroll-behavior'], 'contain');
  assert.equal(menu['min-width'], 'min(178px, calc(100% - 12px))');
  assert.equal(declarationsFor(css, '.tool-palettes__menu-item')['overflow-wrap'], 'anywhere');

  // Touch targets: the palette's buttons/tabs/menu items are all >=22px, and
  // the tile stops keep the smallest icon-only tile above that minimum.
  const touch = [
    ['.tool-palettes .ui-button', 'min-height'],
    ['.tool-palettes .ui-icon-button', 'min-width'],
    ['.tool-palettes .ui-icon-button', 'min-height'],
    ['.tool-palettes .quick-view__tab', 'min-height'],
    ['.tool-palettes .references__head button', 'min-height'],
    ['.tool-palettes__menu-item', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
  assert.equal(declarationsFor(css, '.tool-palettes__tile')['min-height'], 'calc(var(--tp-icon-size) + 18px)');
  assert.equal(
    declarationsFor(css, ".tool-palettes[data-view-style='iconOnly'] .tool-palettes__tile")['min-height'],
    'calc(var(--tp-icon-size) + 12px)',
  );
  for (const size of TOOL_PALETTES_IMAGE_SIZES) {
    assert.ok(TOOL_PALETTES_ICON_PX[size] + 12 >= 22, `${size} icon-only tile is >=22px tall`);
    for (const styleName of TOOL_PALETTES_VIEW_STYLES) {
      const minWidth = toolPalettesTileMinWidthPx({
        style: styleName,
        size,
        applyTo: 'currentPalette',
      });
      assert.ok(minWidth >= 22, `${styleName}/${size} tile min width ${minWidth}px`);
      assert.equal(toolPalettesIconPx({ style: styleName, size, applyTo: 'currentPalette' }),
        TOOL_PALETTES_ICON_PX[size]);
    }
  }
});
