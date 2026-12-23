// The View > Section Planes > Set Section Plane... dialog and its numeric
// SECTIONPLANE SET command construction. These are Node-only contract tests:
// they exercise the pure helpers and read the component source as text (no DOM).
import assert from 'node:assert/strict';
import test from 'node:test';

import {
  SECTION_PLANE_DEFAULT_FIELDS,
  closeConceptSectionPlaneDialog,
  conceptSectionPlaneDialogOpen,
  openConceptSectionPlaneDialog,
  sectionPlaneFailureText,
  sectionPlaneSetCommand,
  sectionSubmitBaseline,
  sectionSubmitTransition,
  subscribeConceptSectionPlaneDialog,
} from '../src/domains/concept/section-plane-dialog.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { isSectionPlaneArgument } from '../src/commands/argument-section-grammar.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { CONCEPT_HELP_ENTRIES } from '../src/domains/concept/help.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from '../src/domains/concept/shortcut-commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = Object.freeze({
  documentLabel: 'demo.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
});

const SET_COMMANDS = Object.freeze([
  'SECTIONPLANE SET 0 0 0 0 0 1',
  'SECTIONPLANE SET -1.5 2 0.5 0.25 0 3',
]);
const OPTION_COMMANDS = Object.freeze([
  'SECTIONPLANE ON',
  'SECTIONPLANE OFF',
  'SECTIONPLANE TOGGLE',
  'SECTIONPLANE LIST',
  'SECTIONPLANE CLEAR',
]);
const BRAND_OR_DEV_COPY =
  /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;

const DIALOG_KEYS = Object.freeze([
  'concept.section_dialog.title',
  'concept.section_dialog.close',
  'concept.section_dialog.defaults_note',
  'concept.section_dialog.origin',
  'concept.section_dialog.normal',
  'concept.section_dialog.origin_x',
  'concept.section_dialog.origin_y',
  'concept.section_dialog.origin_z',
  'concept.section_dialog.normal_x',
  'concept.section_dialog.normal_y',
  'concept.section_dialog.normal_z',
  'concept.section_dialog.command_label',
  'concept.section_dialog.command_placeholder',
  'concept.section_dialog.reset',
  'concept.section_dialog.cancel',
  'concept.section_dialog.submit',
  'concept.section_dialog.submitting',
  'concept.section_dialog.error_number',
  'concept.section_dialog.error_normal_zero',
  'concept.section_dialog.failed',
  'concept.section_dialog.failed_unknown',
  'concept.section_dialog.disabled_no_document',
  'concept.section_dialog.disabled_unavailable',
  'concept.section_dialog.busy',
]);

function fields(overrides = {}) {
  return { ...SECTION_PLANE_DEFAULT_FIELDS, ...overrides };
}

function fakeTranslator() {
  const calls = [];
  const t = (key, params) => {
    calls.push([key, params]);
    return params && typeof params.reason === 'string' ? `${key}:${params.reason}` : key;
  };
  return { t, calls };
}

function sectionRow() {
  const view = CONCEPT_MENUS.find(entry => entry.id === 'view');
  assert.ok(view);
  const display = view.panels.find(entry => entry.id === 'concept.view.display');
  assert.ok(display);
  const row = display.items.find(entry => entry.id === 'SECTIONPLANES');
  assert.ok(row);
  return row;
}

function baseStatus(extra = {}) {
  return { error: '', frameCount: 1, commandLog: [], ...extra };
}

test('the dialog defaults are editable new-plane starting values, not stored state', () => {
  assert.deepEqual(SECTION_PLANE_DEFAULT_FIELDS, {
    originX: '0',
    originY: '0',
    originZ: '0',
    normalX: '0',
    normalY: '0',
    normalZ: '1',
  });
  assert.ok(Object.isFrozen(SECTION_PLANE_DEFAULT_FIELDS));
});

test('sectionPlaneSetCommand normalizes plain decimals, signs and whitespace', () => {
  assert.deepEqual(sectionPlaneSetCommand(fields()), {
    ok: true,
    command: 'SECTIONPLANE SET 0 0 0 0 0 1',
    numbers: ['0', '0', '0', '0', '0', '1'],
  });
  assert.deepEqual(
    sectionPlaneSetCommand(fields({
      originX: ' -1.50 ',
      originY: '+2',
      originZ: '.5',
      normalX: '00.250',
      normalY: '-0',
      normalZ: '3',
    })),
    {
      ok: true,
      command: 'SECTIONPLANE SET -1.5 2 0.5 0.25 0 3',
      numbers: ['-1.5', '2', '0.5', '0.25', '0', '3'],
    },
  );
  // A trailing decimal point and all-zero spellings normalize without a sign.
  assert.deepEqual(
    sectionPlaneSetCommand(fields({ originX: '5.', originY: '-000.000', normalZ: '+0.0' })),
    {
      ok: false,
      key: 'concept.section_dialog.error_normal_zero',
      fields: ['normal_x', 'normal_y', 'normal_z'],
    },
  );
  const positive = sectionPlaneSetCommand(fields({ originX: '5.', originY: '-000.000', normalX: '.0' }));
  assert.equal(positive.ok, true);
  assert.equal(positive.command, 'SECTIONPLANE SET 5 0 0 0 0 1');
  for (const command of SET_COMMANDS) {
    assert.equal(isSectionPlaneArgument(command.slice('SECTIONPLANE '.length)), true, command);
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'admitted', command, reasonKey: null },
      command,
    );
  }
});

