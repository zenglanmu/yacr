// Dimension Style Manager model + bare DIMSTYLE selector + status projection.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { dimStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  DIM_STYLE_BOOLEAN_FIELDS,
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_FIELD_VARIABLES,
  DIM_STYLE_FIELDS,
  DIM_STYLE_LIST_FILTERS,
  DIM_STYLE_PREVIEW_FIELDS,
  DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS,
  DIM_STYLE_FRACTION_FORMAT_OPTIONS,
  DIM_STYLE_SELECT_FIELDS,
  DIM_STYLE_UNIT_FORMAT_OPTIONS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleApplyCenterMarkKind,
  dimStyleApplyFitOption,
  dimStyleApplyTextAlignment,
  dimStyleCenterMarkKind,
  dimStyleDeleteBlockReason,
  dimStyleDeleteCommand,
  dimStyleDeleteReasonKey,
  dimStyleDraft,
  dimStyleFieldDescriptionKey,
  dimStyleFieldErrorKey,
  dimStyleFieldInputMode,
  dimStyleFieldKind,
  dimStyleFieldLabelKey,
  dimStyleFitOption,
  dimStyleIsStandard,
  dimStyleListFilterPending,
  dimStyleUsageCountsKnown,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
  dimStyleTextAlignment,
  filterDimStyleRows,
  isDimensionStyleDialogCommand,
} from '../src/properties/dimension-style.ts';
import {
  DIM_STYLE_LAYOUT_FIELDS,
  DIM_STYLE_PENDING_ENTRIES,
  DIM_STYLE_TAB_LAYOUT,
  DIM_STYLE_TABS,
  dimStyleFieldGroup,
  dimStyleFieldTab,
  dimStyleTabFields,
  dimStyleTabLayout,
  dimStyleTabPending,
} from '../src/properties/dimension-style-layout.ts';
import {
  dimStyleCompareDisplayValue,
  dimStyleCompareRows,
  dimStyleCompareText,
} from '../src/properties/dimension-style-compare.ts';
import { baseStatus, en, styleRow, zh } from "./bare-dialog.ts";

