// Contract tests for the real XREF Bind/Insert action: eligibility, the quoted
// `-XREF BIND "<name>"` / `-XREF INSERT "<name>"` commands, the Bind Type
// dialog, success only after an accepted answer + fresh rows without the
// target, host refusal prose verbatim, both panels' wiring, the `-XREF
// INSERT|I` grammar, and the bilingual copy (no developer note, no product
// name).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS, CLASSIC_XREF_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import {
  bindXrefCommand, insertXrefCommand, xrefBindCommand,
  xrefBindRefusalKey, xrefBindTransition,
} from '../src/references/xref-bind.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { readCatalog, readModule } from './helpers.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const reference = (overrides = {}) => ({
  name: 'plan-base',
  path: 'C:\\projects\\base.dwg',
  resolvedPath: 'C:\\projects\\base.dwg',
  status: 'loaded',
  reason: null,
  overlay: false,
  depth: 0,
  ...overrides,
});

const status = overrides => ({ ...base, ...overrides });

test('Bind is offered for a loaded top-level named row with an open drawing and no busy command', () => {
  const rows = referenceRows(status({
    documentLabel: 'plan.dwg',
    references: [
      reference(),
      reference({ name: 'overlay-site', overlay: true }),
      reference({ name: 'nested-detail', depth: 1 }),
      reference({ name: 'already-unloaded', status: 'unloaded', resolvedPath: null }),
      reference({ name: 'missing-file', status: 'missing', resolvedPath: null }),
      reference({ name: 'bad"name' }),
    ],
  }));
  assert.equal(rows.length, 6);
  assert.equal(xrefBindRefusalKey(rows[0], { documentOpen: true }), null,
    'a loaded direct reference is eligible');
  assert.equal(xrefBindRefusalKey(rows[1], { documentOpen: true }), null,
    'a loaded overlay is a direct reference and is still offered');
  assert.equal(xrefBindRefusalKey(rows[0], { documentOpen: false }),
    'references.bind.refusal.no_document');
  assert.equal(xrefBindRefusalKey(rows[0], { documentOpen: false, busy: true }),
    'references.bind.refusal.no_document', 'the no-document reason comes first');
  assert.equal(xrefBindRefusalKey(rows[0], { documentOpen: true, busy: true }),
    'references.bind.refusal.busy');
  assert.equal(xrefBindRefusalKey(rows[2], { documentOpen: true }),
    'references.bind.refusal.nested', 'a nested reference is bound through its parent');
  assert.equal(xrefBindRefusalKey(rows[3], { documentOpen: true }),
    'references.bind.refusal.not_loaded');
  assert.equal(xrefBindRefusalKey(rows[4], { documentOpen: true }),
    'references.bind.refusal.not_loaded');
  assert.equal(xrefBindRefusalKey(rows[5], { documentOpen: true }),
    'references.bind.refusal.invalid_name');
  assert.equal(xrefBindRefusalKey({ ...rows[3], name: '' }, { documentOpen: true }),
    'references.bind.refusal.not_loaded', 'status is judged before the quote check');
});

test('Bind builds the exact quoted -XREF BIND command or refuses an unquotable name', () => {
  assert.equal(bindXrefCommand('plan-base'), '-XREF BIND "plan-base"');
  assert.equal(bindXrefCommand('Site Plan'), '-XREF BIND "Site Plan"',
    'case and inner spaces are kept inside the quoted token');
  assert.equal(bindXrefCommand('bad"name'), null, 'a double quote cannot be quoted');
  assert.equal(bindXrefCommand('bad\nname'), null, 'control characters cannot be quoted');
  assert.equal(bindXrefCommand(''), null, 'an empty name is refused');
  assert.equal(insertXrefCommand('plan-base'), '-XREF INSERT "plan-base"');
  assert.equal(insertXrefCommand('Site Plan'), '-XREF INSERT "Site Plan"',
    'case and inner spaces are kept inside the quoted token');
  assert.equal(insertXrefCommand('bad"name'), null, 'a double quote cannot be quoted');
  assert.equal(insertXrefCommand('bad\nname'), null, 'control characters cannot be quoted');
  assert.equal(insertXrefCommand(''), null, 'an empty name is refused');
  assert.equal(xrefBindCommand('plan-base', 'bind'), '-XREF BIND "plan-base"',
    'the default Bind type submits -XREF BIND');
  assert.equal(xrefBindCommand('plan-base', 'insert'), '-XREF INSERT "plan-base"',
    'choosing Insert submits -XREF INSERT');
  assert.equal(xrefBindCommand('bad"name', 'insert'), null,
    'the Insert spelling refuses the same unquotable names');
});

