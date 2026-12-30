// The BIM Properties palette's Type Properties section: status-driven type
// matching, parameter filtering/order, empty/mixed/unmatched fallbacks, the
// component's source contract and the scoped stylesheet rules. The host owns
// the `cad_status.bimFamilies` projection; this suite pins only the pure model
// and the markup/CSS the panel derives from it.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  typeParametersOf,
  typePropertyInfo,
} from '../src/domains/bim/properties-type-model.ts';
import { readCatalog, readModule } from './helpers.ts';

function parameter(group, name, value) {
  return { group, name, value };
}

function typeRow(id, name, parameters = []) {
  return {
    id,
    name,
    category: null,
    class: null,
    source: 'rvt',
    instanceCount: 0,
    parameterCount: parameters.length,
    parameters,
  };
}

function family(name, types) {
  return { name, category: null, source: 'rvt', types };
}

const SINGLE = Object.freeze({ empty: false, mixed: false });

function sampleFamilies() {
  return [
    family('Walls', [
      typeRow('type-wall-200', 'Basic Wall 200mm', [
        parameter('Dimensions', 'Width', '200 mm'),
        parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
        parameter('Family', 'Name', 'Walls'),
        parameter('Identity', 'Type', 'Basic Wall 200mm'),
      ]),
      typeRow('type-wall-100', 'Basic Wall 100mm', [
        parameter('Dimensions', 'Width', '100 mm'),
      ]),
    ]),
    family('Doors', [
      typeRow('type-door-200', 'Basic Wall 200mm', [
        parameter('Dimensions', 'Width', '900 mm'),
      ]),
      typeRow('type-door-900', '900 mm', [
        parameter('Dimensions', 'Width', '900'),
      ]),
    ]),
  ];
}

test('typePropertyInfo resolves the selected type and its filtered parameters in stored order', () => {
  assert.deepEqual(typePropertyInfo(sampleFamilies(), 'Basic Wall 200mm', SINGLE), {
    family: 'Walls',
    type: 'Basic Wall 200mm',
    parameters: [
      { group: 'Dimensions', name: 'Width', value: '200 mm' },
      { group: 'Identity', name: 'Type', value: 'Basic Wall 200mm' },
    ],
  });
});

test('duplicate type names resolve to the first reported family; colon labels disambiguate', () => {
  const families = sampleFamilies();
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', SINGLE)?.family, 'Walls');
  assert.deepEqual(typePropertyInfo(families, 'Doors: Basic Wall 200mm', SINGLE), {
    family: 'Doors',
    type: 'Basic Wall 200mm',
    parameters: [{ group: 'Dimensions', name: 'Width', value: '900 mm' }],
  });
  assert.equal(typePropertyInfo(families, 'Doors:Basic Wall 200mm', SINGLE)?.family, 'Doors');
  assert.equal(typePropertyInfo(families, '900 mm', SINGLE)?.family, 'Doors');

  const colonNames = [
    family('Fam: A', [typeRow('t-a', 'B: C', [parameter('P', 'K', '1')])]),
  ];
  const colon = typePropertyInfo(colonNames, 'Fam: A: B: C', SINGLE);
  assert.equal(colon?.family, 'Fam: A');
  assert.equal(colon?.type, 'B: C');
});

test('metadata, family identity, blank/control and duplicate parameters are dropped, order kept', () => {
  const type = typeRow('type-filtered', 'Filtered', [
    parameter('Dimensions', 'Width', '900'),
    parameter('Dimensions', 'Width', '1000'),
    parameter('Revit Type Parameter Metadata', 'Width', 'meta'),
    parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
    parameter('Family', 'Name', 'Fam'),
    parameter('Identity', 'Type', 'Filtered'),
    parameter('Identity', 'Empty', ''),
    parameter('', '   ', 'blank name'),
    parameter('Identity', 'Bad\u0000Name', 'bad'),
    null,
    { group: 'Dimensions', name: 'MissingValue' },
    { group: 'Dimensions', name: 'BadValue', value: 3 },
  ]);
  const info = typePropertyInfo([family('Fam', [type])], 'Filtered', SINGLE);
  assert.deepEqual(info?.parameters, [
    { group: 'Dimensions', name: 'Width', value: '900' },
    { group: 'Identity', name: 'Type', value: 'Filtered' },
    { group: 'Identity', name: 'Empty', value: '' },
  ]);
  assert.deepEqual(typeParametersOf(null), []);
  assert.deepEqual(typeParametersOf(undefined), []);
  assert.deepEqual(typeParametersOf([]), []);
});

test('empty, mixed, missing and unmatched selections return null', () => {
  const families = sampleFamilies();
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: true, mixed: false }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: false, mixed: true }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', { empty: true, mixed: true }), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', null), null);
  assert.equal(typePropertyInfo(families, 'Basic Wall 200mm', undefined), null);
  assert.equal(typePropertyInfo(families, null, SINGLE), null);
  assert.equal(typePropertyInfo(families, undefined, SINGLE), null);
  assert.equal(typePropertyInfo(families, '', SINGLE), null);
  assert.equal(typePropertyInfo(families, '   ', SINGLE), null);
  assert.equal(typePropertyInfo(families, 'Unknown Type', SINGLE), null);
  assert.equal(typePropertyInfo([], 'Basic Wall 200mm', SINGLE), null);
  assert.equal(typePropertyInfo(null, 'Basic Wall 200mm', SINGLE), null);
  assert.equal(typePropertyInfo(undefined, 'Basic Wall 200mm', SINGLE), null);
});

