// Layer States Manager, Edit Layer State and sub-dialog hardening audit.
//
// The suite reads the dialogs, the shared model and the stylesheet as text and
// exercises the pure command/mask builders. It pins the real LAYERSTATE
// operations and the single command funnel, the distinct empty/no-document/
// loading/error/busy states, long-name ellipsis + title, button titles/aria/
// disabled wiring, Tab/Escape/focus ownership across the nested dialogs, the
// busy close lock, >=22px touch targets, narrow-window scrolling, catalog-key
// closure (no new keys, no CJK/product copy), the absence of extra I/O or
// status writes, and the scoped CSS.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_STATE_MASK_ALL,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  LAYERSTATE_COMMAND,
  LAYER_STATES_COMMAND,
  layerStateCommand,
  layerStateExportCommand,
  layerStateImportCommand,
  layerStateMaskHasBit,
  layerStateMaskUnknownBits,
  layerStateRenameCommand,
  layerStateRestoreCommand,
  layerStateRowReportsMask,
  layerStateSaveCommand,
  layerStateUpdateCommand,
  normalizeLayerStateDescription,
  parseLayerStatesAnswer,
  toggleLayerStateMaskBit,
} from '../src/layers/layer-states.ts';
import {
  LAYER_STATE_EMPTY_CELL,
  LAYER_STATE_LIST_COLUMN_KEYS,
  layerStateSpaceLabelKey,
} from '../src/layers/layer-states-view.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/LayerStatesDialog.tsx',
  edit: 'components/LayerStateEditDialog.tsx',
  naming: 'components/LayerStateNamingDialog.tsx',
  file: 'components/LayerStatesFileDialog.tsx',
  panel: 'components/LayerStatesPropertiesPanel.tsx',
};

const SOURCES = [
  ...Object.values(COMPONENTS),
  'layers/layer-states.ts',
  'layers/layer-states-view.ts',
  'layers/command-invoke.ts',
  'layers/update-command.ts',
];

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

test('empty, no-document, loading, error and busy states stay distinct', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  assert.ok(dialog.includes('const noDocument = (shell.documentLabel ?? null) === null;'));
  assert.ok(dialog.includes("t('concept.tags.no_document')"));
  assert.ok(dialog.includes("t('layers.states.empty')"));
  assert.ok(dialog.includes(
    "error === null ? <p className=\"layer-states__empty\">{t('layers.states.empty')}</p> : null",
  ), 'a read error must not also claim the drawing has no saved states');
  assert.ok(dialog.includes('className="layer-states__skeleton" aria-hidden="true"'));
  assert.ok(dialog.includes('aria-busy={loading || busy}'));
  assert.ok(dialog.includes("t('layers.states.read_failed', { reason })"));
  assert.ok(dialog.includes("reason.toLowerCase().includes('cad_waiting')"));
  assert.ok(dialog.includes('await sleep(120)'));
  assert.ok(dialog.includes(
    "{busy ? <span className=\"layer-states__busy\" role=\"status\">{t('layers.states.busy')}</span> : null}",
  ));
  assert.ok(dialog.includes('className="layer-states__error" role="alert"'));
  assert.ok(dialog.includes('className="layer-states__notice" role="status"'));

  // No drawing: the trigger is hidden and the manager states it directly rather
  // than reusing the empty-drawing sentence; every write/selection is gated.
  assert.ok(dialog.includes('const canNew = !loading && !busy && !noDocument;'));
  assert.ok(dialog.includes('const canUpdate = selected !== null && !loading && !busy && !noDocument;'));
  assert.ok(dialog.includes('const canRename = selected !== null && !loading && !busy && !noDocument;'));
  assert.ok(dialog.includes('const canEdit = selected !== null && !loading && !busy && !noDocument;'));
  assert.ok(dialog.includes('const canDelete = selected !== null && !loading && !busy && !noDocument;'));
  assert.ok(dialog.includes('disabled={!canNew}'));
  assert.ok(dialog.includes('disabled={selected === null || loading || busy || noDocument}'));
  assert.ok(dialog.includes('disabled={loading || busy || noDocument}'));
  assert.ok(dialog.includes('disabled={busy || noDocument}'));
  assert.ok(dialog.includes('disabled={!selected || loading || busy || noDocument}'));
  assert.ok(dialog.includes('if (busy || loading || noDocument) return;'));
  assert.ok(dialog.includes('noDocument={noDocument}'));

  const panel = await readModule(COMPONENTS.panel);
  assert.ok(panel.includes('readonly noDocument: boolean;'));
  assert.ok(panel.includes('disabled={loading || busy || noDocument}'));
  assert.ok(panel.includes('hidden={!expanded}'));

  // The current-state line and list columns are honest: the read reports no
  // current-state field, so the catalog sentence keeps the neutral em dash.
  assert.ok(dialog.includes("t('layers.states.current_state')"));
  assert.equal(en['layers.states.current_state'], 'Current layer state: —');
  assert.ok(zh['layers.states.current_state'].includes('—'));
  assert.ok(dialog.includes('LAYER_STATE_LIST_COLUMN_KEYS.map'));
  assert.ok(dialog.includes('layerStateSpaceLabelKey(row.spaceRaw)'));
  assert.ok(dialog.includes('LAYER_STATE_EMPTY_CELL'));
  assert.equal(LAYER_STATE_EMPTY_CELL, '—');
  assert.equal(layerStateSpaceLabelKey(0), 'layers.states.space.model');
  assert.equal(layerStateSpaceLabelKey(1), 'layers.states.space.layout');
  assert.equal(layerStateSpaceLabelKey(undefined), null);
  assert.equal(LAYER_STATE_LIST_COLUMN_KEYS.length, 4);
});

