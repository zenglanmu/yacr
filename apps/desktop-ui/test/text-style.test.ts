// Text Style dialog model + bare STYLE selector contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { textStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { textStyleSetCommand } from '../src/ribbon/gallery.ts';
import {
  TEXT_STYLE_PENDING_GROUPS,
  TEXT_STYLE_PREVIEW_SAMPLE,
  isTextStyleDialogCommand,
  normalizeTextStyleKeys,
  textStyleCurrentCommand,
  textStyleCurrentName,
  textStyleDeleteCommand,
  textStyleInitialName,
  textStyleIsCurrent,
  textStyleKeyErrorKey,
  textStyleKeysCommand,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
  textStyleSetCurrentPlan,
} from '../src/properties/text-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const styleRow = { name: 'Standard', resourceKeys: [] };
const titled = { name: 'Title', resourceKeys: ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf'] };

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare STYLE is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isTextStyleDialogCommand('STYLE'), true);
  assert.equal(isTextStyleDialogCommand(' style '), true);
  assert.equal(isTextStyleDialogCommand('STYLE NEW Title Standard'), false);
  assert.equal(isTextStyleDialogCommand('-STYLE'), false);
  assert.deepEqual(localSelectorFor('STYLE', 'desktop'), { kind: 'textStyle' });
  assert.deepEqual(localSelectorFor(' style ', 'mobile'), { kind: 'textStyle' });
  assert.equal(localSelectorFor('STYLE NEW Title', 'desktop'), null);
  assert.equal(localSelectorFor('-STYLE', 'desktop'), null);
  for (const argument of [
    '?', 'LIST', 'NEW Title', 'NEW Title Standard', 'RENAME Title Heading',
    'DELETE Title', 'SET Title FONT fonts/a.ttf', 'SET Title KEYS fonts/a.ttf,fonts/b.ttf',
    'MODIFY Title ADDKEY fonts/a.ttf',
  ]) {
    assert.equal(ARGUMENT_COMMANDS.STYLE.parse(argument), true, argument);
    assert.equal(ARGUMENT_COMMANDS['-STYLE'].parse(argument), true, argument);
  }
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse('NEW'), false);
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse('SET Title FONT'), false);
  const typed = 'STYLE NEW Title Standard';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'style names keep typed case');
});

test('text style name validation and command builders mirror the host grammar', () => {
  assert.equal(textStyleNameErrorKey('', []), 'text_style.error.required');
  assert.equal(textStyleNameErrorKey('a"b', []), 'text_style.error.invalid_name');
  assert.equal(textStyleNameErrorKey('standard', ['Standard']), 'text_style.error.duplicate');
  assert.equal(textStyleNameErrorKey('Standard', ['Standard'], 'Standard'), null);
  assert.equal(textStyleNewCommand('Title', 'Standard'), 'STYLE NEW Title Standard');
  assert.equal(textStyleNewCommand('My Style', 'Standard'), 'STYLE NEW "My Style" Standard');
  assert.equal(textStyleNewCommand('Title'), 'STYLE NEW Title');
  assert.equal(textStyleRenameCommand('Title', 'Heading'), 'STYLE RENAME Title Heading');
  assert.equal(textStyleRenameCommand('My Style', 'Dash Copy'), 'STYLE RENAME "My Style" "Dash Copy"');
  assert.equal(textStyleDeleteCommand('Title'), 'STYLE DELETE Title');
  assert.equal(textStyleDeleteCommand('a"b'), null);
});

