// Rounds 212-213: the mechanical drawing/BOM/feature/weldment rows in the
// command catalog.
//
// The catalog is a display table over real router commands: every row must
// resolve in both translation catalogs and name a real glyph. The BOM row
// edits, THICKEN and the drawing-table CSV exports are mechanical-only (the
// plugin command-ownership mirror pins the same sets).
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

// The rows appended in `catalog-mechanical.ts` (id, labelKey, icon, group):
// the round-212 batch followed by the round-213 batch.
const NEW_ROWS = [
  ['MAKEDRAWING', 'draw.kind.makedrawing', 'drawing', 'file'],
  ['NEWSHEET', 'draw.kind.newsheet', 'plus', 'file'],
  ['DRAWTITLE', 'draw.kind.drawtitle', 'pencil', 'annotate'],
  ['DRAWVIEW', 'draw.kind.drawview', 'view', 'annotate'],
  ['SECTIONVIEW', 'draw.kind.sectionview', 'cut', 'annotate'],
  ['DETAILVIEW', 'draw.kind.detailview', 'zoomIn', 'annotate'],
  ['DRAWDIM', 'draw.kind.drawdim', 'dimlinear', 'annotate'],
  ['DRAWSMARTDIM', 'draw.kind.drawsmartdim', 'dimlinear', 'annotate'],
  ['DRAWMODELITEMS', 'draw.kind.drawmodelitems', 'list', 'annotate'],
  ['DRAWBOM', 'draw.kind.drawbom', 'table', 'annotate'],
  ['DRAWNOTE', 'draw.kind.drawnote', 'pencil', 'annotate'],
  ['DATUMAXIS', 'draw.kind.datumaxis', 'axes', 'draw'],
  ['DRAFTCHECK', 'draw.kind.draftcheck', 'check', 'properties'],
  ['INTERFERENCECHECK', 'draw.kind.interferencecheck', 'alert', 'properties'],
  ['SECTIONPROPS', 'draw.kind.sectionprops', 'massprop', 'measure'],
  ['BOMINSERT', 'draw.kind.bominsert', 'plus', 'modify'],
  ['BOMCOPY', 'draw.kind.bomcopy', 'copy', 'modify'],
  ['BOMMOVEUP', 'draw.kind.bommoveup', 'chevronUp', 'modify'],
  ['BOMMOVEDOWN', 'draw.kind.bommovedown', 'chevronDown', 'modify'],
  ['BOMSORT', 'draw.kind.bomsort', 'list', 'modify'],
  ['BOMCLEAR', 'draw.kind.bomclear', 'erase', 'modify'],
  ['BOMRENUMBER', 'draw.kind.bomrenumber', 'list', 'modify'],
  ['BOMSET', 'draw.kind.bomset', 'table', 'modify'],
  ['BOMDELETE', 'draw.kind.bomdelete', 'erase', 'modify'],
  ['BOMTEMPLATE', 'draw.kind.bomtemplate', 'settings', 'properties'],
  ['BOMCOLUMN', 'draw.kind.bomcolumn', 'list', 'modify'],
  ['BOMROLLUP', 'draw.kind.bomrollup', 'table', 'annotate'],
  ['BOMDERIVED', 'draw.kind.bomderived', 'list', 'modify'],
  ['BOMTEMPLATESAVE', 'draw.kind.bomtemplatesave', 'table', 'file'],
  ['BOMTEMPLATEAPPLY', 'draw.kind.bomtemplateapply', 'table', 'file'],
  ['BOMTEMPLATEDELETE', 'draw.kind.bomtemplatedelete', 'erase', 'file'],
  ['FEATUREEDIT', 'draw.kind.featureedit', 'pencil', 'modify'],
  ['FEATURESUPPRESS', 'draw.kind.featuresuppress', 'eyeOff', 'modify'],
  ['FEATUREUNSUPPRESS', 'draw.kind.featureunsuppress', 'eye', 'modify'],
  ['ROLLBACK', 'draw.kind.rollback', 'undo', 'modify'],
  ['ROLLFORWARD', 'draw.kind.rollforward', 'redo', 'modify'],
  ['STRUCTURALMEMBER', 'draw.kind.structuralmember', 'line', 'modify'],
  ['ENDCAP', 'draw.kind.endcap', 'rectang', 'modify'],
  ['GUSSET', 'draw.kind.gusset', 'polygon', 'modify'],
  ['WELDBEAD', 'draw.kind.weldbead', 'fillet', 'modify'],
  ['WELDPROFILE', 'draw.kind.weldprofile', 'settings', 'modify'],
  ['ENDTRIM', 'draw.kind.endtrim', 'cut', 'modify'],
  ['WELDSYMBOL', 'draw.kind.weldsymbol', 'pencil', 'annotate'],
  ['MATLISTEXPORT', 'draw.kind.matlistexport', 'table', 'annotate'],
  ['SHEETLISTEXPORT', 'draw.kind.sheetlistexport', 'table', 'annotate'],
  ['REVISIONTABLEEXPORT', 'draw.kind.revisiontableexport', 'table', 'annotate'],
  ['INTERFERE', 'draw.kind.interfere', 'alert', 'properties'],
  ['VIEWBASE', 'draw.kind.viewbase', 'view', 'annotate'],
  ['VIEWPROJ', 'draw.kind.viewproj', 'viewFront', 'annotate'],
  ['VIEWUPDATE', 'draw.kind.viewupdate', 'refresh', 'annotate'],
  ['VIEWDETAIL', 'draw.kind.viewdetail', 'zoomIn', 'annotate'],
  ['VIEWSECTION', 'draw.kind.viewsection', 'cut', 'annotate'],
] as const;

