// Selection context toolbar: the compact action row beside the mechanical
// selection breadcrumbs. The pure row data and the admission helper are
// imported and executed; the component, its breadcrumb mount point and the
// shared stylesheet are read as text, like the breadcrumb contract test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  SELECTION_CONTEXT_TOOLBAR_ENTRIES,
  selectionContextToolbarEnabled,
} from '../src/domains/mechanical/selection-context-toolbar.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

setCommandCatalog(HOST_NAMES);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');
const tEn = createTranslator({ en, 'zh-CN': zh }, 'en');

const BREADCRUMBS = 'domains/mechanical/SelectionBreadcrumbs.tsx';
const TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';
const MODEL = 'domains/mechanical/selection-context-toolbar.ts';
const STYLES = 'domains/mechanical/selection-breadcrumbs.css';

const DOC_WITHOUT_SELECTION = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};
const DOC_WITH_ONE_SELECTED = {
  ...DOC_WITHOUT_SELECTION,
  selection: { count: 1 },
};
const NO_DOCUMENT = {
  ...DOC_WITHOUT_SELECTION,
  documentLabel: null,
  selection: null,
};

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    rules.push({ selector, body: chunk.slice(open + 1) });
  }
  return rules;
}

test('the seven rows keep the reference order and each names one real dispatch token', () => {
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.id),
    [
      'mechanical.selection_toolbar.appearance',
      'mechanical.selection_toolbar.hide',
      'mechanical.selection_toolbar.zoom',
      'mechanical.selection_toolbar.properties',
      'mechanical.selection_toolbar.delete',
      'mechanical.selection_toolbar.isolate',
      'mechanical.selection_toolbar.unisolate',
    ],
  );
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.icon),
    ['palette', 'eyeOff', 'fit', 'properties', 'erase', 'layers', 'layers'],
  );
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.labelKey),
    [
      'mechanical.item.appearance',
      'draw.kind.hideobjects',
      'toolbar.zoom_object',
      'properties.panel',
      'draw.kind.erase',
      'draw.kind.isolateobjects',
      'draw.kind.unisolateobjects',
    ],
  );
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.command ?? null),
    ['MATERIALS', 'HIDEOBJECTS', 'ZOOM OBJECT', null, 'ERASE', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS'],
  );
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.action ?? null),
    [null, null, null, SHELL_ACTIONS.properties, null, null, null],
  );
  assert.equal(SHELL_ACTIONS.properties, 'properties');
  assert.equal(
    new Set(SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => entry.id)).size,
    7,
    'the row ids are unique',
  );
  for (const [index, entry] of SELECTION_CONTEXT_TOOLBAR_ENTRIES.entries()) {
    const tokens = [entry.command ?? null, entry.action ?? null].filter(value => value !== null);
    assert.equal(tokens.length, 1, `${entry.id} must carry exactly one dispatch token`);
    assert.ok(entry.labelKey.length > 0);
    assert.ok(entry.icon.length > 0);
    // Every label resolves through the shared translator in both locales.
    for (const t of [tZh, tEn]) {
      assert.ok(t(entry.labelKey).length > 0);
      assert.notEqual(t(entry.labelKey), entry.labelKey, `${entry.id} label resolves`);
    }
    assert.ok(index >= 0);
  }
  // The reference five rows stay ahead of the two visibility rows in their
  // original relative order; the row context menu reads the leading four.
  assert.deepEqual(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.slice(0, 4).map(entry => entry.id),
    [
      'mechanical.selection_toolbar.appearance',
      'mechanical.selection_toolbar.hide',
      'mechanical.selection_toolbar.zoom',
      'mechanical.selection_toolbar.properties',
    ],
  );
});

