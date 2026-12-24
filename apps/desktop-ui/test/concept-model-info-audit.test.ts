// Round 154 Model Info > Statistics audit entry: a real "Check Drawing…"
// button that closes the window and runs the shared detect-only AUDIT command
// through the one command funnel.
//
// Node has no DOM, so the component is asserted as source text (same style as
// the other Model Info suites): the button markup, admission gating, the
// close-then-run ordering, the untouched disabled Fix Problems entry and the
// real PURGE path are pinned from the dialog source; admission goes through the
// real `admitCommandText` and both i18n catalogs are read directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;
const REPAIR_WORDING = /\bfix\b|\brepair\b|修复|修正/i;

async function statisticsSource() {
  return readModule('domains/concept/ConceptModelInfoStatisticsPage.tsx');
}

test('Statistics has a real Check Drawing button gated on AUDIT admission', async () => {
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const statistics = await statisticsSource();

  assert.ok(hook.includes("const auditAdmitted = shell.canCommand('AUDIT');"));
  assert.ok(statistics.includes('disabled={!auditAdmitted}'));
  assert.ok(statistics.includes('title={auditTitle}'));
  assert.ok(statistics.includes('aria-label={t(\'concept.model_info.statistics.audit\')}'));
  assert.ok(statistics.includes('onClick={runAudit}'));
  assert.ok(statistics.includes("{t('concept.model_info.statistics.audit')}"));
  assert.ok(hook.includes("t('concept.model_info.statistics.audit_hint')"));

  // Without a document the neutral "no drawing is open" title is used; with a
  // document but a pending command the shared unavailable title is used.
  assert.ok(hook.includes("'units_dialog.no_document'"));
  assert.ok(hook.includes("'concept.model_info.unavailable'"));

  // The button is a real <button> in the shared row, reusing the existing
  // stylesheet class rather than inventing a new visual treatment.
  const buttonAt = statistics.indexOf('onClick={runAudit}');
  assert.ok(buttonAt >= 0);
  const buttonStart = statistics.lastIndexOf('<button', buttonAt);
  assert.ok(buttonStart >= 0);
  const button = statistics.slice(buttonStart, statistics.indexOf('</button>', buttonAt));
  assert.ok(button.includes('type="button"'));
  assert.ok(button.includes('className="concept-model-info__button"'));
  assert.ok(button.includes('disabled={!auditAdmitted}'), 'admission controls the button');
  assert.ok(statistics.includes('className="concept-model-info__button-row"'));
});

test('clicking Check Drawing closes the window and runs AUDIT through the one funnel', async () => {
  const source = await readModule('domains/concept/useModelInfoDialog.ts');
  const statistics = await statisticsSource();
  const runStart = source.indexOf('function runAudit(): void {');
  assert.ok(runStart >= 0, 'runAudit must exist');
  const runEnd = source.indexOf('\n  }', runStart);
  assert.ok(runEnd > runStart, 'runAudit must be a complete function');
  const runAudit = source.slice(runStart, runEnd);

  assert.ok(runAudit.includes("if (!shell.canCommand('AUDIT')) return;"));
  assert.ok(runAudit.includes('closeConceptModelInfoDialog();'));
  assert.ok(runAudit.includes("shell.runCommand('AUDIT');"));
  assert.ok(
    runAudit.indexOf('closeConceptModelInfoDialog();') <
      runAudit.indexOf("shell.runCommand('AUDIT');"),
    'the window closes before the command runs',
  );

  // AUDIT is payload-free and goes through the shared shell funnel only.
  assert.equal(
    (source.match(/runCommand\('AUDIT'\)/g) ?? []).length,
    1,
    'AUDIT is dispatched once from the dialog',
  );
  assert.equal(/runCommand\(['"]AUDIT [^'"]*['"]\)/.test(source), false, 'no AUDIT payload/repair form');
  assert.equal(source.includes('submitCommand(\'AUDIT\')'), false);
  assert.equal(source.includes('invoke('), false, 'no direct IPC');
  assert.equal(source.includes('@tauri-apps'), false);
  assert.equal(source.includes('cad_command'), false);
  assert.equal(/fetch\(|XMLHttpRequest/.test(source), false);

  // No local result/success state could pretend the audit reported anything:
  // the shared command funnel owns the real report.
  const purgeStart = source.indexOf('function runPurge(): void {');
  assert.ok(purgeStart >= 0, 'runPurge must exist');
  const purgeEnd = source.indexOf('\n  }', purgeStart);
  assert.ok(purgeEnd > purgeStart, 'runPurge must be a complete function');
  const runPurge = source.slice(purgeStart, purgeEnd);
  for (const forbidden of [
    'setCommandResult',
    'commandResult',
    'setAuditResult',
    'auditReport',
    'setError',
    'success',
  ]) {
    assert.equal(statistics.includes(forbidden), false, `Statistics must not fake: ${forbidden}`);
    assert.equal(runPurge.includes(forbidden), false, `Purge must not fake: ${forbidden}`);
    assert.equal(runAudit.includes(forbidden), false, `Audit must not fake: ${forbidden}`);
  }

  // The disabled Fix Problems button is not this action and never runs AUDIT.
  const fixAt = statistics.indexOf("labelKey=\"concept.model_info.statistics.fix\"");
  assert.ok(fixAt >= 0, 'the disabled Fix Problems button stays in the statistics page');
  assert.ok(statistics.includes('<DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />'));
  assert.ok(statistics.indexOf('onClick={runAudit}') < fixAt, 'Check Drawing sits before Fix Problems');
  assert.equal(/<button[^>]*>\s*\{t\('concept.model_info.statistics.fix'\)\}/.test(statistics), false);
});

test('the existing Purge action and the statistics content are unchanged', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const statistics = await statisticsSource();

  // Purge keeps its admission gate, real selector, and close-before-run order.
  assert.ok(hook.includes('modelInfoStatistics(status)'));
  assert.ok(hook.includes("const purgeAdmitted = shell.canCommand('PURGE');"));
  assert.ok(hook.includes("if (!shell.canCommand('PURGE')) return;"));
  assert.ok(statistics.includes('disabled={!purgeAdmitted}'));
  assert.ok(statistics.includes('title={purgeTitle}'));
  assert.ok(statistics.includes('onClick={runPurge}'));
  assert.ok(hook.includes("shell.runCommand('PURGE')"));
  assert.ok(hook.includes('closeConceptModelInfoDialog();'));
  assert.ok(statistics.includes("{t('concept.model_info.statistics.purge')}"));
  assert.ok(hook.includes("t('concept.model_info.statistics.purge_hint')"));
  assert.ok(statistics.indexOf('onClick={runPurge}') < statistics.indexOf('onClick={runAudit}'));

  // Rows, headers, the empty state and the disabled Show nested checkbox stay.
  assert.ok(statistics.includes("{t('concept.model_info.statistics.name')}"));
  assert.ok(statistics.includes("{t('concept.model_info.statistics.count')}"));
  assert.ok(statistics.includes("{t('concept.model_info.statistics.empty')}"));
  assert.ok(statistics.includes('rows.map(row =>'));
  assert.ok(statistics.includes('{row.count}'));
  assert.ok(statistics.includes('<DisabledCheck labelKey="concept.model_info.statistics.show_nested" t={t} />'));

  // The audit action is confined to the statistics page; other pages still
  // render through their own cases.
  const source = dialog;
  for (const page of [
    "case 'animation':",
    "case 'components':",
    "case 'file':",
    "case 'units':",
    "case 'statistics':",
  ]) {
    assert.ok(source.includes(page), `${page} must remain`);
  }
  const runAuditStart = hook.indexOf('function runAudit(): void {');
  const runAuditEnd = hook.indexOf('\n  }', runAuditStart);
  assert.ok(runAuditStart >= 0 && runAuditEnd > runAuditStart);
  const outsideAudit = hook.replace(hook.slice(runAuditStart, runAuditEnd), '');
  assert.equal(outsideAudit.includes("runCommand('AUDIT')"), false);
  assert.equal(statistics.includes("runCommand('AUDIT')"), false);
});