test('every operation builds its real LAYERSTATE line and writes through the one funnel', async () => {
  assert.equal(LAYER_STATES_COMMAND, 'cad_layer_states');
  assert.equal(LAYERSTATE_COMMAND, 'LAYERSTATE');
  assert.equal(
    layerStateSaveCommand('Plan A', 'note one', 5),
    'LAYERSTATE SAVE "Plan A" DESCRIPTION "note one" MASK 5',
  );
  assert.equal(
    layerStateUpdateCommand('Plan A', '', 0),
    'LAYERSTATE UPDATE "Plan A" DESCRIPTION "" MASK 0',
  );
  assert.equal(
    layerStateRenameCommand('Plan A', 'Plan B'),
    'LAYERSTATE RENAME "Plan A" "Plan B"',
  );
  assert.equal(
    layerStateRestoreCommand('Plan A', LAYER_STATE_MASK_ALL),
    'LAYERSTATE RESTORE "Plan A" MASK 2047',
  );
  assert.equal(layerStateCommand('restore', 'Plan A'), 'LAYERSTATE RESTORE Plan A');
  assert.equal(layerStateCommand('delete', 'Plan A'), 'LAYERSTATE DELETE Plan A');
  assert.equal(
    layerStateExportCommand('Plan A', '/tmp/plan a.las'),
    'LAYERSTATE EXPORT "Plan A" "/tmp/plan a.las"',
  );
  assert.equal(layerStateImportCommand('/tmp/plan.las', false), 'LAYERSTATE IMPORT "/tmp/plan.las"');
  assert.equal(
    layerStateImportCommand('/tmp/plan.las', true),
    'LAYERSTATE IMPORT "/tmp/plan.las" REPLACE',
  );
  for (const bad of ['', '   ', 'A\u0001B', 'A"B']) {
    assert.equal(layerStateSaveCommand(bad, '', 0), null, `bad save name ${JSON.stringify(bad)}`);
    assert.equal(layerStateUpdateCommand(bad, '', 0), null, `bad update name ${JSON.stringify(bad)}`);
    assert.equal(layerStateRenameCommand(bad, 'B'), null, `bad rename old ${JSON.stringify(bad)}`);
    assert.equal(layerStateRenameCommand('A', bad), null, `bad rename new ${JSON.stringify(bad)}`);
  }
  for (const bad of ['', '   ', 'A\u0001B']) {
    assert.equal(layerStateCommand('delete', bad), null, `bad delete name ${JSON.stringify(bad)}`);
  }
  assert.equal(layerStateSaveCommand('A', 'bad"note', 0), null);
  assert.equal(layerStateSaveCommand('A', '', 1.5), null);
  assert.equal(layerStateRestoreCommand('A', -1), 'LAYERSTATE RESTORE "A" MASK -1');
  assert.equal(layerStateExportCommand('A', '/tmp/a.txt'), null);
  assert.equal(layerStateImportCommand('/tmp/a.las', true), 'LAYERSTATE IMPORT "/tmp/a.las" REPLACE');
  assert.equal(normalizeLayerStateDescription('  note  '), 'note');
  assert.equal(normalizeLayerStateDescription('bad\nnote'), null);

  // Mask helpers: the 11 property bits follow the model order, unknown upper
  // bits survive a toggle and are reported rather than discarded.
  const withUnknown = (LAYER_STATE_MASK_ALL | 0x800) | 0;
  assert.equal(layerStateMaskHasBit(5, 0), true);
  assert.equal(layerStateMaskHasBit(5, 1), false);
  assert.equal(layerStateMaskUnknownBits(withUnknown), 0x800);
  const toggled = toggleLayerStateMaskBit(withUnknown, 0);
  assert.equal(toggled, (withUnknown ^ 1) | 0);
  assert.equal(layerStateMaskUnknownBits(toggled), 0x800);
  assert.equal(LAYER_STATE_PROPERTY_LABEL_KEYS.length, 11);
  assert.equal(LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.length, 2);

  // Normalisation keeps the host contract and flags legacy answers that did
  // not report a mask so the dialog cannot send RESTORE ... MASK to them.
  const parsed = parseLayerStatesAnswer({
    states: [
      { name: 'Plan A', layerCount: 2, description: 'd', restoreMask: 5, spaceRaw: 1 },
      { name: 'Legacy', layerCount: 0 },
    ],
    cap: 32,
  });
  assert.equal(parsed.cap, 32);
  assert.equal(parsed.states.length, 2);
  assert.equal(parsed.states[0].name, 'Plan A');
  assert.equal(parsed.states[0].restoreMask, 5);
  assert.equal(parsed.states[0].spaceRaw, 1);
  assert.equal(layerStateRowReportsMask(parsed.states[0]), true);
  assert.equal(layerStateRowReportsMask(parsed.states[1]), false);

  const dialog = await readModule(COMPONENTS.dialog);
  for (const needle of [
    'layerStateSaveCommand(name, description, mask)',
    'layerStateUpdateCommand(name, description, mask)',
    'layerStateRenameCommand(oldName, newName)',
    'layerStateRestoreCommand(name, maskDraft)',
    'layerStateCommand(action, name)',
    'layerStateExportCommand(name, path)',
    'layerStateImportCommand(path, replace)',
    'shell.submitCommand(line)',
    'readLayerStates(invoke)',
    'liveLayerCount(invoke)',
    'pollLayerStates(invoke',
    'restoreLayerStateAndConfirm(invoke, row, maskDraft)',
    'confirmLayerStateExportStatus(status, name, path)',
    'confirmLayerStateImportStatus(status, path, replace)',
    'confirmLayerStateImport(before, latest, importedName, replace)',
    'confirmLayerStateUpdate(name, await liveLayerCount(invoke), latest, description, mask)',
    'confirmLayerStateRename(before, latest, oldName, newName)',
    'onChanged?.()',
  ]) {
    assert.ok(dialog.includes(needle), `manager wires ${needle}`);
  }
  assert.equal(dialog.includes('sendCadCommand'), false);
  assert.equal(dialog.includes('cad_command'), false);
});

