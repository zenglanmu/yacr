// Round 183 Model Info > Units page display split structure.
//
// The dialog keeps the editable Units draft, busy and error state plus the
// awaiting UNITS submit funnel; the extracted Units page owns only the display
// markup and calls the callbacks it receives. This suite pins the named export,
// the import set, the prop wiring, state ownership, the display-only boundary,
// the DOM order and the line-count band.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

function importsOf(source) {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Units page is a named display module imported and rendered by the dialog', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');

  assert.match(page, /export function ConceptModelInfoUnitsPage\(/);
  assert.equal(
    (page.match(/export function ConceptModelInfoUnitsPage\b/g) ?? []).length,
    1,
    'the Units page export is defined once',
  );
  assert.match(page, /export interface ConceptModelInfoUnitsOption\b/);
  assert.ok(page.includes('function UnitsSelect('));
  assert.equal(page.includes('function UnitsPage('), false, 'the dialog wrapper stays in the dialog');

  assert.ok(
    dialog.includes(
      "import { ConceptModelInfoUnitsPage } from './ConceptModelInfoUnitsPage.tsx';",
    ),
  );
  assert.ok(
    dialog.includes(
      "import type { ConceptModelInfoUnitsOption } from './ConceptModelInfoUnitsPage.tsx';",
    ),
  );
  assert.ok(dialog.includes('<ConceptModelInfoUnitsPage'));
  assert.match(dialog, /function UnitsPage\(/);
  assert.ok(dialog.includes('return <UnitsPage t={t} status={status} />;'));
  assert.ok(dialog.includes("case 'units':"));

  // The dialog passes the state-derived view and callbacks down as props.
  for (const prop of [
    't={t}',
    'activeDraft={activeDraft}',
    'disabled={disabled}',
    'applyDisabled={applyDisabled}',
    'applyTitle={applyTitle}',
    'unavailableTitle={unavailableTitle}',
    'unavailableOptions={UNAVAILABLE_OPTIONS}',
    'precisionOptions={UNIT_PRECISION_OPTIONS}',
    'lengthFormatOptions={lengthFormatOptions}',
    'lengthUnitOptions={lengthUnitOptions}',
    'angleFormatOptions={angleFormatOptions}',
    'directionOptions={directionOptions}',
    'emptyKey={emptyKey}',
    'planErrorKey={plan?.errorKey ?? null}',
    'submitError={error}',
    'busy={busy}',
    'onUpdate={update}',
    'onApply={applyUnits}',
  ]) {
    assert.ok(dialog.includes(prop), `the dialog must pass ${prop}`);
  }
});

test('the Units page import set stays display-only and explicit', async () => {
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  assert.deepEqual(importsOf(page), [
    '../../cad/units-dialog.ts',
    '../../i18n.ts',
    './ConceptModelInfoControls.tsx',
  ]);
  for (const typeImport of [
    "import type { Translator } from '../../i18n.ts';",
    "import type { UnitsDraft } from '../../cad/units-dialog.ts';",
  ]) {
    assert.ok(page.includes(typeImport), typeImport);
  }
  for (const target of importsOf(page)) {
    if (target.startsWith('.')) {
      assert.match(target, /\.(ts|tsx)$/, `${target} needs an explicit extension`);
    }
  }
  for (const forbidden of [
    'ConceptModelInfoDialog',
    'model-info-dialog',
    'useState',
    'useEffect',
    'useSyncExternalStore',
    'useRef',
    'useShell',
    'submitCommand',
    'runCommand',
    'invoke(',
    'localStorage',
    'sessionStorage',
    '@tauri-apps',
    'cad_command',
  ]) {
    assert.ok(!page.includes(forbidden), `the Units page must stay display-only: ${forbidden}`);
  }
  assert.ok(page.includes('onUpdate('), 'edits flow through the update callback');
  assert.ok(page.includes('onClick={() => { void onApply(); }}'), 'Apply calls the callback');

  // Helpers stay unaware of the extracted page, so there is no cycle.
  for (const helperName of [
    'model-info.ts',
    'model-info-dialog.ts',
    'model-info-units.ts',
    'ConceptModelInfoControls.tsx',
  ]) {
    const helper = await readModule(`domains/concept/${helperName}`);
    assert.ok(
      !helper.includes('ConceptModelInfoUnitsPage'),
      `${helperName}: no cycle to the Units page`,
    );
  }
});

