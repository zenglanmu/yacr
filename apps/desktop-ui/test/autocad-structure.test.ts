// AutoCAD 2024 ribbon structure contract (ADR-0053 D7).
//
// The fixture is a hand transcription of the reference tab/panel order (File is
// this build's extension). The test fails when a tab is renamed, reordered, or a
// self-made top-level tab returns; a panel moving inside its tab is a deliberate
// structural edit and must update the fixture in the same change.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/tabs.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';

const FIXTURE = new URL('./fixtures/autocad-2024-drafting.json', import.meta.url);

test('the tab order is the reference order, with File as the one extension tab', async () => {
  const expected = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(
    RIBBON_TABS.map(tab => tab.id),
    [...expected.extensionTabs, ...expected.tabs.map(tab => tab.id)],
  );
  assert.equal(RIBBON_TABS[0].id, 'file', 'the extension tab stays first');
  assert.equal(RIBBON_TABS[1].id, 'home', 'Home is the first reference tab');
});

test('every tab carries the reference panels in order', async () => {
  const expected = JSON.parse(await readFile(FIXTURE, 'utf8'));
  for (const tab of expected.tabs) {
    const actual = RIBBON_TABS.find(entry => entry.id === tab.id);
    assert.ok(actual, `missing reference tab ${tab.id}`);
    assert.deepEqual(
      actual.panels.map(panel => panel.id),
      tab.panels,
      `${tab.id} panel order drifted from the reference`,
    );
  }
});

test('the self-made top-level tabs do not come back', () => {
  for (const id of ['draw', 'measure', 'review']) {
    assert.equal(RIBBON_TABS.some(tab => tab.id === id), false, `${id} must not be a top-level tab`);
  }
});

test('reference-pending panels are empty and say so', async () => {
  const expected = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const pending = new Set(expected.pendingPanels);
  for (const tab of RIBBON_TABS) {
    for (const panel of tab.panels) {
      assert.equal(Boolean(panel.pending), pending.has(panel.id), `${panel.id} pending flag`);
      if (panel.pending) {
        assert.deepEqual(panel.items, [], `${panel.id} must not offer a fake button`);
      } else {
        assert.ok(panel.items.length > 0, `${panel.id} must carry at least one real item`);
      }
    }
  }
  // The two drawing groups moved into Home with their commands intact; the old
  // top-level tabs are gone but no selector is lost.
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  const draw = home.panels.find(panel => panel.id === 'draw');
  const utilities = home.panels.find(panel => panel.id === 'utilities');
  assert.ok(draw.items.some(item => item.command === 'LINE'));
  assert.ok(utilities.items.some(item => item.command === 'DIST'));
});

test('the catalog names use the reference localization', async () => {
  const zh = await readCatalog('zh-CN');
  assert.equal(zh['ribbon.annotate'], '注释', 'AutoCAD zh-CN calls the tab 注释, not 批注');
  for (const key of ['ribbon.home', 'ribbon.insert', 'ribbon.annotate', 'ribbon.parametric',
    'ribbon.view', 'ribbon.manage', 'ribbon.output', 'ribbon.addins', 'ribbon.collaborate',
    'ribbon.express']) {
    assert.equal(typeof zh[key], 'string', key);
  }
});

test('the wired reference panels carry only commands this build actually exposes', () => {
  const known = new Set(COMMAND_CATALOG.map(command => command.id));
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const expected = {
    // The reference panel's implemented commands, in reference reading order.
    viewports: ['VPORTS', 'MVIEW', 'VPCLIP', 'VPMAX', 'VPMIN', 'VPSCALE', 'LAYVPI'],
    // The reference Coordinates panel: the UCS Icon toggle and Named UCS (the
    // bare `UCSMAN` manager).
    coordinates: ['UCSICON', 'UCSMAN'],
    content: ['TOOLPALETTES'],
    annotation_scaling: ['SCALELISTEDIT'],
    // The Parameters Manager is a shell action, not a router token: it opens the
    // chrome-local panel whose writes ride `-PARAMETERS`.
    parametric_manage: [SHELL_ACTIONS.parameters],
    // The Action Recorder is the same shape: a chrome-local panel action that
    // reads `cad_action_recorder` and writes through the typed ACT* lines.
    action_recorder: [SHELL_ACTIONS.actionRecorder],
  };
  const panels = new Map(RIBBON_TABS.flatMap(tab => tab.panels).map(panel => [panel.id, panel]));
  for (const [id, commands] of Object.entries(expected)) {
    const panel = panels.get(id);
    assert.ok(panel, `missing reference panel ${id}`);
    assert.equal(Boolean(panel.pending), false, `${id} must no longer be a placeholder`);
    // A panel entry carries exactly one dispatch token: a router/chrome command,
    // or a DOM-only shell action (`parametric_manage`).
    assert.deepEqual(
      panel.items.map(item => item.command ?? item.action),
      commands,
      `${id} wiring drifted`,
    );
    const actions = new Set(Object.values(SHELL_ACTIONS));
    for (const command of commands) {
      assert.ok(
        known.has(command) || local.has(command) || actions.has(command),
        `${id}/${command} is not a known command or shell action`,
      );
    }
  }
});

test('every reference tab still references at least one real router selector', () => {
  const ids = new Set(ribbonCommandIds());
  // Home/Insert/Annotate/View/Manage/Output carry wired commands; Parametric now
  // carries the real constraint commands too, while Add-ins stays a placeholder.
  for (const command of ['LINE', 'PLINE', 'DIMLINEAR', 'INSERT', 'TABLE', 'PLOT', 'EXPORT', 'XREF']) {
    assert.ok(ids.has(command), `${command} must stay on the ribbon`);
  }
});