test('in-flight writes lock close, Escape, backdrop and the delete confirmation', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes(
    'onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}',
  ));
  assert.equal((dialog.match(/onClick=\{requestClose\}/g) ?? []).length, 2,
    'header close and footer Close both use the busy-guarded requestClose');
  assert.equal((dialog.match(/title=\{busy \? t\('layers\.states\.busy'\) : t\('layers\.states\.close'\)\}/g) ?? []).length, 2);
  // Escape prevents the shell behind from acting, then refuses to close while
  // a write is running; it still cancels a delete confirmation first.
  const escapeAt = dialog.indexOf("if (event.key !== 'Escape'");
  assert.ok(escapeAt >= 0);
  const preventAt = dialog.indexOf('event.preventDefault();', escapeAt);
  const busyAt = dialog.indexOf('if (busy) return;', escapeAt);
  const confirmAt = dialog.indexOf('if (confirmDelete !== null)', escapeAt);
  const closeAt = dialog.indexOf('onClose();', escapeAt);
  assert.ok(preventAt > escapeAt && busyAt > preventAt && confirmAt > busyAt && closeAt > confirmAt);

  const cancelAt = dialog.indexOf('onClick={() => setConfirmDelete(null)}');
  assert.ok(cancelAt > 0);
  const cancelStart = dialog.lastIndexOf('<Button', cancelAt);
  assert.ok(dialog.slice(cancelStart, cancelAt).includes('disabled={busy}'),
    'delete-confirmation Cancel is disabled while deleting');

  const naming = await readModule(COMPONENTS.naming);
  assert.ok(naming.includes('aria-busy={busy || undefined}'));
  assert.ok(naming.includes('if (!busy) onClose();'));
  assert.ok(naming.includes('if (event.target === event.currentTarget && !busy) onClose();'));
  assert.ok(naming.includes('const canSubmit = !busy && ('));
  assert.ok(naming.includes('disabled={busy}'));
  assert.ok(naming.includes(
    "{busy ? <p className=\"layer-states__busy\" role=\"status\">{t('layers.states.busy')}</p> : null}",
  ));

  const file = await readModule(COMPONENTS.file);
  assert.ok(file.includes('aria-busy={busy || undefined}'));
  assert.ok(file.includes('if (!busy) onClose();'));
  assert.ok(file.includes('if (event.target === event.currentTarget && !busy) onClose();'));
  assert.ok(file.includes('disabled={busy || pathDraft.trim() === \'\'}'));
  assert.ok(file.includes('disabled={busy}'));
  assert.ok(file.includes(
    "{busy ? <p className=\"layer-states__busy\" role=\"status\">{t('layers.states.busy')}</p> : null}",
  ));

  const edit = await readModule(COMPONENTS.edit);
  assert.equal(edit.includes('submitCommand'), false, 'Edit Layer State is read-only');
  assert.equal(edit.includes('onChanged'), false);
});