test('a matched type with no visible parameters returns an empty parameter list', () => {
  const families = [
    family('Fam', [
      typeRow('empty', 'Empty Type', []),
      typeRow('meta-only', 'Meta Only', [
        parameter('Revit Type Parameter Metadata', 'Width.units', 'mm'),
        parameter('Family', 'Name', 'Fam'),
      ]),
    ]),
  ];
  assert.deepEqual(typePropertyInfo(families, 'Empty Type', SINGLE), {
    family: 'Fam',
    type: 'Empty Type',
    parameters: [],
  });
  assert.deepEqual(typePropertyInfo(families, 'Meta Only', SINGLE), {
    family: 'Fam',
    type: 'Meta Only',
    parameters: [],
  });
});

test('the Type Properties section renders real parameters and falls back to the existing pending key', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  assert.match(source, /const typeInfo = typePropertyInfo\(/);
  assert.match(source, /bimFamiliesOf\(shell\.status\)/);
  assert.match(source, /mixed: typeRow\?\.mixed === true/);
  assert.match(source, /typeInfo === null/);
  assert.match(source, /typeInfo\.parameters\.length === 0/);
  assert.match(source, /typeInfo\.parameters\.map\(parameter =>/);
  assert.match(source, /<ul className="bim-dock__type-params">/);
  assert.match(source, /className="bim-dock__type-param"/);
  assert.match(source, /className="bim-dock__type-param-label"/);
  assert.match(source, /className="bim-dock__type-param-value"/);
  assert.match(source, /title=\{parameter\.name\}/);
  assert.match(source, /title=\{parameter\.value\}/);
  assert.match(source, /title=\{`\$\{typeInfo\.family\}: \$\{typeInfo\.type\}`\}/);
  assert.match(source, /\$\{typeInfo\.family\}: \$\{typeInfo\.type\}/);
  // The existing pending key is the only fallback; no new key is introduced.
  assert.ok(source.includes("t('bim.dock.properties.type_pending')"));
  assert.equal(source.includes('type_no_parameters'), false);
  assert.ok(source.includes("t('bim.dock.properties.type')"));
  assert.ok(source.includes('onClick={() => shell.runAction(SHELL_ACTIONS.properties)}'));
  // The fallback sentence names the live Type Selector instead of denying
  // type switching.
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    const copy = catalog['bim.dock.properties.type_pending'];
    assert.ok(copy.trim().length > 0, `${locale} keeps the fallback copy`);
    assert.doesNotMatch(copy, /暂不支持|not supported/i, `${locale} denies no capability`);
    assert.match(copy, locale === 'zh-CN' ? /类型选择器/ : /Type Selector/i);
  }
});

test('the Type Properties model and markup do no I/O, write no local state and use no product names', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const model = await readModule('domains/bim/properties-type-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /Autodesk|Revit|RVT|AutoCAD/i);
    assert.doesNotMatch(text, /localStorage|sessionStorage/);
    assert.doesNotMatch(text, /invoke\(|fetch\(|readFile|writeFile|XMLHttpRequest/);
  }
  assert.doesNotMatch(source, /useState|useEffect|useReducer/);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /document\.|window\./);
  assert.doesNotMatch(model, /document\.|window\.|from ['"]react['"]/);
  assert.doesNotMatch(model, /useState|useEffect/);
  assert.match(model, /FAMILY_EDIT_SKIPPED_GROUPS/);
});

test('the Type Properties keys are existing catalog entries (no new key)', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const keys = [...new Set(
    [...source.matchAll(/t\('(bim\.dock\.properties\.[a-z_]+)'/g)].map(match => match[1]),
  )].sort();
  assert.ok(keys.includes('bim.dock.properties.type_pending'));
  assert.ok(keys.includes('bim.dock.properties.type'));
  assert.equal(keys.some(key => key.includes('no_parameters')), false);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
  }
});

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function selectors(css) {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) out.push(part.trim());
  }
  return out;
}

test('type parameter rows keep compact 22px label/value columns inside the type-param scope', async () => {
  const css = await readModule('domains/bim/dock.css');
  const start = css.indexOf('/* Type parameter rows');
  const end = css.indexOf('\n.bim-dock__action', start);
  assert.ok(start >= 0 && end > start, 'the type parameter rules are delimited in dock.css');
  const block = css.slice(start, end);
  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/i.test(block), false);

  const params = declarations(block, '.bim-dock__type-params');
  assert.equal(params.display, 'flex');
  assert.equal(params['flex-direction'], 'column');
  assert.equal(params.background, '#ffffff');
  assert.equal(params['list-style'], 'none');

  const row = declarations(block, '.bim-dock__type-param');
  assert.equal(row.display, 'grid');
  assert.equal(row['grid-template-columns'], 'minmax(84px, 52%) minmax(0, 1fr)');
  assert.equal(row['min-height'], '22px');
  assert.equal(row['align-items'], 'stretch');
  assert.equal(row['border-bottom'], '1px solid #ececec');

  const label = declarations(block, '.bim-dock__type-param-label');
  assert.equal(label.display, 'flex');
  assert.equal(label['align-items'], 'center');
  assert.equal(label['border-right'], '1px solid #ececec');
  assert.equal(label['line-height'], '21px');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');

  const value = declarations(block, '.bim-dock__type-param-value');
  assert.equal(value.display, 'flex');
  assert.equal(value['align-items'], 'center');
  assert.equal(value['line-height'], '21px');
  assert.equal(value['text-overflow'], 'ellipsis');
  assert.equal(value['white-space'], 'nowrap');

  const list = selectors(block);
  assert.ok(list.length >= 6, 'the type parameter rules are parsed');
  for (const selector of list) {
    assert.match(selector, /^\.bim-dock__type-params?(?:-label|-value)?(?::[\w-]+)*$/);
  }
});
