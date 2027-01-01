// Mechanical Help Center hint fallback tests (rounds 25 and 26).
//
// Split out of `mechanical-help-center.test.ts` in round 272 without changing
// any test name or assertion. The catalog naming candidates are checked against
// the real ribbon, simplified ribbon and menu rows; a candidate is hidden when
// the real catalog does not carry it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
  mechanicalHelpHintKey,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';

function localizer(catalog: Record<string, string>): (key: string) => string {
  return key => catalog[key] ?? key;
}

async function catalogs(): Promise<{ en: Record<string, string>; zh: Record<string, string> }> {
  return {
    en: await readCatalog('en') as Record<string, string>,
    zh: await readCatalog('zh-CN') as Record<string, string>,
  };
}

function expectedEntries() {
  const entries: Array<{
    id: string;
    labelKey: string;
    icon: string;
    hintKey: string | null;
    explicitHint: boolean;
    kind: string;
    value: string;
    category: string;
  }> = [];
  const seen = new Set<string>();
  const visitItem = (item: any, category: string) => {
    if (item.pendingKey === undefined) {
      let kind: 'command' | 'action' | null = null;
      let value = '';
      if (typeof item.command === 'string' && item.command.trim() !== '') {
        kind = 'command';
        value = item.command.trim().toUpperCase();
      } else if (typeof item.action === 'string' && item.action.trim() !== '') {
        kind = 'action';
        value = item.action.trim();
      }
      if (kind !== null) {
        const key = `${kind}:${value}`;
        if (!seen.has(key)) {
          seen.add(key);
          const explicitHint = typeof item.hintKey === 'string' && item.hintKey.trim().length > 0
            ? item.hintKey.trim()
            : null;
          entries.push({
            id: item.id,
            labelKey: item.labelKey,
            icon: item.icon,
            hintKey: explicitHint ?? (
              item.labelKey.endsWith('.hint') ? item.labelKey : `${item.labelKey}.hint`
            ),
            explicitHint: explicitHint !== null,
            kind,
            value,
            category,
          });
        }
      }
    }
    for (const variant of item.variants ?? []) visitItem(variant, category);
  };
  for (const tab of [
    ...MECHANICAL_RIBBON_TABS,
    ...(['part', 'assembly', 'drawing'] as const).flatMap(
      kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
    ),
    ...MECHANICAL_MENU,
  ]) {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        visitItem(item, tab.labelKey);
      }
    }
  }
  return entries;
}