test('Tab traps, initial focus, focus restore and IME-safe Escape are layered', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const edit = await readModule(COMPONENTS.edit);
  const naming = await readModule(COMPONENTS.naming);
  const file = await readModule(COMPONENTS.file);

  for (const [name, source] of Object.entries({ dialog, edit, naming, file })) {
    assert.ok(source.includes('const FOCUSABLE = ['), `${name}: focusable selector list`);
    for (const selector of [
      "'button:not([disabled])'",
      "'[href]'",
      "'input:not([disabled])'",
      "'select:not([disabled])'",
      "'textarea:not([disabled])'",
      "'[tabindex]:not([tabindex=\"-1\"])'",
    ]) {
      assert.ok(source.includes(selector), `${name}: focusable ${selector}`);
    }
    assert.ok(source.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'), name);
    assert.ok(source.includes('trapTabKey(event, dialogRef.current)'), `${name}: traps Tab`);
    assert.ok(source.includes('const inside = active !== null && active !== node && node.contains(active);'),
      `${name}: container focus is treated as outside for Shift+Tab`);
    assert.ok(source.includes('event.shiftKey && (!inside || active === first)'), `${name}: wraps backwards`);
    assert.ok(source.includes('!event.shiftKey && (!inside || active === last)'), `${name}: wraps forwards`);
    assert.ok(source.includes('tabIndex={-1}'), `${name}: dialog container is focusable`);
    assert.ok(source.includes('const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;'), name);
    assert.ok(source.includes('document.contains(previous)'), `${name}: restores only a live opener`);
    assert.ok(source.includes('previous.focus({ preventScroll: true })'), `${name}: focus restore`);
    assert.ok(source.includes('event.isComposing || event.keyCode === 229'), `${name}: IME guard`);
    assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"), name);
    assert.ok(source.includes('event.preventDefault();'));
    assert.ok(source.includes('event.stopPropagation();'));
    assert.ok(source.includes('role="dialog"'));
    assert.ok(source.includes('aria-modal="true"'));
  }

  // The manager starts on its dialog container, the sub-dialogs focus their
  // field, and Edit starts on the safe OK action (not an autoFocus race).
  assert.ok(dialog.includes('dialogRef.current?.focus({ preventScroll: true })'));
  assert.ok(naming.includes('nameRef.current?.focus?.()'));
  assert.ok(naming.includes('nameRef.current?.select?.()'));
  assert.ok(naming.includes('descriptionRef.current?.focus?.()'));
  assert.ok(file.includes('pathRef.current?.focus?.()'));
  assert.ok(edit.includes('(okRef.current ?? dialogRef.current)?.focus({ preventScroll: true })'));
  assert.equal(edit.includes('autoFocus'), false);

  // While a sub-dialog is open the manager stands down for Escape/Tab, is
  // hidden from the accessibility tree, and does not let Escape leak to a tool
  // behind both dialogs.
  assert.ok(dialog.includes('if (editName !== null || naming !== null || fileForm !== null) return;'));
  assert.ok(dialog.includes('aria-hidden={editName !== null || naming !== null || fileForm !== null || undefined}'));
  assert.ok(dialog.includes('ref={dialogRef}'));
  const escapeAt = dialog.indexOf("if (event.key !== 'Escape'");
  const nestedAt = dialog.indexOf('if (editName !== null || naming !== null || fileForm !== null) return;', escapeAt);
  const preventAt = dialog.indexOf('event.preventDefault();', escapeAt);
  assert.ok(nestedAt > escapeAt && nestedAt < preventAt, 'nested dialogs own Escape before the manager acts');
  assert.ok(dialog.includes('ref={dialogRef}'));
  assert.ok(edit.includes('ref={dialogRef}'));
  assert.ok(naming.includes('ref={dialogRef}'));
  assert.ok(file.includes('ref={dialogRef}'));
});