test('text style key editing validates tokens and builds one KEYS command', () => {
  assert.equal(textStyleKeyErrorKey(''), 'text_style.error.key_required');
  assert.equal(textStyleKeyErrorKey('fonts/a b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a,b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a\n.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/noto-sans.ttf'), null);
  assert.deepEqual(normalizeTextStyleKeys([' a ', 'b', 'a', '']), ['a', 'b']);
  const same = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf']);
  assert.equal(same.changed, false);
  const added = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf', 'fonts/extra.ttf']);
  assert.equal(added.changed, true);
  assert.equal(added.errorKey, null);
  assert.deepEqual(added.keys, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf', 'fonts/extra.ttf']);
  assert.equal(textStyleKeysCommand('Title', added.keys),
    'STYLE SET Title KEYS fonts/noto-sans.ttf,fonts/noto-bold.ttf,fonts/extra.ttf');
  assert.equal(textStyleKeysCommand('Title', []), 'STYLE SET Title KEYS ""');
  assert.equal(textStyleKeysCommand('My Style', ['fonts/a.ttf']), 'STYLE SET "My Style" KEYS fonts/a.ttf');
  assert.equal(textStyleKeysCommand('Title', ['fonts/a b.ttf']), null);
  const invalid = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'bad key']);
  assert.equal(invalid.errorKey, 'text_style.error.key_invalid');
  assert.equal(invalid.changed, false);
});

test('textStyles status rows parse strictly and tolerate older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, textStyles: [styleRow, titled] });
  assert.equal(textStylesOf(status).length, 2);
  assert.deepEqual(textStylesOf(status)[1].resourceKeys, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf']);
  assert.equal(textStyleRows({ textStyles: [styleRow] }).length, 1);
  assert.equal(textStyleRows(null).length, 0);
  assert.equal(textStylesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...styleRow, name: '' },
    { ...styleRow, resourceKeys: 'fonts/a.ttf' },
    { ...styleRow, resourceKeys: [''] },
    { ...styleRow, resourceKeys: [7] },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, textStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the current text style comes from currentProperties, never from a local mirror', () => {
  assert.equal(textStyleCurrentName(null), null);
  assert.equal(textStyleCurrentName({}), null);
  assert.equal(textStyleCurrentName({ currentProperties: { colorAci: 256 } }), null);
  const status = parseCadStatus({
    ...baseStatus,
    textStyles: [styleRow, titled],
    currentProperties: { colorAci: 256, textStyle: 'Title', textStyleOptions: ['Standard', 'Title'] },
  });
  assert.equal(textStyleCurrentName(status), 'Title');
  assert.equal(textStyleIsCurrent('title', 'Title'), true);
  assert.equal(textStyleIsCurrent('Standard', 'Title'), false);
  assert.equal(textStyleIsCurrent('Title', null), false);
  assert.equal(textStyleInitialName([styleRow, titled], 'Title'), 'Title');
  assert.equal(textStyleInitialName([styleRow, titled], 'Missing'), 'Standard');
  assert.equal(textStyleInitialName([], 'Title'), null);
});

test('Set Current builds SETVAR TEXTSTYLE through the ribbon spelling and disables non-applicable states', () => {
  const ready = textStyleSetCurrentPlan('Title', 'Standard');
  assert.equal(ready.enabled, true);
  assert.equal(ready.reasonKey, null);
  assert.equal(ready.command, 'SETVAR TEXTSTYLE Title');
  assert.equal(textStyleSetCurrentPlan('My Style', 'Standard').command, 'SETVAR TEXTSTYLE My Style');
  assert.equal(textStyleCurrentCommand('Title'), textStyleSetCommand('Title'));
  const current = textStyleSetCurrentPlan('Standard', 'Standard');
  assert.equal(current.enabled, false);
  assert.equal(current.reasonKey, 'text_style.set_current.already_current');
  assert.equal(current.command, 'SETVAR TEXTSTYLE Standard');
  const unknown = textStyleSetCurrentPlan('Title', null);
  assert.equal(unknown.enabled, false);
  assert.equal(unknown.reasonKey, 'text_style.set_current.no_current');
  const invalid = textStyleSetCurrentPlan('bad\nname', 'Standard');
  assert.equal(invalid.enabled, false);
  assert.equal(invalid.reasonKey, 'text_style.set_current.invalid_name');
  assert.equal(invalid.command, null);
  const none = textStyleSetCurrentPlan(null, 'Standard');
  assert.equal(none.enabled, false);
  assert.equal(none.reasonKey, 'text_style.set_current.no_selection');
});