test('hint keys prefer the source row, fall back for every label and hide missing keys', async () => {
  assert.equal(mechanicalHelpHintKey({ labelKey: 'draw.kind.sample' }), 'draw.kind.sample.hint');
  assert.equal(
    mechanicalHelpHintKey({ labelKey: 'draw.kind.sample', hintKey: 'mechanical.item.sample.hint' }),
    'mechanical.item.sample.hint',
    'an existing source hintKey wins over the naming fallback',
  );
  assert.equal(
    mechanicalHelpHintKey({ labelKey: 'draw.kind.sample', hintKey: '   ' }),
    'draw.kind.sample.hint',
    'a blank source hintKey falls back',
  );
  assert.equal(
    mechanicalHelpHintKey({ labelKey: 'mechanical.item.sample' }),
    'mechanical.item.sample.hint',
    'non-draw.kind labels use the same naming candidate',
  );
  assert.equal(mechanicalHelpHintKey({ labelKey: 'file.about' }), 'file.about.hint');
  assert.equal(
    mechanicalHelpHintKey({ labelKey: 'draw.kind.sample.hint' }),
    'draw.kind.sample.hint',
    'a label that already ends in .hint is not suffixed twice',
  );
  assert.equal(
    mechanicalHelpHintKey({ labelKey: 'draw.kind.sample.hint', hintKey: 'mechanical.item.sample.hint' }),
    'mechanical.item.sample.hint',
    'an explicit hintKey still wins on a .hint label',
  );

  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);
  const missing = mechanicalHelpEntryFor('command', 'LINE');
  assert.ok(missing);
  assert.equal(missing.hintKey, 'draw.kind.line.hint');
  assert.equal(en['draw.kind.line.hint'], undefined, 'the LINE catalog has no hint text');
  assert.equal(mechanicalHelpHintText(tEn, missing), null, 'a missing key is hidden, not shown raw');
  assert.equal(mechanicalHelpHintText(tZh, missing), null);
  assert.equal(
    mechanicalHelpHintText(key => key, missing),
    null,
    'the identity localizer is the missing-key signal',
  );

  const xline = mechanicalHelpEntryFor('command', 'XLINE');
  assert.ok(xline);
  assert.equal(xline.labelKey, 'draw.kind.xline');
  assert.equal(xline.hintKey, 'draw.kind.xline.hint');
  assert.equal(typeof en['draw.kind.xline.hint'], 'string');
  assert.equal(mechanicalHelpHintText(tEn, xline), en['draw.kind.xline.hint']);
  assert.equal(mechanicalHelpHintText(tZh, xline), zh['draw.kind.xline.hint']);

  const extrude = mechanicalHelpEntryFor('command', 'EXTRUDE');
  assert.ok(extrude);
  assert.equal(extrude.hintKey, 'draw.kind.extrude.hint');
  assert.equal(mechanicalHelpHintText(tEn, extrude), en['draw.kind.extrude.hint']);

  const missingCandidate = mechanicalHelpEntryFor('action', 'about');
  assert.ok(missingCandidate);
  assert.equal(missingCandidate.hintKey, 'file.about.hint');
  assert.equal(en['file.about.hint'], undefined, 'the About row has no hint text in the catalog');
  assert.equal(
    mechanicalHelpHintText(tEn, missingCandidate),
    null,
    'a missing naming candidate is hidden rather than shown raw',
  );
  assert.equal(mechanicalHelpHintText(tZh, missingCandidate), null);
});

