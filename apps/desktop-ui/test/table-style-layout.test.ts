// Table Style manager / Modify / Create New layout model + source contracts.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TABLE_ROW_KEYS,
  tableStyleCreatePlan,
  tableStyleCopyName,
  tableStyleDraft,
} from '../src/cad/table-style.ts';
import {
  TABLE_STYLE_BORDER_BUTTONS,
  TABLE_STYLE_CELL_STYLES,
  TABLE_STYLE_CREATE_BUTTONS,
  TABLE_STYLE_LIST_FILTERS,
  TABLE_STYLE_MANAGER_ACTIONS,
  TABLE_STYLE_MANAGER_FOOTER,
  TABLE_STYLE_MODIFY_BUTTONS,
  TABLE_STYLE_MODIFY_SECTIONS,
  TABLE_STYLE_STARTING_TABLE,
  TABLE_STYLE_STYLE_GROUP,
  TABLE_STYLE_TABS,
  TABLE_STYLE_TABLE_DIRECTION,
  tableStylePendingRows,
  tableStyleRealRows,
  tableStyleTab,
  tableStyleTabForField,
  tableStyleTabRows,
} from '../src/cad/table-style-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const style = {
  tableId: '7',
  name: 'Standard',
  description: '',
  horizontalMargin: 0.06,
  verticalMargin: 0.06,
  dataRow: { textHeight: 2.5, textStyleName: 'Standard', alignment: 'MC' },
  titleSuppressed: false,
  headerSuppressed: false,
};

test('Table Style tabs follow the reference order and map every real field', () => {
  assert.deepEqual(TABLE_STYLE_TABS.map(tab => tab.id), ['general', 'text', 'borders']);
  assert.deepEqual(
    TABLE_STYLE_TABS.map(tab => tab.labelKey),
    ['table_style.tab.general', 'table_style.tab.text', 'table_style.tab.borders'],
  );
  assert.deepEqual(
    tableStyleRealRows(tableStyleTab('general')).map(row => row.field),
    ['fillColor', 'alignment', 'format', 'horizontalMargin', 'verticalMargin', 'titleShown', 'headerShown'],
  );
  assert.deepEqual(
    tableStyleRealRows(tableStyleTab('text')).map(row => row.field),
    ['textStyleName', 'textHeight', 'textColor'],
  );
  assert.deepEqual(
    tableStyleRealRows(tableStyleTab('borders')).map(row => row.field),
    ['lineweight', 'borderColor', 'doubleLine', 'doubleSpacing'],
  );
  assert.equal(tableStyleTabForField('alignment')?.id, 'general');
  assert.equal(tableStyleTabForField('format')?.id, 'general');
  assert.equal(tableStyleTabForField('horizontalMargin')?.id, 'general');
  assert.equal(tableStyleTabForField('fillColor')?.id, 'general');
  assert.equal(tableStyleTabForField('textStyleName')?.id, 'text');
  assert.equal(tableStyleTabForField('textHeight')?.id, 'text');
  assert.equal(tableStyleTabForField('textColor')?.id, 'text');
  assert.equal(tableStyleTabForField('lineweight')?.id, 'borders');
  assert.equal(tableStyleTabForField('borderColor')?.id, 'borders');
  assert.equal(tableStyleTabForField('doubleLine')?.id, 'borders');
  assert.equal(tableStyleTabForField('doubleSpacing')?.id, 'borders');
  assert.equal(tableStyleTabForField('name'), null, 'style identity lives in the left column');
  assert.equal(tableStyleTabForField('description'), null);
  assert.deepEqual(
    TABLE_STYLE_STYLE_GROUP.rows.map(row => row.field),
    ['name', 'description'],
  );
  assert.equal(TABLE_STYLE_STYLE_GROUP.noteKey, 'table_style.note.host_style_fields');
  assert.deepEqual(
    TABLE_STYLE_MODIFY_SECTIONS,
    ['startingTable', 'tableDirection', 'styleFields', 'preview', 'cellStyles', 'rowSets', 'tabs'],
  );
});

