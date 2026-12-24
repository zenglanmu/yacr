// Round 127 Model Info actions: deep-linked category selection, the status-bar
// Geo-location entry and the real Statistics purge path.
//
// The store and helpers are imported and exercised directly; the component,
// status bar and stylesheet are checked as source text because Node has no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  closeConceptModelInfoDialog,
  conceptModelInfoDialogCategory,
  conceptModelInfoDialogOpen,
  openConceptModelInfoDialog,
  selectConceptModelInfoCategory,
  subscribeConceptModelInfoDialog,
} from '../src/domains/concept/model-info-dialog.ts';
import {
  CONCEPT_MODEL_INFO_CATEGORIES,
  DEFAULT_CONCEPT_MODEL_INFO_CATEGORY,
  resolveConceptModelInfoCategory,
} from '../src/domains/concept/model-info.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;
const METRICS = JSON.parse(
  await readFile(new URL('./fixtures/concept-statusbar-metrics.json', import.meta.url), 'utf8'),
);

function resetModelInfo() {
  openConceptModelInfoDialog('animation');
  closeConceptModelInfoDialog();
}

test('all eleven category tokens resolve; geo_location aliases geo-location', () => {
  assert.equal(CONCEPT_MODEL_INFO_CATEGORIES.length, 11);
  assert.equal(DEFAULT_CONCEPT_MODEL_INFO_CATEGORY, 'animation');
  for (const category of CONCEPT_MODEL_INFO_CATEGORIES) {
    assert.equal(resolveConceptModelInfoCategory(category.id), category.id);
  }
  assert.equal(resolveConceptModelInfoCategory('geo_location'), 'geo-location');
  assert.equal(resolveConceptModelInfoCategory(' GEO_location '), 'geo-location');
  assert.equal(resolveConceptModelInfoCategory('Statistics'), 'statistics');
  for (const undecided of [
    undefined, null, '', '   ', 'geo location', 'statistic', 'file.txt', 7, {}, [], true,
  ]) {
    assert.equal(
      resolveConceptModelInfoCategory(undecided),
      null,
      `${String(undecided)} must not resolve to a category`,
    );
  }
});

test('deep links select the category, keep it across close and ignore repeated or unknown calls', () => {
  resetModelInfo();
  let calls = 0;
  const off = subscribeConceptModelInfoDialog(() => { calls += 1; });

  assert.equal(conceptModelInfoDialogOpen(), false);
  assert.equal(conceptModelInfoDialogCategory(), 'animation');

  openConceptModelInfoDialog('statistics');
  assert.equal(conceptModelInfoDialogOpen(), true);
  assert.equal(conceptModelInfoDialogCategory(), 'statistics');
  assert.equal(calls, 1);

  openConceptModelInfoDialog('statistics');
  assert.equal(calls, 1, 'opening on the same category is a no-op');

  openConceptModelInfoDialog('geo_location');
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location');
  assert.equal(calls, 2, 'a new deep link updates the open window');

  openConceptModelInfoDialog('bogus');
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location');
  assert.equal(calls, 2, 'an unknown token keeps the current category');

  // A click handler passes its event object when the function is used
  // directly as onClick: a non-string argument behaves like a bare open.
  openConceptModelInfoDialog({});
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location');
  assert.equal(calls, 2, 'a non-string argument keeps the current category');

  openConceptModelInfoDialog();
  assert.equal(conceptModelInfoDialogOpen(), true);
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location');
  assert.equal(calls, 2, 'the bare open keeps the current category and does not notify');

  selectConceptModelInfoCategory('units');
  assert.equal(conceptModelInfoDialogCategory(), 'units');
  assert.equal(calls, 3);
  selectConceptModelInfoCategory('units');
  selectConceptModelInfoCategory('not-a-category');
  assert.equal(conceptModelInfoDialogCategory(), 'units');
  assert.equal(calls, 3, 'repeated or unknown selection is ignored');

  selectConceptModelInfoCategory('geo_location');
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location');
  assert.equal(calls, 4);

  closeConceptModelInfoDialog();
  assert.equal(conceptModelInfoDialogOpen(), false);
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location', 'closing keeps the category');
  assert.equal(calls, 5);

  selectConceptModelInfoCategory('text');
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location', 'selection is ignored while closed');

  openConceptModelInfoDialog();
  assert.equal(conceptModelInfoDialogOpen(), true);
  assert.equal(conceptModelInfoDialogCategory(), 'geo-location', 'bare reopen keeps the last category');
  assert.equal(calls, 6);

  closeConceptModelInfoDialog();
  openConceptModelInfoDialog('bogus');
  assert.equal(conceptModelInfoDialogOpen(), true);
  assert.equal(
    conceptModelInfoDialogCategory(),
    'geo-location',
    'an unknown token falls back to the current category',
  );

  off();
  closeConceptModelInfoDialog();
  resetModelInfo();
});

