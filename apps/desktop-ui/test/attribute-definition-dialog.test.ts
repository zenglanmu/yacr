// Attribute Definition dialog contract (bare `ATTDEF`).
//
// The Rust lane is the authority for the write: `ATTDEF` needs a stored block
// name, a unique tag, a positive height and finite placement, and the command
// layer re-validates all of it. This suite pins the frontend surface instead:
// the bare-token routing (argument forms never intercepted), the real block
// choices, the typed line's exact spelling and quoting, the explicit refusals,
// the chrome-surface wiring and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isAttributeDefinitionArgument } from '../src/commands/argument-attribute-grammar.ts';
import {
  ATTDEF_ALIGN_BELOW_PENDING_KEY,
  ATTDEF_HELP_PENDING_KEY,
  ATTDEF_REFUSAL,
  ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY,
  ATTRIBUTE_DEFINITION_AXES,
  ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS,
  ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS,
  ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS,
  ATTRIBUTE_DEFINITION_MODES,
  attributeDefinitionBlockOptions,
  attributeDefinitionCommand,
  attributeDefinitionDraftFor,
  attributeDefinitionJustificationSelection,
  attributeDefinitionJustificationValue,
  attributeDefinitionTextStyles,
  isAttributeDefinitionDialogCommand,
} from '../src/cad/attribute-definition.ts';
import type { AttributeDefinitionDraft } from '../src/cad/attribute-definition.ts';
import {
  chromeSurfaceSnapshot,
  closeAttributeDefinition,
  openAttributeDefinition,
  openBlockAttributeManager,
  openEnhancedAttributeEditor,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { BASE, CJK, DOC, PRODUCT, commandOf, draft, en, zh } from "./bare-attdef.ts";

test('the dialog mounts the two-column layout, writes through the one funnel', async () => {
  const dialog = await readModule('components/AttributeDefinitionDialog.tsx');
  const css = await readModule('components/attribute-definition-dialog.css');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  // Two columns: Mode over Insertion Point on the left, Attribute over Text
  // Settings on the right, in that document order.
  const groupOrder = [...dialog.matchAll(/data-group="([a-z_]+)"/g)].map(match => match[1]);
  assert.deepEqual(groupOrder, ['mode', 'insertion_point', 'attribute', 'text_settings']);
  assert.ok(dialog.includes('attdef-dialog__columns'));
  const left = dialog.indexOf('data-column="left"');
  const right = dialog.indexOf('data-column="right"');
  assert.ok(left > 0 && right > left, 'the left column comes before the right column');
  assert.ok(left < dialog.indexOf('data-group="mode"'));
  assert.ok(dialog.indexOf('data-group="mode"') < dialog.indexOf('data-group="insertion_point"'));
  assert.ok(dialog.indexOf('data-group="insertion_point"') < right);
  assert.ok(right < dialog.indexOf('data-group="attribute"'));
  assert.ok(dialog.indexOf('data-group="attribute"') < dialog.indexOf('data-group="text_settings"'));
  // The stylesheet lays the two columns out side by side.
  assert.match(css, /\.attdef-dialog__columns\s*\{[^}]*display:\s*grid/s);
  assert.match(css, /\.attdef-dialog__columns\s*\{[^}]*grid-template-columns:\s*158px minmax\(0,\s*1fr\)/s);
  // The dialog width matches the compact form; the right column uses a shorter
  // label gutter for Attribute rows and a wider one for Text Settings rows, with
  // a trailing icon-button column where the form has one.
  assert.match(css, /\.attdef-dialog\s*\{[^}]*width:\s*min\(458px,\s*calc\(100vw - 32px\)\)/s);
  assert.match(css, /\.attdef-dialog__row\s*\{[^}]*grid-template-columns:\s*var\(--attdef-label-col\)\s+minmax\(0,\s*1fr\)/s);
  assert.match(css, /\.attdef-dialog__row--button\s*\{[^}]*grid-template-columns:\s*var\(--attdef-label-col\)\s+minmax\(0,\s*1fr\)\s+18px/s);
  assert.match(css, /\.attdef-dialog__group\[data-group="text_settings"\]\s+\.attdef-dialog__row\s*\{[^}]*--attdef-label-col:\s*112px/s);
  assert.match(css, /\.attdef-dialog__label::after\s*\{\s*content:\s*':';?\s*\}/s);
  // The command-preview / pending-note block styles are gone with their JSX.
  assert.equal(css.includes('attdef-dialog__preview'), false);
  assert.equal(css.includes('attdef-dialog__pending'), false);

  // Real controls: the attribute fields, text settings and block choice.
  for (const id of ['attdef-block', 'attdef-tag', 'attdef-prompt', 'attdef-default',
    'attdef-height', 'attdef-rotation', 'attdef-boundary-width',
    'attdef-justification', 'attdef-text-style']) {
    assert.ok(dialog.includes(`id="${id}"`), `missing ${id}`);
  }
  // Width factor / Oblique are not in the reference form and the two old
  // justification selects were merged into one.
  for (const id of ['attdef-width-factor', 'attdef-oblique', 'attdef-justify-h', 'attdef-justify-v']) {
    assert.equal(dialog.includes(`id="${id}"`), false, `unexpected ${id}`);
  }
  for (const key of ['attdef.field.width_factor', 'attdef.field.oblique',
    'attdef.field.justify_h', 'attdef.field.justify_v']) {
    assert.equal(dialog.includes(key), false, `unexpected ${key}`);
  }
  // Justification is one select over the combined host alignment pairs.
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.map('));
  assert.ok(dialog.includes('attributeDefinitionJustificationValue(draft.hAlign, draft.vAlign)'));
  assert.ok(dialog.includes('onChange={event => setJustification(event.target.value)}'));
  assert.ok(dialog.includes('const next = attributeDefinitionJustificationSelection(value);'));
  assert.equal(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS'), false);
  assert.equal(dialog.includes('ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS'), false);
  // The label is "Text height" and Boundary width follows Multiple lines.
  assert.equal(en['attdef.field.height'], 'Text height');
  assert.equal(zh['attdef.field.height'], '文字高度');
  assert.ok(dialog.includes('disabled={shellBusy || !draft.multipleLines}'));
  assert.ok(dialog.includes("t('attdef.hint.boundary_width')"));

  // Six real modes, no pending-mode list; Annotative is a real switch.
  assert.deepEqual(ATTRIBUTE_DEFINITION_MODES.map(mode => mode.id),
    ['invisible', 'constant', 'verify', 'preset', 'lockPosition', 'multipleLines']);
  assert.equal(ATTRIBUTE_DEFINITION_MODES.some(mode => mode.id === 'lockPosition'), true);
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_MODES.map('));
  assert.ok(dialog.includes("onChange={event => set('annotative', event.target.checked)}"));
  assert.ok(dialog.includes('id={field.id}'), 'the insertion-point fields keep their modelled ids');
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.id), ['attdef-x', 'attdef-y', 'attdef-z']);
  assert.deepEqual(ATTRIBUTE_DEFINITION_AXES.map(field => field.axis), ['x', 'y', 'z']);
  assert.ok(dialog.includes('ATTRIBUTE_DEFINITION_AXES.map('));
  assert.ok(dialog.includes('attributeDefinitionBlockOptions(status)'));
  assert.ok(dialog.includes('attributeDefinitionCommand(draft)'));
  assert.ok(dialog.includes('shell.canCommand(plan.command)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes('setError(t(plan.reasonKey))'));
  assert.ok(dialog.includes("t('attdef.error.failed', { reason: reasonText(reason) })"));
  assert.ok(dialog.includes("import './attribute-definition-dialog.css'"));
  assert.ok(dialog.includes("onChange={event => set('textStyle', event.target.value)}"));
  // Default, Text height and Rotation stay real editable inputs; only the
  // trailing icon buttons are disabled placeholders.
  assert.ok(dialog.includes("onChange={event => set('defaultValue', event.target.value)}"));
  assert.ok(dialog.includes("onChange={event => set('height', event.target.value)}"));
  assert.ok(dialog.includes("onChange={event => set('rotation', event.target.value)}"));

  // Official icon buttons: Insert Field beside Default and the pick buttons
  // beside Text height, Rotation and Boundary width. Each is a disabled
  // placeholder with a short neutral tooltip and no handler — no fake pick or
  // field insertion.
  for (const [testId, labelKey] of [
    ['attdef-insert-field', 'attdef.action.insert_field'],
    ['attdef-pick-height', 'attdef.action.pick_height'],
    ['attdef-pick-rotation', 'attdef.action.pick_rotation'],
    ['attdef-pick-width', 'attdef.action.pick_width'],
  ] as const) {
    const at = dialog.indexOf(`data-testid="${testId}"`);
    assert.ok(at > 0, `missing ${testId}`);
    const open = dialog.lastIndexOf('<IconButton', at);
    const end = dialog.indexOf('/>', at);
    assert.ok(open >= 0 && end > at, `${testId} is an IconButton`);
    const tag = dialog.slice(open, end);
    assert.ok(tag.includes(`label={t('${labelKey}')}`), `${testId} keeps its accessible label`);
    assert.ok(tag.includes("title={t('attdef.unavailable')}"), `${testId} uses the short neutral tooltip`);
    assert.ok(tag.includes('disabled'), `${testId} is disabled`);
    assert.equal(tag.includes('onClick'), false, `${testId} has no handler`);
    assert.equal(typeof en[labelKey], 'string', `en missing ${labelKey}`);
    assert.equal(typeof zh[labelKey], 'string', `zh missing ${labelKey}`);
  }

  // Disabled placeholders: Specify on-screen, Align below previous, Help.
  assert.ok(dialog.includes("t(ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY)"));
  assert.ok(dialog.includes("t(ATTDEF_ALIGN_BELOW_PENDING_KEY)"));
  assert.ok(dialog.includes("t(ATTDEF_HELP_PENDING_KEY)"));
  assert.ok(dialog.includes("t('attdef.field.specify_on_screen')"));
  assert.ok(dialog.includes("t('attdef.field.align_below')"));
  assert.ok(dialog.includes('data-pending="true"'));
  for (const key of ['attdef.pending.specify_on_screen', 'attdef.pending.align_below', 'attdef.pending.help']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }

  // Developer-note / command-preview / old pending copy is gone.
  for (const text of ['attdef.preview.label', 'attdef.note.host_verdict', 'attdef.pending.insertion',
    'attdef.pending.hint', 'attdef.pick_point', 'attdef-preview']) {
    assert.equal(dialog.includes(text), false, `stale ${text}`);
  }
  for (const key of ['attdef.preview.label', 'attdef.note.host_verdict', 'attdef.pending.insertion',
    'attdef.pending.hint', 'attdef.pick_point',
    'attdef.field.width_factor', 'attdef.field.oblique', 'attdef.field.justify_h',
    'attdef.field.justify_v', 'attdef.justification.fixed']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  for (const key of ['attdef.pending.text_settings', 'attdef.pending.justification',
    'attdef.pending.text_style', 'attdef.pending.mode', 'attdef.pending.multiple_lines']) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  // The dialog claims no creation of its own: the host verdict is on the line.
  assert.equal(dialog.includes('attdef.success'), false);
  // No developer tone in the dialog copy or the stylesheet comment.
  for (const forbidden of [/not modelled/i, /in this build/i, /this build/i, /未建模/, /本构建/, /本版本/, /本宿主/]) {
    assert.equal(forbidden.test(dialog), false, `dev tone in dialog: ${forbidden}`);
  }
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'no reference product name');
});

test('the dialog is wired through the chrome surfaces and the one funnel', async () => {
  resetChromeSurfaces();
  openAttributeDefinition();
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, true);
  openBlockAttributeManager();
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, true);
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, false, 'one chrome float at a time');
  openEnhancedAttributeEditor();
  assert.equal(chromeSurfaceSnapshot().enhancedAttributeEditor, true);
  assert.equal(chromeSurfaceSnapshot().blockAttributeManager, false);
  closeAttributeDefinition();
  assert.equal(chromeSurfaceSnapshot().attributeDefinition, false);
  resetChromeSurfaces();

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly attributeDefinition: boolean'));
  assert.ok(surfaces.includes('export function openAttributeDefinition()'));
  assert.ok(surfaces.includes('export function closeAttributeDefinition()'));
  assert.ok(surfaces.includes('if (!state.attributeDefinition) return;'), 'the close is idempotent');

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('import { AttributeDefinitionDialog }'));
  assert.ok(chrome.includes('<AttributeDefinitionDialog onClose={closeAttributeDefinition} />'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openAttributeDefinition,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isAttributeDefinitionDialogCommand(text)'));
  assert.ok(selectors.includes("case 'attributeDefinition': openAttributeDefinition(); break;"));
  assert.ok(selectors.includes('readonly openAttributeDefinition: () => void;'));
});

test('every dialog key exists in both catalogs without the reference product name', () => {
  const keys = Object.keys(en).filter(key => key.startsWith('attdef.'));
  assert.ok(keys.length >= 45, `expected the attribute-definition rows, got ${keys.length}`);
  assert.deepEqual(keys.filter(key => !(key in zh)), [], 'en/zh key sets stay identical');

  // Every key the model's tables name is a real catalog row, not a typo.
  const referenced = new Set<string>();
  for (const mode of ATTRIBUTE_DEFINITION_MODES) referenced.add(mode.labelKey);
  for (const axis of ATTRIBUTE_DEFINITION_AXES) referenced.add(axis.labelKey);
  for (const option of ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS) referenced.add(option.labelKey);
  for (const key of [
    'attdef.field.specify_on_screen',
    'attdef.field.align_below',
    'attdef.hint.boundary_width',
    ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY,
    ATTDEF_ALIGN_BELOW_PENDING_KEY,
    ATTDEF_HELP_PENDING_KEY,
  ]) referenced.add(key);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS.length, 3);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS.length, 4);
  assert.equal(ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.length, 12);
  assert.deepEqual(
    attributeDefinitionTextStyles({
      currentProperties: { textStyle: 'Standard', textStyleOptions: ['Standard', 'Header'] },
      textStyles: [{ name: 'Header', resourceKeys: [] }],
    }),
    ['Standard', 'Header'],
  );
  for (const key of referenced) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }

  // Developer tone and implementation vocabulary never reach the visible copy.
  const DEV = /not model|this build|host|未建模|本构建|本版本|本宿主|参考实现/i;
  for (const key of keys) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `product name in ${key}`);
    assert.equal(CJK.test(en[key]), false, `CJK in the English row ${key}`);
    assert.equal(DEV.test(en[key]) || DEV.test(zh[key]), false, `dev tone in ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
  }
  // Disabled placeholders use one short neutral phrase and never explain the
  // implementation or the transport.
  for (const key of [
    'attdef.unavailable',
    'attdef.pending.specify_on_screen',
    'attdef.pending.align_below',
    'attdef.pending.help',
  ]) {
    assert.equal(en[key], 'Unavailable', key);
    assert.equal(zh[key], '当前不可用', key);
  }
  for (const key of ['attdef.ok_hint', 'attdef.error.not_admitted', 'attdef.refusal.unrepresentable']) {
    assert.equal(/command line|命令行|sent|发送/i.test(`${en[key]} ${zh[key]}`), false, `transport talk in ${key}`);
  }
  assert.equal(en['attdef.ok_hint'], 'Create the attribute definition.');
  assert.equal(zh['attdef.ok_hint'], '创建属性定义。');
  assert.equal(en['attdef.action.insert_field'], 'Insert Field');
  assert.equal(zh['attdef.action.insert_field'], '插入字段');
  for (const key of ['attdef.action.pick_height', 'attdef.action.pick_rotation', 'attdef.action.pick_width']) {
    assert.ok(en[key].trim().length > 0, `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh missing ${key}`);
  }
  // The failure sentence carries its reason in both locales.
  assert.equal(en['attdef.error.failed'].includes('{reason}'), true);
  assert.equal(zh['attdef.error.failed'].includes('{reason}'), true);
});