test('unmodelled Table Style controls are pending rows in the right groups', () => {
  const general = tableStylePendingRows(tableStyleTab('general'));
  assert.deepEqual(
    general.map(row => row.id),
    [
      'pending.formatButton',
      'pending.type',
      'pending.mergeCells',
    ],
  );
  assert.deepEqual(
    general.map(row => row.control),
    ['button-icon', 'select', 'checkbox'],
  );
  assert.ok(general.every(row => row.pendingKey === 'table_style.pending.field'));
  assert.equal(general.find(row => row.id === 'pending.type')?.referenceKey, 'table_style.row.data');

  const text = tableStylePendingRows(tableStyleTab('text'));
  assert.deepEqual(text.map(row => row.id), ['pending.textStyleButton', 'pending.textAngle']);
  assert.equal(text.find(row => row.id === 'pending.textAngle')?.referenceValue, '0');

  const borders = tableStylePendingRows(tableStyleTab('borders'));
  assert.deepEqual(borders.map(row => row.id), ['pending.linetype']);
  assert.equal(borders.find(row => row.id === 'pending.linetype')?.referenceKey, 'table_style.ref.byblock');

  assert.equal(tableStyleTab('general').showCellPreview, true);
  assert.equal(tableStyleTab('borders').showBorderButtons, true);
  assert.deepEqual(
    TABLE_STYLE_BORDER_BUTTONS.map(button => button.id),
    ['all', 'outside', 'inside', 'bottom', 'left', 'top', 'right', 'none'],
  );
  assert.equal(TABLE_STYLE_BORDER_BUTTONS.length, 8);
  assert.deepEqual(
    TABLE_STYLE_BORDER_BUTTONS.filter(button => button.kind === 'real').map(button => button.id),
    ['all', 'bottom', 'left', 'top', 'right', 'none'],
  );
  const pendingButtons = TABLE_STYLE_BORDER_BUTTONS.filter(button => button.kind === 'pending');
  assert.deepEqual(pendingButtons.map(button => button.id), ['outside', 'inside']);
  assert.ok(pendingButtons.every(button => button.pendingKey === 'table_style.pending.border_buttons'));

  assert.equal(TABLE_STYLE_STARTING_TABLE.pendingKey, 'table_style.pending.starting_table');
  assert.deepEqual(TABLE_STYLE_STARTING_TABLE.actions.map(action => action.id), ['select', 'remove']);
  assert.deepEqual(TABLE_STYLE_TABLE_DIRECTION.options.map(option => option.value), ['down', 'up']);
  assert.deepEqual(
    TABLE_STYLE_TABLE_DIRECTION.options.map(option => option.labelKey),
    ['table_style.ref.down', 'table_style.ref.up'],
  );
  const generalReal = tableStyleRealRows(tableStyleTab('general'));
  assert.equal(generalReal.find(row => row.field === 'format')?.control, 'format');
  assert.equal(TABLE_STYLE_CELL_STYLES.pendingKey, 'table_style.pending.cell_styles');
  assert.deepEqual(TABLE_STYLE_CELL_STYLES.actions.map(action => action.id), ['create', 'manage']);
  assert.ok(tableStyleTabRows(tableStyleTab('general')).length > 0);
});

