// Mechanical-domain contracts (ADR-0053 mechanical stage): the preliminary
// ribbon/tray structure, the design tree wire and the honest pending set.
//
// Mechanical design is one application domain: part, assembly and drawing are
// tabs on the same band. The fixture pins the fixed subset this build models
// rather than a whole reference product. Every label is our own catalog string
// and every glyph our own line icon.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import { SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { headsupViewSettingsMenu } from '../src/domains/mechanical/headsup-view-settings.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  MECHANICAL_TREE_COMMAND,
  bodyKindKey,
  featureEditCommand,
  featureOperationKey,
  featureRollbackCommand,
  featureRollforwardCommand,
  featureSuppressCommand,
  mechanicalStatusKey,
  parseMechanicalTreeAnswer,
  readMechanicalTree,
} from '../src/domains/mechanical/tree.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  structuralMemberProfileCommand,
  weldBeadCommand,
  weldSymbolCommand,
  weldProfileAddRectCommand,
  weldProfileAddTubeCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
} from '../src/domains/mechanical/weldment.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { DOMAIN_IDS, DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';
import type { RibbonItem, RibbonPanel, RibbonTab } from '../src/ribbon/ribbon-model.ts';
import { FIXTURE, PRIMITIVE_ENTRIES, allItems, allPanels, fixture, primitivePanel } from "./nine-command.ts";

