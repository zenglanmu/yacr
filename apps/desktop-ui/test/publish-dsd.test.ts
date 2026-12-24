// Publish Sheets DSD preview: the read-only `cad_dsd` host read, the
// `PUBLISH DSD <path.dsd> PDF <path.pdf>` command builder and its admission /
// domain behavior, and the bilingual copy. The Rust session/host tests own the
// real parser and publishing; this suite pins the user-facing TypeScript
// surface.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DSD_READ_COMMAND,
  dsdPathValid,
  dsdUnknownPairs,
  isPublishDialogCommand,
  normalizeDsdAnswer,
  publishDsdCommand,
  readDsd,
} from '../src/cad/publish-dialog.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { chromeSurfaceSnapshot } from '../src/chrome/surfaces.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'plan.dwg', loading: false };

function hostAnswer() {
  return {
    readOnly: true,
    applied: false,
    path: '/tmp/list.dsd',
    name: 'list.dsd',
    version: '1',
    minorVersion: '1',
    sheets: [
      {
        index: 1,
        section: 'DWF6Sheet:Plan-Sheet B',
        sheetName: 'Plan-Sheet B',
        dwg: '/work/plan.dwg',
        layout: 'Layout2',
        setup: '',
        originalSheetPath: '/work/plan.dwg',
        hasPlotPort: false,
        has3ddwf: false,
        unknownKeys: [{ key: 'Extra', value: 'kept' }],
      },
      {
        index: 2,
        section: 'DWF6Sheet:Plan-Sheet A',
        sheetName: 'Plan-Sheet A',
        dwg: '/work/plan.dwg',
        layout: 'Layout1',
        setup: 'Monochrome',
        originalSheetPath: null,
        hasPlotPort: true,
        has3ddwf: false,
        unknownKeys: [],
      },
    ],
    target: {
      targetType: '2',
      dwf: '/out/set.dwfx',
      out: '/out',
      hasPwd: true,
      pwd: 'never-show-this',
      unknownKeys: [{ key: 'TargetExtra', value: 'x' }],
    },
    blockData: [{ key: 'IncludeBlockInfo', value: '0' }],
    sheetSetProperties: [{ key: '3DDWFOptions', value: '0 0' }],
    unknownSections: [{ name: 'Vendor Section', keys: [{ key: 'VendorKey', value: 'v' }] }],
    versionUnknownKeys: [],
    minorVersionUnknownKeys: [],
    hasPwd: true,
  };
}

test('a cad_dsd answer is normalised read-only and never carries the pwd value', () => {
  const parsed = normalizeDsdAnswer(hostAnswer());
  assert.ok(parsed, 'the real answer shape parses');
  assert.equal(parsed.readOnly, true);
  assert.equal(parsed.applied, false);
  assert.equal(parsed.name, 'list.dsd');
  assert.deepEqual(parsed.sheets.map(sheet => [sheet.index, sheet.sheetName, sheet.layout]), [
    [1, 'Plan-Sheet B', 'Layout2'],
    [2, 'Plan-Sheet A', 'Layout1'],
  ]);
  assert.equal(parsed.sheets[1].setup, 'Monochrome');
  assert.equal(parsed.target.hasPwd, true);
  assert.equal(parsed.hasPwd, true);
  assert.equal(parsed.target.targetType, '2');
  assert.deepEqual(parsed.unknownSections.map(section => section.name), ['Vendor Section']);
  const unknown = dsdUnknownPairs(parsed);
  assert.deepEqual(unknown.map(pair => `${pair.source}.${pair.key}`), [
    'Target.TargetExtra',
    'Plan-Sheet B.Extra',
    'Vendor Section.VendorKey',
  ]);
  const text = JSON.stringify(parsed);
  assert.equal(text.includes('never-show-this'), false, 'the password is never carried');
  assert.equal(/"pwd"/.test(text), false, 'no plaintext pwd field is copied');
});