test('Table Style manager actions, filter and footers use the reference order', () => {
  assert.deepEqual(TABLE_STYLE_MANAGER_ACTIONS.map(action => action.id), ['setCurrent', 'new', 'modify', 'delete']);
  assert.deepEqual(TABLE_STYLE_MANAGER_ACTIONS.map(action => action.enabled), [false, true, true, false]);
  assert.equal(TABLE_STYLE_MANAGER_ACTIONS[0].pendingKey, 'table_style.pending.manager');
  assert.equal(TABLE_STYLE_MANAGER_ACTIONS[3].pendingKey, 'table_style.pending.manager');
  assert.deepEqual(TABLE_STYLE_LIST_FILTERS.map(filter => filter.id), ['all']);
  assert.equal(TABLE_STYLE_LIST_FILTERS[0].labelKey, 'table_style.list.all_styles');
  assert.equal(TABLE_STYLE_LIST_FILTERS[0].enabled, false);
  assert.equal(TABLE_STYLE_LIST_FILTERS[0].pendingKey, 'table_style.pending.list');
  assert.deepEqual(TABLE_STYLE_MANAGER_FOOTER.map(button => button.id), ['close', 'help']);
  assert.equal(TABLE_STYLE_MANAGER_FOOTER[1].enabled, false);
  assert.deepEqual(TABLE_STYLE_CREATE_BUTTONS.map(button => button.id), ['continue', 'cancel', 'help']);
  assert.deepEqual(TABLE_STYLE_MODIFY_BUTTONS.map(button => button.id), ['reset', 'ok', 'cancel', 'help']);
  for (const button of [TABLE_STYLE_MANAGER_FOOTER, TABLE_STYLE_CREATE_BUTTONS, TABLE_STYLE_MODIFY_BUTTONS]) {
    const help = button.find(entry => entry.id === 'help');
    assert.equal(help?.enabled, false);
    assert.equal(help?.pendingKey, 'table_style.help_pending');
  }
});

test('Create New copies the snapshot into a whitespace-free style name', () => {
  assert.equal(tableStyleCopyName('Standard'), 'Standard_Copy');
  assert.equal(tableStyleCopyName('  '), 'Standard_Copy');
  assert.equal(/\s/.test(tableStyleCopyName('Report')), false);
  const draft = tableStyleDraft(style);
  const copy = tableStyleCreatePlan(style, 'Standard_Copy');
  assert.equal(copy.errorKey, null);
  assert.equal(copy.changed, true);
  assert.ok(copy.command?.startsWith('TABLESTYLE Standard_Copy '));
  assert.ok(copy.command?.includes('MARGIN 0.06 0.06'));
  assert.ok(copy.command?.includes('ROW DATA HEIGHT 2.5 TEXTSTYLE Standard ALIGN MC'));
  assert.ok(copy.command?.includes('COLOR BYLAYER'));
  assert.ok(copy.command?.includes('FILL NONE'));
  assert.ok(copy.command?.includes('BORDERCOLOR BYLAYER'));
  assert.ok(copy.command?.includes('LINEWEIGHT BYLAYER'));
  assert.ok(copy.command?.includes('BORDER TOP SINGLE'));
  for (const kind of TABLE_ROW_KEYS) {
    assert.ok(copy.command?.includes(`ROW ${kind.toUpperCase()} `), kind);
  }
  assert.equal(tableStyleCreatePlan(style, '').errorKey, 'table_style.error.name_required');
  assert.equal(tableStyleCreatePlan(style, 'Copy of Standard').errorKey, 'table_style.error.name_invalid');
  assert.equal(tableStyleCreatePlan(style, 'standard').errorKey, 'table_style.error.name_exists');
  assert.equal(tableStyleCreatePlan(style, 'Standard').errorKey, 'table_style.error.name_exists');
  assert.equal(draft.name, 'Standard');
  const described = tableStyleCreatePlan({ ...style, description: 'BOM' }, 'Report');
  assert.ok(described.command?.endsWith('DESC BOM'));
});