test('the dialog keeps the Units draft, busy, error and submit funnel state', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');

  // The wrapper owns the three local states and the real UNITS funnel.
  for (const needle of [
    'const [draft, setDraft] = useState<UnitsDraft | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'const activeDraft = draft ?? modelInfoUnitsDraft(units);',
    'const plan = modelInfoUnitsPlan(units, activeDraft);',
    'const editable = modelInfoUnitsEditable(hasDocument, units);',
    'const disabled = busy || !editable || activeDraft === null;',
    'const applyDisabled = modelInfoUnitsApplyDisabled(editable, plan, busy);',
    'function update<K extends keyof UnitsDraft>(field: K, value: UnitsDraft[K]) {',
    'const seed = unitsDraft(units);',
    'setDraft(previous => ({ ...(previous ?? seed), [field]: value }));',
    'setError(null);',
    'for (const line of plan.commands) await shell.submitCommand(line);',
    'setDraft(null);',
    "t('units_dialog.error.failed'",
    'setBusy(false);',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  assert.equal(
    (dialog.match(/const \[[^\]]+\] = useState/g) ?? []).length,
    3,
    'the Units page keeps exactly its three state hooks',
  );

  // The display module owns no state, refs, effects or store subscriptions.
  for (const forbidden of ['useState', 'useRef', 'useEffect', 'useSyncExternalStore']) {
    assert.equal(page.includes(forbidden), false, `the Units page must own no ${forbidden}`);
  }
  assert.equal(page.includes('shell.'), false, 'the display page never reaches the shell');
});

test('the Units page keeps the exact control, markup order and empty states', async () => {
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');

  // The empty-state keys stay chosen by the dialog and rendered by the page.
  assert.ok(dialog.includes("'units_dialog.no_document'"));
  assert.ok(dialog.includes("'concept.model_info.units.unavailable'"));
  assert.ok(dialog.includes('const emptyKey = !hasDocument'));
  assert.ok(page.includes('{emptyKey !== null ? ('));
  assert.ok(page.includes('className="concept-model-info__empty"'));
  assert.ok(page.includes('{t(emptyKey)}'));

  // The controls appear in their original order with the original classes.
  const order = [
    'concept.model_info.units.format',
    'concept.model_info.units.length_format',
    'concept.model_info.units.length_unit',
    'concept.model_info.units.area',
    'concept.model_info.units.volume',
    'concept.model_info.units.precision',
    'concept.model_info.units.enable_length_snapping',
    'concept.model_info.units.angle',
    'concept.model_info.units.angle_format',
    'concept.model_info.units.angle_precision',
    'concept.model_info.units.angle_direction',
    'units_dialog.direction_degrees',
    'units_dialog.clockwise',
    'concept.model_info.units.enable_angle_snapping',
    'concept-model-info__units-actions',
    'concept.model_info.units.apply',
    'concept.model_info.units.apply_note',
  ];
  let previous = -1;
  for (const needle of order) {
    const at = page.indexOf(needle);
    assert.ok(at > previous, `${needle} keeps its original position`);
    previous = at;
  }
  for (const needle of [
    '<label className="concept-model-info__field" title={disabled ? title : undefined}>',
    'className="concept-model-info__select"',
    'aria-label={t(labelKey)}',
    'onChange={event => onChange?.(event.target.value)}',
    'disabled={disabled}',
    'title={disabled ? title : undefined}',
    'aria-busy={busy || undefined}',
    'disabled={applyDisabled}',
    'title={applyTitle}',
    'className="concept-model-info__input"',
    'inputMode="decimal"',
    'className={`concept-model-info__check${disabled ? \' is-disabled\' : \'\'}`}',
    'className="concept-model-info__error" role="alert"',
  ]) {
    assert.ok(page.includes(needle), needle);
  }
  // The area and volume selects stay disabled with no invented value.
  const areaStart = page.indexOf('labelKey="concept.model_info.units.area"');
  const areaEnd = page.indexOf('/>', areaStart);
  const area = page.slice(areaStart, areaEnd);
  assert.ok(area.includes('value=""'));
  assert.ok(area.includes('disabled'));
  assert.ok(area.includes('options={unavailableOptions}'));
  const volumeStart = page.indexOf('labelKey="concept.model_info.units.volume"');
  const volumeEnd = page.indexOf('/>', volumeStart);
  const volume = page.slice(volumeStart, volumeEnd);
  assert.ok(volume.includes('value=""'));
  assert.ok(volume.includes('disabled'));
  assert.ok(volume.includes('options={unavailableOptions}'));
});

test('the Units split files stay under the ceilings, unbranded and CJK-free', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const dialogLines = dialog.split('\n').length;
  const pageLines = page.split('\n').length;
  const hookLines = hook.split('\n').length;
  assert.ok(dialogLines >= 180, `dialog has ${dialogLines} lines, expected >= 180`);
  assert.ok(dialogLines <= 280, `dialog has ${dialogLines} lines, expected <= 280`);
  assert.ok(hookLines < 1000, `useModelInfoDialog.ts has ${hookLines} lines`);
  assert.ok(pageLines < 1000, `the Units page has ${pageLines} lines`);
  assert.ok(pageLines >= 150, `the Units page has ${pageLines} lines, expected >= 150`);
  for (const [name, source] of [
    ['ConceptModelInfoDialog.tsx', dialog],
    ['ConceptModelInfoUnitsPage.tsx', page],
    ['useModelInfoDialog.ts', hook],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
});
