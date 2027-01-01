// HPGAPTOL gap-tolerance user-visible controls (Round 63 hatch-gap-ui lane).
//
// The host stays the authority: the Hatch creation surfaces (the Hatch Options
// panel row and the Hatch Creation tab's Gap Tolerance dialog row) and the
// Hatch Edit dialog's More Options row all read the live value from the
// modelled `cad_status.systemVariables[]` HPGAPTOL row and write through the
// existing `SETVAR HPGAPTOL <value>` command on the shell's one command funnel.
// This suite pins the pure model (row lookup, grammar, command spelling), the
// bilingual copy and the source wiring, including the disabled gates and the
// Enter/Escape handling; no DOM mount and no node/npm test command is run by
// this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  HATCH_GAP_ADMISSION_LINE,
  HATCH_GAP_APPLY_KEY,
  HATCH_GAP_FAILED_KEY,
  HATCH_GAP_HINT_KEY,
  HATCH_GAP_INVALID_KEY,
  HATCH_GAP_LABEL_KEY,
  HATCH_GAP_UNAVAILABLE_KEY,
  HPGAPTOL_NAME,
  hatchGapToleranceAvailable,
  hatchGapToleranceErrorKey,
  hatchGapToleranceIsEditable,
  hatchGapToleranceRow,
  hatchGapToleranceSetCommand,
  hatchGapToleranceValue,
} from '../src/cad/hatch-gap-tolerance.ts';
import { HATCH_EDIT_PENDING } from '../src/cad/hatch-edit.ts';
import {
  HATCH_CREATION_PANELS,
  HATCH_GAP_TOLERANCE_ACTION,
} from '../src/ribbon/contextual-hatch-create.ts';
import { panelItems } from '../src/ribbon/ribbon-model.ts';
import { CONTEXTUAL_HATCH_TAB } from '../src/ribbon/contextual-hatch.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u9fff]/;
const REFERENCE_PRODUCT = /autocad|2024/i;

/** A loaded status carrying the modelled `systemVariables` rows. */
function statusWith(hpgaptol) {
  return {
    documentLabel: 'fixture.dwg',
    loading: false,
    systemVariables: [
      { name: 'PDMODE', value: '3', kind: 'integer', absent: null, watched: false },
      { name: 'HPGAPTOL', ...hpgaptol },
    ],
  };
}

test('HPGAPTOL current value comes from the modelled systemVariables row, never a default', () => {
  assert.equal(HPGAPTOL_NAME, 'HPGAPTOL');
  assert.equal(HATCH_GAP_LABEL_KEY, 'ribbon.hatch.create.gap_tolerance');
  const row = { name: 'HPGAPTOL', value: '0.5', kind: 'real', absent: null, watched: false };
  assert.deepEqual(hatchGapToleranceRow(statusWith(row)), { name: 'HPGAPTOL', ...row });
  assert.equal(hatchGapToleranceValue(statusWith(row)), '0.5');
  assert.equal(hatchGapToleranceAvailable(statusWith(row)), true);
  // Case-insensitive name match, whitespace trimmed.
  assert.equal(hatchGapToleranceValue({
    systemVariables: [{ name: ' hpgaptol ', value: ' 2.5 ', kind: 'real', absent: null, watched: false }],
  }), '2.5');
  // An older host that omits the row, an absent reason, a null/blank value:
  // no value is invented.
  assert.equal(hatchGapToleranceRow(null), null);
  assert.equal(hatchGapToleranceRow({}), null);
  assert.equal(hatchGapToleranceRow({ systemVariables: [] }), null);
  assert.equal(hatchGapToleranceRow({ systemVariables: [{ name: 'PDMODE', value: '0', kind: 'integer', absent: null, watched: false }] }), null);
  for (const bad of [
    { name: 'HPGAPTOL', value: null, kind: 'real', absent: 'setvar.not_stored', watched: false },
    { name: 'HPGAPTOL', value: '0', kind: 'real', absent: 'setvar.not_stored', watched: false },
    { name: 'HPGAPTOL', value: null, kind: 'real', absent: null, watched: false },
    { name: 'HPGAPTOL', value: '   ', kind: 'real', absent: null, watched: false },
  ]) {
    const status = statusWith(bad);
    assert.equal(hatchGapToleranceValue(status), null);
    assert.equal(hatchGapToleranceAvailable(status), false);
    assert.equal(hatchGapToleranceIsEditable(status), false);
  }
  assert.equal(hatchGapToleranceIsEditable(statusWith(row)), true);
  // The no-document / loading gates mirror the shared document state.
  assert.equal(hatchGapToleranceIsEditable({ ...statusWith(row), documentLabel: null }), false);
  assert.equal(hatchGapToleranceIsEditable({ ...statusWith(row), loading: true }), false);
});