test('the Table Style dialog source renders manager, Modify tabs and pending placeholders', async () => {
  const dialog = await readModule('components/TableStyleDialog.tsx');
  const modify = await readModule('components/TableStyleModifyDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('tableStyleState(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes('tableStyleCreatePlan(style, newName)'));
  assert.ok(dialog.includes('import \'./table-style.css\''));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('data-testid="table-style"'));
  assert.ok(dialog.includes('data-mode={mode}'));
  assert.ok(dialog.includes('event.key !== \'Escape\''));
  assert.ok(dialog.includes('restoreFocusRef'));
  assert.ok(dialog.includes('TABLE_STYLE_MANAGER_ACTIONS.map'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('t(\'table_style.current_style\')'));
  assert.ok(dialog.includes('t(\'table_style.preview_of\')'));
  assert.ok(dialog.includes('t(\'table_style.list\')'));
  assert.ok(dialog.includes('data-style-name={style.name}'));
  // The manager keeps the reference shell: no hint, row badge, preview note or
  // summary table, and the preview is drawn from the real draft rows.
  assert.equal(dialog.includes("t('table_style.hint')"), false);
  assert.equal(dialog.includes('table-style__hint'), false);
  assert.equal(dialog.includes('table-style__badge'), false);
  assert.equal(dialog.includes("t('table_style.current')"), false);
  assert.equal(dialog.includes("t('table_style.preview_note')"), false);
  assert.equal(dialog.includes('table-style__summary-clause'), false);
  assert.equal(dialog.includes('data-preview-summary'), false);
  assert.ok(dialog.includes('data-preview-table="true"'));
  assert.ok(dialog.includes('table-style__preview-row'));
  assert.ok(dialog.includes('table-style__preview-cell'));
  assert.ok(dialog.includes('table-style__preview-cell--title'));
  assert.ok(dialog.includes('data-row={kind}'));
  // The Create New form keeps only the real name/base fields.
  assert.equal(dialog.includes("t('table_style.create_note')"), false);
  assert.equal(dialog.includes("t('table_style.start_with_note')"), false);
  // The List filter is still present (real position under the Styles list) and
  // its unavailable state is a tooltip rather than a visible pending note.
  assert.ok(dialog.includes('id="table-style-list-filter"'));
  assert.equal(dialog.includes('table-style__pending-note'), false);
  assert.ok(dialog.includes("t('table_style.new_style_name')"));
  assert.ok(dialog.includes("t('table_style.start_with')"));
  assert.ok(dialog.includes('form="table-style-create-form"'));
  assert.ok(dialog.includes('form="table-style-modify-form"'));
  assert.ok(dialog.includes("t('table_style.new_title'"));
  assert.ok(dialog.includes("mode === 'modify' || mode === 'new'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(modify), false, 'no hardcoded CJK');

  assert.ok(modify.includes('role="tablist"'));
  assert.ok(modify.includes('TABLE_STYLE_TABS.map'));
  assert.ok(modify.includes('TABLE_STYLE_BORDER_BUTTONS.map'));
  assert.ok(modify.includes('data-table-row-tab={kind}'));
  assert.ok(modify.includes('TABLE_STYLE_STARTING_TABLE.titleKey'));
  assert.ok(modify.includes('TABLE_STYLE_TABLE_DIRECTION.titleKey'));
  assert.ok(modify.includes('TABLE_STYLE_CELL_STYLES.labelKey'));
  assert.ok(modify.includes('TABLE_STYLE_STYLE_GROUP.titleKey'));
  assert.ok(modify.includes('data-pending="true"'));
  assert.ok(modify.includes('table-style__cell-preview'));
  assert.ok(modify.includes('TABLE_ALIGNMENT_CODES'));
  assert.ok(modify.includes('ColorField'));
  assert.ok(modify.includes('tableBorderButtonPatch'));
  assert.ok(modify.includes('tableBorderButtonPressed'));
  assert.ok(modify.includes('tableRowSetDoubleLine'));
  assert.ok(modify.includes('tableRowSetBorderSpacing'));
  assert.ok(modify.includes('data-border-button'));
});

test('all Table Style layout keys exist in both catalogs without a product name', () => {
  const layoutKeys = new Set();
  const add = value => { if (typeof value === 'string' && value.includes('.')) layoutKeys.add(value); };
  add(TABLE_STYLE_STYLE_GROUP.titleKey);
  add(TABLE_STYLE_STYLE_GROUP.noteKey);
  for (const row of TABLE_STYLE_STYLE_GROUP.rows) add(row.labelKey);
  add('table_style.current_style');
  add('table_style.preview_of');
  add('table_style.preview_summary');
  add('table_style.preview_note');
  add('table_style.current');
  add('table_style.yes');
  add('table_style.no');
  add('table_style.list');
  add('table_style.new_style_name');
  add('table_style.start_with');
  add('table_style.start_with_note');
  add('table_style.create_note');
  add('table_style.create_title');
  add('table_style.modify_title');
  add('table_style.new_title');
  add('table_style.tabs_label');
  add('table_style.rows_note');
  add('table_style.border_hint');
  add('table_style.boundary_note');
  add('table_style.cell_style_preview');
  add('table_style.cell_style_preview_note');
  add('table_style.error.name_exists');
  add(TABLE_STYLE_STARTING_TABLE.titleKey);
  add(TABLE_STYLE_STARTING_TABLE.labelKey);
  add(TABLE_STYLE_STARTING_TABLE.pendingKey);
  for (const action of TABLE_STYLE_STARTING_TABLE.actions) add(action.labelKey);
  add(TABLE_STYLE_TABLE_DIRECTION.titleKey);
  add(TABLE_STYLE_TABLE_DIRECTION.labelKey);
  for (const option of TABLE_STYLE_TABLE_DIRECTION.options) add(option.labelKey);
  add(TABLE_STYLE_CELL_STYLES.labelKey);
  add(TABLE_STYLE_CELL_STYLES.referenceKey);
  add(TABLE_STYLE_CELL_STYLES.pendingKey);
  for (const action of TABLE_STYLE_CELL_STYLES.actions) add(action.labelKey);
  for (const tab of TABLE_STYLE_TABS) {
    add(tab.labelKey);
    add(tab.pendingNoticeKey);
    for (const group of tab.groups) {
      add(group.titleKey);
      for (const row of group.rows) {
        add(row.labelKey);
        if (row.kind === 'pending') {
          add(row.pendingKey);
          if (row.referenceKey) add(row.referenceKey);
        } else if (row.noteKey) add(row.noteKey);
      }
    }
  }
  for (const button of TABLE_STYLE_BORDER_BUTTONS) {
    add(button.labelKey);
    if (button.kind === 'pending' && button.pendingKey) add(button.pendingKey);
  }
  for (const action of TABLE_STYLE_MANAGER_ACTIONS) {
    add(action.labelKey);
    if (action.pendingKey) add(action.pendingKey);
  }
  for (const filter of TABLE_STYLE_LIST_FILTERS) {
    add(filter.labelKey);
    if (filter.pendingKey) add(filter.pendingKey);
  }
  for (const list of [TABLE_STYLE_MANAGER_FOOTER, TABLE_STYLE_CREATE_BUTTONS, TABLE_STYLE_MODIFY_BUTTONS]) {
    for (const button of list) {
      add(button.labelKey);
      if (button.pendingKey) add(button.pendingKey);
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of layoutKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  const devEn = /not model+ed|in this build|this build|this host|older host|development|official|reference placeholder|reference default|not implemented|not editable|AutoCAD|2024|\bhost\b|placeholder|snapshot/i;
  const devZh = /未建模|本构建|本宿主|开发|官方|参考占位|参考默认|未实现|宿主|AutoCAD|2024|占位|快照/;
  for (const catalog of [zh, en]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('table_style.') && !key.startsWith('ml_style.')) continue;
      assert.doesNotMatch(value, /AutoCAD|2024|官方/i, key);
    }
  }
  for (const key of Object.keys(en).filter(key => key.startsWith('table_style.'))) {
    assert.doesNotMatch(en[key], devEn, key);
    assert.doesNotMatch(zh[key], devZh, key);
  }
});