test('sectionPlaneSetCommand refuses non-finite, non-decimal and overflowing values', () => {
  const refused = [
    '',
    ' ',
    '1e3',
    '1E-3',
    'NaN',
    'Infinity',
    '-Infinity',
    '0x10',
    '1,000',
    '1 2',
    '--1',
    '.',
    '+.',
    '1.2.3',
    '9'.repeat(400),
  ];
  for (const token of refused) {
    for (const field of ['originX', 'normalX']) {
      const result = sectionPlaneSetCommand(fields({ [field]: token }));
      assert.equal(result.ok, false, `${field}=${token}`);
      assert.equal(result.key, 'concept.section_dialog.error_number', `${field}=${token}`);
      assert.deepEqual(
        result.fields,
        [field === 'originX' ? 'origin_x' : 'normal_x'],
        `${field}=${token}`,
      );
    }
  }
  // A non-finite value in a later field points at that exact field.
  const later = sectionPlaneSetCommand(fields({ normalZ: 'Infinity' }));
  assert.equal(later.ok, false);
  assert.deepEqual(later.fields, ['normal_z']);
});

test('sectionPlaneSetCommand refuses an all-zero normal, including negative zero', () => {
  for (const normal of [
    { normalX: '0', normalY: '0', normalZ: '0' },
    { normalX: '-0', normalY: '0.0', normalZ: '-0.000' },
    { normalX: '00', normalY: '.0', normalZ: '000.' },
  ]) {
    const result = sectionPlaneSetCommand(fields(normal));
    assert.equal(result.ok, false);
    assert.equal(result.key, 'concept.section_dialog.error_normal_zero');
    assert.deepEqual(result.fields, ['normal_x', 'normal_y', 'normal_z']);
  }
  const one = sectionPlaneSetCommand(fields({ normalX: '0', normalY: '0', normalZ: '0.0001' }));
  assert.equal(one.ok, true);
  assert.equal(one.command, 'SECTIONPLANE SET 0 0 0 0 0 0.0001');
});

test('the open store notifies only on transitions and survives menu actions', () => {
  closeConceptSectionPlaneDialog();
  assert.equal(conceptSectionPlaneDialogOpen(), false);
  let notifications = 0;
  const unsubscribe = subscribeConceptSectionPlaneDialog(() => { notifications += 1; });
  try {
    closeConceptSectionPlaneDialog();
    assert.equal(notifications, 0, 'closing an already closed dialog is silent');
    openConceptSectionPlaneDialog();
    assert.equal(conceptSectionPlaneDialogOpen(), true);
    assert.equal(notifications, 1);
    openConceptSectionPlaneDialog();
    assert.equal(notifications, 1, 'opening an already open dialog is silent');
    closeConceptSectionPlaneDialog();
    assert.equal(conceptSectionPlaneDialogOpen(), false);
    assert.equal(notifications, 2);
    unsubscribe();
    openConceptSectionPlaneDialog();
    assert.equal(notifications, 2, 'unsubscribed listeners are not called');
  } finally {
    unsubscribe();
    closeConceptSectionPlaneDialog();
  }
});

test('the View submenu row is a real shell action while the five typed rows stay commands', () => {
  const row = sectionRow();
  assert.equal(row.id, 'SECTIONPLANES');
  assert.equal(row.command, 'SECTIONPLANE');
  assert.equal(row.action, undefined);
  const variants = row.variants ?? [];
  assert.deepEqual(
    variants.map(entry => entry.id),
    [...OPTION_COMMANDS, 'SECTIONPLANE SET'],
  );
  assert.deepEqual(
    variants.slice(0, OPTION_COMMANDS.length).map(entry => entry.command),
    OPTION_COMMANDS,
  );
  const set = variants[variants.length - 1];
  assert.equal(set.action, SHELL_ACTIONS.conceptSectionPlane);
  assert.equal(set.labelKey, 'concept.tool.section_plane_set');
  assert.equal(set.command, undefined, 'SET never carries made-up coordinates');
  assert.equal(set.pendingKey, undefined);
  assert.equal(set.standardView, undefined);
  assert.equal(set.viewPreset, undefined);
  assert.equal(set.activeKey, undefined);

  assert.equal(SHELL_ACTIONS.conceptSectionPlane, 'conceptSectionPlane');
  assert.equal(typeof PANEL_ACTIONS.conceptSectionPlane, 'function');
  closeConceptSectionPlaneDialog();
  PANEL_ACTIONS.conceptSectionPlane();
  assert.equal(conceptSectionPlaneDialogOpen(), true, 'the action token opens the dialog');
  closeConceptSectionPlaneDialog();
  assert.equal(conceptSectionPlaneDialogOpen(), false);
});