test('malformed DSD answers are refused and malformed rows are dropped, not repaired', () => {
  assert.equal(normalizeDsdAnswer(null), null);
  assert.equal(normalizeDsdAnswer({ ...hostAnswer(), path: 3 }), null);
  assert.equal(normalizeDsdAnswer({ ...hostAnswer(), sheets: 'nope' }), null);
  assert.equal(normalizeDsdAnswer({ ...hostAnswer(), target: null }), null);
  assert.equal(normalizeDsdAnswer({ ...hostAnswer(), blockData: null }), null);
  const withBadSheet = {
    ...hostAnswer(),
    sheets: [
      { index: 0, sheetName: 'bad index' },
      { index: '3', sheetName: 'bad type' },
      hostAnswer().sheets[0],
    ],
  };
  const parsed = normalizeDsdAnswer(withBadSheet);
  assert.ok(parsed);
  assert.equal(parsed.sheets.length, 1, 'only the valid sheet row survives');
  assert.equal(parsed.sheets[0].sheetName, 'Plan-Sheet B');
});

test('readDsd calls cad_dsd and refuses answers that are not read-only / not applied', async () => {
  assert.equal(DSD_READ_COMMAND, 'cad_dsd');
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return hostAnswer();
  };
  const answer = await readDsd(invoke, '/tmp/list.dsd');
  assert.deepEqual(calls, [{ command: 'cad_dsd', args: { path: '/tmp/list.dsd' } }]);
  assert.equal(answer.path, '/tmp/list.dsd');

  await assert.rejects(
    readDsd(async () => ({ ...hostAnswer(), readOnly: false }), '/tmp/list.dsd'),
    /publish\.dsd\.invalid_answer/,
  );
  await assert.rejects(
    readDsd(async () => ({ ...hostAnswer(), applied: true }), '/tmp/list.dsd'),
    /publish\.dsd\.invalid_answer/,
  );
  await assert.rejects(
    readDsd(async () => {
      throw new Error('publish.dsd.not_found: /tmp/missing.dsd: no such file');
    }, '/tmp/missing.dsd'),
    /publish\.dsd\.not_found: \/tmp\/missing\.dsd: no such file/,
    'the host refusal reaches the dialog verbatim',
  );
});

test('the PUBLISH DSD line is quote-aware and refuses unspellable paths locally', () => {
  assert.equal(dsdPathValid('/tmp/list.dsd'), true);
  assert.equal(dsdPathValid('list.DSD'), true);
  assert.equal(dsdPathValid('list.bp3'), false);
  assert.equal(dsdPathValid('list.txt'), false);
  assert.equal(dsdPathValid(''), false);
  assert.equal(dsdPathValid('/tmp/list.dsd\u0007'), false);
  assert.equal(
    publishDsdCommand('/tmp/list.dsd', '/tmp/out.pdf'),
    'PUBLISH DSD /tmp/list.dsd PDF /tmp/out.pdf',
  );
  assert.equal(
    publishDsdCommand(' /tmp/My List.dsd ', ' /tmp/My Out.PDF '),
    'PUBLISH DSD "/tmp/My List.dsd" PDF "/tmp/My Out.PDF"',
  );
  assert.equal(publishDsdCommand('list.bp3', '/tmp/out.pdf'), null);
  assert.equal(publishDsdCommand('/tmp/list.dsd', '/tmp/out.txt'), null);
  assert.equal(publishDsdCommand('/tmp/list.dsd', ''), null);
  assert.equal(publishDsdCommand('', '/tmp/out.pdf'), null);
  assert.equal(publishDsdCommand('/tmp/li"st.dsd', '/tmp/out.pdf'), null);
});

test('PUBLISH DSD passes admission in every domain and stays a router line, not the dialog', () => {
  const parse = ARGUMENT_COMMANDS.PUBLISH.parse;
  assert.equal(parse('DSD list.dsd PDF out.pdf'), true);
  assert.equal(parse('DSD "My List.dsd" PDF "My Out.pdf"'), true);
  const line = 'PUBLISH DSD /tmp/list.dsd PDF /tmp/out.pdf';
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.deepEqual(admitCommandText(line, { status: DOC, domain }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    }, domain);
  }
  assert.equal(
    admitCommandText(line, { status: { documentLabel: null, loading: false } }).kind,
    'unavailable',
  );
  assert.equal(isPublishDialogCommand(line), false);
  assert.equal(localSelectorFor(line, 'desktop'), null);
  assert.equal(localSelectorFor(line, 'mobile'), null);
  assert.equal(chromeSurfaceSnapshot().publish, false, 'no dialog is opened by the typed form');
});