test('long state names, descriptions and rename subjects ellipsize and keep full-name titles', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const edit = await readModule(COMPONENTS.edit);
  const naming = await readModule(COMPONENTS.naming);
  assert.ok(dialog.includes('<span className="layer-states__row-name" title={row.name}>{row.name}</span>'));
  assert.ok(dialog.includes('title={row.description ?? \'\'}'));
  assert.ok(dialog.includes('title={t(\'layers.states.same_as_dwg_unavailable\')}'));
  assert.ok(edit.includes('<p className="layer-states__row-name" title={row.name}>{row.name}</p>'));
  assert.ok(naming.includes('<p className="layer-states__row-name" title={subjectName ?? undefined}>{subjectName ?? \'\'}</p>'));
  assert.ok(naming.includes('<span className="layer-states__name-label" title={subjectName ?? undefined}>'));

  const css = await readModule('components/layer-states.css');
  const rowName = declarationsFor(css, '.layer-states__row-name');
  assert.equal(rowName['min-width'], '0');
  assert.equal(rowName.overflow, 'hidden');
  assert.equal(rowName['text-overflow'], 'ellipsis');
  assert.equal(rowName['white-space'], 'nowrap');
  for (const selector of [
    '.layer-states__row-description',
    '.layer-states__row-space',
    '.layer-states__row-same',
  ]) {
    const rule = declarationsFor(css, selector);
    assert.equal(rule['min-width'], '0', selector);
    assert.equal(rule.overflow, 'hidden', selector);
    assert.equal(rule['text-overflow'], 'ellipsis', selector);
    assert.equal(rule['white-space'], 'nowrap', selector);
  }
  const label = declarationsFor(css, '.layer-states__name-label');
  assert.equal(label['min-width'], '0');
  assert.equal(label['max-width'], '100%');
  assert.equal(label.overflow, 'hidden');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');
});

