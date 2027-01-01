// The 2026-11-09 Wave 5 batch of command-line names.
//
// Thirty names are wired into the chrome so the command line can complete them:
// one **session token** (ATTDISP), three **read-only reports** (BATTMAN,
// BATTORDER, -XREF), three **chrome-local xref panel words** (XREF,
// EXTERNALREFERENCES, EXTERNALREFERENCESCLOSE),
// fourteen **real attribute commands** (ATTDEF through GATTE, the typed
// ATTOUT/ATTIN CSV file lanes and the typed ATTEXT/-EATTEXT/EATTEXT extraction
// lanes), eight **named refusals** (-ATTEXT and XDATA/xref attachment) and one
// **chrome-local classic panel** (CLASSICXREF)
// beside the three References panel words above. The Rust lane is the behaviour
// authority; this suite pins only the user-facing
// surface: one
// catalog row each, real label and hint keys in both catalogs, membership in the
// host vocabulary mirror, and the "needs an open drawing" rule with no capability
// gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import {
  CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS, LOCAL_CHROME_COMMANDS,
} from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const TOKEN = ['ATTDISP'];

const REPORTS = [
  'BATTMAN', 'BATTORDER', '-XREF',
];

/** The XREF/EXTERNALREFERENCES panel words; they open/close the References panel. */
const XREF_PANEL = ['XREF', 'EXTERNALREFERENCES', 'EXTERNALREFERENCESCLOSE'];

// ADR-0055 M3: the in-drawing attribute family is real now. Each name is a
// canonical selector; the bare form is a report/sync and the typed line writes.
// ATTOUT/ATTIN are the CSV file lanes and ATTEXT/-EATTEXT/EATTEXT the classic
// CDF/SDF extraction lanes: they are typed-only, so their admitted form carries
// a path (and the extraction forms their format/template arguments).
const ATTRIBUTE_COMMANDS = [
  'ATTDEF', '-ATTDEF', 'ATTEDIT', '-ATTEDIT', 'ATTIPEDIT', 'EATTEDIT',
  'ATTREDEF', 'ATTSYNC', 'GATTE', 'ATTOUT', 'ATTIN',
  'ATTEXT', '-EATTEXT', 'EATTEXT',
];

// `-ATTEXT` and XDATA/xref attachment remain a separate slice.
const REFUSALS = [
  '-ATTEXT', 'XDATA',
  'XBIND', '-XBIND', 'XATTACH', 'ATTACH', '-ATTACH', 'XOPEN',
];

/** `CLASSICXREF` and the References panel words are answered by the chrome. */
const LOCAL = ['CLASSICXREF', ...XREF_PANEL];

const BATCH = [...TOKEN, ...REPORTS, ...ATTRIBUTE_COMMANDS, ...REFUSALS, ...LOCAL];

// `ATTOUT`/`ATTIN` and the extraction spellings are typed-only: their bare
// selector keeps a stable host refusal, so admission answers
// `command.unsupported` and the line that really runs must carry a path.
const TYPED_ONLY: Record<string, string> = {
  ATTOUT: 'ATTOUT values.csv',
  ATTIN: 'ATTIN values.csv',
  ATTEXT: 'ATTEXT values.cdf',
  '-EATTEXT': '-EATTEXT values.cdf',
  EATTEXT: 'EATTEXT values.cdf',
};

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

setCommandCatalog(HOST_NAMES);

async function iconNames() {
  const map = (await readModule('icons.tsx')).match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
}

/** The mechanical label slug; the dash-prefixed selector gets a `dash` prefix. */
function labelSlug(id) {
  return `draw.kind.${id.startsWith('-') ? `dash${id.slice(1)}` : id}`.toLowerCase();
}

