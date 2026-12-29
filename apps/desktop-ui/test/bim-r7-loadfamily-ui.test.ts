// Round-7 BIM load-family front-end wiring: the two Library ribbon rows open
// the load-family tray panel instead of staying pending, the panel builds and
// dispatches LOADFAMILY/LOADFAMILYTYPE, and the fixture/i18n mirrors follow.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  loadFamilyCommand,
  loadFamilyTypeCommand,
} from '../src/domains/bim/load-family-model.ts';

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

const ROWS = [
  { id: 'bim.load_family', labelKey: 'bim.item.load_family', icon: 'bimLoadFamily', large: true },
  { id: 'bim.load_family_type', labelKey: 'bim.item.load_family_type', icon: 'bimLoadFamilyType', large: undefined },
];

test('the Library load-family rows open the load-family panel instead of staying pending', () => {
  const items = allItems();
  for (const row of ROWS) {
    const item = items.find(entry => entry.id === row.id);
    assert.ok(item, `${row.id} ribbon row`);
    assert.equal(item.action, SHELL_ACTIONS.loadFamily, `${row.id} opens the panel`);
    assert.equal(item.command, undefined, `${row.id} does not fire a value-less command`);
    assert.equal(item.pendingKey, undefined, `${row.id} is live`);
    assert.equal(item.labelKey, row.labelKey, `${row.id} label`);
    assert.equal(item.icon, row.icon, `${row.id} icon`);
    assert.equal(item.large, row.large, `${row.id} size`);
  }
});

test('the tray declares the load-family panel and mounts its body', async () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.load_family');
  assert.ok(panel, 'bim.load_family tray panel');
  assert.equal(panel.kind, 'bimLoadFamily');
  assert.equal(panel.titleKey, 'bim.item.load_family');
  assert.equal(panel.pendingKey, undefined);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'bimLoadFamily': return <BimLoadFamilyBody \/>;/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'bimLoadFamily'"), 'the registry admits the tray panel kind');
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'bimLoadFamily'"), 'the slot kind union names the panel kind');
});

test('the loadFamily shell action focuses the load-family tray panel', () => {
  assert.equal(SHELL_ACTIONS.loadFamily, 'loadFamily');
  resetDomainStore();
  PANEL_ACTIONS.loadFamily();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.load_family');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the fixture drops both rows from pendingTools and includes the tray panel', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.id), false, `${row.id} is not pending`);
  }
  // Round 9 registered the link and worksharing rows, so no BIM row is pending.
  assert.equal(fixture.pendingTools.length, 0);
  assert.ok(fixture.tray.includes('bim.load_family'), 'bim.load_family in tray fixture');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id));
});

test('the panel model builds both typed lines with spaced paths and type names', () => {
  assert.equal(
    loadFamilyCommand({ path: ' /tmp/My Family.RFA ' }),
    'LOADFAMILY /tmp/My Family.RFA',
  );
  assert.equal(
    loadFamilyTypeCommand({ path: '/tmp/My Family.rfa', typeName: '600 x 2100mm' }),
    'LOADFAMILYTYPE /tmp/My Family.rfa 600 x 2100mm',
  );
  assert.equal(
    loadFamilyTypeCommand({ path: '/tmp/My Family.rfa', typeName: '   ' }),
    null,
    'the type-only action refuses an empty type name',
  );
  for (const typed of [
    'LOADFAMILY /tmp/My Family.rfa',
    'LOADFAMILYTYPE /tmp/My Family.rfa 600 x 2100mm',
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), typed);
  }
});

test('the six new bilingual keys exist with exact copy and no placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const expected = {
    'bim.loadfamily.hint': [
      '输入族文件路径，载入全部类型或指定类型。',
      'Enter a family file path to load every type or one named type.',
    ],
    'bim.loadfamily.path': ['族文件', 'Family file'],
    'bim.loadfamily.type': ['类型名称（可选）', 'Type name (optional)'],
    'bim.loadfamily.load': ['载入族', 'Load Family'],
    'bim.loadfamily.load_type': ['仅载入类型', 'Load Type Only'],
    'bim.loadfamily.invalid': [
      '请输入 .rfa 或 .rft 族文件路径。',
      'Enter an .rfa or .rft family file path.',
    ],
  };
  const PRODUCT_NAME = /AutoCAD|2024|SolidWorks|SketchUp|Revit/i;
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
    for (const copy of [zh[key], en[key]]) {
      assert.doesNotMatch(copy, /\{[^}]+\}/, `${key} has no placeholders`);
      assert.doesNotMatch(copy, PRODUCT_NAME, `${key} names no reference product`);
    }
  }
});

test('the panel source carries no local I/O and no hard-coded CJK copy', async () => {
  const source = await readModule('domains/bim/BimLoadFamily.tsx');
  const model = await readModule('domains/bim/load-family-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  }
  assert.doesNotMatch(source, /shell\.status/, 'the panel does not forge a success status');
  assert.match(source, /shell\.runCommand\(/);
});
