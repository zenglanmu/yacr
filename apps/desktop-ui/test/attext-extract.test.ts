// `ATTEXT` / `-EATTEXT` / `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`:
// the typed classic attribute-extraction file lane.
//
// The host owns the file access and every semantic refusal
// (`attext.template_required`, `attext.path`, `attext.template`, the template
// grammar, the selection and the `unsupported-runtime: attext` capability
// answer). `DXF` is a real bounded ASCII DXF extraction format now, with or
// without a template (Round 62), so it stays inside the local grammar and is
// answered by the host lane like CDF/SDF. This suite pins only the local
// admission shape: the first quote-aware token is the output path, the format
// token and `TEMPLATE <path>` follow in either order at most once, a bare
// selector is not a command, and the typed path/template spelling survives
// normalization for a case-sensitive filesystem.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isAttributeExtractionArgument } from '../src/commands/argument-attribute-grammar.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const UNSUPPORTED = 'command.unsupported';

test('ATTEXT, -EATTEXT and EATTEXT admit the documented typed forms', () => {
  const lines = [
    'ATTEXT attributes.cdf',
    'ATTEXT attributes.cdf CDF',
    'ATTEXT attributes.cdf cdf template template.txt',
    'ATTEXT "C:\\My Folder\\out.cdf" TEMPLATE "C:\\My Folder\\tpl.txt"',
    'ATTEXT attributes.sdf TEMPLATE template.txt SDF',
    '-EATTEXT attributes.cdf',
    '-EATTEXT attributes.sdf SDF TEMPLATE template.txt',
    'EATTEXT attributes.cdf',
    'EATTEXT "C:\\Temp\\out.cdf" TEMPLATE "C:\\Temp\\tpl.txt"',
    // DXF (no template or with a template) and template-less SDF are inside the
    // local grammar: DXF is a real bounded ASCII DXF extraction format, while
    // template-less SDF is answered by the host with `attext.template_required`.
    'ATTEXT attributes.dxf DXF',
    'ATTEXT attributes.dxf DXF TEMPLATE template.txt',
    'EATTEXT attributes.dxf dxf template template.txt',
    '-EATTEXT attributes.dxf DXF TEMPLATE template.txt',
    'ATTEXT attributes.sdf SDF',
  ];
  for (const line of lines) {
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'admitted', `${line}: ${JSON.stringify(admission)}`);
    assert.equal(admission.command, line, line);
  }
});

test('the typed output and template paths survive normalization with their case', () => {
  const admission = admitCommandText(
    'attext "C:\\T Mpl\\Out.CDF" cdf template "C:\\T Mpl\\Tpl.Txt"',
    { status: DOC },
  );
  assert.equal(admission.kind, 'admitted', JSON.stringify(admission));
  assert.equal(
    admission.command,
    'ATTEXT "C:\\T Mpl\\Out.CDF" cdf template "C:\\T Mpl\\Tpl.Txt"',
    'only the selector is upper-cased; both paths keep their typed spelling',
  );
  for (const line of [
    'ATTEXT "C:\\T Mpl\\Out.CDF" CDF TEMPLATE "C:\\T Mpl\\Tpl.txt"',
    'EATTEXT /tmp/QuarterlyReport.CDF',
    '-EATTEXT /tmp/QuarterlyReport.SDF SDF TEMPLATE /tmp/Template.TXT',
  ]) {
    const admitted = admitCommandText(line, { status: DOC });
    assert.equal(admitted.kind, 'admitted', `${line}: ${JSON.stringify(admitted)}`);
  }
  assert.equal(isAttributeExtractionArgument('  A.CDF  cdf  TEMPLATE  B.TXT  '), true);
  assert.equal(isAttributeExtractionArgument('A.CDF TEMPLATE B.TXT SDF'), true);
  assert.equal(isAttributeExtractionArgument('A.DXF DXF'), true);
  assert.equal(isAttributeExtractionArgument('A.DXF DXF TEMPLATE B.TXT'), true);
});

test('a bare ATTEXT, -EATTEXT or EATTEXT is not a command', () => {
  for (const id of ['ATTEXT', '-EATTEXT', 'EATTEXT']) {
    const admission = admitCommandText(id, { status: DOC });
    assert.equal(admission.kind, 'unsupported', id);
    assert.equal(admission.reasonKey, UNSUPPORTED, id);
  }
  // `-ATTEXT` keeps its host-side named refusal (no typed grammar here).
  assert.equal(admitCommandText('-ATTEXT', { status: DOC }).kind, 'admitted');
  assert.equal(admitCommandText('-ATTEXT out.cdf', { status: DOC }).kind, 'unsupported');
});

test('a line outside the extraction grammar is refused before IPC', () => {
  for (const line of [
    'ATTEXT',
    'ATTEXT ',
    'ATTEXT out.cdf BOGUS',
    'ATTEXT out.cdf CDF SDF',
    'ATTEXT out.cdf TEMPLATE a.txt TEMPLATE b.txt',
    'ATTEXT out.cdf TEMPLATE',
    'ATTEXT out.cdf TEMPLATE ""',
    'ATTEXT "unbalanced out.cdf CDF',
    'ATTEXT bad\0.cdf',
    'ATTEXT out.cdf TEMPLATE bad\0.txt',
    'ATTEXT "out cdf.cdf" CDF EXTRA',
  ]) {
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'unsupported', `${JSON.stringify(line)}: ${JSON.stringify(admission)}`);
    assert.equal(admission.reasonKey, UNSUPPORTED, JSON.stringify(line));
  }
});

test('the local extraction predicate mirrors the host token rules', () => {
  for (const text of [
    '',
    '   ',
    'out.cdf CDF SDF',
    'out.cdf TEMPLATE',
    'out.cdf TEMPLATE ""',
    '"unbalanced',
    'out.cdf UNKNOWN',
    '\0.cdf',
  ]) {
    assert.equal(isAttributeExtractionArgument(text), false, JSON.stringify(text));
  }
  for (const text of [
    'out.cdf',
    'out.cdf CDF',
    'out.sdf sdf TEMPLATE tpl.txt',
    '"C:\\My Folder\\out.cdf" TEMPLATE "C:\\My Folder\\tpl.txt"',
    'out.dxf dxf',
  ]) {
    assert.equal(isAttributeExtractionArgument(text), true, JSON.stringify(text));
  }
});
