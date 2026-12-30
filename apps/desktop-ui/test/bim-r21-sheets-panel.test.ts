// Round-21 BIM sheet and title-block contracts: the BIM domain exposes the
// shared drawing panels through its left tray and Manage > Project Settings
// ribbon rows. The panels reuse the existing host sheet/title commands and
// `cad_command` IPC lane, so no new command, IPC surface or catalog key is
// added; the fixture tray follows BIM_TRAY in order.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readModule } from './helpers.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import {
  copySheetCommand,
  deleteSheetCommand,
  newSheetCommand,
  renameSheetCommand,
  sheetFormatApplyCommand,
} from '../src/domains/drawing/sheet-actions.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

const DOC_STATUS = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};

setCommandCatalog(HOST_NAMES);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

test('the BIM tray carries the shared sheet and title-field panels before Instructor', async () => {
  const expected = await fixture();
  const entries = [
    ['bim.sheets', 'drawingSheets', 'drawing.panel.sheets'],
    ['bim.title_fields', 'drawingFields', 'drawing.panel.fields'],
  ];
  for (const [id, kind, titleKey] of entries) {
    const matches = BIM_TRAY.filter(panel => panel.id === id);
    assert.equal(matches.length, 1, `${id} appears once in BIM_TRAY`);
    const panel = matches[0];
    assert.equal(panel.kind, kind, `${id} uses the shared ${kind} body`);
    assert.equal(panel.titleKey, titleKey, `${id} reuses the shared drawing panel title`);
    assert.equal(panel.pendingKey, undefined, `${id} is a live panel`);
  }
  assert.deepEqual(expected.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
  assert.deepEqual(expected.pendingTools, [], 'fixture pendingTools stays empty');
  const ids = BIM_TRAY.map(panel => panel.id);
  assert.ok(ids.indexOf('bim.sheets') < ids.indexOf('bim.instructor'), 'sheets sits before instructor');
  assert.ok(ids.indexOf('bim.title_fields') < ids.indexOf('bim.instructor'), 'title fields sits before instructor');
});

test('the generic tray dispatcher renders both kinds and the BIM dock keeps them', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("import { DrawingSheetsBody } from '../drawing/SheetList.tsx';"));
  assert.ok(body.includes("import { DrawingFieldsBody } from '../drawing/DrawingFields.tsx';"));
  assert.ok(body.includes("case 'drawingSheets': return <DrawingSheetsBody />;"));
  assert.ok(body.includes("case 'drawingFields': return <DrawingFieldsBody />;"));

  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'drawingSheets'"), 'TrayPanelKind includes drawingSheets');
  assert.ok(slots.includes("'drawingFields'"), 'TrayPanelKind includes drawingFields');

  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'drawingSheets'"), 'registry accepts drawingSheets');
  assert.ok(registry.includes("'drawingFields'"), 'registry accepts drawingFields');

  const tray = await readModule('domains/ui/DomainTray.tsx');
  assert.ok(
    tray.includes("panel.kind !== 'bimProperties' && panel.kind !== 'bimBrowser'"),
    'the BIM dock only removes the two dedicated palettes from the remaining panel list',
  );
  assert.ok(
    tray.includes('renderPanel={panel => <Body panel={panel} />}'),
    'remaining BIM panels use the shared tray body dispatcher',
  );
});

test('the Manage > Project Settings rows open the shared panels through real actions', () => {
  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const settings = manage?.panels.find(panel => panel.id === 'bim.project_settings');
  assert.ok(settings, 'bim.manage > bim.project_settings exists');
  const rows = [
    ['bim.sheets', 'drawing.panel.sheets', 'bimViewports', SHELL_ACTIONS.sheets],
    ['bim.title_fields', 'drawing.panel.fields', 'bimBlockList', SHELL_ACTIONS.titleFields],
  ];
  for (const [id, labelKey, icon, action] of rows) {
    const matches = settings.items.filter(item => item.id === id);
    assert.equal(matches.length, 1, `${id} appears once in Project Settings`);
    const row = matches[0];
    assert.equal(row.labelKey, labelKey, `${id} reuses the shared drawing label key`);
    assert.equal(row.icon, icon, `${id} uses its BIM color glyph`);
    assert.ok(row.icon.startsWith('bim'), `${id} keeps a BIM color glyph`);
    assert.equal(row.action, action, `${id} binds the shell action`);
    assert.equal(row.command, undefined, `${id} opens a panel, not a bare command`);
    assert.equal(row.pendingKey, undefined, `${id} is live`);
    assert.equal(
      BIM_RIBBON_TABS.flatMap(tab => tab.panels)
        .flatMap(panel => panel.items)
        .filter(item => item.id === id).length,
      1,
      `${id} ribbon row appears once`,
    );
  }

  const actions = [
    ['sheets', 'bim.sheets'],
    ['titleFields', 'bim.title_fields'],
  ];
  for (const [token, panelId] of actions) {
    assert.equal(SHELL_ACTIONS[token], token, `${token} action token`);
    assert.equal(
      Object.values(SHELL_ACTIONS).filter(value => value === token).length,
      1,
      `${token} action token is unique`,
    );
    assert.equal(typeof PANEL_ACTIONS[token], 'function', `${token} panel action`);
    assert.equal(
      PANEL_ACTIONS[SHELL_ACTIONS[token]],
      PANEL_ACTIONS[token],
      `${token} resolves through the action token`,
    );
    resetDomainStore();
    try {
      PANEL_ACTIONS[token]();
      const snapshot = domainStoreSnapshot();
      assert.equal(snapshot.focusedPanel, panelId, `${token} focuses ${panelId}`);
      assert.equal(snapshot.trayHidden, false, `${token} shows the tray`);
    } finally {
      resetDomainStore();
    }
  }
});

