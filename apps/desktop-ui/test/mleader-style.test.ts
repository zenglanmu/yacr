// Multileader Style Manager model + bare MLEADERSTYLE selector contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { mleaderStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  MLEADER_STYLE_FIELDS,
  MLEADER_STYLE_LIST_FILTERS,
  MLEADER_STYLE_MANAGER_ACTIONS,
  currentMLeaderStyle,
  filterMLeaderStyleRows,
  isMLeaderStyleDialogCommand,
  mleaderStyleDeleteBlockKey,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleFieldErrorKey,
  mleaderStyleIsStandard,
  mleaderStyleListFilterPending,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNewCommand,
  mleaderStyleOptionKey,
  mleaderStylePreviewRows,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleUsageCountsKnown,
  mleaderStyleSetCommand,
} from '../src/properties/mleader-style.ts';
import {
  MLEADER_STYLE_TABS,
  mleaderStyleActionRows,
  mleaderStyleGroupRows,
  mleaderStylePendingRows,
  mleaderStyleRealRows,
  mleaderStyleRowDisabled,
  mleaderStyleTab,
  mleaderStyleTabForField,
  mleaderStyleTabRows,
} from '../src/properties/mleader-style-layout.ts';
import { baseStatus, en, styleRow, zh } from "./bare-dialog-selector-typed.ts";

