// Text Style dialog model + bare STYLE selector contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { fontsOf, textStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { textStyleSetCommand } from '../src/ribbon/gallery.ts';
import {
  TEXT_STYLE_ATTRIBUTE_DEFAULTS,
  TEXT_STYLE_FIELD_GROUPS,
  TEXT_STYLE_LIST_FILTERS,
  TEXT_STYLE_PREVIEW_SAMPLE,
  filterTextStyleRows,
  textStyleApplyPlan,
  textStyleAttributeAssignments,
  textStyleAttributes,
  textStyleDraft,
  textStyleDraftEdit,
  textStyleFieldChoices,
  textStyleDraftErrorKey,
  textStyleFieldVisible,
  textStyleFontList,
  textStyleFontFields,
  textStyleFontTokenErrorKey,
  isTextStyleDialogCommand,
  normalizeTextStyleKeys,
  textStyleCurrentCommand,
  textStyleCurrentName,
  textStyleDeleteCommand,
  textStyleInitialName,
  textStyleIsCurrent,
  textStyleKeyErrorKey,
  textStyleListFilterPending,
  textStyleKeysCommand,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
  textStyleSelectValues,
  textStyleSetCurrentPlan,
  textStyleUsageCountsKnown,
} from '../src/properties/text-style.ts';
import { baseStatus, en, fontAnswer, styleRow, titled, zh } from "./bare-dialog-selector-typed-forms-stay.ts";

test('the status parser accepts the projected fields and refuses a malformed row', () => {
  const ok = parseCadStatus({
    ...baseStatus,
    textStyles: [{
      name: 'Title', resourceKeys: [], fontName: 'romans.shx', bigFont: 'big.shx',
      useBigFont: true, height: 2.5, widthFactor: 0.8, obliqueAngle: 12,
      backwards: true, upsideDown: false, vertical: true, annotative: true,
      matchOrientation: true, inUse: true, usageCount: 4,
    }],
  });
  const rows = textStylesOf(ok);
  assert.equal(rows.length, 1);
  assert.equal(rows[0].inUse, true);
  assert.equal(rows[0].usageCount, 4);
  const legacy = parseCadStatus({ ...baseStatus, textStyles: [styleRow] });
  assert.equal(textStylesOf(legacy)[0].inUse, undefined);
  assert.equal(textStylesOf(legacy)[0].usageCount, undefined);
  const rejects = [
    { name: 'A', resourceKeys: [], height: -1 },
    { name: 'A', resourceKeys: [], widthFactor: 0 },
    { name: 'A', resourceKeys: [], obliqueAngle: 120 },
    { name: 'A', resourceKeys: [], height: Number.NaN },
    { name: 'A', resourceKeys: [], backwards: 'yes' },
    { name: 'A', resourceKeys: [], bigFont: 'big.shx' },
    { name: 'A', resourceKeys: [], useBigFont: true },
    { name: 'A', resourceKeys: [], matchOrientation: true },
    { name: 'A', resourceKeys: [], fontName: '' },
    { name: 'A', resourceKeys: [], inUse: true },
    { name: 'A', resourceKeys: [], usageCount: 0 },
    { name: 'A', resourceKeys: [], inUse: 'yes', usageCount: 0 },
    { name: 'A', resourceKeys: [], inUse: true, usageCount: 0 },
    { name: 'A', resourceKeys: [], inUse: false, usageCount: 1 },
    { name: 'A', resourceKeys: [], inUse: true, usageCount: -1 },
  ];
  for (const row of rejects) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, textStyles: [row] }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(row),
    );
  }
});

