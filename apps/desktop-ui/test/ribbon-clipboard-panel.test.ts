// Home > Clipboard panel contract (AutoCAD 2024 reference panels): Paste split
// button with its three real paste selectors, then Cut, Copy Clip and Copy with
// Base Point. Every command is a host router selector and the panel carries no
// fabricated Paste Special/OLE rows. Match Properties lives on Home > Properties
// per the 2024 command reference.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { HOME_CLIPBOARD_PANEL } from '../src/ribbon/panel-items.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { admitCommandText, isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
// PASTECLIP is a one-point capture with no selection input, so the admission
// view carries a loaded document.
const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, selection: { count: 0 } };

test('the Clipboard panel follows the reference item order and dispatch tokens', () => {
  assert.deepEqual(HOME_CLIPBOARD_PANEL.items.map(item => item.id), [
    'PASTECLIP', 'CUTCLIP', 'COPYCLIP', 'COPYBASE',
  ]);
  const paste = HOME_CLIPBOARD_PANEL.items[0];
  assert.equal(paste.large, true);
  assert.equal(paste.command, 'PASTECLIP');
  assert.equal(paste.icon, 'paste');
  assert.deepEqual(paste.variants.map(variant => [variant.id, variant.command]), [
    ['PASTECLIP', 'PASTECLIP'],
    ['PASTEBLOCK', 'PASTEBLOCK'],
    ['PASTEORIG', 'PASTEORIG'],
  ]);
  for (const id of ['CUTCLIP', 'COPYCLIP', 'COPYBASE']) {
    const item = HOME_CLIPBOARD_PANEL.items.find(candidate => candidate.id === id);
    assert.ok(item, `clipboard must offer ${id}`);
    assert.equal(item.command, id);
    assert.equal(item.action, undefined, `${id} must be a router command`);
  }
  assert.equal(HOME_CLIPBOARD_PANEL.items.find(item => item.id === 'CUTCLIP').icon, 'cut');
  // Select All and the modify COPY are not Clipboard-panel tiles; they stay on
  // their own surfaces (Ctrl+A / shortcut menu and the Modify panel).
  assert.equal(HOME_CLIPBOARD_PANEL.items.some(item => item.id === 'SELECTALL'), false);
  assert.equal(HOME_CLIPBOARD_PANEL.items.some(item => item.id === 'COPY'), false);
  // Only one clipboard panel carries these selectors, and the panel is on Home.
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels.filter(panel => panel.id === 'clipboard').map(panel => tab.id));
  assert.deepEqual(carriers, ['home']);
});

test('every Clipboard row is an admitted host selector, with no fabricated paste forms', () => {
  const entries = HOME_CLIPBOARD_PANEL.items.flatMap(item => [item, ...(item.variants ?? [])]);
  const commands = [...new Set(entries.map(entry => entry.command))].sort();
  assert.deepEqual(commands, ['COPYBASE', 'COPYCLIP', 'CUTCLIP', 'PASTEBLOCK', 'PASTECLIP', 'PASTEORIG']);
  for (const id of commands) {
    assert.ok(HOST_NAMES.includes(id), `${id} is host router vocabulary`);
    assert.equal(isSupportedCommand(id), true, id);
    assert.equal(admitCommandText(id, { status: loaded }).kind, 'admitted', id);
  }
  // Paste Special and OLE linking have no host model, so no caret row is added
  // for them; the three paste shapes are the complete drop-down.
  assert.deepEqual(HOME_CLIPBOARD_PANEL.items[0].variants.map(variant => variant.id), [
    'PASTECLIP', 'PASTEBLOCK', 'PASTEORIG',
  ]);
});

test('every Clipboard row label/hint exists in both catalogs and states its real input', () => {
  const entries = HOME_CLIPBOARD_PANEL.items.flatMap(item => [item, ...(item.variants ?? [])]);
  for (const entry of entries) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[entry.labelKey], 'string', `${entry.id} label ${entry.labelKey}`);
      if (entry.hintKey) assert.equal(typeof catalog[entry.hintKey], 'string', `${entry.id} hint ${entry.hintKey}`);
    }
  }
  // Paste asks for an insertion point; Copy with Base Point asks for a base
  // point first; Paste to Original Coordinates promises no pick at all.
  assert.match(en['draw.kind.pasteclip.hint'], /insertion point/i);
  assert.match(zh['draw.kind.pasteclip.hint'], /插入点/);
  assert.match(en['draw.kind.copybase.hint'], /base point/i);
  assert.match(zh['draw.kind.copybase.hint'], /基点/);
  assert.match(en['draw.kind.pasteorig.hint'], /coordinates/i);
  assert.match(zh['draw.kind.pasteorig.hint'], /坐标/);
  assert.match(en['draw.kind.copyclip.hint'], /COPYCLIP/);
  assert.match(zh['draw.kind.cutclip.hint'], /CUTCLIP/);
  // The official ribbon labels are distinct: Copy Clip is not the modify Copy.
  assert.notEqual(en['draw.kind.copyclip'], en['draw.kind.copy']);
  assert.notEqual(zh['draw.kind.copyclip'], zh['draw.kind.copy']);
});

test('the Clipboard panel source stays catalog-driven (no hardcoded CJK)', async () => {
  for (const file of ['ribbon/panel-items.ts', 'components/Ribbon.tsx']) {
    const source = await readModule(file);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${file} must not hardcode CJK`);
  }
});