test('sources use only existing catalog keys and add no CJK/product copy, extra I/O or status writes', async () => {
  const sources = {};
  for (const name of SOURCES) sources[name] = await readModule(name);
  sources['components/layer-states.css'] = await readModule('components/layer-states.css');

  for (const [name, source] of Object.entries(sources)) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(source), false, `${name}: no TODO/FIXME/XXX`);
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status command/write`);
    if (name === 'layers/layer-states.ts' || name.endsWith('command-invoke.ts')) {
      // The logical wire module folds command-invoke.ts (its split sibling);
      // the shared typed read is the one place that calls the injected invoke.
      assert.ok(code.includes('return parseLayerStatesAnswer(await invoke(LAYER_STATES_COMMAND));'));
      assert.equal((code.match(/\binvoke\s*\(/g) ?? []).length, 1, 'one typed cad_layer_states read only');
    } else {
      assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke() call`);
    }
  }

  // Only the manager reads shell.status, and only to capture the host's last
  // error sentence for write confirmation; there is no local status mirror or
  // status writer.
  const dialog = sources[COMPONENTS.dialog];
  const dialogCode = stripComments(dialog);
  assert.ok(dialogCode.includes('statusErrorRef.current = typeof shell.status?.error === \'string\''));
  assert.equal(/shell\.status\s*=/.test(dialogCode), false);
  assert.equal(/setStatus|updateStatus|writeStatus|useState[^\n]*status/i.test(dialogCode), false);
  for (const [name, source] of Object.entries(sources)) {
    if (name === COMPONENTS.dialog || name.endsWith('.css')) continue;
    assert.equal(stripComments(source).includes('shell.status'), false, `${name}: no status read`);
  }

  // Every dotted catalog key referenced by the sources exists in both shipped
  // catalogs; no new/invented key was introduced. Placeholder sets match.
  const keys = new Set();
  for (const name of SOURCES) {
    const code = stripComments(sources[name]);
    for (const match of code.matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      keys.add(match[1]);
    }
  }
  assert.ok(keys.size > 0);
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    if (key.startsWith('layers.states.')) {
      assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
    }
  }
  // The two existing cross-panel keys used for the list header/no-document
  // notice are present in both catalogs (no new key was added for them).
  for (const key of ['layers.column.name', 'concept.tags.no_document', 'tool.cancel']) {
    assert.ok(keys.has(key), `uses existing ${key}`);
    assert.equal(typeof en[key], 'string');
    assert.equal(typeof zh[key], 'string');
  }
  for (const key of [
    'layers.states.manager', 'layers.states.busy', 'layers.states.close',
    'layers.states.restore', 'layers.states.new', 'layers.states.update',
    'layers.states.edit', 'layers.states.rename', 'layers.states.delete',
    'layers.states.import', 'layers.states.export', 'layers.states.read_failed',
    'layers.states.write_failed', 'layers.states.empty', 'layers.states.current_state',
  ]) {
    assert.ok(keys.has(key), `manager references ${key}`);
  }
});

