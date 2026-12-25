// The mechanical manager chrome: the design-tree tools collapse by default,
// and the manager strip shows the four primary managers plus a More menu for
// the secondary ones. These tests read the shipped source and catalogs; they
// do not render React or touch a host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const TOOLBARS = 'domains/mechanical/MechanicalTreeToolbars.tsx';
const TRAY = 'domains/ui/DomainTray.tsx';
const CSS = 'domains/mechanical/mechanical-manager.css';

const PRIMARY = [
  'mechanical.tree',
  'mechanical.properties',
  'mechanical.configurations',
  'mechanical.display',
];
const SECONDARY = ['mechanical.mates', '__drawing'];

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function placeholders(text) {
  return [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

function managerLine(source, id) {
  const line = source.split('\n').find(text => text.includes(`id: '${id}'`));
  assert.ok(line, `${id} is still registered`);
  return line;
}

test('the numeric feature tools default to collapsed and a row edit opens the PropertyManager', async () => {
  const tree = await readModule(TREE);

  assert.match(tree, /const \[toolsOpen, setToolsOpen\] = useState\(false\);/);
  assert.match(tree, /<details\s+className="sw-tree__tools"\s+open=\{toolsOpen\}\s+onToggle=/);
  assert.match(tree, /<summary className="sw-tree__tools-summary">\{t\('mechanical\.tree\.tools'\)\}<\/summary>/);
  assert.doesNotMatch(
    tree,
    /<details[^>]*\sopen(?!\s*=)/,
    'the tools section is never forced open on mount',
  );
  assert.match(
    tree,
    /import \{ beginFeatureEdit \} from '\.\/feature-edit-store\.ts';/,
    'the row edit goes through the shared feature-edit store',
  );

  const load = tree.slice(
    tree.indexOf('const loadFeatureIntoEdit'),
    tree.indexOf('const runFeatureMenu'),
  );
  assert.ok(load.length > 0, 'the feature edit loader is still present');
  assert.match(load, /if \(documentLabel === null\) return;/);
  assert.match(load, /const labelKey = featureOperationKey\(row\.token\);/);
  assert.match(load, /beginFeatureEdit\(\{/);
  for (const field of [
    'document: documentLabel,',
    'order,',
    'value: row.value,',
    'label: labelKey === null ? row.token : t(labelKey),',
  ]) {
    assert.ok(load.includes(field), `the row edit passes ${field}`);
  }
  assert.doesNotMatch(load, /setToolsOpen\(true\)/, 'a row edit no longer expands the numeric strip');
  assert.doesNotMatch(load, /setEditOrder\(|setEditValue\(/, 'a row edit no longer prefills the numeric strip');
  assert.doesNotMatch(load, /editOrderRef|window\.setTimeout/, 'the PropertyManager owns the edit focus');

  assert.match(tree, /onDoubleClick=\{\(\) => loadFeatureIntoEdit\(row\)\}/);
  assert.match(
    tree,
    /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{\s*loadFeatureIntoEdit\(target\.row\);/,
    'the right-click Edit feature item begins the same edit',
  );

  const detailsStart = tree.indexOf('<details');
  const detailsEnd = tree.indexOf('</details>', detailsStart);
  assert.ok(detailsStart > 0 && detailsEnd > detailsStart, 'the tools live inside a details element');
  const details = tree.slice(detailsStart, detailsEnd);
  assert.ok(details.includes('<MechanicalTreeToolbars'), 'the existing toolbar component is rendered');
  for (const prop of [
    'onEditError={setEditError}',
    'onChanged={() => setNonce(current => current + 1)}',
    'editOrder={editOrder}',
    'editValue={editValue}',
    'onEditOrder={setEditOrder}',
    'onEditValue={setEditValue}',
    'editOrderRef={editOrderRef}',
  ]) {
    assert.ok(details.includes(prop), `${prop} is still wired`);
  }
});

test('all seven numeric feature and weldment strips remain complete', async () => {
  const toolbars = await readModule(TOOLBARS);

  assert.equal(
    (toolbars.match(/className="sw-tree__edit"/g) ?? []).length,
    7,
    'seven edit strips are still rendered',
  );
  assert.equal(
    (toolbars.match(/invoke\('cad_command'/g) ?? []).length,
    11,
    'every strip still dispatches through the same command funnel',
  );
  for (const builder of [
    'featureEditCommand',
    'featureSuppressCommand',
    'featureRollbackCommand',
    'featureRollforwardCommand',
    'structuralMemberCommand',
    'structuralMemberProfileCommand',
    'endCapCommand',
    'gussetCommand',
    'weldBeadCommand',
    'endTrimCommand',
    'weldSymbolCommand',
  ]) {
    assert.ok(toolbars.includes(builder), `${builder} is still imported and used`);
  }
});

test('the manager strip keeps four primary tabs and puts secondary managers in More', async () => {
  const tray = await readModule(TRAY);
  const tabs = MECHANICAL_MANAGER_TABS;

  assert.deepEqual(tabs.map(tab => tab.id), PRIMARY, 'the four primary managers keep strip order');
  assert.deepEqual(
    tabs.map(tab => tab.labelKey),
    [
      'mechanical.manager.feature',
      'mechanical.manager.property',
      'mechanical.manager.configuration',
      'mechanical.manager.display',
    ],
    'the tabs reuse the existing manager labels',
  );
  assert.deepEqual(
    tabs.map(tab => tab.icon),
    ['view', 'properties', 'layers', 'palette'],
    'the tabs keep the view/properties/layers/palette glyphs',
  );
  assert.equal(
    tabs.some(tab => /dimxpert/i.test(tab.id) || /dimxpert/i.test(tab.labelKey)),
    false,
    'no DimXpertManager row is fabricated',
  );
  assert.equal(
    tabs.some(tab => tab.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone',
  );
  assert.match(
    tray,
    /import\s*\{[\s\S]*?\bvisibleManagerTabs\b[\s\S]*?\}\s*from '\.\.\/mechanical\/manager-tabs\.ts';/,
    'the tray renders the primary managers from the shared tab data',
  );
  assert.match(
    tray,
    /const primaryManagers = visibleManagerTabs\(hiddenManagerTabs\)\.map\(tab => \(\{/,
    'the primary strip is filtered by the session visibility store',
  );
  assert.match(tray, /const secondaryManagers = \[/, 'secondary managers stay tray-local');
  for (const id of SECONDARY) {
    assert.match(managerLine(tray, id), /group: 'secondary' as const/, `${id} is a secondary manager`);
  }
  for (const id of SECONDARY) {
    assert.ok(tray.includes(`id: '${id}'`), `${id} is still reachable`);
  }

  assert.match(tray, /if \(entry\.id === '__drawing'\) return drawingPanels\.length > 0;/);
  assert.match(tray, /\{secondaryManagers\.length > 0 \? \(/, 'More only renders when a secondary manager exists');
  assert.match(tray, /<Icon name="more" size=\{14\} \/>/);
  assert.match(tray, /aria-haspopup="menu"/);
  assert.match(tray, /aria-expanded=\{moreOpen\}/);
  assert.match(
    tray,
    /onClick=\{\(\) => \{\s*setTabMenu\(null\);\s*setMoreOpen\(open => !open\);\s*\}\}/,
    'opening More closes the manager-tab shortcut menu',
  );

  assert.match(
    tray,
    /role="menuitemradio"[\s\S]{0,500}setMechanicalManager\(entry\.id\);\s*setMoreOpen\(false\);/,
    'picking a secondary manager switches to it and closes the menu',
  );
  assert.match(
    tray,
    /useSyncExternalStore\(\s*subscribeMechanicalManager,\s*\(\) => mechanicalManagerSnapshot\(\)\.active,/,
    'the manager selection is read from the shared chrome-local store',
  );
  assert.doesNotMatch(tray, /setManager\(/, 'no local manager setter remains');
  assert.doesNotMatch(tray, /useState\('mechanical\.tree'\)/, 'the manager selection is no longer local state');
  assert.match(tray, /if \(event\.key !== 'Escape'\) return;\s*setMoreOpen\(false\);/, 'Escape closes the menu');
  assert.match(tray, /!moreRef\.current\.contains\(event\.target as Node\)/, 'an outside pointer closes the menu');
  assert.match(
    tray,
    /aria-selected\s+className="sw-tray__tab sw-tray__tab--secondary is-active"/,
    'an active secondary manager shows its own active tab',
  );

  assert.match(tray, /role="tablist"/);
  assert.match(tray, /role="tab"/);
  assert.match(tray, /role="tabpanel"/);
  assert.match(tray, /aria-selected=\{entry\.id === activeId\}/);
  assert.doesNotMatch(tray, /invoke\(|cad_command|@tauri-apps/, 'the manager chrome adds no host command');
  assert.doesNotMatch(
    tray,
    /localStorage|sessionStorage|indexedDB|yacr\.mechanical\.managerPaneTabs/,
    'persistence is owned by the visibility store, not the tray chrome',
  );
});

test('both catalogs carry the new manager-chrome keys with neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of ['mechanical.tree.tools', 'mechanical.manager.more']) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
      assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
    }
  }
});

test('the manager chrome stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  for (const className of [
    '.sw-tree__tools',
    '.sw-tree__tools-summary',
    '.sw-tree__tools-body',
    '.sw-tray__more-toggle',
    '.sw-tray__more-menu',
    '.sw-tray__more-item',
    '.sw-tray__tab--secondary',
  ]) {
    assert.ok(stripped.includes(className), `${className} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched manager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['MechanicalTreeToolbars.tsx', await readModule(TOOLBARS)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['mechanical-manager.css', await readModule(CSS)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