test('the dialog reads and writes the shared category store instead of a local copy', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const sidebar = await readModule('domains/concept/ConceptModelInfoSidebar.tsx');
  const staticPages = await readModule('domains/concept/ConceptModelInfoStaticPages.tsx');
  assert.ok(hook.includes('conceptModelInfoDialogCategory'));
  assert.ok(source.includes('selectConceptModelInfoCategory'));
  assert.ok(hook.includes('selectConceptModelInfoCategory'));
  assert.equal(source.includes('useState<ConceptModelInfoCategoryId>'), false);
  assert.equal(hook.includes('useState<ConceptModelInfoCategoryId>'), false);
  assert.ok(sidebar.includes('onClick={() => onSelect(category.id)}'));
  assert.ok(source.includes('onSelect={selectConceptModelInfoCategory}'));
  assert.ok(hook.includes('selectConceptModelInfoCategory(next.id)'));
  assert.ok(hook.includes('tabRefs.current[activeRef.current]?.focus()'));
  assert.ok(source.includes('if (!open) return null;'));
  assert.ok(hook.includes("event.key !== 'Escape'"));

  // The Geo-location page still reports only the real unavailable state with
  // disabled actions; no coordinates or editable fake settings are invented.
  const geoStart = staticPages.indexOf('function GeoPage');
  assert.ok(geoStart >= 0, 'function GeoPage must exist');
  const geo = staticPages.slice(geoStart);
  assert.ok(source.includes("case 'geo-location':"));
  assert.ok(source.includes('return <GeoPage t={t} />;'));
  assert.ok(geo.includes("t('concept.model_info.geo.unavailable')"));
  assert.ok(geo.includes('labelKey="concept.model_info.geo.add_location"'));
  assert.ok(geo.includes('labelKey="concept.model_info.geo.set_manual"'));
  assert.equal(/latitude|longitude|coordinate/i.test(geo), false, 'no invented location data');
});

test('Statistics Purge Unused is admission-gated and runs the real PURGE selector', async () => {
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const statistics = await readModule('domains/concept/ConceptModelInfoStatisticsPage.tsx');

  assert.ok(hook.includes('modelInfoStatistics(status)'));
  assert.ok(hook.includes("const purgeAdmitted = shell.canCommand('PURGE');"));
  assert.ok(hook.includes("if (!shell.canCommand('PURGE')) return;"));
  assert.ok(statistics.includes('disabled={!purgeAdmitted}'));
  assert.ok(statistics.includes('title={purgeTitle}'));
  assert.ok(statistics.includes('onClick={runPurge}'));
  assert.ok(hook.includes("shell.runCommand('PURGE')"));
  assert.ok(hook.includes('closeConceptModelInfoDialog()'));
  assert.ok(statistics.includes("t('concept.model_info.statistics.purge')"));
  assert.ok(hook.includes("t('concept.model_info.statistics.purge_hint')"));
  assert.ok(hook.includes("'units_dialog.no_document'"));
  assert.ok(hook.includes("'concept.model_info.unavailable'"));

  // Fix Problems stays disabled with a neutral title: the drawing audit is
  // detect-only, so wiring it to a repair-labelled button would be false.
  assert.ok(statistics.includes('<DisabledButton labelKey="concept.model_info.statistics.fix" t={t} />'));
  // The real detect-only AUDIT command now has its own Check Drawing action;
  // it is never wired to the disabled Fix Problems entry.
  assert.ok(hook.includes("shell.runCommand('AUDIT')"));
  const auditRunAt = hook.indexOf("shell.runCommand('AUDIT')");
  const fixAt = statistics.indexOf("labelKey=\"concept.model_info.statistics.fix\"");
  assert.ok(
    auditRunAt >= 0 && fixAt >= 0 &&
      statistics.indexOf('onClick={runAudit}') < fixAt,
    'the audit run belongs to the audit action, ahead of the disabled fix button',
  );

  // No direct IPC and no local success/result state that could fake a purge:
  // the shared command funnel and status banner own the real outcome.
  assert.equal(hook.includes('invoke('), false);
  assert.equal(hook.includes('cad_command'), false);
  const purgeRunStart = hook.indexOf('function runPurge(): void {');
  const purgeRunEnd = hook.indexOf('\n  }', purgeRunStart);
  const auditRunStart = hook.indexOf('function runAudit(): void {');
  const auditRunEnd = hook.indexOf('\n  }', auditRunStart);
  assert.ok(purgeRunStart >= 0 && purgeRunEnd > purgeRunStart);
  assert.ok(auditRunStart >= 0 && auditRunEnd > auditRunStart);
  const statisticsBehaviour = [
    statistics,
    hook.slice(purgeRunStart, purgeRunEnd),
    hook.slice(auditRunStart, auditRunEnd),
  ].join('\n');
  assert.equal(statisticsBehaviour.includes('setError'), false);
  assert.equal(statisticsBehaviour.includes('setCommandResult'), false);
  assert.equal(statisticsBehaviour.includes('commandResult'), false);
  assert.equal(/success|成功/i.test(statisticsBehaviour), false);
});