test('Help Center and shortcuts keep the existing SECTIONPLANE vocabulary only', () => {
  const helpCommands = CONCEPT_HELP_ENTRIES
    .filter(entry => entry.command.startsWith('SECTIONPLANE'))
    .map(entry => entry.command);
  assert.deepEqual(helpCommands, ['SECTIONPLANE', ...OPTION_COMMANDS]);
  assert.equal(helpCommands.includes('SECTIONPLANE SET'), false);
  const shortcutCommands = CONCEPT_SHORTCUT_COMMANDS.map(entry => entry.command);
  for (const command of ['SECTIONPLANE', ...OPTION_COMMANDS]) {
    assert.ok(shortcutCommands.includes(command), command);
  }
  assert.equal(shortcutCommands.includes('SECTIONPLANE SET'), false);
});

test('the result transition waits for host evidence and keeps the host error words', () => {
  const command = 'SECTIONPLANE SET 0 0 0 0 0 1';
  const accepted = { kind: 'accepted', command };
  const baseline = sectionSubmitBaseline(baseStatus(), null);
  assert.equal(
    sectionSubmitTransition({
      baseline,
      status: baseline.status,
      commandResult: accepted,
    }).kind,
    'wait',
  );
  assert.equal(
    sectionSubmitTransition({
      baseline,
      status: baseStatus({ frameCount: 2 }),
      commandResult: accepted,
    }).kind,
    'wait',
    'an unrelated status tick is not host completion',
  );
  assert.equal(
    sectionSubmitTransition({
      baseline,
      status: baseStatus({
        commandLog: [{ sequence: 1, kind: 'command', command: 'LINE' }],
      }),
      commandResult: accepted,
    }).kind,
    'wait',
    'another command in the log is not our completion',
  );
  assert.equal(
    sectionSubmitTransition({
      baseline,
      status: baseStatus({
        commandLog: [{ sequence: 1, kind: 'command', command: 'SECTIONPLANE' }],
      }),
      commandResult: accepted,
    }).kind,
    'accepted',
  );
  const hostError = 'section.normal_zero: the section normal must be non-zero';
  const failed = sectionSubmitTransition({
    baseline,
    status: baseStatus({
      error: hostError,
      commandLog: [
        { sequence: 1, kind: 'command', command: 'SECTIONPLANE' },
        { sequence: 2, kind: 'error', code: 'section.normal_zero' },
      ],
    }),
    commandResult: accepted,
  });
  assert.deepEqual(failed, {
    kind: 'failed',
    failure: { kind: 'host', detail: hostError },
  });
  // A new error sentence is a failure even without a log entry.
  assert.deepEqual(
    sectionSubmitTransition({
      baseline,
      status: baseStatus({ error: hostError, frameCount: 2 }),
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
  );
  // A stale error that was already on the baseline is not a new failure.
  const withStale = baseStatus({ error: 'older failure' });
  const staleBaseline = sectionSubmitBaseline(withStale, null);
  assert.equal(
    sectionSubmitTransition({
      baseline: staleBaseline,
      status: baseStatus({
        error: 'older failure',
        commandLog: [{ sequence: 1, kind: 'command', command: 'SECTIONPLANE' }],
      }),
      commandResult: accepted,
    }).kind,
    'accepted',
  );
  // An error log entry without a status sentence still reports the stable code.
  assert.deepEqual(
    sectionSubmitTransition({
      baseline,
      status: baseStatus({
        commandLog: [{ sequence: 1, kind: 'error', code: 'section.invalid' }],
      }),
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'section.invalid' } },
  );
});

test('a refused funnel result settles immediately and failure text keeps the reason', () => {
  const command = 'SECTIONPLANE SET 0 0 0 0 0 1';
  const baseline = sectionSubmitBaseline(baseStatus(), null);
  const refused = { kind: 'failed', command, error: 'CAD_COMMAND_UNAVAILABLE', reasonKey: null };
  const transition = sectionSubmitTransition({
    baseline,
    status: baseline.status,
    commandResult: refused,
  });
  assert.deepEqual(transition, {
    kind: 'failed',
    failure: { kind: 'result', result: refused },
  });
  const { t } = fakeTranslator();
  assert.equal(
    sectionPlaneFailureText(t, transition.failure),
    'concept.section_dialog.failed:command.failed',
  );
  assert.equal(
    sectionPlaneFailureText(t, { kind: 'host', detail: 'host says no' }),
    'concept.section_dialog.failed:host says no',
  );
  assert.equal(
    sectionPlaneFailureText(t, { kind: 'host', detail: '' }),
    'concept.section_dialog.failed_unknown',
  );
  assert.equal(
    sectionPlaneFailureText(t, {
      kind: 'result',
      result: { kind: 'unsupported', command, reasonKey: 'command.unsupported' },
    }),
    'concept.section_dialog.failed:command.unsupported',
  );
});

test('the dialog builds one command through the unique funnel with no direct IPC', async () => {
  const source = await readModule('domains/concept/ConceptSectionPlaneDialog.tsx');
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-section-plane-title"/);
  assert.match(source, /aria-describedby="concept-section-plane-intro"/);
  assert.match(source, /aria-busy=/);
  assert.match(source, /aria-invalid=/);
  assert.match(source, /useConfirmDialogFocus\(/);
  assert.match(source, /onSubmit=\{/);
  assert.match(source, /closeConceptSectionPlaneDialog/);
  assert.match(source, /sectionPlaneSetCommand\(fields\)/);
  assert.match(source, /sectionSubmitTransition\(/);
  assert.match(source, /SECTION_PLANE_DEFAULT_FIELDS/);
  for (const id of [
    'origin_x',
    'origin_y',
    'origin_z',
    'normal_x',
    'normal_y',
    'normal_z',
  ]) {
    assert.ok(source.includes(`id: '${id}'`), `missing field ${id}`);
  }
  assert.equal(
    (source.match(/shell\.submitCommand\(/g) ?? []).length,
    1,
    'the dialog has exactly one submit call',
  );
  assert.equal((source.match(/\.submitCommand\(/g) ?? []).length, 1);
  assert.equal(source.includes('invoke('), false, 'no direct invoke');
  assert.equal(source.includes('@tauri-apps/api'), false);
  assert.equal(source.includes('cad_command'), false);
  assert.equal(source.includes('fetch('), false);
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('SECTIONPLANE SET '), false, 'the line is built by the helper');
  assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/);
  assert.match(source, /concept\.section_dialog\.busy/);
  assert.match(source, /concept\.section_dialog\.disabled_no_document/);
  assert.match(source, /concept\.section_dialog\.disabled_unavailable/);
  assert.match(source, /sectionPlaneFailureText\(/);
  assert.match(source, /import '\.\/concept-section-plane-dialog\.css';/);

  const helper = await readModule('domains/concept/section-plane-dialog.ts');
  assert.equal(helper.includes('invoke('), false);
  assert.equal(helper.includes('@tauri-apps/api'), false);
  assert.equal(helper.includes("from 'react'"), false);

  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(
    host,
    /import \{ ConceptSectionPlaneDialog \} from '\.\/ConceptSectionPlaneDialog\.tsx';/,
  );
  assert.match(host, /<ConceptSectionPlaneDialog \/>/);
});

test('the dialog copy is bilingual, placeholder-consistent and free of brand or dev wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of ['concept.tool.section_plane_set', ...DIALOG_KEYS]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}: ${catalog[key]}`);
    }
  }
  assert.equal((zh['concept.section_dialog.failed'].match(/\{reason\}/g) ?? []).length, 1);
  assert.equal((en['concept.section_dialog.failed'].match(/\{reason\}/g) ?? []).length, 1);
  assert.match(zh['concept.section_dialog.defaults_note'], /默认|起始|不代表/);
  assert.match(en['concept.section_dialog.defaults_note'], /starting inputs|not represent/i);
  for (const key of DIALOG_KEYS) {
    assert.equal(typeof zh[key], 'string');
    assert.equal(typeof en[key], 'string');
  }
});

test('the dialog stylesheet is scoped, modal and has a disabled/invalid state', async () => {
  const css = await readModule('domains/concept/concept-section-plane-dialog.css');
  assert.match(css, /\.concept-section-layer\s*\{/);
  assert.match(css, /position:\s*fixed/);
  assert.match(css, /\.concept-section\s*\{/);
  assert.match(css, /\.concept-section__titlebar\s*\{/);
  assert.match(css, /\.concept-section__input/);
  assert.match(css, /\.concept-section__input\[aria-invalid="true"\]/);
  assert.match(css, /\.concept-section__button:disabled/);
  assert.match(css, /@media/);
  assert.doesNotMatch(css, /sketchup|trimble|2026|2027/i);
  assert.equal(/\.concept-section[^{]*\{[^}]*invoke/s.test(css), false);
});