test('pending Font / Size / Effects fields follow the reference order and are all unmodelled placeholders', () => {
  assert.equal(TEXT_STYLE_PREVIEW_SAMPLE, 'AaBb123');
  assert.deepEqual(TEXT_STYLE_PENDING_GROUPS.map(group => group.id), ['font', 'size', 'effects']);
  assert.deepEqual(
    TEXT_STYLE_PENDING_GROUPS.flatMap(group => group.fields.map(field => field.id)),
    ['fontName', 'fontStyle', 'useBigFont', 'annotative', 'matchOrientation', 'height',
      'upsideDown', 'backwards', 'vertical', 'widthFactor', 'obliqueAngle'],
  );
  const controls = Object.fromEntries(
    TEXT_STYLE_PENDING_GROUPS.flatMap(group => group.fields.map(field => [field.id, field.control])),
  );
  assert.equal(controls.fontName, 'select');
  assert.equal(controls.fontStyle, 'select');
  assert.equal(controls.useBigFont, 'checkbox');
  assert.equal(controls.annotative, 'checkbox');
  assert.equal(controls.matchOrientation, 'checkbox');
  assert.equal(controls.height, 'text');
  assert.equal(controls.upsideDown, 'checkbox');
  assert.equal(controls.backwards, 'checkbox');
  assert.equal(controls.vertical, 'checkbox');
  assert.equal(controls.widthFactor, 'text');
  assert.equal(controls.obliqueAngle, 'text');
  const references = Object.fromEntries(
    TEXT_STYLE_PENDING_GROUPS.flatMap(group => group.fields.map(field => [field.id, field.reference])),
  );
  assert.equal(references.fontName, 'Arial');
  assert.equal(references.fontStyle, 'Regular');
  assert.equal(references.height, '0.0000');
  assert.equal(references.widthFactor, '1.0000');
  assert.equal(references.obliqueAngle, '0');
  for (const catalog of [zh, en]) {
    for (const group of TEXT_STYLE_PENDING_GROUPS) {
      assert.equal(typeof catalog[group.labelKey], 'string', group.labelKey);
      for (const field of group.fields) {
        assert.equal(typeof catalog[field.labelKey], 'string', field.labelKey);
        assert.equal(typeof catalog[field.pendingKey], 'string', field.pendingKey);
      }
    }
  }
});

