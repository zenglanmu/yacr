// Contract tests for copying/exporting a SQL result without a DOM.
//
// CSV quoting and TSV flattening are pure; the download path is exercised with
// injected document/URL/Blob surfaces, the same pattern `clipboard.ts` uses.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  csvDownloadText,
  csvText,
  downloadTextFile,
  exportFileName,
  tsvText,
} from '../src/sql/result-text.ts';

const COLUMNS = ['id', 'name', 'note'];
const ROWS = [
  [1, 'plain', null],
  [2, 'comma, quote " and newline\nhere', 'tab\tand\r\nlines'],
];

test('CSV quotes only the fields that need it and keeps NULL empty', () => {
  assert.equal(
    csvText(COLUMNS, ROWS),
    'id,name,note\r\n' +
    '1,plain,\r\n' +
    '2,"comma, quote "" and newline\nhere","tab\tand\r\nlines"',
  );
  assert.equal(csvDownloadText(COLUMNS, ROWS).startsWith('\uFEFFid,name,note'), true);
});

test('TSV keeps one rectangular row per record', () => {
  assert.equal(
    tsvText(COLUMNS, ROWS),
    'id\tname\tnote\n' +
    '1\tplain\t\n' +
    '2\tcomma, quote " and newline here\ttab and lines',
  );
});

test('the CSV filename is safe and deterministic', () => {
  const name = exportFileName('entities', new Date('2026-12-09T12:34:56.789Z'));
  assert.equal(name, 'yacr-sql-entities-2026-12-09T12-34-56-789Z.csv');
  assert.equal(
    exportFileName('../odd table', new Date('2026-12-09T00:00:00.000Z')),
    'yacr-sql-.._odd_table-2026-12-09T00-00-00-000Z.csv',
  );
  assert.equal(
    exportFileName(null, new Date('2026-12-09T00:00:00.000Z')),
    'yacr-sql-result-2026-12-09T00-00-00-000Z.csv',
  );
});

test('the download helper clicks one temporary anchor and revokes the URL', async () => {
  const clicked = [];
  const removed = [];
  let revoked = '';
  let created = '';
  const anchor = {
    href: '',
    download: '',
    style: {},
    setAttribute() {},
    click() { clicked.push(this.download); },
    remove() { removed.push(this.download); },
  };
  const documentLike = {
    body: { appendChild() {} },
    createElement() { return anchor; },
  };
  const urlLike = {
    createObjectURL(blob) {
      created = blob.marker;
      return 'blob:test';
    },
    revokeObjectURL(url) { revoked = url; },
  };
  const started = downloadTextFile('result.csv', 'a,b\r\n', 'text/csv', {
    document: documentLike,
    url: urlLike,
    blob: () => ({ marker: 'the-blob' }),
  });
  assert.equal(started, true);
  assert.equal(created, 'the-blob');
  assert.deepEqual(clicked, ['result.csv']);
  assert.deepEqual(removed, ['result.csv']);
  await new Promise(resolve => setTimeout(resolve, 0));
  assert.equal(revoked, 'blob:test');
});

test('a carrier without a document or URL refuses to claim a download', () => {
  assert.equal(
    downloadTextFile('result.csv', 'a', 'text/csv', { document: null, url: null }),
    false,
  );
});