test('Styles list filter uses real counts and stays pending on an older host', () => {
  assert.deepEqual(TEXT_STYLE_LIST_FILTERS.map(filter => filter.id), ['all', 'inUse']);
  assert.equal(en[TEXT_STYLE_LIST_FILTERS[0].labelKey], 'All styles');
  assert.equal(en[TEXT_STYLE_LIST_FILTERS[1].labelKey], 'Styles in use');
  const legacy = [styleRow, titled];
  assert.equal(textStyleUsageCountsKnown(legacy), false);
  assert.equal(textStyleListFilterPending('all', legacy), false);
  assert.equal(textStyleListFilterPending('inUse', legacy), true);
  assert.equal(filterTextStyleRows(legacy, 'inUse').length, 2,
    'older host filter is a pending no-op');
  const rows = [
    { ...styleRow, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Note', inUse: true, usageCount: 3 },
    { ...styleRow, name: 'Title', inUse: false, usageCount: 0 },
  ];
  assert.equal(textStyleUsageCountsKnown(rows), true);
  assert.equal(textStyleListFilterPending('inUse', rows), false);
  assert.deepEqual(filterTextStyleRows(rows, 'all').map(row => row.name),
    ['Standard', 'Note', 'Title']);
  assert.deepEqual(filterTextStyleRows(rows, 'inUse').map(row => row.name), ['Note'],
    'the default/current Standard row is not included without real usage');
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
  assert.ok(dialog.includes('filterTextStyleRows(styles, listFilter)'));
  assert.ok(dialog.includes('textStyleListFilterPending'));
  assert.ok(dialog.includes("t('text_style.pending.filter')"));
  assert.ok(dialog.includes("t('text_style.filter.in_use_empty')"));
  assert.ok(dialog.includes('textStyleApplyPlan(selectedStyle, fields, keys)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await shell.submitCommand(currentPlan.command)'));
  assert.ok(dialog.includes('textStyleSetCurrentPlan(selectedStyle?.name ?? null, current)'));
  assert.ok(dialog.includes("import './text-style.css'"));
  assert.ok(dialog.includes('TEXT_STYLE_FIELD_GROUPS.map'));
  assert.ok(dialog.includes('<FieldControl'));
  assert.ok(dialog.includes('textStyleFieldVisible(field, fields.useBigFont)'));
  assert.equal(dialog.includes("field.id === 'useBigFont'"), false,
    'Use Big Font stays clickable so the Big Font Name control can appear');
  assert.ok(dialog.includes("field.id === 'matchOrientation' && !draft.annotative"));
  assert.equal(dialog.includes("t('text_style.font_tokens.note')"), false,
    'the long font-token note stays out of the manager surface');
  assert.ok(dialog.includes('void applyChanges()'));
  assert.ok(dialog.includes('TEXT_STYLE_PREVIEW_SAMPLE'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.equal(dialog.includes("t('text_style.attributes.note')"), false,
    'the long attributes note stays out of the manager surface');
  assert.equal(dialog.includes("t('text_style.pending.note')"), false,
    'the long pending note stays out of the manager surface');
  assert.equal(dialog.includes("t('text_style.hint')"), false,
    'no long hint paragraph in the manager');
  assert.equal(dialog.includes('text-style__hint'), false);
  assert.equal(dialog.includes('text-style__current-badge'), false,
    'no Current badge on the row');
  assert.equal(dialog.includes('text-style__badge'), false,
    'no resource-key count badge on the row');
  assert.equal(dialog.includes("t('text_style.current_badge')"), false);
  assert.equal(dialog.includes("t('text_style.key_count'"), false);
  assert.equal(dialog.includes('text-style-preview-note'), false,
    'the preview keeps the static sample without a pending note');
  assert.equal(dialog.includes("t('text_style.preview.pending')"), false);
  // The resource-key editor is a real extension kept collapsed inside Font.
  assert.ok(dialog.includes('<details className="text-style__resources">'));
  assert.ok(dialog.includes("t('text_style.resource_keys')"));
  assert.ok(dialog.includes("t('text_style.add_key')"));
  assert.ok(dialog.includes("t('text_style.remove_key')"));
  assert.ok(dialog.includes("t('text_style.keys_empty')"));
  // The Font / Size / Effects controls are real inputs, not read-only placeholders.
  assert.equal(dialog.includes('readOnly'), false, 'no read-only field placeholder left');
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
  // The side buttons keep the reference order: Set Current, New..., Delete,
  // then the real Rename extension in the same action column.
  const setAt = dialog.indexOf("t('text_style.set_current')");
  const newAt = dialog.indexOf("t('text_style.new')", setAt);
  const delAt = dialog.indexOf("t('text_style.delete')", newAt);
  const renameAt = dialog.indexOf("t('text_style.rename')", delAt);
  assert.ok(setAt >= 0 && newAt > setAt && delAt > newAt && renameAt > delAt);
  // Dialog width/height target the reference dialog and stay responsive.
  assert.ok(css.includes('width: min(616px, calc(100vw - 32px))'));
  assert.ok(css.includes('min-height: min(407px, calc(100vh - 32px))'));
  assert.equal(css.includes('min(700px'), false, 'the old 700px width is gone');
  // No development wording or reference product name in the user-visible copy.
  const devEn = /not model+ed|in this build|this build|this host|older host|development|official|reference placeholder|reference default|not implemented|not editable|AutoCAD|2024|\bhost\b|placeholder|snapshot/i;
  const devZh = /未建模|本构建|本宿主|开发|官方|参考占位|参考默认|未实现|宿主|AutoCAD|2024|占位|快照/;
  for (const key of Object.keys(en).filter(key => key.startsWith('text_style.'))) {
    assert.doesNotMatch(en[key], devEn, key);
    assert.doesNotMatch(zh[key], devZh, key);
  }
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
    'text_style.filter.in_use', 'text_style.filter.in_use_empty',
    'text_style.pending.filter', 'text_style.preview', 'text_style.preview.pending',
    'text_style.group.font', 'text_style.group.size', 'text_style.group.effects',
    'text_style.field.font_name', 'text_style.field.font_style', 'text_style.field.use_big_font',
    'text_style.field.annotative', 'text_style.field.match_orientation', 'text_style.field.height',
    'text_style.field.upside_down', 'text_style.field.backwards', 'text_style.field.vertical',
    'text_style.field.width_factor', 'text_style.field.oblique_angle', 'text_style.field.big_font_name',
    'text_style.font_tokens.note',
    'text_style.pending.note', 'text_style.pending.help', 'text_style.help',
    'text_style.attributes.note', 'text_style.error.font_invalid', 'text_style.error.height_invalid',
    'text_style.error.width_factor_invalid', 'text_style.error.oblique_invalid',
    'text_style.error.big_font_requires_font', 'text_style.error.use_big_font_requires_name',
    'text_style.error.match_orientation_requires_annotative',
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

test('the additive status.fonts block parses strictly and stays optional for older hosts', () => {
  const answer = fontAnswer({
    catalogEntries: 2,
    defaultFace: 'osifont.ttf',
    requested: ['osifont'],
    textNeeded: true,
    faces: [{
      key: 'osifont', file: 'osifont.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null,
    }],
  });
  const status = parseCadStatus({ ...baseStatus, fonts: answer });
  assert.deepEqual(fontsOf(status), answer);
  assert.equal(fontsOf(parseCadStatus({ ...baseStatus })), null, 'an older host omits the block');
  assert.equal(fontsOf(parseCadStatus({ ...baseStatus, fonts: null })), null);
  for (const bad of [
    { ...answer, available: 'yes' },
    { ...answer, available: false, reason: null },
    { ...answer, faces: [{ ...answer.faces[0], status: 'maybe' }] },
    { ...answer, faces: [{ ...answer.faces[0] }, { ...answer.faces[0] }] },
    { ...answer, requested: [7] },
    { ...answer, faces: 'none' },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, fonts: bad }), /CAD_STATUS_INVALID/);
  }
});

test('the host font report projects only loaded real faces into font choices', () => {
  const faces = [
    { key: 'osifont', file: 'osifont.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null },
    { key: 'bar', file: 'bar.shx', kind: 'shx', source: 'package', status: 'loaded', detail: null },
    { key: 'BAR', file: 'bar2.shx', kind: 'shx', source: 'explicit', status: 'loaded', detail: null },
    { key: '__yacr_default__', file: 'DejaVuSans.ttf', kind: 'system', source: 'system', status: 'loaded', detail: null },
    { key: 'missing', file: null, kind: 'unknown', source: 'package', status: 'unresolved', detail: null },
    { key: 'broken', file: 'broken.shx', kind: 'shx', source: 'package', status: 'failed', detail: 'bad bytes' },
    { key: 'fonts/evil.ttf', file: 'dir/evil.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null },
  ];
  const status = parseCadStatus({
    ...baseStatus,
    fonts: fontAnswer({ catalogEntries: 7, faces }),
  });
  const list = textStyleFontList(status);
  assert.equal(list.state, 'available');
  assert.equal(list.noteKey, 'text_style.fonts.note.loaded');
  assert.equal(list.reason, null);
  assert.deepEqual(list.names, ['osifont', 'bar', 'DejaVuSans.ttf'],
    'loaded only, real case-deduped tokens; failed/unresolved/path tokens are never offered');
  assert.deepEqual(list.bigFonts, ['bar'], 'only loaded SHX faces are Big Font candidates');
  assert.deepEqual(textStyleFieldChoices('fontName', list), list.names);
  assert.deepEqual(textStyleFieldChoices('bigFont', list), ['bar']);
  assert.equal(textStyleFieldChoices('fontStyle', list), null,
    'the host report carries no per-face style, so Font Style stays free text');
  assert.deepEqual(textStyleSelectValues('', list.names), list.names);
  assert.deepEqual(textStyleSelectValues('bar', list.names), list.names);
  assert.deepEqual(textStyleSelectValues('BAR', list.names), ['BAR', ...list.names],
    'a stored token differing only in case is still shown');
  assert.deepEqual(textStyleSelectValues('Stored Font', list.names), ['Stored Font', ...list.names],
    'a stored token missing from the report is kept visible');
});

test('no loaded faces, an unavailable host or an older host never fabricate font choices', () => {
  const absent = textStyleFontList({});
  assert.equal(absent.state, 'absent');
  assert.deepEqual(absent.names, []);
  assert.deepEqual(absent.bigFonts, []);
  assert.equal(absent.noteKey, 'text_style.fonts.note.absent');

  const unavailable = textStyleFontList({
    fonts: fontAnswer({ available: false, reason: 'host.fonts_unavailable' }),
  });
  assert.equal(unavailable.state, 'unavailable');
  assert.equal(unavailable.reason, 'host.fonts_unavailable');
  assert.equal(unavailable.noteKey, 'text_style.fonts.note.unavailable');
  assert.deepEqual(unavailable.names, []);

  const empty = textStyleFontList({ fonts: fontAnswer() });
  assert.equal(empty.state, 'empty');
  assert.equal(empty.noteKey, 'text_style.fonts.note.empty');
  assert.deepEqual(empty.names, []);

  const onlyFailed = textStyleFontList({
    fonts: fontAnswer({
      faces: [
        { key: 'broken', file: 'broken.shx', kind: 'shx', source: 'package', status: 'failed', detail: 'bad bytes' },
        { key: 'mesh', file: 'mesh.otf', kind: 'mesh', source: 'package', status: 'unsupported', detail: 'no woff2' },
      ],
    }),
  });
  assert.equal(onlyFailed.state, 'empty');
  assert.equal(textStyleFieldChoices('fontName', onlyFailed), null);

  const meshOnly = textStyleFontList({
    fonts: fontAnswer({
      faces: [{ key: 'osifont', file: 'osifont.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null }],
    }),
  });
  assert.equal(meshOnly.state, 'available');
  assert.deepEqual(meshOnly.names, ['osifont']);
  assert.deepEqual(meshOnly.bigFonts, []);
  assert.equal(textStyleFieldChoices('bigFont', meshOnly), null,
    'with no loaded SHX face, Big Font Name stays free text');
});

test('a dropdown selection still travels through the existing STYLE SET grammar and read-back', () => {
  const list = textStyleFontList({
    fonts: fontAnswer({
      faces: [
        { key: 'osifont', file: 'osifont.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null },
        { key: 'gbcbig', file: 'gbcbig.shx', kind: 'shx', source: 'package', status: 'loaded', detail: null },
      ],
    }),
  });
  const style = { ...styleRow, fontName: 'osifont', useBigFont: false };
  const chosen = textStyleSelectValues('osifont', textStyleFieldChoices('fontName', list) ?? []);
  assert.ok(chosen.includes('gbcbig'));
  const draft = {
    ...textStyleDraft(style),
    fontName: 'gbcbig',
    useBigFont: true,
    bigFont: 'gbcbig',
  };
  const plan = textStyleApplyPlan(style, draft, []);
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.equal(plan.command, 'STYLE SET Standard FONTNAME gbcbig BIGFONT gbcbig USE_BIG_FONT ON');
  // The dependency rules still hold for a selected Big Font Name: a big font
  // needs a primary font, and Use Big Font needs a big-font token.
  const clearedPrimary = { ...draft, fontName: '' };
  assert.equal(textStyleDraftErrorKey(clearedPrimary), 'text_style.error.big_font_requires_font');
  const missingBig = { ...draft, bigFont: '' };
  assert.equal(textStyleDraftErrorKey(missingBig), 'text_style.error.use_big_font_requires_name');
});

test('the Text Style dialog renders the host font dropdown with free-text fallback and honest notes', async () => {
  const dialog = await readModule('components/TextStyleDialog.tsx');
  assert.ok(dialog.includes('textStyleFontList(shell.status)'));
  assert.ok(dialog.includes('textStyleFieldChoices(field.id, fontList)'));
  assert.ok(dialog.includes('textStyleSelectValues(current, choices)'));
  assert.ok(dialog.includes('data-font-source="host"'));
  assert.ok(dialog.includes("<option value=\"\">{t('text_style.fonts.none')}</option>"));
  assert.ok(dialog.includes('type="text"'), 'the free-text fallback input remains');
  assert.ok(dialog.includes('data-font-list={fontList.state}'));
  assert.ok(dialog.includes('t(fontList.noteKey)'));
  assert.ok(dialog.includes("t('text_style.fonts.note.big_font_fallback')"));
  // Round 33's Font order and Use Big Font conditional swap stay untouched.
  assert.deepEqual(textStyleFontFields(false).map(field => field.id), ['fontName', 'useBigFont', 'fontStyle']);
  assert.deepEqual(textStyleFontFields(true).map(field => field.id), ['fontName', 'useBigFont', 'bigFont']);
  for (const key of [
    'text_style.fonts.none',
    'text_style.fonts.note.absent',
    'text_style.fonts.note.unavailable',
    'text_style.fonts.note.empty',
    'text_style.fonts.note.loaded',
    'text_style.fonts.note.big_font_fallback',
  ]) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
      assert.equal(/AutoCAD|2024/.test(catalog[key]), false, `${key} must not name the reference product`);
    }
  }
  assert.ok(zh['text_style.font_tokens.note'].includes('字体清单'));
  assert.ok(en['text_style.font_tokens.note'].includes('font tokens'));
});