test('the Publish Sheets dialog renders the read-only DSD preview and its bilingual copy', async () => {
  const component = await readModule('components/PublishDialog.tsx');
  assert.match(component, /data-testid="publish-dsd-preview"/);
  assert.match(component, /<details[^>]*data-testid="publish-dsd-preview"/, 'the DSD preview starts collapsed');
  assert.match(component, /<summary[^>]*>\{t\('publish_dialog\.dsd_label'\)\}<\/summary>/);
  assert.match(component, /data-testid="publish-dsd-sheets"/);
  assert.match(component, /data-testid="publish-dsd-error"/);
  assert.match(component, /readDsd\(invoke, trimmed\)/);
  assert.match(component, /dsdPathValid\(dsdPath\)/);
  assert.match(component, /dsdUnknownPairs\(dsdAnswer\)/);
  assert.match(component, /setDsdReason\(reasonText\(reason\)\)/);
  assert.match(component, /publish_dialog\.dsd_load/);
  assert.match(component, /publish_dialog\.dsd_loading/);
  assert.match(component, /publish_dialog\.dsd_failed/);
  assert.match(component, /publish_dialog\.dsd_sheet_meta/);
  assert.match(component, /publish_dialog\.dsd_target/);
  assert.match(component, /publish_dialog\.dsd_unknown_sections/);
  assert.match(component, /publish_dialog\.dsd_unknown_keys/);
  assert.match(component, /publish_dialog\.dsd_read_only/);
  assert.equal(component.includes('publish_dialog.dsd_note'), false, 'the long DSD paragraph is gone');
  assert.equal(/\.pwd\b|target\.pwd|\.value.*pwd/i.test(component), false, 'no plaintext pwd access');
  assert.equal(/BP3|DWFx|DWF/.test(component), false, 'no fake BP3/DWF publish controls');
  // The existing publish path stays intact: the dialog still submits PUBLISH PDF.
  assert.match(component, /shell\.submitCommand\(line\)/);
  assert.match(component, /publishCommand\(pathDraft, rows, effectiveSelected\)/);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'dsd_label', 'dsd_path_placeholder', 'dsd_path_invalid', 'dsd_load',
    'dsd_loading', 'dsd_failed', 'dsd_loaded', 'dsd_sheet_meta', 'dsd_no_setup', 'dsd_target',
    'dsd_has_pwd', 'dsd_no_pwd', 'dsd_unknown_sections', 'dsd_unknown_keys', 'dsd_read_only',
  ];
  for (const key of keys) {
    const full = `publish_dialog.${key}`;
    assert.equal(typeof zh[full], 'string', `zh-CN ${full}`);
    assert.equal(typeof en[full], 'string', `en ${full}`);
    assert.equal(/AutoCAD|2024/.test(zh[full]), false, `zh-CN ${full} must not name the reference product`);
    assert.equal(/AutoCAD|2024/.test(en[full]), false, `en ${full} must not name the reference product`);
  }
  for (const [key, placeholders] of [
    ['publish_dialog.dsd_loaded', ['{name}', '{count}']],
    ['publish_dialog.dsd_sheet_meta', ['{dwg}', '{layout}', '{setup}']],
    ['publish_dialog.dsd_target', ['{type}', '{password}', '{unknown}']],
  ]) {
    for (const catalog of [zh, en]) {
      for (const placeholder of placeholders) {
        assert.equal(catalog[key].includes(placeholder), true, `${key} ${placeholder}`);
      }
    }
  }
  for (const catalog of [zh, en]) {
    assert.match(catalog['draw.kind.publish.hint'], /PUBLISH PDF <path\.pdf> \[layout\.\.\.\]/);
    assert.match(catalog['draw.kind.publish.hint'], /PUBLISH DSD <path\.dsd> PDF <path\.pdf>/);
    assert.equal(/AutoCAD|2024/.test(catalog['draw.kind.publish.hint']), false);
  }
  assert.match(en['draw.kind.publish.hint'], /remain unsupported/i);
  assert.match(zh['draw.kind.publish.hint'], /仍不受支持/);
  assert.equal(en['publish_dialog.dsd_note'], undefined, 'the retired long note key is gone');
  assert.equal(zh['publish_dialog.dsd_note'], undefined, 'the retired long note key is gone');
  assert.ok(en['publish_dialog.dsd_read_only'].length <= 40, 'the read-only status is a short line');
  assert.ok(zh['publish_dialog.dsd_read_only'].length <= 40, 'the read-only status is a short line');
});