test('the command rows are existing commands, not a new vocabulary', () => {
  const catalogIds = new Set(COMMAND_CATALOG.map(command => command.id));
  assert.ok(catalogIds.has('MATERIALS'), 'MATERIALS is a catalog command');
  assert.ok(catalogIds.has('HIDEOBJECTS'), 'HIDEOBJECTS is a catalog command');
  assert.ok(catalogIds.has('ERASE'), 'ERASE is a catalog command');
  assert.ok(catalogIds.has('ISOLATEOBJECTS'), 'ISOLATEOBJECTS is a catalog command');
  assert.ok(catalogIds.has('UNISOLATEOBJECTS'), 'UNISOLATEOBJECTS is a catalog command');
  // `ZOOM OBJECT` is the real argument form of the existing `ZOOM` selector.
  const zoom = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(entry => entry.command === 'ZOOM OBJECT');
  assert.ok(zoom, 'the row uses the real ZOOM OBJECT token');
  const [base, argument] = zoom.command.split(' ');
  assert.equal(base, 'ZOOM');
  assert.equal(argument, 'OBJECT');
  assert.ok(ARGUMENT_COMMANDS.ZOOM, 'ZOOM stays the existing argument selector');
  assert.equal(ARGUMENT_COMMANDS.ZOOM.parse('OBJECT'), true);
  // The properties row is the chrome action, never a router command.
  const properties = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.properties',
  );
  assert.ok(properties, 'the properties row exists');
  assert.equal(properties.command, undefined, 'properties must not send a CAD command');
  assert.equal(properties.action, SHELL_ACTIONS.properties);
  assert.ok(Object.values(SHELL_ACTIONS).includes(properties.action));
  // The delete row reuses the existing ERASE vocabulary, never an action.
  const erase = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.delete',
  );
  assert.ok(erase, 'the delete row exists');
  assert.equal(erase.command, 'ERASE');
  assert.equal(erase.action, undefined, 'delete must not dispatch a chrome action');
  const eraseCommand = COMMAND_CATALOG.find(command => command.id === 'ERASE');
  assert.ok(eraseCommand, 'the existing ERASE catalog entry exists');
  assert.equal(erase.icon, eraseCommand.icon, 'the delete row reuses the ERASE icon');
  assert.equal(erase.labelKey, eraseCommand.labelKey, 'the delete row reuses the ERASE label');
  assert.equal(eraseCommand.labelKey, 'draw.kind.erase');
  // The two isolation rows reuse the existing session-visibility commands,
  // labels and icons; neither sends a chrome action.
  for (const [rowId, command] of [
    ['mechanical.selection_toolbar.isolate', 'ISOLATEOBJECTS'],
    ['mechanical.selection_toolbar.unisolate', 'UNISOLATEOBJECTS'],
  ]) {
    const row = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(entry => entry.id === rowId);
    assert.ok(row, `${rowId} exists`);
    assert.equal(row.command, command, `${rowId} uses the existing ${command} command`);
    assert.equal(row.action, undefined, `${rowId} must not dispatch a chrome action`);
    const commandEntry = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(commandEntry, `the existing ${command} catalog entry exists`);
    assert.equal(row.icon, commandEntry.icon, `${rowId} reuses the ${command} icon`);
    assert.equal(row.labelKey, commandEntry.labelKey, `${rowId} reuses the ${command} label`);
  }
  const isolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.isolate',
  );
  assert.ok(isolate, 'the isolate row exists');
  assert.equal(isolate.icon, 'layers');
  assert.equal(isolate.labelKey, 'draw.kind.isolateobjects');
  const unisolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.unisolate',
  );
  assert.ok(unisolate, 'the unisolate row exists');
  assert.equal(unisolate.icon, 'layers');
  assert.equal(unisolate.labelKey, 'draw.kind.unisolateobjects');
});

test('the delete row runs the existing ERASE command through the shared runCommand path', async () => {
  const entry = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    row => row.id === 'mechanical.selection_toolbar.delete',
  );
  assert.ok(entry, 'the delete row exists');
  assert.equal(entry.command, 'ERASE');
  assert.equal(entry.action, undefined, 'delete must not route through a chrome action');
  // The component has one shared command dispatch branch. Delete is not
  // special-cased, and nothing clears the selection before or after the click.
  const component = await readModule(TOOLBAR);
  assert.ok(component.includes('if (entry.command !== undefined) shell.runCommand(entry.command);'));
  assert.ok(component.includes('else if (entry.action !== undefined) shell.runAction(entry.action);'));
  assert.ok(!component.includes('ERASE'), 'the delete token stays in the model, not the view');
  assert.doesNotMatch(component, /delete/i, 'the component adds no bespoke delete handler');
  assert.doesNotMatch(
    component,
    /\b(setSelection|clearSelection|removeSelection|removeEntity|setDeleted|deletedIds)\b/,
  );
});