test('PURGE admission requires an open idle document in the concept domain', () => {
  setCommandCatalog(['PURGE', 'AUDIT']);
  const open = { documentLabel: 'model.ymodel', loading: false };
  assert.equal(admitCommandText('PURGE', { status: open, domain: 'concept' }).kind, 'admitted');
  assert.equal(
    admitCommandText('PURGE', {
      status: { documentLabel: null, loading: false },
      domain: 'concept',
    }).kind,
    'unavailable',
    'no document disables the purge action',
  );
  assert.equal(
    admitCommandText('PURGE', { status: open, domain: 'concept', pending: true }).kind,
    'unavailable',
    'a command in flight disables the purge action',
  );
  assert.equal(
    admitCommandText('PURGE', { status: null, domain: 'concept' }).kind,
    'unavailable',
    'before the host status arrives the action is disabled',
  );
  // AUDIT is real but detect-only; it is wired to Check Drawing, never to Fix Problems.
  assert.equal(admitCommandText('AUDIT', { status: open, domain: 'concept' }).kind, 'admitted');
  setCommandCatalog([]);
});

test('bare PURGE is the real Purge dialog selector, not a fabricated purge result', () => {
  assert.deepEqual(localSelectorFor('PURGE', 'desktop'), { kind: 'purge' });
  assert.deepEqual(localSelectorFor('purge', 'desktop'), { kind: 'purge' });
  assert.equal(
    localSelectorFor('PURGE LAYER', 'desktop'),
    null,
    'the typed per-kind form stays the host command',
  );
});

test('the status bar geo pin opens the geo-location page ahead of the info button', async () => {
  const bar = await readModule('components/ConceptStatusBar.tsx');
  const css = await readModule('components/ConceptStatusBar.css');

  assert.ok(bar.includes("import { openConceptModelInfoDialog } from '../domains/concept/model-info-dialog.ts';"));
  const geoClass = bar.indexOf('className="concept-statusbar__geo"');
  assert.ok(geoClass >= 0, 'the geo button must exist');
  const geoStart = bar.lastIndexOf('<button', geoClass);
  assert.ok(geoStart >= 0);
  const geo = bar.slice(geoStart, bar.indexOf('</button>', geoClass));
  assert.ok(geo.includes('type="button"'));
  assert.ok(geo.includes("aria-label={t('concept.model_info.geo.open')}"));
  assert.ok(geo.includes("title={t('concept.model_info.geo.open')}"));
  assert.ok(geo.includes("onClick={() => openConceptModelInfoDialog('geo-location')}"));
  assert.ok(geo.includes('<Icon name="pin" size={16} />'));

  assert.ok(
    bar.indexOf('concept-statusbar__geo') < bar.indexOf('concept-statusbar__model-info'),
    'the geo pin sits ahead of the Model Info button',
  );
  assert.ok(
    bar.indexOf('concept-statusbar__model-info') < bar.indexOf('concept-statusbar__lead'),
    'both icon buttons stay before the hint area',
  );

  const infoClass = bar.indexOf('className="concept-statusbar__model-info"');
  assert.ok(infoClass >= 0, 'the Model Info button must exist');
  const infoStart = bar.lastIndexOf('<button', infoClass);
  assert.ok(infoStart >= 0);
  const info = bar.slice(infoStart, bar.indexOf('</button>', infoClass));
  assert.ok(info.includes('type="button"'));
  assert.ok(info.includes('onClick={openConceptModelInfoDialog}'));
  assert.ok(info.includes("aria-label={t('concept.model_info.open')}"));
  assert.ok(info.includes("title={t('concept.model_info.open')}"));
  assert.ok(info.includes('<Icon name="info" size={16} />'));

  const geoRuleStart = css.indexOf('.concept-statusbar__geo {');
  assert.ok(geoRuleStart >= 0, 'the geo entry must be styled');
  const rule = css.slice(geoRuleStart, css.indexOf('}', geoRuleStart));
  assert.ok(rule.includes('flex: 0 0 auto;'), 'the icon never shrinks into the hint line');
  assert.ok(rule.includes(`width: ${METRICS.geo.widthPx}px;`));
  assert.ok(rule.includes(`height: ${METRICS.geo.heightPx}px;`));
  assert.ok(rule.includes(`color: ${METRICS.geo.color};`));
  assert.ok(css.includes('.concept-statusbar__geo:hover'));
  assert.ok(css.includes('.concept-statusbar__geo:focus-visible'));
});

test('the new Model Info entry and purge hint keys exist in both locales without development copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.model_info.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.model_info.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  for (const key of [
    'concept.model_info.geo.open',
    'concept.model_info.statistics.purge_hint',
    'concept.model_info.statistics.purge',
    'concept.model_info.statistics.fix',
    'concept.model_info.statistics.audit',
    'concept.model_info.statistics.audit_hint',
  ]) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }

  // No new success copy claims the purge action; the shared funnel reports it.
  for (const key of Object.keys(zh).filter(key => key.startsWith('concept.model_info.statistics.'))) {
    assert.equal(/success|成功/i.test(zh[key]), false, `zh-CN ${key} claims a result`);
    assert.equal(/success/i.test(en[key]), false, `en ${key} claims a result`);
  }
});