test('-XREF INSERT and I take exactly one or more names and keep the Attach INSERT option', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('INSERT "plan-base"'), true, 'INSERT is admitted');
  assert.equal(spec.parse('I "plan-base"'), true, 'the I abbreviation is admitted');
  assert.equal(spec.parse('insert "Site Plan" other'), true,
    'INSERT takes one or more quoted names and the keyword is case-insensitive');
  assert.equal(spec.parse('i "Site Plan"'), true);
  assert.equal(spec.parse('INSERT'), false, 'INSERT needs a name');
  assert.equal(spec.parse('I'), false, 'the I abbreviation needs a name');
  assert.equal(spec.parse('INSERT ""'), false, 'INSERT refuses an empty name');
  assert.equal(spec.parse('INSERT " "'), false, 'INSERT refuses a whitespace-only name');
  assert.equal(spec.parse('INSERT "unbalanced'), false, 'INSERT refuses unbalanced quotes');
  assert.equal(spec.parse('INSERT "plan-base" "unterminated'), false);
  // Attach's tail INSERT x y [z] option still belongs to ATTACH, not to the
  // top-level INSERT action.
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2'), true,
    'Attach still accepts the two-value INSERT option');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 3'), true,
    'Attach still accepts the three-value INSERT option');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1'), false,
    'Attach still refuses an INSERT option without X and Y');
  // The selector is upper-cased but the INSERT/I keyword and quoted names keep
  // their typed case and spelling in the forwarded tail.
  const typed = '-xref insert "Site Plan" other';
  assert.equal(commandTextForHost(splitCommandText(typed), typed),
    '-XREF insert "Site Plan" other',
    'the INSERT keyword case and quoted name are kept in the tail');
  const abbreviated = '-xref i "Site Plan"';
  assert.equal(commandTextForHost(splitCommandText(abbreviated), abbreviated),
    '-XREF i "Site Plan"',
    'the I abbreviation and quoted name are kept in the tail');
});

test('Bind succeeds only from an accepted answer and fresh rows without the target; failures keep the row and host words', () => {
  const existing = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = { status: existing, statusError: '', commandResult: null };
  const command = '-XREF BIND "plan-base"';
  const accepted = { kind: 'accepted', command };
  const freshGone = status({
    documentLabel: 'plan.dwg',
    references: [reference({ name: 'other-ref' })],
  });

  assert.deepEqual(
    xrefBindTransition({ targetName: 'plan-base', baseline, status: freshGone, commandResult: null }),
    { kind: 'wait' },
    'the row disappearing without this command accepted is not success',
  );
  assert.deepEqual(
    xrefBindTransition({ targetName: 'plan-base', baseline, status: existing, commandResult: accepted }),
    { kind: 'wait' },
    'an accepted answer against the pre-submit snapshot is not success',
  );
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference()] }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'fresh rows that still contain the target are not success',
  );
  assert.deepEqual(
    xrefBindTransition({ targetName: 'plan-base', baseline, status: freshGone, commandResult: accepted }),
    { kind: 'succeeded' },
    'accepted plus a fresh snapshot without the target row is success',
  );
  const hostError = 'xref.bind_locked: a member entity of external reference \'plan-base\' is locked; unlock it first';
  const insertCommand = '-XREF INSERT "plan-base"';
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline, status: freshGone,
      commandResult: { kind: 'accepted', command: insertCommand },
    }),
    { kind: 'succeeded' },
    'an accepted -XREF INSERT answer plus fresh rows without the target is also success',
  );
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline, status: existing,
      commandResult: { kind: 'failed', command: insertCommand, error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'an Insert failure shows the host words verbatim and keeps the row',
  );
  assert.equal(referenceRows(freshGone).some(row => row.name === 'plan-base'), false,
    'the panel renders the refreshed rows without the bound target');

  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference()], error: hostError }),
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'a host refusal prose is carried verbatim and the row stays',
  );
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline, status: existing,
      commandResult: { kind: 'failed', command, error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
  );
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline, status: existing,
      commandResult: { kind: 'unsupported', command, reasonKey: 'command.unsupported' },
    }),
    { kind: 'failed', failure: { kind: 'local', key: 'command.unsupported', params: { command } } },
  );
  assert.deepEqual(
    xrefBindTransition({
      targetName: 'plan-base', baseline, status: existing,
      commandResult: { kind: 'blocked', command, messageKey: 'plugin.veto' },
    }),
    { kind: 'failed', failure: { kind: 'local', key: 'plugin.veto', params: { command } } },
  );
  assert.equal(referenceRows(existing).some(row => row.name === 'plan-base'), true,
    'failure leaves the target row visible');
});