test('enabled follows canCommand for commands and palette availability for the action', () => {
  const calls = [];
  const shell = {
    canCommand(command) {
      calls.push(command);
      return command === 'HIDEOBJECTS';
    },
    palettesAvailable: true,
  };
  const enabled = Object.fromEntries(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.map(entry => [
      entry.id,
      selectionContextToolbarEnabled(entry, shell),
    ]),
  );
  assert.deepEqual(calls, [
    'MATERIALS',
    'HIDEOBJECTS',
    'ZOOM OBJECT',
    'ERASE',
    'ISOLATEOBJECTS',
    'UNISOLATEOBJECTS',
  ]);
  assert.equal(enabled['mechanical.selection_toolbar.appearance'], false);
  assert.equal(enabled['mechanical.selection_toolbar.hide'], true);
  assert.equal(enabled['mechanical.selection_toolbar.zoom'], false);
  assert.equal(enabled['mechanical.selection_toolbar.properties'], true);
  assert.equal(enabled['mechanical.selection_toolbar.delete'], false);
  assert.equal(enabled['mechanical.selection_toolbar.isolate'], false);
  assert.equal(enabled['mechanical.selection_toolbar.unisolate'], false);

  // The action never reaches canCommand; a carrier without palettes disables it.
  const propertyCalls = [];
  const properties = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.properties',
  );
  assert.equal(
    selectionContextToolbarEnabled(properties, {
      canCommand(command) {
        propertyCalls.push(command);
        return true;
      },
      palettesAvailable: false,
    }),
    false,
  );
  assert.deepEqual(propertyCalls, []);

  // Delete is a command row: only canCommand('ERASE') decides it.
  const erase = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.delete',
  );
  assert.ok(erase, 'the delete row exists');
  const eraseCalls = [];
  assert.equal(
    selectionContextToolbarEnabled(erase, {
      canCommand(command) {
        eraseCalls.push(command);
        return command === 'ERASE';
      },
      palettesAvailable: false,
    }),
    true,
    'an admitting ERASE enables delete even without palettes',
  );
  assert.deepEqual(eraseCalls, ['ERASE']);
  assert.equal(
    selectionContextToolbarEnabled(erase, {
      canCommand: () => false,
      palettesAvailable: true,
    }),
    false,
    'a refusing ERASE disables delete even when palettes are available',
  );

  // An all-refusing shell disables every command row and keeps the action off.
  for (const entry of SELECTION_CONTEXT_TOOLBAR_ENTRIES) {
    assert.equal(
      selectionContextToolbarEnabled(entry, {
        canCommand: () => false,
        palettesAvailable: false,
      }),
      false,
      `${entry.id} is disabled by its real admission`,
    );
  }
  // An action-only row cannot be enabled by a permissive canCommand alone.
  assert.equal(
    selectionContextToolbarEnabled(properties, {
      canCommand: () => true,
      palettesAvailable: false,
    }),
    false,
  );
});

test('isolate and unisolate follow the real canCommand selection admission', () => {
  const isolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.isolate',
  );
  const unisolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.unisolate',
  );
  assert.ok(isolate, 'the isolate row exists');
  assert.ok(unisolate, 'the unisolate row exists');
  // The rows use the shared base commands and add no new host vocabulary.
  assert.ok(HOST_NAMES.includes('ISOLATEOBJECTS'));
  assert.ok(HOST_NAMES.includes('UNISOLATEOBJECTS'));
  assert.deepEqual(
    admitCommandText('ISOLATEOBJECTS', { status: DOC_WITH_ONE_SELECTED, domain: 'mechanical' }),
    { kind: 'admitted', command: 'ISOLATEOBJECTS', reasonKey: null },
  );
  assert.deepEqual(
    admitCommandText('ISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }),
    {
      kind: 'unavailable',
      command: 'ISOLATEOBJECTS',
      reasonKey: 'draw.kind.isolateobjects.hint',
    },
  );
  assert.deepEqual(
    admitCommandText('UNISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }),
    { kind: 'admitted', command: 'UNISOLATEOBJECTS', reasonKey: null },
  );
  assert.deepEqual(
    admitCommandText('UNISOLATEOBJECTS', { status: DOC_WITH_ONE_SELECTED, domain: 'mechanical' }),
    { kind: 'admitted', command: 'UNISOLATEOBJECTS', reasonKey: null },
  );
  for (const command of ['ISOLATEOBJECTS', 'UNISOLATEOBJECTS']) {
    assert.notEqual(
      admitCommandText(command, { status: NO_DOCUMENT, domain: 'mechanical' }).kind,
      'admitted',
      `${command} needs an open drawing`,
    );
  }

  function realShell(status) {
    return {
      canCommand(command) {
        return admitCommandText(command, { status, domain: 'mechanical' }).kind === 'admitted';
      },
      palettesAvailable: false,
    };
  }
  // With one selected object, isolate is admitted; unisolate never reads it.
  const selected = realShell(DOC_WITH_ONE_SELECTED);
  assert.equal(selectionContextToolbarEnabled(isolate, selected), true);
  assert.equal(selectionContextToolbarEnabled(unisolate, selected), true);
  // With no selection isolate disables through the existing hint; unisolate
  // stays enabled and is not silently dropped from the row.
  const empty = realShell(DOC_WITHOUT_SELECTION);
  assert.equal(selectionContextToolbarEnabled(isolate, empty), false);
  assert.equal(selectionContextToolbarEnabled(unisolate, empty), true);
  // No drawing disables both; a permissive canCommand is not involved.
  const noDocument = realShell(NO_DOCUMENT);
  assert.equal(selectionContextToolbarEnabled(isolate, noDocument), false);
  assert.equal(selectionContextToolbarEnabled(unisolate, noDocument), false);
  // The disabled row stays in the model: admission never filters entries.
  assert.equal(
    SELECTION_CONTEXT_TOOLBAR_ENTRIES.filter(
      entry =>
        entry.id === 'mechanical.selection_toolbar.isolate' ||
        entry.id === 'mechanical.selection_toolbar.unisolate',
    ).length,
    2,
  );
});