const NEW_OWNERS = [
  ['BOMINSERT', 'BOMINSERT PART_A 3'],
  ['BOMCOPY', 'BOMCOPY 2'],
  ['BOMMOVEUP', 'BOMMOVEUP 1'],
  ['BOMMOVEDOWN', 'BOMMOVEDOWN 2'],
  ['BOMSORT', 'BOMSORT PART'],
  ['BOMCLEAR', 'BOMCLEAR'],
  ['BOMRENUMBER', 'BOMRENUMBER'],
  ['THICKEN', 'THICKEN 10'],
  ['MATLISTEXPORT', 'MATLISTEXPORT out.csv'],
  ['SHEETLISTEXPORT', 'SHEETLISTEXPORT out.csv'],
  ['REVISIONTABLEEXPORT', 'REVISIONTABLEEXPORT out.csv'],
  ['VIEWBASE', 'VIEWBASE FRONT'],
  ['VIEWPROJ', 'VIEWPROJ FRONT'],
  ['VIEWUPDATE', 'VIEWUPDATE'],
  ['VIEWDETAIL', 'VIEWDETAIL 0 0 5'],
  ['VIEWSECTION', 'VIEWSECTION 0 0 10 0'],
] as const;

const GROUPS = new Set(['annotate', 'draw', 'file', 'measure', 'modify', 'properties', 'view']);
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;

const DOC = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1 },
};

function iconNames(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
}

test('the new mechanical catalog rows are appended once with real glyphs and bilingual labels', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const icons = iconNames(await readModule('icons.tsx'));
  for (const [id, labelKey, icon, group] of NEW_ROWS) {
    const rows = COMMAND_CATALOG.filter(row => row.id === id);
    assert.equal(rows.length, 1, `${id} must be catalogued exactly once`);
    const row = rows[0];
    assert.deepEqual({ ...row }, { id, labelKey, icon, group }, id);
    assert.equal(labelKey, `draw.kind.${id.toLowerCase()}`, id);
    assert.ok(icons.has(icon), `${id}: icon ${icon} must exist in icons.tsx`);
    assert.ok(GROUPS.has(group), `${id}: unknown group ${group}`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const value = catalog[labelKey];
      assert.equal(typeof value, 'string', `${locale} is missing ${labelKey}`);
      assert.ok(value.trim().length > 0, `${locale} ${labelKey} is empty`);
      assert.doesNotMatch(value, DEV_COPY, `${locale} ${labelKey} uses development wording`);
    }
    assert.match(zh[labelKey], CJK, `${labelKey} needs a Chinese label`);
    assert.doesNotMatch(en[labelKey], CJK, `${labelKey} needs an English label`);
  }
  // The batch is appended last so no shipped row moves.
  assert.deepEqual(
    COMMAND_CATALOG.slice(-NEW_ROWS.length).map(row => row.id),
    NEW_ROWS.map(([id]) => id),
  );
});

test('the new mechanical commands are searchable in the command palette', () => {
  for (const [id, labelKey] of NEW_ROWS) {
    const hit = filterCommandSuggestions(id).find(row => row.id === id);
    assert.ok(hit, `${id} must be offered by the command line`);
    assert.equal(hit.labelKey, labelKey, id);
  }
});