test('the local grammar mirrors HPGAPTOL: unsigned plain decimal, finite, no clamp', () => {
  for (const [text, spelled] of [
    ['0', '0'],
    ['0.5', '0.5'],
    ['10', '10'],
    ['0.50', '0.50'],
    ['  2.5  ', '2.5'],
    ['123456789.123', '123456789.123'],
  ]) {
    assert.equal(hatchGapToleranceErrorKey(text), null, text);
    assert.equal(hatchGapToleranceSetCommand(text), `SETVAR HPGAPTOL ${spelled}`);
  }
  for (const bad of [
    '', '   ', '-1', '+1', '1e-3', '.5', '5.', '.', 'NaN', 'inf', 'ON', 'OFF',
    '0.5 0.5', '0,5', 'abc', '0x10', '1 2', '9'.repeat(400),
    '0\n5', '0\t5',
  ]) {
    assert.equal(hatchGapToleranceErrorKey(bad), HATCH_GAP_INVALID_KEY, JSON.stringify(bad));
    assert.equal(hatchGapToleranceSetCommand(bad), null, JSON.stringify(bad));
  }
  assert.equal(HATCH_GAP_ADMISSION_LINE, 'SETVAR HPGAPTOL 0');
});

test('the gap row is no longer a Hatch Edit pending row and every creation row keeps one token', () => {
  assert.equal(HATCH_EDIT_PENDING.some(row => row.id === 'gapTolerance'), false,
    'gap tolerance is a real editable control now');
  const gap = panelItems(HATCH_CREATION_PANELS.find(panel => panel.id === 'contextual_hatch_create_options'))
    .find(item => item.id === 'HATCHCREATIONGAP');
  assert.ok(gap, 'the Hatch Creation Options panel keeps its Gap Tolerance row');
  assert.equal(gap.action, HATCH_GAP_TOLERANCE_ACTION);
  assert.equal(gap.command, undefined);
  assert.equal(gap.pendingKey, undefined);
  assert.equal(gap.labelKey, 'ribbon.hatch.create.gap_tolerance');
  const editorGap = CONTEXTUAL_HATCH_TAB.panels.flatMap(panel => panel.items)
    .find(item => item.id === 'HATCHEDITGAP');
  assert.equal(editorGap?.action, HATCH_GAP_TOLERANCE_ACTION);
  assert.equal(editorGap?.pendingKey, undefined);
  // The token is chrome-local: the router and its display catalog know no such
  // command, so the row can never be mistaken for a document edit.
  assert.equal(HOST_NAMES.includes(HATCH_GAP_TOLERANCE_ACTION), false);
  assert.equal(COMMAND_CATALOG.some(command => command.id === HATCH_GAP_TOLERANCE_ACTION), false);
});

test('the gap copy is bilingual, parameterised and free of development wording', () => {
  const keys = [
    HATCH_GAP_APPLY_KEY, HATCH_GAP_FAILED_KEY, HATCH_GAP_HINT_KEY,
    HATCH_GAP_INVALID_KEY, HATCH_GAP_UNAVAILABLE_KEY, HATCH_GAP_LABEL_KEY,
  ];
  const DEV = /pending|not implemented|not wired|\bhost\b|placeholder|宿主|待定|占位|未实现|未接线/i;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.equal(CJK.test(en[key]), false, `en ${key} has no CJK`);
    for (const text of [zh[key], en[key]]) {
      assert.equal(REFERENCE_PRODUCT.test(text), false, `${key} names no reference product`);
      assert.equal(DEV.test(text), false, `${key} has no development wording`);
    }
  }
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  assert.deepEqual(placeholders(zh[HATCH_GAP_FAILED_KEY]), ['reason']);
  assert.deepEqual(placeholders(en[HATCH_GAP_FAILED_KEY]), ['reason']);
  // The hint states the unit, the off switch and where the value applies.
  assert.match(en[HATCH_GAP_HINT_KEY], /drawing units/i);
  assert.match(en[HATCH_GAP_HINT_KEY], /0 turns bridging off/i);
  assert.match(en[HATCH_GAP_HINT_KEY], /Enter/i);
  assert.match(zh[HATCH_GAP_HINT_KEY], /图形单位/);
  assert.match(zh[HATCH_GAP_HINT_KEY], /0 表示关闭/);
  assert.match(zh[HATCH_GAP_HINT_KEY], /回车/);
  // The label reuses the existing catalog word for the ribbon row.
  assert.equal(zh[HATCH_GAP_LABEL_KEY], '间隙公差');
  assert.equal(en[HATCH_GAP_LABEL_KEY], 'Gap Tolerance');
});