test('both panels wire the live Bind action, the dialog and no disabled placeholder', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const refs = await readModule('references/references.ts');
  const hook = await readModule('references/use-xref-bind.ts');
  const dialog = await readModule('references/XrefBindDialog.tsx');
  const pure = await readModule('references/xref-bind.ts');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefBind'), 'Bind uses the shared controller');
    assert.ok(text.includes('XrefBindDialog'), 'Bind is dialog-backed');
    assert.ok(text.includes('xrefBindRefusalKey'), 'Bind row eligibility is explicit');
    assert.ok(text.includes('bind.requestBind(row)'), 'a row asks for Bind confirmation');
    assert.ok(text.includes('bind.busy'), 'an in-flight bind counts as busy');
    assert.ok(text.includes('bind.phase !== \'idle\''), 'the dialog opens from the controller phase');
    assert.ok(text.includes('disabled={bindRefusalKey !== null}'),
      'ineligible rows disable the Bind button with a reason');
    assert.ok(text.includes('t(bindRefusalKey, { name: row.name })'),
      'an ineligible row shows its reason in the title; Bind itself is live');
    assert.ok(text.includes('t(\'references.action.bind_name\', { name: row.name })'));
    assert.ok(text.includes('bind.confirmBind'));
    assert.ok(text.includes('bind.closeBind'));
    assert.ok(text.includes('bind.bindType'), 'the selected Bind Type reaches the dialog');
    assert.ok(text.includes('bind.setBindType'), 'the dialog can change the Bind Type');
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
    assert.equal(text.includes('REFERENCE_DISABLED_ACTIONS.map'), false,
      'no disabled footer placeholder list is rendered');
    assert.equal(text.includes('CLASSIC_XREF_DISABLED_ACTIONS.map'), false,
      'no classic disabled placeholder list is rendered');
    assert.equal(text.includes('references.refusal.bind'), false,
      'the retired bind refusal key is not referenced');
    assert.equal(text.includes('classicxref.refusal.bind'), false,
      'the retired classic bind refusal key is not referenced');
    assert.equal(text.includes('classicxref.bind_unsupported'), false,
      'the retired classic bind code is not referenced');
    assert.equal(text.includes('no write API'), false,
      'the panel no longer says Bind has no write API');
  }
  assert.ok(classic.includes('bind.closeBind'),
    'Escape closes the Bind confirmation before the panel');
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('xrefBindCommand'));
  assert.ok(hook.includes('setBindType'), 'the controller exposes the Bind Type setter');
  assert.ok(hook.includes("bindType: 'bind'"), 'Bind is the default Bind Type');
  assert.ok(hook.includes('xrefBindCommand(current.name, bindType)'),
    'confirm sends the command for the selected Bind Type');
  assert.ok(hook.includes('xrefBindTransition'));
  assert.ok(hook.includes('findReferenceRow'), 'the live row is re-checked before sending');
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(hook.includes("phase: 'succeeded'"), 'success is a real confirmed phase');
  assert.ok(pure.includes('requireFreshStatus: true'), 'success needs a fresh snapshot');
  assert.ok(pure.includes('requireAccepted: true'), 'success needs this command accepted');
  assert.ok(pure.includes('!rows.some(row => row.name === input.targetName)'),
    'success requires the target row to be gone');
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes("t('references.bind.title')"));
  assert.ok(dialog.includes("t(isInsert ? 'references.bind.confirm_insert' : 'references.bind.confirm', { name })"),
    'the explanation follows the selected Bind Type');
  assert.ok(dialog.includes("t('references.bind.command_label')"));
  assert.ok(dialog.includes("t('references.bind.type_group')"));
  assert.ok(dialog.includes("t('references.bind.type_bind')"));
  assert.ok(dialog.includes("t('references.bind.type_insert')"));
  assert.ok(dialog.includes("t(isInsert ? 'references.bind.submitting_insert' : 'references.bind.submitting', { name })"));
  assert.ok(dialog.includes("t(isInsert ? 'references.bind.submitting_button_insert' : 'references.bind.submitting_button')"));
  assert.ok(dialog.includes("t(isInsert ? 'references.bind.success_insert' : 'references.bind.success', { name })"));
  assert.ok(dialog.includes("t('references.bind.retry')"));
  assert.ok(dialog.includes("t('references.bind.ok')"));
  assert.ok(dialog.includes("t('references.bind.cancel')"));
  assert.ok(dialog.includes("t('references.bind.close')"));
  assert.ok(dialog.includes("checked={bindType === 'bind'}"), 'Bind is a controlled radio');
  assert.ok(dialog.includes("checked={bindType === 'insert'}"), 'Insert is a controlled radio');
  assert.ok(dialog.includes("onChange={() => onTypeChange('insert')}"),
    'Insert is selectable');
  assert.ok(dialog.includes("onChange={() => onTypeChange('bind')}"),
    'Bind is selectable');
  assert.equal(dialog.includes('defaultChecked'), false,
    'the Insert type is no longer a disabled placeholder');
  assert.equal(dialog.includes('insert_reason'), false,
    'the disabled Insert explanation is gone');
  assert.equal(dialog.includes('is-disabled'), false,
    'no Bind Type option is rendered disabled');
  assert.ok(dialog.includes('<code>{command}</code>'), 'the command is previewed');
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.equal(dialog.includes('help_label'), false, 'Bind has no Help button');
  assert.equal(dialog.includes('invoke('), false, 'the dialog dispatches only through the controller');

  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'bind')?.refusalKey, null,
    'Bind is a live action');
  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), []);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), []);
  assert.equal(refs.includes('references.refusal.bind'), false,
    'the retired bind refusal key is not referenced');
});