test('the BOM row edits, THICKEN and table CSV exports are mechanical-only and admit from the command line', () => {
  for (const [id] of NEW_OWNERS) {
    assert.deepEqual([...commandOwnerDomains(id)], ['mechanical'], `${id} is mechanical-only`);
    assert.equal(commandAllowedInDomain(id, 'mechanical'), true, `${id} in mechanical`);
    assert.equal(commandAllowedInDomain(id.toLowerCase(), 'mechanical'), true, `${id} in mechanical, case-insensitive`);
    for (const domain of ['bim', 'concept', 'cad2d']) {
      assert.equal(commandAllowedInDomain(id, domain), false, `${id} in ${domain}`);
    }
  }
  setCommandCatalog([...HOST_NAMES, ...NEW_OWNERS.map(([id]) => id)]);
  try {
    for (const [, line] of NEW_OWNERS) {
      const admitted = admitCommandText(line, { status: DOC, domain: 'mechanical' });
      assert.equal(admitted.kind, 'admitted', line);
      assert.equal(admitted.reasonKey, null, line);
      for (const domain of ['bim', 'concept', 'cad2d']) {
        const refused = admitCommandText(line, { status: DOC, domain });
        assert.equal(refused.kind, 'unsupported', `${line} in ${domain}`);
        assert.equal(refused.reasonKey, 'command.domain', `${line} in ${domain}`);
      }
    }
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
});

// Round 63: the five model-document view commands carry a user-visible label
// and hint in both catalogs with no development wording, and the hint spells
// out the syntax and the real limits.
const MODEL_VIEW_COPY: ReadonlyArray<readonly [string, string]> = [
  ['draw.kind.viewbase', 'draw.kind.viewbase.hint'],
  ['draw.kind.viewproj', 'draw.kind.viewproj.hint'],
  ['draw.kind.viewupdate', 'draw.kind.viewupdate.hint'],
  ['draw.kind.viewdetail', 'draw.kind.viewdetail.hint'],
  ['draw.kind.viewsection', 'draw.kind.viewsection.hint'],
];

test('the model-document view commands have bilingual labels and hints without development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [labelKey, hintKey] of MODEL_VIEW_COPY) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[labelKey], 'string', `${locale} is missing ${labelKey}`);
      assert.ok(catalog[labelKey].trim().length > 0, `${locale} ${labelKey} is empty`);
      assert.doesNotMatch(catalog[labelKey], DEV_COPY, `${locale} ${labelKey} uses development wording`);
      assert.equal(typeof catalog[hintKey], 'string', `${locale} is missing ${hintKey}`);
      assert.ok(catalog[hintKey].trim().length > 0, `${locale} ${hintKey} is empty`);
      assert.doesNotMatch(catalog[hintKey], DEV_COPY, `${locale} ${hintKey} uses development wording`);
    }
    assert.match(zh[labelKey], CJK, `${labelKey} needs a Chinese label`);
    assert.doesNotMatch(en[labelKey], CJK, `${labelKey} needs an English label`);
    assert.doesNotMatch(en[hintKey], CJK, `${hintKey} needs English hint text`);
  }
  // Each hint names the command it documents so a hint cannot drift onto
  // another row.
  assert.match(en['draw.kind.viewbase.hint'], /VIEWBASE/);
  assert.match(en['draw.kind.viewproj.hint'], /VIEWPROJ/);
  assert.match(en['draw.kind.viewupdate.hint'], /Rebuild every recorded model view/i);
  assert.match(en['draw.kind.viewdetail.hint'], /VIEWDETAIL/);
  assert.match(en['draw.kind.viewsection.hint'], /VIEWSECTION/);
  assert.match(zh['draw.kind.viewbase.hint'], /VIEWBASE/);
  assert.match(zh['draw.kind.viewproj.hint'], /VIEWPROJ/);
  assert.match(zh['draw.kind.viewdetail.hint'], /VIEWDETAIL/);
  assert.match(zh['draw.kind.viewsection.hint'], /VIEWSECTION/);
  // The static-view limits stay in the hint copy (no associative rebuild).
  assert.match(en['draw.kind.viewbase.hint'], /VIEWUPDATE/);
  assert.match(en['draw.kind.viewdetail.hint'], /2D disc clip/i);
  assert.match(en['draw.kind.viewsection.hint'], /no hatching/i);
});