test('AUDIT admission needs an open idle document in the concept domain', () => {
  setCommandCatalog(HOST_NAMES);
  const open = { documentLabel: 'model.ymodel', loading: false };
  assert.equal(admitCommandText('AUDIT', { status: open, domain: 'concept' }).kind, 'admitted');
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('AUDIT'), true);
  assert.equal(
    admitCommandText('AUDIT', {
      status: { documentLabel: null, loading: false },
      domain: 'concept',
    }).kind,
    'unavailable',
    'no document disables the audit action',
  );
  assert.equal(
    admitCommandText('AUDIT', { status: open, domain: 'concept', pending: true }).kind,
    'unavailable',
    'a command in flight disables the audit action',
  );
  assert.equal(
    admitCommandText('AUDIT', { status: null, domain: 'concept' }).kind,
    'unavailable',
    'before the host status arrives the audit action is disabled',
  );
  setCommandCatalog([]);
});

test('both catalogs word the audit entry neutrally without repair claims', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  for (const key of [
    'concept.model_info.statistics.audit',
    'concept.model_info.statistics.audit_hint',
  ]) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
      assert.doesNotMatch(catalog[key], REPAIR_WORDING, `${locale} ${key} must not claim a repair`);
    }
  }

  assert.match(zh['concept.model_info.statistics.audit'], /核查|检查/);
  assert.match(zh['concept.model_info.statistics.audit_hint'], /报告/);
  assert.match(zh['concept.model_info.statistics.audit_hint'], /不会改动/);
  assert.match(en['concept.model_info.statistics.audit'], /check/i);
  assert.match(en['concept.model_info.statistics.audit_hint'], /report/i);
  assert.match(en['concept.model_info.statistics.audit_hint'], /not changed/i);

  // The labels stay distinct from the disabled Fix Problems entry.
  assert.notEqual(zh['concept.model_info.statistics.audit'], zh['concept.model_info.statistics.fix']);
  assert.notEqual(en['concept.model_info.statistics.audit'], en['concept.model_info.statistics.fix']);

  // The key sets stay identical between the two catalogs.
  assert.deepEqual(
    Object.keys(zh).filter(key => key.startsWith('concept.model_info.statistics.')).sort(),
    Object.keys(en).filter(key => key.startsWith('concept.model_info.statistics.')).sort(),
  );
});

test('the dialog stays under the code-file ceiling', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const lines = source.split('\n').length;
  assert.ok(lines < 1000, `ConceptModelInfoDialog.tsx has ${lines} lines`);
  assert.ok(lines >= 180, `ConceptModelInfoDialog.tsx has ${lines} lines, expected >= 180`);
  assert.ok(lines <= 280, `ConceptModelInfoDialog.tsx has ${lines} lines, expected <= 280`);
});