test('manager and modify follow the official widths, right-click menu and neutral pending state', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const modifyA2 = await readModule('components/DimensionStyleModifyA2.tsx');
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  const css = await readModule('components/dimension-style.css');
  const layout = await readModule('properties/dimension-style-layout.ts');
  assert.ok(css.includes('.dim-style--manager { width: min(521px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('.dim-style--modify { width: min(566px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('.dim-style--compare { width: min(580px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('overflow-wrap: anywhere'), 'long names and labels wrap in the narrow layout');

  // Rename/Delete live in the row shortcut menu, and both dispatch the real commands.
  assert.ok(dialog.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(dialog.includes('onContextMenu={event => { openRowMenu(style, event); }}'));
  assert.ok(dialog.includes('openRowMenuFromKeyboard'));
  assert.ok(dialog.includes("id: 'rename'"));
  assert.ok(dialog.includes("key: 'dim_style.rename'"));
  assert.ok(dialog.includes("id: 'delete'"));
  assert.ok(dialog.includes("key: 'dim_style.delete'"));
  assert.ok(dialog.includes('pendingKey: dimStyleDeleteReasonKey(reason)'));
  assert.ok(dialog.includes('dimStyleRenameCommand(selectedStyle.name, next)'));
  assert.ok(dialog.includes('dimStyleDeleteCommand(selectedStyle.name)'));
  assert.ok(dialog.includes('dimStyleSetCommand(selectedStyle.name)'));
  assert.ok(dialog.includes('dimStyleNewCommand(name, newBase || null)'));
  assert.ok(dialog.includes('openCompare'));
  assert.equal(dialog.includes('dim-style__actions-secondary'), false,
    'Rename/Delete are no longer permanent list buttons');
  assert.equal(dialog.includes('dim-style__badge'), false, 'the Current badge is gone');
  assert.ok(dialog.includes("t('dim_style.current_style'"), 'the current style name stays visible');
  assert.ok(dialog.includes('aria-haspopup="menu"'));
  assert.ok(dialog.includes('aria-current={style.current ?'));

  // Pending controls stay disabled with a neutral title; no badge, no dev note, no suffix.
  assert.equal(dialog.includes('pending_badge'), false);
  assert.equal(modify.includes('pending_badge'), false);
  assert.ok(dialog.includes("title={t('dim_style.pending_tip')}"));
  assert.ok(modify.includes("title={t('dim_style.pending_tip')}"));
  assert.ok(modify.includes("entry.reference ?? '—'"));
  assert.ok(dialog.includes("const pending = dimStyleListFilterPending(filter.id, styles);"));
  assert.equal(dialog.includes('t(filter.labelKey)} ({'), false, 'filter labels carry no suffix');
  assert.equal(en['dim_style.pending_tip'], 'Unavailable');
  assert.equal(zh['dim_style.pending_tip'], '当前不可用');
  for (const key of ['dim_style.pending_tip']) {
    assert.ok(en[key].length <= 24, key);
    assert.ok(zh[key].length <= 24, key);
    assert.equal(/not model|this build|未建模|本构建|pending/i.test(en[key]), false, key);
  }

  // No visible development notes remain in either view or in the A2 panels.
  for (const source of [dialog, modify, modifyA2, compare, layout]) {
    assert.equal(/AutoCAD|2024/.test(source), false, 'no reference product name');
  }
  for (const key of [
    'dim_style.hint', 'dim_style.current', 'dim_style.preview_note',
    'dim_style.manager_pending_note', 'dim_style.pending_badge', 'dim_style.pending_note',
    'dim_style.new_pending_note', 'dim_style.reset_note', 'dim_style.list_pending',
    'dim_style.center_mark.note', 'dim_style.postfix.note',
  ]) {
    assert.equal([dialog, modify, modifyA2, layout].some(source => source.includes(`'${key}'`)),
      false, key);
    assert.equal(en[key], undefined, `en:${key}`);
    assert.equal(zh[key], undefined, `zh:${key}`);
  }
  assert.deepEqual(Object.keys(en).filter(key => key.startsWith('dim_style.note.')), []);
  assert.deepEqual(Object.keys(zh).filter(key => key.startsWith('dim_style.note.')), []);
  for (const source of [dialog, modify, modifyA2]) {
    assert.equal(/dim_style\.note\./.test(source), false, 'no field development note keys');
    assert.equal(source.includes('dim-style__pending-tag'), false);
    assert.equal(source.includes('dim-style__pending-note'), false);
  }
});

test('dimension style i18n covers official tabs, groups, pending fields and compare keys', () => {
  const required = [
    'dim_style.current_style', 'dim_style.list', 'dim_style.xrefs', 'dim_style.preview_of',
    'dim_style.list_in_use_empty',
    'dim_style.description', 'dim_style.description.current',
    'dim_style.description.other', 'dim_style.description.same', 'dim_style.modify',
    'dim_style.override', 'dim_style.compare', 'dim_style.help',
    'dim_style.pending_tip',
    'dim_style.copy_of', 'dim_style.start_with', 'dim_style.annotative', 'dim_style.use_for',
    'dim_style.use_for_all', 'dim_style.continue', 'dim_style.new_title',
    'dim_style.modify_title', 'dim_style.tabs_label', 'dim_style.ok',
    'dim_style.center_mark.type', 'dim_style.center_mark.none', 'dim_style.center_mark.mark',
    'dim_style.center_mark.line',
    'dim_style.alignment.horizontal', 'dim_style.alignment.aligned', 'dim_style.alignment.iso',
    'dim_style.alignment.mixed', 'dim_style.fit_options.either', 'dim_style.fit_options.arrows',
    'dim_style.fit_options.text', 'dim_style.fit_options.both', 'dim_style.fit_options.between',
    'dim_style.fit_options.custom', 'dim_style.unit_format.custom',
    'dim_style.compare.title', 'dim_style.compare.heading', 'dim_style.compare.with',
    'dim_style.compare.summary', 'dim_style.compare.description', 'dim_style.compare.variable',
    'dim_style.compare.no_diff', 'dim_style.compare.copy', 'dim_style.compare.copied',
    'dim_style.compare.copy_failed', 'dim_style.compare.clipboard_unavailable',
    'dim_style.compare.readonly', 'dim_style.fraction_format.horizontal',
    'dim_style.fraction_format.diagonal', 'dim_style.fraction_format.not_stacked',
    'dim_style.arrow.default', 'dim_style.option.custom',
  ];
  for (const key of required) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
  }
  for (const tab of DIM_STYLE_TABS) {
    assert.ok(en[tab.labelKey]?.trim().length > 0, tab.labelKey);
    assert.ok(zh[tab.labelKey]?.trim().length > 0, tab.labelKey);
    for (const group of dimStyleTabLayout(tab.id).groups) {
      assert.ok(en[group.labelKey]?.trim().length > 0, group.labelKey);
      assert.ok(zh[group.labelKey]?.trim().length > 0, group.labelKey);
    }
  }
  for (const field of DIM_STYLE_ALL_FIELDS) {
    const labelKey = dimStyleFieldLabelKey(field);
    const descriptionKey = dimStyleFieldDescriptionKey(field);
    assert.ok(en[labelKey]?.trim().length > 0, labelKey);
    assert.ok(zh[labelKey]?.trim().length > 0, labelKey);
    assert.ok(en[descriptionKey]?.trim().length > 0, descriptionKey);
    assert.ok(zh[descriptionKey]?.trim().length > 0, descriptionKey);
  }
  for (const option of DIM_STYLE_UNIT_FORMAT_OPTIONS) {
    assert.ok(en[`dim_style.unit_format.${option}`]?.trim().length > 0, option);
    assert.ok(zh[`dim_style.unit_format.${option}`]?.trim().length > 0, option);
  }
  for (const option of [...DIM_STYLE_FRACTION_FORMAT_OPTIONS, ...DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS]) {
    assert.ok(en[option.labelKey]?.trim().length > 0, `en:${option.labelKey}`);
    assert.ok(zh[option.labelKey]?.trim().length > 0, `zh:${option.labelKey}`);
  }
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of [
    'dim_style.current_style', 'dim_style.preview_of', 'dim_style.modify_title',
    'dim_style.description.other', 'dim_style.description.same', 'dim_style.copy_of',
    'dim_style.unit_format.custom', 'dim_style.compare.summary',
    'dim_style.compare.no_diff', 'dim_style.compare.copy_failed', 'dim_style.option.custom',
  ]) {
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), key);
  }
});