test('the shared sheet panels ride the existing shell commands with no mechanical dependency', async () => {
  for (const file of ['domains/drawing/SheetList.tsx', 'domains/drawing/DrawingFields.tsx']) {
    const source = await readModule(file);
    assert.equal(
      /from ['"][^'"]*mechanical/.test(source),
      false,
      `${file} must not import the mechanical domain`,
    );
    assert.equal(
      /cad_mechanical|mechanical_store|useMechanical/.test(source),
      false,
      `${file} must not depend on a mechanical store or IPC`,
    );
    assert.equal(source.includes('localStorage'), false, `${file} adds no storage`);
    assert.equal(source.includes('sessionStorage'), false, `${file} adds no storage`);
    const channels = [...source.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]);
    assert.ok(channels.length > 0, `${file} uses the shared invoke seam`);
    assert.deepEqual(
      [...new Set(channels)],
      ['cad_command'],
      `${file} uses only the shared cad_command channel`,
    );
  }

  const sheets = await readModule('domains/drawing/SheetList.tsx');
  assert.ok(
    sheets.includes("import { useI18n, useShell } from '../../context.ts';"),
    'SheetList reads the shared shell context',
  );
  assert.ok(
    sheets.includes("import { activeSpaceOf, layoutTabsOf } from '../../cad/cad-status.ts';"),
    'SheetList reads the host layouts and active space from cad_status',
  );
  assert.ok(
    sheets.includes('from \'./sheet-actions.ts\''),
    'SheetList builds typed lines through the shared sheet-actions module',
  );

  const fields = await readModule('domains/drawing/DrawingFields.tsx');
  assert.ok(fields.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(fields.includes("import { activeSpaceOf, layoutTabsOf } from '../../cad/cad-status.ts';"));
  assert.ok(fields.includes('DRAWTITLE '), 'title fields send DRAWTITLE');
  assert.ok(fields.includes('DRAWDIM '), 'the panel sends DRAWDIM');

  const lines = [
    ['NEWSHEET', newSheetCommand('A4')],
    ['NEWSHEET', newSheetCommand('A3')],
    ['SHEETFORMAT', sheetFormatApplyCommand('A3', false)],
    ['SHEETFORMAT', sheetFormatApplyCommand('A3', true)],
    ['LAYOUT', renameSheetCommand('A101', 'B101')],
    ['LAYOUT', copySheetCommand('A101', 'B101')],
    ['LAYOUT', deleteSheetCommand('A101')],
  ];
  for (const [command, line] of lines) {
    assert.equal(typeof line, 'string', `${command} line resolves`);
    assert.equal(line.split(' ')[0], command, `${command} line starts with the existing command`);
    assert.ok(HOST_NAMES.includes(command), `${command} is existing host vocabulary`);
  }
  for (const command of ['DRAWTITLE', 'DRAWDIM', 'SPACE']) {
    assert.ok(HOST_NAMES.includes(command), `${command} is existing host vocabulary`);
  }
});

test('the shared sheet and title commands are admitted from the BIM command line', () => {
  const lines = [
    newSheetCommand('A4'),
    newSheetCommand('A3'),
    sheetFormatApplyCommand('A3', false),
    sheetFormatApplyCommand('A3', true),
    'DRAWTITLE TITLE MAIN',
    'DRAWDIM 70 90 220 90',
  ];
  for (const line of lines) {
    const command = line.split(' ')[0];
    assert.deepEqual(commandOwnerDomains(command), [], `${command} is shared base`);
    for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(command, domain), true, `${command} in ${domain}`);
    }
    const admission = admitCommandText(line, { status: DOC_STATUS, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.reasonKey, null, line);
  }
});
