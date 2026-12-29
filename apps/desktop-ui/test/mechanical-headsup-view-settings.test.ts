// The mechanical heads-up view-settings menu: one gear dropdown with the four
// existing command-line capabilities GRID, UCSICON TOGGLE, SHADOWS and FOG,
// opened through the shared ContextMenu. Each row also carries the host's real
// checked state (grid switch, UCS-icon flag, `cad_display` Shadows/Fog switch)
// when the status/display reports it, while admission still independently
// decides enabled/disabled and the command/icon stay.
//
// Pure model tests and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HEADSUP_FOG_ID,
  HEADSUP_GRID_ID,
  HEADSUP_SHADOWS_ID,
  HEADSUP_UCSICON_ID,
  HEADSUP_VIEW_SETTINGS_COMMANDS,
  HEADSUP_VIEW_SETTINGS_SECTION_ID,
  headsupViewSettingsCommandForMenuId,
  headsupViewSettingsEnabled,
  headsupViewSettingsMenu,
} from '../src/domains/mechanical/headsup-view-settings.ts';
import {
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
} from '../src/domains/mechanical/headsup.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { DATA, DOC, MODEL, SHARED_MENU, TOOLBAR, display, items, physicalLines, status } from "./menu-lists.ts";

test('the view-settings labels resolve in both catalogs without changing other prefixes', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of [
      'mechanical.headsup.view_settings',
      'overlay.grid',
      'draw.kind.ucsicon',
      'concept.panel.shadows',
      'concept.panel.fog',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(zh['mechanical.headsup.view_settings'], '视图设置');
  assert.equal(en['mechanical.headsup.view_settings'], 'View Settings');
  assert.equal(zh['overlay.grid'], '网格');
  assert.equal(en['overlay.grid'], 'Grid');
  assert.equal(zh['draw.kind.ucsicon'], 'UCS 图标（UCSICON）');
  assert.equal(en['draw.kind.ucsicon'], 'UCS icon (UCSICON)');
  assert.equal(zh['concept.panel.shadows'], '阴影');
  assert.equal(en['concept.panel.shadows'], 'Shadows');
  assert.equal(zh['concept.panel.fog'], '雾');
  assert.equal(en['concept.panel.fog'], 'Fog');
});

test('the heads-up view-settings files stay within the 1000-line code ceiling', async () => {
  for (const name of [MODEL, TOOLBAR, DATA]) {
    const source = await readModule(name);
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