test('the field reads the host projection and writes only SETVAR HPGAPTOL on the one funnel', async () => {
  const field = await readModule('components/HatchGapToleranceField.tsx');
  assert.ok(field.includes('hatchGapToleranceValue(shell.status)'));
  assert.ok(field.includes('shell.canCommand(HATCH_GAP_ADMISSION_LINE)'));
  assert.ok(field.includes('hatchGapToleranceSetCommand(text)'));
  assert.ok(field.includes('await shell.submitCommand(line)'));
  assert.ok(field.includes('hatchGapToleranceErrorKey(text)'));
  assert.ok(field.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(field.includes('const disabled = busy || ownerBusy || !hasDocument || !hostAvailable || !admitted;'));
  assert.ok(field.includes('data-hatch-gap-input="true"'));
  assert.ok(field.includes('aria-label={label}'));
  assert.ok(field.includes('aria-invalid={error !== null ? true : undefined}'));
  assert.ok(field.includes('role="alert"'));
  assert.ok(field.includes('event.key === \'Enter\''));
  assert.ok(field.includes('event.key === \'Escape\''));
  assert.ok(field.includes('event.preventDefault();'));
  assert.ok(field.includes('event.stopPropagation();'));
  assert.equal(/cad_command|invoke\s*\(|localStorage|sessionStorage/.test(field), false,
    'no direct IPC or extra storage');
  assert.equal(CJK.test(field), false, 'no hardcoded CJK in the field');
});

test('both HATCH surfaces render the same live field and the Edit dialog lets Escape cancel its draft', async () => {
  const panel = await readModule('components/ToolOptionsPanel.tsx');
  assert.ok(panel.includes('<HatchGapToleranceField showLabel />'));
  assert.ok(panel.includes('{hatch ? ('));
  const dialog = await readModule('components/HatchEditDialog.tsx');
  assert.ok(dialog.includes('<HatchGapToleranceField disabled={busy || !hasDocument} />'));
  assert.ok(dialog.includes('<Row label={t(\'ribbon.hatch.create.gap_tolerance\')}>'));
  assert.equal(dialog.includes("pendingLabel('gapTolerance')"), false,
    'the old disabled gap placeholder is gone');
  assert.ok(dialog.includes("event.target.closest('[data-hatch-gap-input]') !== null"));
  // The dialog's own OK assemble path is untouched: no SETVAR is smuggled into
  // the HATCHEDIT plan.
  const model = await readModule('cad/hatch-edit.ts');
  assert.equal(model.includes('HPGAPTOL'), false);
});

test('the Gap Tolerance dialog is chrome-local, mounted once, and focuses the field', async () => {
  const dialog = await readModule('components/HatchGapToleranceDialog.tsx');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="hatch-gap-heading"'));
  assert.ok(dialog.includes('export function openHatchGapTolerance()'));
  assert.ok(dialog.includes('export function closeHatchGapTolerance()'));
  assert.ok(dialog.includes('export function HatchGapToleranceHost()'));
  assert.ok(dialog.includes('useSyncExternalStore'));
  assert.ok(dialog.includes('<HatchGapToleranceField autoFocus onApplied={onClose} />'));
  assert.ok(dialog.includes("if (event.key !== 'Escape') return;"));
  assert.ok(dialog.includes('window.addEventListener(\'keydown\', onKeyDown);'),
    'Escape bubbles to the dialog only after the field cancels its draft');
  assert.equal(/cad_command|invoke\s*\(|localStorage|sessionStorage/.test(dialog), false,
    'no direct IPC or extra storage');
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK in the dialog');
  const dispatcher = await readModule('components/item-unavailable.tsx');
  assert.ok(dispatcher.includes('if (item.action === HATCH_GAP_TOLERANCE_ACTION) {'));
  assert.ok(dispatcher.includes('openHatchGapTolerance();'));
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('<HatchGapToleranceHost />'));
});