test('Modify Multileader Style has three official tabs and maps every host field', () => {
  assert.deepEqual(MLEADER_STYLE_TABS.map(tab => tab.id), ['leaderFormat', 'leaderStructure', 'content']);
  assert.deepEqual(MLEADER_STYLE_TABS.map(tab => tab.labelKey), [
    'mleader_style.tab.leaderFormat', 'mleader_style.tab.leaderStructure', 'mleader_style.tab.content',
  ]);
  for (const tab of MLEADER_STYLE_TABS) {
    assert.equal(tab.pendingNoticeKey, 'mleader_style.pending.notice');
  }
  assert.deepEqual(mleaderStyleTab('leaderFormat').groups.map(g => g.id), ['general', 'arrowhead', 'leaderBreak']);
  assert.deepEqual(mleaderStyleTab('leaderStructure').groups.map(g => g.id), ['constraints', 'landing', 'scale']);
  assert.deepEqual(mleaderStyleTab('content').groups.map(g => g.id),
    ['multileaderType', 'textOptions', 'leaderConnection', 'blockOptions']);
  const connection = mleaderStyleTab('content').groups.find(g => g.id === 'leaderConnection');
  assert.deepEqual(connection.subgroups.map(g => g.id), ['horizontalAttachment', 'verticalAttachment']);
  assert.equal(mleaderStyleGroupRows(connection).every(row => row.kind === 'real' || row.kind === 'pending'), true);

  assert.deepEqual(mleaderStyleRealRows('leaderFormat').map(row => row.field), [
    'pathType', 'leaderColor', 'leaderLinetype', 'leaderLineweight',
    'arrowheadBlock', 'arrowheadSize', 'breakSize',
  ]);
  assert.deepEqual(mleaderStyleRealRows('leaderStructure').map(row => row.field), [
    'maxLeaderPoints', 'firstSegmentAngle', 'secondSegmentAngle',
    'autoLanding', 'doglegLength', 'annotative', 'scaleFactor',
  ]);
  assert.deepEqual(mleaderStyleRealRows('content').map(row => row.field), [
    'contentType', 'defaultText', 'textStyleName', 'textAngleType', 'textColor',
    'textHeight', 'alwaysLeftJustify', 'frameText',
    'leftAttachment', 'rightAttachment', 'landingGap',
    'topAttachment', 'bottomAttachment', 'landingGap',
    'blockName', 'blockConnection', 'blockColor', 'blockScale',
  ]);
  const mapped = MLEADER_STYLE_TABS.flatMap(tab => mleaderStyleRealRows(tab.id).map(row => row.field));
  assert.equal(mapped.length, 32, 'the vertical landing-gap row binds the existing landingGap field');
  assert.deepEqual([...new Set(mapped)].sort(), [...MLEADER_STYLE_FIELDS].sort());
  for (const field of MLEADER_STYLE_FIELDS) {
    assert.notEqual(mleaderStyleTabForField(field), null, field);
  }
  assert.equal(mleaderStyleTabForField('leaderColor'), 'leaderFormat');
  assert.equal(mleaderStyleTabForField('breakSize'), 'leaderFormat');
  assert.equal(mleaderStyleTabForField('maxLeaderPoints'), 'leaderStructure');
  assert.equal(mleaderStyleTabForField('scaleFactor'), 'leaderStructure');
  assert.equal(mleaderStyleTabForField('blockScale'), 'content');
  assert.equal(mleaderStyleTabForField('blockConnection'), 'content');

  const byField = new Map();
  for (const tab of MLEADER_STYLE_TABS) {
    for (const row of mleaderStyleTabRows(tab.id)) {
      if (row.kind === 'real') byField.set(row.field, row);
    }
  }
  assert.equal(byField.get('pathType').labelKey, 'mleader_style.row.type');
  assert.equal(byField.get('leaderColor').labelKey, 'mleader_style.row.color');
  assert.equal(byField.get('leaderLinetype').labelKey, 'mleader_style.row.linetype');
  assert.equal(byField.get('arrowheadBlock').labelKey, 'mleader_style.row.arrowheadSymbol');
  assert.equal(byField.get('arrowheadSize').labelKey, 'mleader_style.row.arrowheadSize');
  assert.equal(byField.get('breakSize').labelKey, 'mleader_style.row.breakSize');
  assert.equal(byField.get('doglegLength').labelKey, 'mleader_style.row.landingDistance');
  assert.equal(byField.get('contentType').labelKey, 'mleader_style.row.multileaderType');
  assert.equal(byField.get('textStyleName').labelKey, 'mleader_style.row.textStyle');
  assert.equal(byField.get('textAngleType').labelKey, 'mleader_style.row.textAngle');
  assert.equal(byField.get('textHeight').labelKey, 'mleader_style.row.textHeight');
  assert.equal(byField.get('leftAttachment').labelKey, 'mleader_style.row.leftAttachment');
  assert.equal(byField.get('landingGap').labelKey, 'mleader_style.row.landingGap');
  assert.equal(byField.get('blockName').labelKey, 'mleader_style.row.sourceBlock');
  assert.equal(byField.get('blockConnection').labelKey, 'mleader_style.row.attachment');
  assert.equal(byField.get('blockColor').labelKey, 'mleader_style.row.color');
  assert.equal(byField.get('blockScale').labelKey, 'mleader_style.row.blockScale');
  assert.equal(byField.get('doglegLength').noteKey, 'mleader_style.note.dogleg');
  assert.equal(byField.get('landingGap').noteKey, 'mleader_style.note.landingGap');
  assert.equal(byField.get('leftAttachment').noteKey, 'mleader_style.note.leftAttachment');
  assert.equal(byField.get('textAngleType').noteKey, 'mleader_style.note.textAngle');
  assert.equal(byField.get('leaderColor').noteKey, 'mleader_style.note.leaderColor');
  assert.equal(byField.get('annotative').noteKey, 'mleader_style.note.annotative');
  assert.equal(byField.get('scaleFactor').noteKey, 'mleader_style.note.scaleFactor');
  assert.equal(byField.get('topAttachment').noteKey, 'mleader_style.note.topBottomAttachment');
  assert.equal(byField.get('blockColor').noteKey, 'mleader_style.note.blockColor');
  assert.equal(byField.get('blockScale').noteKey, 'mleader_style.note.blockScale');
  const verticalGap = mleaderStyleRealRows('content').find(row => row.id === 'real.verticalLandingGap');
  assert.ok(verticalGap, 'vertical landing gap is a real row');
  assert.equal(verticalGap.field, 'landingGap');
  assert.equal(verticalGap.labelKey, 'mleader_style.row.landingGap');
  assert.equal(verticalGap.noteKey, 'mleader_style.note.landingGap');
  assert.deepEqual(
    mleaderStyleActionRows('content').map(row => [row.id, row.action, row.labelKey]),
    [['action.textStyleButton', 'openTextStyle', 'mleader_style.row.textStyleButton']],
  );

  // Conditional disabling follows the official dialog: content type decides
  // MText vs Block options; Specify scale is available only when not annotative.
  const draft = mleaderStyleDraft(styleRow);
  assert.equal(mleaderStyleRowDisabled('textHeight', draft), false);
  assert.equal(mleaderStyleRowDisabled('blockScale', draft), true);
  assert.equal(mleaderStyleRowDisabled('blockScale', { ...draft, contentType: '1' }), false);
  assert.equal(mleaderStyleRowDisabled('textHeight', { ...draft, contentType: '1' }), true);
  assert.equal(mleaderStyleRowDisabled('textHeight', { ...draft, contentType: '3' }), false);
  assert.equal(mleaderStyleRowDisabled('blockName', { ...draft, contentType: '0' }), true);
  assert.equal(mleaderStyleRowDisabled('leftAttachment', { ...draft, contentType: '0' }), true);
  assert.equal(mleaderStyleRowDisabled('leftAttachment', draft), false);
  assert.equal(mleaderStyleRowDisabled('scaleFactor', draft), false);
  assert.equal(mleaderStyleRowDisabled('scaleFactor', { ...draft, annotative: 'true' }), true);
});