test('Bind/Insert copy is bilingual, explains both official naming rules/row removal/undo', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.bind', 'references.action.bind_name',
    'references.bind.title', 'references.bind.confirm',
    'references.bind.command_label', 'references.bind.submitting',
    'references.bind.submitting_button', 'references.bind.success',
    'references.bind.retry', 'references.bind.ok',
    'references.bind.cancel', 'references.bind.close',
    'references.bind.type_group', 'references.bind.type_bind',
    'references.bind.type_insert',
    'references.bind.refusal.no_document', 'references.bind.refusal.busy',
    'references.bind.refusal.nested', 'references.bind.refusal.not_loaded',
    'references.bind.refusal.invalid_name', 'references.bind.refusal.missing_row',
  ];
  const insertKeys = [
    'references.bind.confirm_insert', 'references.bind.submitting_insert',
    'references.bind.submitting_button_insert', 'references.bind.success_insert',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].length > 0, `${key} is non-empty`);
    assert.ok(zh[key].length > 0, `${key} is non-empty`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not modeled|not modelled|in this build|this build|development|host/i, key);
    assert.doesNotMatch(zh[key], /本构建|未建模|开发|宿主/, key);
  }
  for (const key of insertKeys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].length > 0, `${key} is non-empty`);
    assert.ok(zh[key].length > 0, `${key} is non-empty`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not modeled|not modelled|in this build|this build|development|host/i, key);
    assert.doesNotMatch(zh[key], /本构建|未建模|开发|宿主/, key);
  }
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    const confirm = catalog['references.bind.confirm'];
    assert.match(confirm, /\{name\}/, `${locale} confirms the target name`);
    assert.match(confirm, /\$<n>\$/, `${locale} explains the $<n>$ namespace slot`);
    assert.equal(catalog['references.refusal.bind'], undefined,
      `${locale} no longer claims panel Bind is unavailable`);
    assert.equal(catalog['classicxref.refusal.bind'], undefined,
      `${locale} no longer claims classic Bind is unavailable`);
    assert.equal(catalog['classicxref.action.bind'], undefined,
      `${locale} no longer keeps the classic-only bind label`);
    assert.equal(catalog['references.bind.insert_reason'], undefined,
      `${locale} no longer says only Bind is available`);
  }
  assert.match(en['references.bind.title'], /^Bind Xrefs$/);
  assert.match(en['references.bind.confirm'], /keeps the xref namespace/i);
  assert.match(en['references.bind.confirm'], /namespaced blocks keep/i);
  assert.match(en['references.bind.confirm'], /\$0\$/);
  assert.match(en['references.bind.confirm'], /\$<n>\$/);
  assert.match(en['references.bind.confirm'], /removes the external-reference row/i);
  assert.match(en['references.bind.confirm'], /keeps the reference's entities and placement/i);
  assert.match(en['references.bind.confirm'], /undo/i);
  assert.doesNotMatch(en['references.bind.confirm'], /_<n>/,
    'Bind no longer uses the `_<n>` suffix');
  assert.doesNotMatch(en['references.bind.confirm'], /local names/i,
    'Bind never strips names to prefixless local names');
  assert.match(zh['references.bind.confirm'], /保留外部参照命名空间/);
  assert.match(zh['references.bind.confirm'], /\$0\$/);
  assert.match(zh['references.bind.confirm'], /\$<n>\$/);
  assert.match(zh['references.bind.confirm'], /移除该外部参照行/);
  assert.match(zh['references.bind.confirm'], /保留参照的实体和插入位置不变/);
  assert.match(zh['references.bind.confirm'], /撤销/);
  assert.doesNotMatch(zh['references.bind.confirm'], /_<n>/,
    'Bind no longer uses the `_<n>` suffix');
  assert.doesNotMatch(zh['references.bind.confirm'], /本地名称/,
    'Bind never strips names to prefixless local names');
  assert.match(en['references.bind.confirm_insert'], /\{name\}/);
  assert.match(en['references.bind.confirm_insert'], /strips the xref name/i);
  assert.match(en['references.bind.confirm_insert'], /\$0\$/);
  assert.match(en['references.bind.confirm_insert'], /No name incrementing occurs/i);
  assert.match(en['references.bind.confirm_insert'], /same-name local block or layer is reused/i);
  assert.match(en['references.bind.confirm_insert'], /assumes the local object's properties/i);
  assert.match(en['references.bind.confirm_insert'], /removes the external-reference row/i);
  assert.match(en['references.bind.confirm_insert'], /keeps the reference's entities and placement/i);
  assert.match(en['references.bind.confirm_insert'], /undo/i);
  assert.doesNotMatch(en['references.bind.confirm_insert'], /keeps the xref namespace/i,
    'Insert never promises keeping the xref namespace');
  assert.doesNotMatch(en['references.bind.confirm_insert'], /_<n>/,
    'Insert never uses the `_<n>` suffix');
  assert.match(zh['references.bind.confirm_insert'], /\{name\}/);
  assert.match(zh['references.bind.confirm_insert'], /剥掉外部参照名称/);
  assert.match(zh['references.bind.confirm_insert'], /\$0\$/);
  assert.match(zh['references.bind.confirm_insert'], /不递增名称/);
  assert.match(zh['references.bind.confirm_insert'], /直接复用本地块或图层/);
  assert.match(zh['references.bind.confirm_insert'], /采用本地对象的属性/);
  assert.match(zh['references.bind.confirm_insert'], /移除该外部参照行/);
  assert.match(zh['references.bind.confirm_insert'], /保留参照的实体和插入位置不变/);
  assert.match(zh['references.bind.confirm_insert'], /撤销/);
  assert.doesNotMatch(zh['references.bind.confirm_insert'], /保留外部参照命名空间/,
    'Insert never promises keeping the xref namespace');
  assert.doesNotMatch(zh['references.bind.confirm_insert'], /_<n>/,
    'Insert never uses the `_<n>` suffix');
  assert.match(en['references.bind.success'], /\$<n>\$/);
  assert.match(zh['references.bind.success'], /外部参照命名空间/);
  assert.match(en['references.bind.success_insert'], /stripped to local names/i);
  assert.match(en['references.bind.success_insert'], /reusing same-name local objects/i);
  assert.match(zh['references.bind.success_insert'], /改为本地名称/);
  assert.match(zh['references.bind.success_insert'], /直接复用/);
  assert.match(en['references.bind.type_bind'], /Bind/);
  assert.match(en['references.bind.type_insert'], /Insert/);
  assert.match(zh['references.bind.type_bind'], /绑定/);
  assert.match(zh['references.bind.type_insert'], /插入/);
  assert.match(en['references.bind.refusal.not_loaded'], /loaded/i);
  assert.match(zh['references.bind.refusal.not_loaded'], /已加载/);
  assert.match(en['references.bind.refusal.nested'], /nested/i);
  assert.match(zh['references.bind.refusal.nested'], /嵌套/);
  assert.match(en['references.bind.refusal.invalid_name'], /quote/i);
  assert.match(zh['references.bind.refusal.invalid_name'], /引用/);
  assert.match(en['references.bind.refusal.no_document'], /open a drawing/i);
  assert.match(zh['references.bind.refusal.no_document'], /先打开图纸/);
  assert.match(en['references.bind.refusal.busy'], /current command/i);
  assert.match(zh['references.bind.refusal.busy'], /当前命令/);
  assert.match(en['references.bind.refusal.missing_row'], /no longer/i);
  assert.match(zh['references.bind.refusal.missing_row'], /不在列表/);

  for (const key of [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
    'draw.kind.xref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.classicxref.hint', 'draw.kind.dashxref.hint',
  ]) {
    assert.match(en[key], /-XREF BIND/, `${key} names the bind command`);
    assert.match(zh[key], /-XREF BIND/, `${key} zh names the bind command`);
    assert.match(en[key], /-XREF INSERT/, `${key} names the insert command`);
    assert.match(zh[key], /-XREF INSERT/, `${key} zh names the insert command`);
    assert.match(en[key], /\$<n>\$/, `${key} explains the Bind namespace slot`);
    assert.match(zh[key], /\$<n>\$/, `${key} zh explains the Bind namespace slot`);
    assert.match(en[key], /local names/i, `${key} explains the Insert strip`);
    assert.match(zh[key], /本地名称/, `${key} zh explains the Insert strip`);
    assert.doesNotMatch(en[key], /Insert keeps the xref namespace/i,
      `${key} does not invert the Insert semantics`);
    assert.doesNotMatch(zh[key], /插入.*保留外部参照命名空间/,
      `${key} zh does not invert the Insert semantics`);
    assert.doesNotMatch(en[key], /Bind.*disabled/i, `${key} no longer keeps bind disabled`);
    assert.doesNotMatch(en[key], /no write API/i, `${key} no longer says bind has no write API`);
    assert.doesNotMatch(zh[key], /绑定.*禁用/, `${key} zh no longer keeps bind disabled`);
    assert.doesNotMatch(zh[key], /写 API/, `${key} zh no longer says bind has no write API`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
});