test('the Text Style dialog follows the reference layout with real and pending fields', async () => {
  const dialog = await readModule('components/TextStyleDialog.tsx');
  const model = await readModule('properties/text-style.ts');
  const css = await readModule('components/text-style.css');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes("role=\"dialog\""));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="text-style-heading"'));
  assert.ok(dialog.includes('textStyleRows(shell.status)'));
  assert.ok(dialog.includes('textStyleCurrentName(shell.status)'));
  assert.ok(dialog.includes('textStyleModifyPlan(selectedStyle, keys)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await shell.submitCommand(currentPlan.command)'));
  assert.ok(dialog.includes('textStyleSetCurrentPlan(selectedStyle?.name ?? null, current)'));
  assert.ok(dialog.includes("import './text-style.css'"));
  assert.ok(dialog.includes('TEXT_STYLE_PENDING_GROUPS.map'));
  assert.ok(dialog.includes('TEXT_STYLE_PREVIEW_SAMPLE'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('readOnly'));
  assert.ok(dialog.includes('onPointerDown'));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));
  assert.ok(dialog.includes("t('ribbon.current_text_style.current', { style: current })"));
  assert.ok(dialog.includes("t('text_style.current_unknown')"));
  // The footer keeps the reference button order: Apply, Cancel, Help.
  const applyAt = dialog.indexOf("t('text_style.apply')");
  const cancelAt = dialog.indexOf("t('dialog.options.cancel')", applyAt);
  const helpAt = dialog.indexOf("t('text_style.help')", cancelAt);
  assert.ok(applyAt >= 0 && cancelAt > applyAt && helpAt > cancelAt);
  assert.ok(dialog.includes("disabled data-pending=\"true\" title={t('text_style.pending.help')}"));
  // The side buttons keep the reference order: Set Current, New..., Delete.
  const setAt = dialog.indexOf("t('text_style.set_current')");
  const newAt = dialog.indexOf("t('text_style.new')", setAt);
  const delAt = dialog.indexOf("t('text_style.delete')", newAt);
  assert.ok(setAt >= 0 && newAt > setAt && delAt > newAt);
  // No hardcoded CJK in the dialog, model or stylesheet; no product name in copy.
  for (const text of [dialog, model, css]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(text), false, 'no hardcoded CJK');
    assert.equal(/AutoCAD|2024/.test(text), false, 'no reference product name');
  }
  // Every literal t('...') key the dialog uses exists in both catalogs.
  for (const match of dialog.matchAll(/\bt\('([a-zA-Z0-9_.]+)'/g)) {
    const key = match[1];
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
  for (const key of [
    'text_style.title', 'text_style.styles', 'text_style.hint', 'text_style.current_unknown',
    'text_style.current_badge', 'text_style.set_current', 'text_style.set_current.no_selection',
    'text_style.set_current.invalid_name', 'text_style.set_current.no_current',
    'text_style.set_current.already_current', 'text_style.filter.all', 'text_style.filter.label',
    'text_style.pending.filter', 'text_style.preview', 'text_style.preview.pending',
    'text_style.group.font', 'text_style.group.size', 'text_style.group.effects',
    'text_style.field.font_name', 'text_style.field.font_style', 'text_style.field.use_big_font',
    'text_style.field.annotative', 'text_style.field.match_orientation', 'text_style.field.height',
    'text_style.field.upside_down', 'text_style.field.backwards', 'text_style.field.vertical',
    'text_style.field.width_factor', 'text_style.field.oblique_angle', 'text_style.pending.tip',
    'text_style.pending.note', 'text_style.pending.help', 'text_style.help',
    'text_style.resource_keys.note', 'text_style.key_count', 'text_style.new', 'text_style.rename',
    'text_style.delete', 'text_style.delete_confirm', 'text_style.new_name', 'text_style.base_style',
    'text_style.create', 'text_style.rename_name', 'text_style.apply_rename',
    'text_style.resource_keys', 'text_style.keys_empty', 'text_style.key_placeholder',
    'text_style.add_key', 'text_style.remove_key', 'text_style.apply', 'text_style.reset',
    'text_style.no_document', 'text_style.empty', 'text_style.error.required',
    'text_style.error.invalid_name', 'text_style.error.duplicate',
    'text_style.error.key_required', 'text_style.error.key_invalid',
    'text_style.error.key_duplicate', 'text_style.error.failed',
    'draw.kind.style.hint', 'draw.kind.dashstyle.hint',
  ]) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
      assert.equal(/AutoCAD|2024/.test(catalog[key]), false, `${key} must not name the reference product`);
    }
  }
  assert.equal(en['text_style.title'], 'Text Style');
  assert.equal(zh['text_style.title'], '文字样式');
});

test('the Text Style dialog mounts through the shared chrome surface', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly textStyle: boolean'));
  assert.ok(surfaces.includes('export function openTextStyle()'));
  assert.ok(surfaces.includes('export function closeTextStyle()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.textStyle ? <TextStyleDialog onClose={closeTextStyle} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openTextStyle,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'textStyle': openTextStyle(); break;"));
  assert.equal(en['text_style.title'], 'Text Style');
});