test('the stylesheet stays scoped, scrolls on narrow windows and keeps >=22px touch targets', async () => {
  const css = await readModule('components/layer-states.css');
  const dialog = await readModule(COMPONENTS.dialog);
  const edit = await readModule(COMPONENTS.edit);
  const naming = await readModule(COMPONENTS.naming);
  const file = await readModule(COMPONENTS.file);
  assert.ok(dialog.includes("import './layer-states.css'"));
  assert.ok(dialog.includes('className="layer-states__backdrop"'));
  assert.ok(edit.includes('className="layer-states layer-states--edit"'));
  assert.ok(naming.includes('className="layer-states__sub-backdrop"'));
  assert.ok(file.includes('className="layer-states__sub-backdrop"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.layer-states'), `scoped selector: ${selector}`);
  }
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in CSS');
  assert.equal(PRODUCT.test(css), false, 'no product names in CSS');
  assert.equal(css.includes('@import'), false, 'no global import');

  // Backdrop/cards are viewport-bounded; body/sub-body own scrolling; long
  // toolbars wrap instead of pushing content out of the card.
  const backdrop = declarationsFor(css, '.layer-states__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.layer-states');
  assert.equal(card.width, 'min(686px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const editCard = declarationsFor(css, '.layer-states--edit');
  assert.equal(editCard.width, 'min(980px, calc(100vw - 32px))');
  const subBackdrop = declarationsFor(css, '.layer-states__sub-backdrop');
  assert.equal(subBackdrop.position, 'fixed');
  assert.equal(subBackdrop.inset, '0');
  assert.equal(subBackdrop.padding, '16px');
  const sub = declarationsFor(css, '.layer-states__sub');
  assert.equal(sub.width, 'min(340px, calc(100vw - 32px))');
  assert.equal(sub['max-height'], 'calc(100dvh - 32px)');
  assert.equal(sub['min-width'], '0');
  assert.equal(sub['min-height'], '0');
  assert.equal(sub.overflow, 'hidden');
  const body = declarationsFor(css, '.layer-states__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  const subBody = declarationsFor(css, '.layer-states__sub-body');
  assert.equal(subBody.flex, '1 1 auto');
  assert.equal(subBody['min-width'], '0');
  assert.equal(subBody['min-height'], '0');
  assert.equal(subBody['overflow-y'], 'auto');
  assert.equal(subBody['overscroll-behavior'], 'contain');
  const foot = declarationsFor(css, '.layer-states__footer');
  assert.equal(foot['flex-wrap'], 'wrap');
  assert.equal(foot['min-width'], '0');
  const confirm = declarationsFor(css, '.layer-states__confirm');
  assert.equal(confirm['flex-wrap'], 'wrap');
  const listArea = declarationsFor(css, '.layer-states__list-area');
  assert.equal(listArea['min-width'], '0');
  assert.match(css, /grid-template-columns: minmax\(0, 1fr\) minmax\(150px, 188px\)/);
  assert.match(css, /@media \(max-width: 640px\) \{[\s\S]*\.layer-states__main,[\s\S]*\.layer-states__list-row \{[\s\S]*grid-template-columns: minmax\(0, 1fr\);/);

  // Touch targets: the shared xs/icon-xs primitives are raised inside both
  // the manager and its sub-dialogs; rows, checkbox rows, inputs and the
  // collapse round button stay >=22px.
  const touch = [
    ['.layer-states .ui-button', 'min-height'],
    ['.layer-states__sub .ui-button', 'min-height'],
    ['.layer-states .ui-icon-button', 'min-width'],
    ['.layer-states .ui-icon-button', 'min-height'],
    ['.layer-states__sub .ui-icon-button', 'min-width'],
    ['.layer-states__sub .ui-icon-button', 'min-height'],
    ['.layer-states__row', 'min-height'],
    ['.layer-states__check', 'min-height'],
    ['.layer-states__name', 'height'],
    ['.layer-states__footer .ui-button.layer-states__collapse', 'width'],
    ['.layer-states__footer .ui-button.layer-states__collapse', 'height'],
  ];
  for (const [selector, prop] of touch) {
    const value = px(declarationsFor(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
});