test('the mechanical menu mirrors the real smart-dimension, sweep, section-properties, material and appearance commands', () => {
  const menuItems = allItems(MECHANICAL_MENU);
  const expected = [
    ['mechanical.menu.smart_dimension', 'DIMCONSTRAINT'],
    ['mechanical.menu.sweep', 'SWEEP'],
    ['mechanical.menu.section_props', 'SECTIONPROPS'],
    ['mechanical.menu.material', 'MATERIALS'],
    ['mechanical.menu.appearance', 'MATERIALS'],
  ] as const;
  for (const [id, command] of expected) {
    const item = menuItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is no longer a pending placeholder`);
  }
});

test('the mechanical assembly "More mates" row opens the mates tray panel', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.more_mates');
  assert.ok(item, 'the More mates row exists');
  assert.equal(item.action, SHELL_ACTIONS.assemblyMates);
  assert.equal(item.command, undefined, 'the row must not fire a value-less MATE');
  assert.equal(item.pendingKey, undefined);
});

test('every label, title and pending sentence resolves in both catalogs', async () => {
  const keys = new Set<string>();
  const ribbonTabs = [
    ...MECHANICAL_RIBBON_TABS,
    ...(['part', 'assembly', 'drawing'] as const).flatMap(
      kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
    ),
  ];
  for (const tab of [...ribbonTabs, ...MECHANICAL_MENU]) keys.add(tab.labelKey);
  for (const panel of [...allPanels(ribbonTabs), ...allPanels(MECHANICAL_MENU)]) keys.add(panel.titleKey);
  for (const item of [...allItems(ribbonTabs), ...allItems(MECHANICAL_MENU)]) {
    keys.add(item.labelKey);
    if (item.hintKey) keys.add(item.hintKey);
    if (item.pendingKey) keys.add(item.pendingKey);
  }
  for (const item of MECHANICAL_HEADSUP_ITEMS) keys.add(item.labelKey);
  for (const panel of MECHANICAL_TRAY) {
    keys.add(panel.titleKey);
    if (panel.pendingKey) keys.add(panel.pendingKey);
  }
  for (const key of ['mechanical.tree.empty', 'mechanical.tree.refresh', 'mechanical.tree.loading',
    'mechanical.tree.no_rows', 'mechanical.tree.error', 'mechanical.tree.truncated',
    'mechanical.sketch.node', 'mechanical.tree.sketch_meta']) keys.add(key);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) assert.ok(catalog[key], `${locale} is missing ${key}`);
  }
});

test('the mechanical profile is wired as a domain ribbon with a left tray', () => {
  assert.deepEqual(
    {
      ribbon: DOMAIN_PROFILES.mechanical.ribbon,
      surface: DOMAIN_PROFILES.mechanical.surface,
      placeholder: DOMAIN_PROFILES.mechanical.placeholder,
    },
    { ribbon: true, surface: 'domain-ribbon', placeholder: false },
  );
  assert.equal(DOMAIN_PROFILES.mechanical.traySide, 'left', 'the manager tray docks on the left');
  assert.deepEqual([...DOMAIN_IDS].filter(id => DOMAIN_PROFILES[id].placeholder), []);
});

test('the registry stores the registered mechanical ribbon and a patch appends panels', () => {
  resetDomainUi();
  registerDomainUi('mechanical', { ribbon: MECHANICAL_RIBBON_TABS, tray: MECHANICAL_TRAY });
  const before = uiLayoutFor('mechanical');
  assert.deepEqual(before.ribbon?.map(tab => tab.id), MECHANICAL_RIBBON_TABS.map(tab => tab.id));
  registerPluginUi({
    id: 'test.mechanical-extension',
    domain: 'mechanical',
    tray: [{ id: 'mechanical.tree', titleKey: 'mechanical.panel.tree', kind: 'mechanicalTree' }],
  });
  assert.equal(uiLayoutFor('mechanical').tray?.length, MECHANICAL_TRAY.length);
  assert.equal(unregisterPluginUi('test.mechanical-extension'), true);
  resetDomainUi();
});

test('the tree answer is normalised without inventing rows or a complete page', () => {
  const answer = parseMechanicalTreeAnswer({
    revision: 7,
    rows: [
      { kind: 'sketch', id: 3, token: 'sketch', status: 'ready', order: null, inputs: 2, parameters: 1, members: [3, 4] },
      { kind: 'feature', id: 7, token: 'extrude', status: 'schema_only', order: 0, inputs: 1, parameters: 2 },
      { kind: 'feature', id: 8, token: 'extrude', status: 'applied', order: 1, inputs: 4, parameters: 1, value: 9.0 },
      { kind: 'body', id: 9, token: 'solid', status: 'ready', order: null, inputs: 0, parameters: 0 },
      { kind: 'body', id: '9', token: 'solid', status: 'ready' },
      { kind: 'body', id: 10, token: '', status: 'ready' },
      null,
    ],
    total: 12,
    truncated: true,
  });
  assert.equal(answer.revision, 7);
  assert.equal(answer.rows.length, 4, 'structurally unusable rows are dropped');
  assert.equal(answer.total, 12, 'the host total survives a short page');
  assert.equal(answer.truncated, true);
  assert.deepEqual(answer.rows[0], {
    kind: 'sketch', id: 3, token: 'sketch', status: 'ready', order: null, inputs: 2, parameters: 1, value: null, members: [3, 4], mirrored: false,
  });
  assert.deepEqual(answer.rows[1], {
    kind: 'feature', id: 7, token: 'extrude', status: 'schema_only', order: 0, inputs: 1, parameters: 2, value: null, members: [], mirrored: false,
  });
  assert.equal(answer.rows[2].value, 9);
  assert.equal(answer.rows[3].order, null);
  // A missing/empty payload is an empty answer, never a guessed tree.
  assert.deepEqual(parseMechanicalTreeAnswer(null), { revision: 0, rows: [], total: 0, truncated: false });
});

test('suppress and unsuppress lines name one applied order', () => {
  assert.equal(featureSuppressCommand(0, true), 'FEATURESUPPRESS 0');
  assert.equal(featureSuppressCommand('2', false), 'FEATUREUNSUPPRESS 2');
  assert.equal(featureSuppressCommand(-1, true), null);
  assert.equal(featureSuppressCommand('x', false), null);
});

test('a feature rebuild line is formed only from a usable order and distance', () => {
  assert.equal(featureEditCommand(0, 18), 'FEATUREEDIT 0 18');
  assert.equal(featureEditCommand('2', '3.5'), 'FEATUREEDIT 2 3.5');
  for (const [order, value] of [['-1', 3], ['1.5', 3], ['0', 0], ['0', 'x'], ['0', '']] as const) {
    assert.equal(featureEditCommand(order, value), null, `${order}/${value}`);
  }
});

test('the tree token maps name only what this build knows', () => {
  assert.equal(featureOperationKey('extrude'), 'mechanical.op.extrude');
  assert.equal(featureOperationKey('boolean_subtract'), 'mechanical.op.boolean_subtract');
  assert.equal(featureOperationKey('future_op'), null);
  assert.equal(bodyKindKey('solid'), 'mechanical.body.solid');
  assert.equal(bodyKindKey('future_body'), null);
  assert.equal(mechanicalStatusKey('schema_only'), 'mechanical.status.schema_only');
  assert.equal(mechanicalStatusKey('suppressed'), 'mechanical.status.suppressed');
  assert.equal(mechanicalStatusKey('rolled_back'), 'mechanical.status.rolled_back');
  assert.equal(mechanicalStatusKey('future_status'), null);
});

test('the tree read goes through the one IPC command', async () => {
  const calls: string[] = [];
  const answer = await readMechanicalTree(async (command: string) => {
    calls.push(command);
    return { revision: 1, rows: [], total: 0, truncated: false };
  });
  assert.deepEqual(calls, [MECHANICAL_TREE_COMMAND]);
  assert.equal(answer.revision, 1);
});

test('rollback/rollforward write lines are exact', () => {
  assert.equal(featureRollbackCommand(0), 'ROLLBACK 0');
  assert.equal(featureRollbackCommand('2'), 'ROLLBACK 2');
  assert.equal(featureRollbackCommand(-1), null);
  assert.equal(featureRollbackCommand('x'), null);
  assert.equal(featureRollforwardCommand(), 'ROLLFORWARD');
});

test('weldment structural-member write line is exact and bounded', () => {
  assert.equal(structuralMemberCommand(5), 'STRUCTURALMEMBER 5');
  assert.equal(structuralMemberCommand('12.5'), 'STRUCTURALMEMBER 12.5');
  assert.equal(structuralMemberCommand(0), null);
  assert.equal(structuralMemberCommand(201), null);
  assert.equal(structuralMemberCommand('x'), null);
});

test('weldment end-cap write line is exact and bounded', () => {
  assert.equal(endCapCommand(3), 'ENDCAP 3');
  assert.equal(endCapCommand('0.5'), 'ENDCAP 0.5');
  assert.equal(endCapCommand(0), null);
  assert.equal(endCapCommand(51), null);
  assert.equal(endCapCommand('x'), null);
});

test('weldment gusset write line is exact and bounded', () => {
  assert.equal(gussetCommand(40, 4), 'GUSSET 40 4');
  assert.equal(gussetCommand('40', '0.5'), 'GUSSET 40 0.5');
  assert.equal(gussetCommand(0, 4), null);
  assert.equal(gussetCommand(40, 0), null);
  assert.equal(gussetCommand(40, 51), null);
  assert.equal(gussetCommand('x', 4), null);
});

test('weld bead write line is exact and bounded', () => {
  assert.equal(weldBeadCommand(6, 40), 'WELDBEAD 6 40');
  assert.equal(weldBeadCommand('0.5', '40'), null);
  assert.equal(weldBeadCommand(6, 0), null);
  assert.equal(weldBeadCommand(51, 40), null);
  assert.equal(weldBeadCommand('x', 40), null);
});

test('weldment profile catalog write lines are exact and bounded', () => {
  assert.equal(weldProfileAddRectCommand('R20x30', 20, 30), 'WELDPROFILE ADD R20x30 RECT 20 30');
  assert.equal(weldProfileAddTubeCommand('T40x4', 40, 4), 'WELDPROFILE ADD T40x4 TUBE 40 4');
  assert.equal(weldProfileAddTubeCommand('T40x4', 40, 20), null);
  assert.equal(weldProfileAddRectCommand('bad name', 20, 30), null);
  assert.equal(weldProfileAddRectCommand('R', 0, 30), null);
  assert.equal(weldProfileRenameCommand('A', 'B'), 'WELDPROFILE RENAME A B');
  assert.equal(weldProfileRenameCommand('A', 'bad name'), null);
  assert.equal(weldProfileDeleteCommand('A'), 'WELDPROFILE DELETE A');
  assert.equal(weldProfileDeleteCommand(''), null);
  assert.equal(structuralMemberProfileCommand('T40x4'), 'STRUCTURALMEMBER PROFILE T40x4');
  assert.equal(structuralMemberProfileCommand('bad name'), null);
});

test('a cut-list row keeps its section token, quantity and length', () => {
  const parsed = parseMechanicalTreeAnswer({
    revision: 1,
    rows: [
      {
        kind: 'cutlist',
        id: 0,
        token: 'T40x4',
        status: 'ready',
        order: null,
        inputs: 2,
        parameters: 0,
        value: 160,
        members: [],
      },
    ],
    total: 1,
    truncated: false,
  });
  assert.equal(parsed.rows[0].kind, 'cutlist');
  assert.equal(parsed.rows[0].token, 'T40x4');
  assert.equal(parsed.rows[0].inputs, 2);
  assert.equal(parsed.rows[0].value, 160);
});

test('weldment end-trim write line follows the typed syntax; the host owns the angle range', () => {
  assert.equal(endTrimCommand(20), 'ENDTRIM 20');
  assert.equal(endTrimCommand('1'), 'ENDTRIM 1');
  assert.equal(endTrimCommand('0.5'), 'ENDTRIM 0.5');
  assert.equal(endTrimCommand(61), 'ENDTRIM 61');
  assert.equal(endTrimCommand(0), null);
  assert.equal(endTrimCommand(-1), null);
  assert.equal(endTrimCommand(NaN), null);
  assert.equal(endTrimCommand(Infinity), null);
  assert.equal(endTrimCommand('x'), null);
});

test('weld symbol write line is exact and bounded', () => {
  assert.equal(weldSymbolCommand('fillet', 40, 45), 'WELDSYMBOL FILLET 40 45');
  assert.equal(weldSymbolCommand('V', '10', '0'), 'WELDSYMBOL V 10 0');
  assert.equal(weldSymbolCommand('BAD', 40, 45), null);
  assert.equal(weldSymbolCommand('FILLET', 0, 45), null);
  assert.equal(weldSymbolCommand('FILLET', 40, 91), null);
});