test('only scaleToLayout and extendLeader remain pending rows with disabled reference controls', () => {
  const pendingIds = id => mleaderStylePendingRows(id).map(row => row.id);
  assert.deepEqual(pendingIds('leaderFormat'), []);
  assert.deepEqual(pendingIds('leaderStructure'), ['pending.scaleToLayout']);
  assert.deepEqual(pendingIds('content'), ['pending.extendLeader']);
  for (const tab of MLEADER_STYLE_TABS) {
    for (const row of mleaderStylePendingRows(tab.id)) {
      assert.equal(typeof row.labelKey, 'string');
      assert.ok(['text', 'select', 'checkbox', 'button'].includes(row.control), row.id);
    }
    for (const row of mleaderStyleRealRows(tab.id)) {
      assert.equal(typeof row.labelKey, 'string');
    }
  }
  assert.equal(mleaderStylePendingRows('leaderStructure').find(row => row.id === 'pending.scaleToLayout').pendingKey,
    'mleader_style.pending.scaleToLayout');
  assert.equal(mleaderStylePendingRows('content').find(row => row.id === 'pending.extendLeader').pendingKey,
    'mleader_style.pending.extendLeader');
  assert.equal(mleaderStylePendingRows('leaderFormat').some(row => row.id === 'pending.color'), false);
  assert.equal(mleaderStylePendingRows('content').some(row => row.id === 'pending.textStyleButton'), false);
  assert.equal(mleaderStylePendingRows('content').some(row => row.id === 'pending.verticalLandingGap'), false);
});