test('every Wave 5 command is catalogued exactly once with real label and hint keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const glyphs = await iconNames();
  for (const id of BATCH) {
    const rows = COMMAND_CATALOG.filter(command => command.id === id);
    assert.equal(rows.length, 1, `${id} must appear exactly once`);
    const [row] = rows;
    assert.equal(row.labelKey, labelSlug(id), `${id} names its own label key`);
    // An unknown icon name would silently render the `dot` fallback.
    assert.ok(glyphs.has(row.icon), `icons.tsx must define '${row.icon}' for ${id}`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[row.labelKey], 'string', `${locale} missing ${row.labelKey}`);
      assert.equal(typeof catalog[`${row.labelKey}.hint`], 'string', `${locale} missing ${row.labelKey}.hint`);
    }
    assert.equal(HOST_NAMES.includes(id), true, `${id} must be in the vocabulary mirror`);
    if (LOCAL.includes(id)) {
      assert.equal(LOCAL_CHROME_COMMANDS.includes(id), true, `${id} is chrome-local`);
    } else {
      assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, `${id} needs an open drawing`);
    }
    // No file I/O is involved, so no capability boolean may gate these names.
    assert.equal(CAPABILITY_GATES[id], undefined, `${id} must not carry a capability gate`);
  }
});

test('the token, reports and panel words state their real boundaries', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of [...TOKEN, ...REPORTS, ...LOCAL]) {
    const key = `${labelSlug(id)}.hint`;
    assert.ok(en[key].length > 20, `en ${key} must say something specific`);
    assert.ok(zh[key].length > 10, `zh ${key} must say something specific`);
    if (id === '-XREF') {
      // Bare `-XREF` stays a report; `-XREF ATTACH "<name>" "<path>"`,
      // `-XREF DETACH "<name>"`, `-XREF RELOAD "<name>"`,
      // `-XREF UNLOAD "<name>"`, `-XREF PATH "<name>" "<newpath>"` and
      // `-XREF BIND "<name>"` are real writes; the panels bind too.
      assert.match(en[key], /Bare `-XREF` is a report/i,
        '-XREF bare form states its report boundary');
      assert.match(en[key], /does not open the References panel/i,
        '-XREF does not open the panel');
      assert.match(en[key], /-XREF DETACH "<name>"` detaches one reference/i,
        '-XREF detach is a real host command');
      assert.match(en[key], /-XREF UNLOAD "<name>"` unloads it/i,
        '-XREF unload is a real host command');
      assert.match(en[key], /-XREF RELOAD "<name>"` re-reads the source file/i,
        '-XREF reload is a real host command');
      assert.match(en[key], /-XREF PATH "<name>" "<newpath>"`/i,
        '-XREF path is a real host command');
      assert.match(en[key], /-XREF ATTACH "<name>" "<path>"/i,
        '-XREF attach is a real host command');
      assert.match(en[key], /-XREF BIND "<name>"/,
        '-XREF names the real bind command');
      assert.doesNotMatch(en[key], /Bind.*disabled/i,
        '-XREF no longer keeps bind disabled in the panels');
      assert.doesNotMatch(en[key], /no write API/i,
        '-XREF no longer says the panel bind has no write API');
      assert.doesNotMatch(en[key], /change path is not wired/i,
        '-XREF no longer calls change path unavailable');
      assert.match(zh[key], /^裸 `-XREF` 是报告命令/,
        'zh -XREF bare form states its report boundary');
      assert.match(zh[key], /不打开外部引用面板/, 'zh -XREF does not open the panel');
      assert.match(zh[key], /-XREF DETACH "<name>"` 拆离一个外部参照/,
        'zh -XREF detach is a real host command');
      assert.match(zh[key], /-XREF UNLOAD "<name>"` 卸载它/,
        'zh -XREF unload is a real host command');
      assert.match(zh[key], /-XREF RELOAD "<name>"` 重新读取源文件/,
        'zh -XREF reload is a real host command');
      assert.match(zh[key], /-XREF PATH "<name>" "<newpath>"`/,
        'zh -XREF path is a real host command');
      assert.match(zh[key], /-XREF ATTACH/,
        'zh -XREF attach is a real host command');
      assert.match(zh[key], /-XREF BIND "<name>"/,
        'zh -XREF names the real bind command');
      assert.doesNotMatch(zh[key], /绑定.*禁用/,
        'zh -XREF no longer keeps bind disabled in the panels');
      assert.doesNotMatch(zh[key], /写 API/,
        'zh -XREF no longer says the panel bind has no write API');
      assert.doesNotMatch(zh[key], /更改路径尚未接入/,
        'zh -XREF no longer calls change path unavailable');
      continue;
    }
    if (id === 'XREF' || id === 'EXTERNALREFERENCES' || id === 'CLASSICXREF') {
      // Panel words: Attach, Detach, Reload, Unload, Change Path and Bind are
      // all real.
      assert.match(en[key], /Chrome-local selector/i,
        `${id} is a chrome-local panel word`);
      assert.match(en[key], /-XREF DETACH/i, `${id} names the real detach command`);
      assert.match(en[key], /-XREF RELOAD/i, `${id} names the real reload command`);
      assert.match(en[key], /-XREF UNLOAD/i, `${id} names the real unload command`);
      assert.match(en[key], /-XREF PATH/i, `${id} names the real change-path command`);
      assert.match(en[key], /-XREF ATTACH/i, `${id} names the real attach command`);
      assert.match(en[key], /-XREF BIND/,
        `${id} names the real bind command`);
      assert.doesNotMatch(en[key], /bind.*disabled/i, `${id} no longer keeps bind disabled in the panel`);
      assert.doesNotMatch(en[key], /no write API/i,
        `${id} no longer says the panel bind has no write API`);
      assert.doesNotMatch(en[key], /change path is not wired/i,
        `${id} no longer calls change path unavailable`);
      assert.match(zh[key], /界面内选择器/, `${id} zh is a chrome-local panel word`);
      assert.match(zh[key], /-XREF DETACH/, `${id} zh names the real detach command`);
      assert.match(zh[key], /-XREF RELOAD/, `${id} zh names the real reload command`);
      assert.match(zh[key], /-XREF UNLOAD/, `${id} zh names the real unload command`);
      assert.match(zh[key], /-XREF PATH/, `${id} zh names the real change-path command`);
      assert.match(zh[key], /-XREF ATTACH/, `${id} zh names the real attach command`);
      assert.match(zh[key], /-XREF BIND/,
        `${id} zh names the real bind command`);
      assert.doesNotMatch(zh[key], /绑定.*禁用/, `${id} zh no longer keeps bind disabled in the panel`);
      assert.doesNotMatch(zh[key], /写 API/, `${id} zh no longer says the panel bind has no write API`);
      assert.doesNotMatch(zh[key], /更改路径尚未在此面板接入/,
        `${id} zh no longer calls change path unavailable`);
      continue;
    }
    assert.match(en[key], /read-only|session|no-op|display setting|does nothing/i, `${id} must state its boundary`);
    assert.match(en[key], /not supported|not implemented|no |nothing|zero/i, `${id} must state its honest gap`);
  }
});