test('the real catalog backs more hint rows through the naming fallback', async () => {
  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);
  const source = expectedEntries();
  const explicit = source.filter(entry => entry.explicitHint);
  const candidates = source.filter(entry => !entry.explicitHint && entry.hintKey !== null);
  const backed = candidates.filter(entry => typeof en[entry.hintKey as string] === 'string');
  assert.equal(explicit.length, 43, '43 first rows carry their own hintKey');
  assert.equal(candidates.length, 143, '143 first rows without a hintKey yield a naming candidate');
  assert.equal(backed.length, 10, 'the catalog actually carries ten of those candidates');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => mechanicalHelpHintText(tEn, entry) !== null).length,
    53,
    'the visible hint rows grow from 43 explicit hints to 53 (43 + 10 fallback)',
  );
  assert.equal(
    source.filter(entry => entry.labelKey.endsWith('.hint')).length,
    0,
    'no real row label ends in .hint; the no-double-suffix guard is defensive',
  );
  const visibleEn = MECHANICAL_HELP_ENTRIES
    .filter(entry => mechanicalHelpHintText(tEn, entry) !== null)
    .map(entry => `${entry.kind}:${entry.kind === 'command' ? entry.command : entry.action}`);
  const visibleZh = MECHANICAL_HELP_ENTRIES
    .filter(entry => mechanicalHelpHintText(tZh, entry) !== null)
    .map(entry => `${entry.kind}:${entry.kind === 'command' ? entry.command : entry.action}`);
  assert.deepEqual(visibleZh, visibleEn, 'both locales hide the same missing candidates');
  assert.deepEqual(visibleEn, [
    'command:EXTRUDE', 'command:REVOLVE', 'command:SWEEP', 'command:LOFT', 'command:LOFT CLOSED', 'command:THICKEN',
    'command:BOX', 'command:CONE', 'command:CYLINDER', 'command:SPHERE', 'command:TORUS',
    'command:WEDGE', 'command:PYRAMID', 'command:SUBTRACT', 'command:UNION',
    'command:INTERSECT', 'command:PRESSPULL', 'action:extrudeCut', 'action:hole',
    'command:CHAMFEREDGE',
    'command:SHELLBOX', 'command:FILLETEDGE', 'command:DATUMPLANE', 'command:DATUMAXIS',
    'command:XLINE', 'action:transform3d', 'command:INTERFERENCECHECK',
    'command:EXPLODEASSEMBLY', 'command:DRAWVIEW STANDARD',
    'action:drawingViewBase', 'action:drawingViewProj', 'action:drawingViewUpdate',
    'action:drawingViewDetail', 'action:drawingViewSection',
    'command:VPORTS',
    'command:QLEADER', 'command:DRAWSMARTDIM', 'command:DRAWMODELITEMS', 'action:drawingWeldSymbol', 'command:WELDSYMBOL',
    'command:REVCLOUD', 'command:REVCLOUDPROPERTIES',
    'command:LAYOUT LIST', 'command:MASSPROP', 'command:SECTIONPROPS', 'command:MEASUREGEOM', 'command:DRAFTCHECK',
    'command:VIEWBACK', 'command:DIMSTYLE', 'command:STATUS', 'command:RECOVER',
    'command:DWGPROPS', 'command:TOOLBAR',
  ], 'the exact visible hint rows under the real catalog');
  assert.deepEqual(
    backed.map(entry => entry.hintKey),
    [
      'draw.kind.xline.hint', 'draw.kind.mirror3d.hint', 'draw.kind.qleader.hint',
      'draw.kind.layout.hint', 'measure.kind.measuregeom.hint', 'toolbar.zoom_previous.hint', 'draw.kind.dimstyle.hint',
      'draw.kind.status.hint', 'draw.kind.recover.hint', 'draw.kind.toolbar.hint',
    ],
    'only these naming candidates are backed by the real catalog',
  );
  assert.ok(visibleEn.includes('command:XLINE'),
    'a formerly hintless draw.kind command gains its real hint');
  assert.ok(visibleEn.includes('command:MEASUREGEOM'),
    'MEASUREGEOM gains its real measure.kind.measuregeom hint');
  assert.ok(visibleEn.includes('command:VIEWBACK'),
    'VIEWBACK gains the real toolbar.zoom_previous hint');
  // The two new candidates outside draw.kind are genuine hint sentences for
  // those rows (MEASUREGEOM options and the previous-view limit), not another
  // item's label or a label collision: `measure.kind.measuregeom.hint` and
  // `toolbar.zoom_previous.hint` are the real catalog hints for these labels.
  assert.match(en['measure.kind.measuregeom.hint'], /DISTANCE \/ ANGLE \/ AREA \/ POLYLINE/);
  assert.match(en['toolbar.zoom_previous.hint'], /last recorded view/);
  assert.equal(visibleEn.includes('command:LINE'), false, 'a missing candidate stays hidden');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(
      entry => entry.hintKey !== null && mechanicalHelpHintText(tEn, entry) === null,
    ).length,
    133,
    '133 naming candidates are absent from the catalog and stay hidden',
  );
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 186, 'the fallback adds no row');

  for (const entry of MECHANICAL_HELP_ENTRIES) {
    const text = mechanicalHelpHintText(tEn, entry);
    if (text !== null) {
      assert.notEqual(text, entry.hintKey, 'a visible hint is never the raw catalog key');
      assert.notEqual(text, en[entry.labelKey], 'a hint sentence is not the label text again');
      assert.ok(text.trim().length > 0, `${entry.hintKey} is non-empty`);
    } else if (entry.hintKey !== null) {
      assert.equal(tEn(entry.hintKey), entry.hintKey, `${entry.hintKey} is genuinely absent`);
    }
  }
});