test('the Manager model keeps the official action order, List filter and preview summary', () => {
  assert.deepEqual(MLEADER_STYLE_MANAGER_ACTIONS.map(action => action.id),
    ['setCurrent', 'new', 'modify', 'delete']);
  assert.deepEqual(MLEADER_STYLE_MANAGER_ACTIONS.map(action => action.labelKey), [
    'mleader_style.set_current', 'mleader_style.new', 'mleader_style.modify', 'mleader_style.delete',
  ]);
  assert.equal(MLEADER_STYLE_LIST_FILTERS.length, 2);
  assert.equal(MLEADER_STYLE_LIST_FILTERS[0].id, 'all');
  assert.equal(MLEADER_STYLE_LIST_FILTERS[0].pendingKey, null);
  assert.equal(MLEADER_STYLE_LIST_FILTERS[1].id, 'inUse');
  assert.equal(MLEADER_STYLE_LIST_FILTERS[1].pendingKey, 'mleader_style.list_pending');
  const legacyRows = [styleRow];
  assert.equal(mleaderStyleUsageCountsKnown(legacyRows), false);
  assert.equal(mleaderStyleListFilterPending('all', legacyRows), false);
  assert.equal(mleaderStyleListFilterPending('inUse', legacyRows), true);
  assert.equal(filterMLeaderStyleRows(legacyRows, 'inUse').length, 1,
    'older host filter is a pending no-op');
  const countedRows = [
    { ...styleRow, current: true, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Callout', current: false, inUse: true, usageCount: 3 },
  ];
  assert.equal(mleaderStyleUsageCountsKnown(countedRows), true);
  assert.equal(mleaderStyleListFilterPending('inUse', countedRows), false);
  assert.deepEqual(filterMLeaderStyleRows(countedRows, 'inUse').map(row => row.name), ['Callout'],
    'current/default flags are not treated as usage');

  const rows = mleaderStylePreviewRows(mleaderStyleDraft(styleRow));
  assert.equal(rows.length, 31);
  assert.deepEqual(rows.map(row => row.field), MLEADER_STYLE_FIELDS);
  assert.equal(rows.find(row => row.field === 'pathType').optionKey, 'mleader_style.path.straight');
  assert.equal(rows.find(row => row.field === 'contentType').optionKey, 'mleader_style.content.mtext');
  assert.equal(rows.find(row => row.field === 'textAngleType').optionKey, 'mleader_style.angle.horizontal');
  assert.equal(rows.find(row => row.field === 'textHeight').optionKey, null);
  assert.equal(rows.find(row => row.field === 'textHeight').value, '0.18');
  const invalid = mleaderStylePreviewRows({ ...mleaderStyleDraft(styleRow), pathType: 'CURVED' });
  assert.equal(invalid.find(row => row.field === 'pathType').optionKey, null);
  assert.equal(invalid.find(row => row.field === 'pathType').value, 'CURVED');
});

test('every tab, group, row and note key exists in both catalogs', () => {
  for (const catalog of [zh, en]) {
    const checkGroup = groupSpec => {
      assert.equal(typeof catalog[groupSpec.titleKey], 'string', groupSpec.titleKey);
      assert.ok(catalog[groupSpec.titleKey].trim().length > 0, groupSpec.titleKey);
      for (const row of groupSpec.rows) {
        assert.equal(typeof catalog[row.labelKey], 'string', row.labelKey);
        assert.ok(catalog[row.labelKey].trim().length > 0, row.labelKey);
        if (row.kind === 'pending') {
          assert.equal(typeof catalog[row.pendingKey], 'string', row.pendingKey);
          if (row.referenceKey !== undefined) {
            assert.equal(typeof catalog[row.referenceKey], 'string', row.referenceKey);
          }
        } else if (row.noteKey !== undefined) {
          assert.equal(typeof catalog[row.noteKey], 'string', row.noteKey);
        }
      }
      for (const subgroup of groupSpec.subgroups ?? []) checkGroup(subgroup);
    };
    for (const tab of MLEADER_STYLE_TABS) {
      assert.equal(typeof catalog[tab.labelKey], 'string', tab.labelKey);
      assert.equal(typeof catalog[tab.pendingNoticeKey], 'string', tab.pendingNoticeKey);
      for (const groupSpec of tab.groups) checkGroup(groupSpec);
    }
  }
});

test('Manager and Modify source follow the official layout, pending markers and OK/Cancel semantics', async () => {
  const dialog = await readModule('components/MultileaderStyleDialog.tsx');
  const modify = await readModule('components/MultileaderStyleModifyDialog.tsx');
  const css = await readModule('components/mleader-style.css');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK in dialog');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(modify), false, 'no hardcoded CJK in modify body');
  for (const token of [
    "t('mleader_style.current_style')", "t('mleader_style.styles')", "t('mleader_style.list')",
    'MLEADER_STYLE_LIST_FILTERS', "t('mleader_style.preview_of')", 'data-preview-leader="true"',
    'mleader-style__preview-svg', 'previewColor(draft.leaderColor)', 'draft.defaultText',
    "t('mleader_style.set_current')", "t('mleader_style.new')", "t('mleader_style.modify')",
    "t('mleader_style.delete')", "t('mleader_style.close')", "t('mleader_style.help')",
    "t('mleader_style.help_pending')", "t('mleader_style.modify_title'", 'openModify', 'cancelModify',
    'MultileaderStyleModifyDialog', 'data-mode=', 'tabIndex={-1}', 'restoreFocusRef',
    'filterMLeaderStyleRows(styles, listFilter)', 'mleaderStyleListFilterPending',
    "t('mleader_style.list_in_use_empty')",
    'dialogRef.current?.focus', 'role="dialog"', 'aria-modal="true"', 'aria-labelledby="mleader-style-heading"',
    'form="mleader-style-modify-form"', "t('mleader_style.ok')", "t('mleader_style.cancel')",
    "t('mleader_style.reset')", "t('mleader_style.create_new_title')",
    "t('mleader_style.new_style_name')", "t('mleader_style.start_with')",
    "t('mleader_style.continue')",
    "window.addEventListener('keydown'", 'onPointerDown', 'data-pending="true"',
  ]) {
    assert.ok(dialog.includes(token), `dialog missing ${token}`);
  }
  // The Manager keeps the reference shell: no hint, Current badge, preview
  // note or pending note; the preview is a compact leader drawing from real
  // draft values.
  for (const absent of [
    "t('mleader_style.hint')", 'mleader-style__hint', 'mleader-style__badge',
    "t('mleader_style.current')", "t('mleader_style.preview_note')", 'mleader-style__preview-note',
    "t('mleader_style.list_pending')", 'mleader-style__pending-note',
  ]) {
    assert.equal(dialog.includes(absent), false, `manager must not include ${absent}`);
  }
  assert.ok(css.includes('width: min(463px, calc(100vw - 32px))'),
    'the Manager targets the reference width');
  assert.ok(css.includes('min-height: min(316px, calc(100vh - 32px))'));
  assert.ok(css.includes(".mleader-style[data-mode='modify']"));
  assert.ok(css.includes('min(595px'), 'Modify uses the wider reference width');
  assert.equal(css.includes('min(820px'), false, 'the old 820px width is gone');
  assert.ok(css.includes('.mleader-style__preview-svg'));
  assert.ok(css.includes('grid-template-columns: 132px minmax(0, 1fr) 104px'));
  assert.equal(dialog.includes("t('mleader_style.use_for')"), false,
    'Create New must not show the non-official Use for field');
  for (const token of [
    'mleaderStyleDeleteBlockKey',
    "import { openTextStyle } from '../chrome/surfaces.ts';",
    'onOpenTextStyle={openTextStyle}',
  ]) {
    assert.ok(dialog.includes(token), `dialog missing ${token}`);
  }
  assert.match(dialog, /disabled=\{disabled \|\| !selectedStyle \|\| deleteBlockKey !== null\}/,
    'Delete is disabled for Standard, current and real in-use rows');
  assert.match(dialog, /function openDelete\(\) \{\s*if \(!selectedStyle \|\| deleteBlockKey !== null\) return;/);
  assert.match(dialog, /async function confirmDelete\(\) \{\s*if \(!selectedStyle \|\| deleteBlockKey !== null\) return;/);
  const actionBlock = dialog.slice(dialog.indexOf('mleader-style__actions--column'));
  const actionOrder = ['set_current', 'new', 'modify', 'delete', 'rename']
    .map(key => actionBlock.indexOf(`t('mleader_style.${key}')`));
  assert.equal(actionOrder.every(index => index >= 0), true);
  assert.deepEqual([...actionOrder].sort((a, b) => a - b), actionOrder, 'official button order');
  assert.match(dialog, /if \(await run\(line\)\) \{\s*setDraft\(null\);\s*setEditing\(false\);/,
    'OK applies and closes the Modify dialog');
  assert.match(dialog,
    /function cancelModify\(\) \{\s*setEditing\(false\);\s*setDraft\(null\);\s*setMode\('none'\);\s*setError\(null\);/,
    'Cancel discards the draft');
  assert.match(dialog, /function openModify\(\) \{[\s\S]*?setTab\('leaderFormat'\);[\s\S]*?setEditing\(true\);/);
  assert.match(dialog, /onClick=\{\(\) => \{ setDraft\(null\); setError\(null\); \}\}/,
    'Reset restores the stored snapshot');
  for (const token of [
    'role="tablist"', 'role="tab"', 'role="tabpanel"', 'aria-selected', 'aria-controls',
    'MLEADER_STYLE_TABS.map', 'ArrowRight', 'ArrowLeft', 'Home', 'End',
    'id="mleader-style-modify-form"', 'data-pending="true"', 'disabled',
    'mleaderStyleFieldErrorKey', 'mleaderStyleOptionKey', 'textStyleOptions', 'onFieldChange',
    'aria-invalid', 'role="alert"', 'mleader-style__mapnote', 'mleader-style__pending-note',
    'onOpenTextStyle', 'renderActionRow', "t('mleader_style.text_style_button_title')",
  ]) {
    assert.ok(modify.includes(token), `modify body missing ${token}`);
  }
});