test('the attribute commands state their typed write or report boundary', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of ATTRIBUTE_COMMANDS) {
    const key = `${labelSlug(id)}.hint`;
    assert.match(en[key], /one transaction|read-only|report|propagates/i,
      `${id} hint must name its write or report boundary: ${en[key]}`);
    assert.ok(zh[key].length > 10, `zh ${key}`);
    assert.doesNotMatch(en[key], /named refusal/i, `${id} is no longer a refusal`);
  }
});

test('the remaining file lanes still say they are named refusals', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const id of REFUSALS) {
    const key = `${labelSlug(id)}.hint`;
    assert.match(
      en[key],
      /not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|owned by|does not|is not|are not/i,
      `${id} hint must state its unavailability: ${en[key]}`,
    );
    assert.ok(zh[key].length > 10, `zh ${key}`);
  }
});

test('the Wave 5 names are advertised and admitted with a drawing', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, `${id} must be in the loaded vocabulary`);
    const line = TYPED_ONLY[id] ?? id;
    const admission = admitCommandText(line, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command: line, reasonKey: null }, id);
    if (TYPED_ONLY[id]) {
      // The bare selector is not a command; the host's bare fallback is a
      // named refusal, so the chrome refuses it with the shared key.
      assert.equal(admitCommandText(id, { status: DOC }).kind, 'unsupported', `${id} is typed-only`);
    }
  }
});

test('the remaining Wave 5 router names are disabled on the start page; the xref/panel words are chrome-local', () => {
  for (const id of BATCH) {
    const admission = admitCommandText(id, { status: NO_DOC });
    if (LOCAL.includes(id)) {
      assert.equal(admission.kind, 'admitted', `${id} needs no drawing`);
      continue;
    }
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', `${id} says a drawing must be open`);
  }
});