test('the component renders only when active and dispatches through the shared shell', async () => {
  const component = await readModule(TOOLBAR);
  assert.ok(component.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(component.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(
    component.includes(
      'SELECTION_CONTEXT_TOOLBAR_ENTRIES,\n  selectionContextToolbarEnabled,',
    ),
  );
  // Visibility is the breadcrumb gate passed in by the parent; no second state.
  const earlyReturn = component.indexOf('if (!active) return null;');
  assert.ok(earlyReturn > 0, 'inactive renders nothing');
  assert.ok(component.indexOf('useI18n()') < earlyReturn);
  assert.ok(component.indexOf('useShell()') < earlyReturn);
  // Toolbar semantics, one label key for title and aria-label.
  assert.ok(component.includes('role="toolbar"'));
  assert.ok(component.includes('aria-orientation="horizontal"'));
  assert.ok(component.includes("aria-label={t('mechanical.selection_toolbar.label')}"));
  assert.ok(component.includes('const label = t(entry.labelKey);'));
  assert.ok(component.includes('title={label}'));
  assert.ok(component.includes('aria-label={label}'));
  assert.ok(component.includes('disabled={!enabled}'));
  assert.ok(component.includes('<Icon name={entry.icon} size={16} />'));
  assert.ok(component.includes('selectionContextToolbarEnabled(entry, shell)'));
  // The Quick Configurations control is a separate child mounted after the
  // seven model rows: the row keeps its own state-free dispatch contract.
  assert.ok(
    component.includes(
      "import { SelectionQuickConfigurations } from './SelectionQuickConfigurations.tsx';",
    ),
  );
  assert.equal(component.split('<SelectionQuickConfigurations').length - 1, 1);
  assert.ok(
    component.indexOf('<SelectionQuickConfigurations') > component.indexOf('SELECTION_CONTEXT_TOOLBAR_ENTRIES.map'),
    'the new control follows the seven entries',
  );
  assert.ok(
    component.includes("import { SelectionQuickMates } from './SelectionQuickMates.tsx';"),
  );
  assert.equal(component.split('<SelectionQuickMates').length - 1, 1);
  assert.ok(
    component.indexOf('<SelectionQuickMates') > component.indexOf('<SelectionQuickConfigurations'),
    'the quick mates control follows the quick configurations control',
  );
  // Real commands/actions, not a local execution flag.
  assert.ok(component.includes('if (entry.command !== undefined) shell.runCommand(entry.command);'));
  assert.ok(component.includes('else if (entry.action !== undefined) shell.runAction(entry.action);'));
  assert.ok(component.includes('onClick={() => {'));
  // The delete row is model-driven: no ERASE/delete branch and no local
  // selection clearing or optimistic "deleted" state after dispatch.
  assert.ok(!component.includes('ERASE'));
  assert.doesNotMatch(component, /delete/i);
  assert.doesNotMatch(
    component,
    /\b(setSelection|clearSelection|removeSelection|removeEntity|setDeleted|deletedIds)\b/,
  );
  // No popup, no state, no IPC, no storage, no CJK literal.
  assert.doesNotMatch(component, /\b(useState|useEffect|useRef|createPortal|ContextMenu)\b/);
  assert.doesNotMatch(component, /\binvoke\b|localStorage|sessionStorage|indexedDB|fetch\(|XMLHttpRequest/);
  assert.doesNotMatch(component, /'cad_[a-z_]+'/);
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  assert.ok(!component.includes('tabIndex={-1}'));
  assert.ok(!component.includes('autoFocus'));
  assert.ok(!component.includes('onPointerDown'));
  // The component's labels are exactly the catalog keys it reads directly.
  const keys = [...component.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]).sort();
  assert.deepEqual(keys, ['mechanical.selection_toolbar.label']);
});

test('the toolbar mounts inside the breadcrumbs nav so D placement moves both', async () => {
  const breadcrumbs = await readModule(BREADCRUMBS);
  assert.ok(
    breadcrumbs.includes(
      "import { SelectionContextToolbar } from './SelectionContextToolbar.tsx';",
    ),
  );
  const navOpen = breadcrumbs.indexOf('<nav');
  const olClose = breadcrumbs.indexOf('</ol>');
  const mount = breadcrumbs.indexOf('<SelectionContextToolbar active={active} />');
  const navClose = breadcrumbs.indexOf('</nav>');
  assert.ok(navOpen > 0 && olClose > navOpen, 'the trail stays inside the nav');
  assert.ok(mount > olClose, 'the toolbar follows the trail');
  assert.ok(navClose > mount, 'the toolbar lives inside the same nav');
  assert.match(
    breadcrumbs,
    /<nav\s+ref=\{placement\.ref\}\s+style=\{placement\.style\}\s+className="sw-breadcrumbs"/,
    'the shared root still owns the D-key placement ref and style',
  );
  const mountCount = breadcrumbs.split('<SelectionContextToolbar').length - 1;
  assert.equal(mountCount, 1, 'one mount point inside the breadcrumbs');
  // The parent gate is untouched: the same keys and selection seam remain.
  const parentKeys = [...new Set(
    [...breadcrumbs.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(parentKeys, ['mechanical.breadcrumbs.label', 'mechanical.tree.select_failed']);
  assert.deepEqual(breadcrumbs.match(/'cad_[a-z_]+'/g), ["'cad_select_entities'"]);
  assert.ok(breadcrumbs.includes('let live = true'));
  assert.ok(breadcrumbs.includes('loaded.key === requestKey'));
  assert.ok(breadcrumbs.includes("invoke('cad_select_entities', { entityIds: [selectId] })"));
  assert.ok(breadcrumbs.includes('if (!active || trail === null) return null;'));
  // No second mount outside the breadcrumbs in the workspace.
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(!workspace.includes('SelectionContextToolbar'));
});

test('the toolbar adds no command, IPC, storage or execution state', async () => {
  for (const name of [MODEL, TOOLBAR]) {
    const raw = await readModule(name);
    const source = raw.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
    for (const banned of [
      '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'invoke(',
    ]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
    assert.doesNotMatch(source, /'cad_[a-z_]+'/);
  }
  const model = await readModule(MODEL);
  assert.deepEqual(
    [...model.matchAll(/command:\s*'([^']+)'/g)].map(match => match[1]).sort(),
    ['ERASE', 'HIDEOBJECTS', 'ISOLATEOBJECTS', 'MATERIALS', 'UNISOLATEOBJECTS', 'ZOOM OBJECT'],
    'the model names only the six existing commands',
  );
  assert.ok(model.includes("command: 'ERASE'"), 'delete names the existing ERASE command');
  assert.ok(model.includes("command: 'ISOLATEOBJECTS'"), 'isolate names the existing command');
  assert.ok(model.includes("command: 'UNISOLATEOBJECTS'"), 'unisolate names the existing command');
  assert.ok(model.includes('action: SHELL_ACTIONS.properties'));
  assert.ok(!model.includes("action: 'properties'"), 'the action comes from the shared table');
  assert.ok(!model.includes('quick_configuration'), 'the seven-row model keeps no quick configuration row');
  // Pure data/helper: no React, DOM or global access.
  const cleanModel = model.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(cleanModel, /\b(window|document|localStorage|sessionStorage|indexedDB)\b/);
  assert.doesNotMatch(cleanModel, /\b(React|useState|useEffect)\b/);
  assert.doesNotMatch(cleanModel, /\b(setSelection|clearSelection|removeEntity|setDeleted)\b/);
});

test('the stylesheet scopes the toolbar, keeps it compact and passes presses through', async () => {
  const css = await readModule(STYLES);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = scopedRules(css);
  assert.ok(rules.length >= 14);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
      assert.ok(part.includes('.sw-breadcrumbs'), `not a breadcrumb selector: ${part.trim()}`);
    }
  }
  const toolbar = rules.find(
    rule => rule.selector === ':root[data-domain="mechanical"] .sw-breadcrumbs__toolbar',
  );
  assert.ok(toolbar, 'the toolbar container rule exists');
  assert.match(toolbar.body, /display:\s*inline-flex/);
  assert.match(toolbar.body, /flex:\s*none/);
  assert.match(toolbar.body, /pointer-events:\s*none/);
  assert.match(toolbar.body, /gap:\s*1px/);
  const tool = rules.find(
    rule => rule.selector === ':root[data-domain="mechanical"] .sw-breadcrumbs__tool',
  );
  assert.ok(tool, 'the toolbar button rule exists');
  const width = Number(/width:\s*(\d+)px/.exec(tool.body)?.[1]);
  const height = Number(/height:\s*(\d+)px/.exec(tool.body)?.[1]);
  assert.ok(width >= 24 && width <= 28, `button width ${width}px stays compact`);
  assert.ok(height >= 24 && height <= 28, `button height ${height}px stays compact`);
  assert.match(tool.body, /pointer-events:\s*auto/);
  assert.ok(tool.body.includes('pointer-events: auto;'), 'only the buttons take input');
  assert.ok(clean.includes('.sw-breadcrumbs__tool:hover:not(:disabled)'));
  assert.ok(clean.includes('.sw-breadcrumbs__tool:focus-visible'));
  assert.ok(clean.includes('.sw-breadcrumbs__tool:disabled'));
  assert.ok(clean.includes('[data-layout="mobile"]'));
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the aria label is bilingual and the delete row reuses the existing ERASE key', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const key = 'mechanical.selection_toolbar.label';
  assert.equal(typeof zh[key], 'string');
  assert.equal(typeof en[key], 'string');
  assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0);
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.selection_toolbar.')).sort(),
      [key],
      'the toolbar adds only its own aria label key',
    );
  }
  for (const entry of SELECTION_CONTEXT_TOOLBAR_ENTRIES) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[entry.labelKey], 'string', `${entry.id} label key exists`);
      assert.ok(catalog[entry.labelKey].trim().length > 0);
    }
  }
  // This round introduces no key: delete reuses the established ERASE label.
  const erase = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.delete',
  );
  assert.ok(erase, 'the delete row exists');
  assert.equal(erase.labelKey, 'draw.kind.erase');
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['draw.kind.erase'], 'string');
    assert.ok(catalog['draw.kind.erase'].trim().length > 0);
  }
  // The isolation rows reuse the established `draw.kind.*` labels; no new
  // selection-toolbar string was introduced.
  const isolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.isolate',
  );
  assert.ok(isolate, 'the isolate row exists');
  assert.equal(isolate.labelKey, 'draw.kind.isolateobjects');
  const unisolate = SELECTION_CONTEXT_TOOLBAR_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.unisolate',
  );
  assert.ok(unisolate, 'the unisolate row exists');
  assert.equal(unisolate.labelKey, 'draw.kind.unisolateobjects');
  for (const catalog of [zh, en]) {
    for (const key of ['draw.kind.isolateobjects', 'draw.kind.unisolateobjects']) {
      assert.equal(typeof catalog[key], 'string', `missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${key} is not empty`);
    }
  }
  // The breadcrumb key family is unchanged.
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.breadcrumbs.')).sort(),
      ['mechanical.breadcrumbs.label'],
    );
  }
});

test('the new files stay within the code-file size gate', async () => {
  for (const name of [
    MODEL,
    TOOLBAR,
    BREADCRUMBS,
    STYLES,
    'domains/mechanical/SelectionQuickConfigurations.tsx',
    'domains/mechanical/selection-quick-configurations.ts',
    'domains/mechanical/mechanical-selection-quick-configurations.css',
    'domains/mechanical/SelectionQuickMates.tsx',
    'domains/mechanical/selection-quick-mates.ts',
    'domains/mechanical/mechanical-selection-quick-mates.css',
  ]) {
    const source = await readModule(name);
    assert.ok(physicalLines(source) <= 1000, `${name} exceeds 1000 lines`);
  }
});
