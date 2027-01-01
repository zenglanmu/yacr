// R63 clipboard/history UI tail: `COPYHIST` as a chrome-local copy, the F2
// window's Copy button, and the notice tokens both report through.
//
// The clipboard write itself lives in `clipboard.ts` (covered by
// `history-copy.test.ts`); these tests pin the routing the typed word takes,
// that the copied text is exactly the F2 window text, that a failed write is
// never reported as a success, and that the button/route wiring is real.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  admitCommandText,
  isLocalChromeCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandWindowRows } from '../src/commands/command-window.ts';
import {
  COPYHIST_COMMAND,
  commandWindowSnapshotText,
  commandWindowText,
  isCopyHistCommand,
} from '../src/commands/history-copy.ts';
import { writeClipboardText } from '../src/clipboard.ts';
import {
  COPY_HISTORY_COPIED_TOKEN,
  COPY_HISTORY_EMPTY_TOKEN,
  bannerTone,
  statusBannerText,
} from '../src/host/notice.ts';

setCommandCatalog(HOST_NAMES);

const en = await readCatalog('en');
const zh = await readCatalog('zh-CN');
const t = createTranslator({ en, 'zh-CN': zh }, 'en');
const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

function entry(kind, text) {
  return { kind, text };
}

function command(sequence, name) {
  return { sequence, kind: 'command', command: name, code: null, measurement: null };
}

function result(sequence, value) {
  return {
    sequence,
    kind: 'result',
    command: null,
    code: null,
    measurement: { algorithm: 'polyline', value, unit: null, precision: 'analytic', points: [] },
  };
}

test('COPYHIST is a chrome-local selector and keeps its document-scoped admission', () => {
  assert.equal(COPYHIST_COMMAND, 'COPYHIST');
  assert.equal(isCopyHistCommand('COPYHIST'), true);
  assert.equal(isCopyHistCommand('  copyhist  '), true);
  assert.equal(isCopyHistCommand('COPYHIST NOW'), false, 'argument forms stay router lines');
  assert.equal(isCopyHistCommand('COPYHISTX'), false);
  assert.deepEqual(localSelectorFor('COPYHIST', 'desktop'), { kind: 'copyHistory' });
  assert.deepEqual(localSelectorFor(' copyhist ', 'mobile'), { kind: 'copyHistory' });
  assert.equal(localSelectorFor('COPYHIST NOW', 'desktop'), null);
  // Admission itself is unchanged: still document-scoped, still not a
  // `LOCAL_CHROME_COMMANDS` word (that list is admitted without a drawing, which
  // would have changed the no-document refusal).
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('COPYHIST'), true);
  assert.equal(LOCAL_CHROME_COMMANDS.includes('COPYHIST'), false);
  assert.equal(isLocalChromeCommand('COPYHIST'), false);
  assert.deepEqual(
    admitCommandText('COPYHIST', { status: DOC }),
    { kind: 'admitted', command: 'COPYHIST', reasonKey: null },
  );
  const noDoc = admitCommandText('COPYHIST', { status: NO_DOC });
  assert.equal(noDoc.kind, 'unavailable');
  assert.equal(noDoc.reasonKey, 'plot.no_document');
});

test('COPYHIST copies exactly the F2 window text (typed record + host echo)', async () => {
  const entries = [
    entry('command', 'LINE'),
    entry('error', 'No drawing is open.'),
    entry('command', 'FIT'),
  ];
  const log = [command(1, 'LINE'), result(2, 5)];
  const rows = commandWindowRows(entries, log, t, null);
  const windowBody = commandWindowText(rows, t);
  const copied = commandWindowSnapshotText(entries, log, t, null);
  assert.equal(copied, windowBody, 'the clipboard text is the window text, row for row');
  assert.ok(copied.includes(`${t('command.log.prompt')} LINE`), 'prompt prefix');
  assert.ok(copied.includes('\nNo drawing is open.\n'), 'refusal sentence verbatim');
  assert.ok(copied.includes('\n  '), 'attached host echo keeps the two-space indent');

  // The clipboard helper receives that exact string, not a re-derivation.
  const writes = [];
  const ok = await writeClipboardText(copied, {
    navigator: { clipboard: { writeText: async text => { writes.push(text); } } },
    document: null,
  });
  assert.equal(ok, true);
  assert.deepEqual(writes, [windowBody]);

  // Empty history: the serializer is empty and the helper refuses to claim a
  // copy, so the shell reports the empty state instead of "Copied".
  assert.equal(commandWindowSnapshotText([], [], t, null), '');
  assert.equal(
    await writeClipboardText(commandWindowSnapshotText([], [], t, null), {
      navigator: null,
      document: null,
    }),
    false,
  );
});

test('a refused clipboard write answers false so the UI cannot claim success', async () => {
  const writes = [];
  const copied = await writeClipboardText('history text', {
    navigator: {
      clipboard: {
        writeText: async text => {
          writes.push(text);
          throw new Error('clipboard denied');
        },
      },
    },
    document: null,
  });
  assert.equal(copied, false);
  assert.deepEqual(writes, ['history text'], 'the write was attempted with the history text');
});

test('App wires COPYHIST through the one clipboard helper and reports honestly', async () => {
  const app = await readModule('App.tsx');
  for (const needle of [
    "import { commandWindowSnapshotText } from './commands/history-copy.ts';",
    "import { writeClipboardText } from './clipboard.ts';",
    "import { COPY_HISTORY_COPIED_TOKEN, COPY_HISTORY_EMPTY_TOKEN } from './host/notice.ts';",
    'const copyCommandHistory = useCallback(() => {',
    'commandWindowSnapshotText(',
    'writeClipboardText(text)',
    "setError(t('command.history.copy_failed'))",
    'setError(COPY_HISTORY_COPIED_TOKEN)',
    'setError(COPY_HISTORY_EMPTY_TOKEN)',
    'COPY_HISTORY_NOTICE_MS',
    'copyCommandHistory,',
  ]) {
    assert.ok(app.includes(needle), `App.tsx is missing ${needle}`);
  }
  assert.equal(app.includes('navigator.clipboard'), false, 'the shell uses the one clipboard helper');

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("if (result.kind === 'copyHistory' && documentLabel === null) return false;"),
    'no drawing leaves COPYHIST to the existing admission refusal');
  assert.ok(selectors.includes("case 'copyHistory': copyCommandHistory(); break;"),
    'an open drawing is answered by the chrome-local copy');
  assert.ok(selectors.includes('copyCommandHistory,'));
});

test('COPYHIST notice tokens select the existing bilingual copy strings', () => {
  assert.equal(bannerTone(COPY_HISTORY_COPIED_TOKEN), 'success');
  assert.equal(bannerTone(COPY_HISTORY_EMPTY_TOKEN), 'notice');
  assert.equal(statusBannerText(COPY_HISTORY_COPIED_TOKEN, t), en['command.history.copied']);
  assert.equal(statusBannerText(COPY_HISTORY_EMPTY_TOKEN, t), en['command.history_empty']);
  assert.equal(statusBannerText(COPY_HISTORY_COPIED_TOKEN, tZh), zh['command.history.copied']);
  assert.equal(statusBannerText(COPY_HISTORY_EMPTY_TOKEN, tZh), zh['command.history_empty']);
  // A failed write is the caller's own localized error sentence; unknown
  // strings keep the error tone.
  assert.equal(bannerTone(zh['command.history.copy_failed']), 'error');
});

test('the F2 window has a keyboard-reachable Copy button over the shared copy status', async () => {
  const window = await readModule('components/CommandHistoryWindow.tsx');
  for (const needle of [
    "import { Button, IconButton } from './primitives.tsx';",
    "import { useHistoryCopy } from '../commands/use-history-copy.ts';",
    'const historyCopy = useHistoryCopy();',
    'onClick={() => historyCopy.copy(body)}',
    'disabled={rows.length === 0}',
    "t('command.history.copy_all')",
    "t('command.history.copy')",
    "t(historyCopy.status === 'failed' ? 'command.history.copy_failed' : 'command.history.copied')",
    'role="status"',
  ]) {
    assert.ok(window.includes(needle), `CommandHistoryWindow.tsx is missing ${needle}`);
  }
  // The button is a real `<Button>` (focusable, in the existing Tab trap), the
  // clipboard path stays in the shared helper, and the text window is never
  // rewritten by a copy.
  assert.ok(window.includes('<Button'), 'a real keyboard-focusable button');
  assert.equal(window.includes('navigator.clipboard'), false, 'the window owns no clipboard path');
  assert.equal(window.includes('setBody'), false, 'copying does not replace the window body');
  assert.ok(window.includes('>{body}</pre>'), 'the same body is rendered and copied');
});

test('the COPYHIST label and hint are bilingual and describe the real copy', () => {
  assert.equal(typeof en['draw.kind.copyhist'], 'string');
  assert.equal(typeof zh['draw.kind.copyhist'], 'string');
  assert.equal(en['draw.kind.copyhist'], 'Copy command history');
  assert.equal(zh['draw.kind.copyhist'], '复制命令历史');
  assert.match(en['draw.kind.copyhist.hint'], /clipboard/i);
  assert.match(en['draw.kind.copyhist.hint'], /cop(y|ies)/i);
  assert.match(zh['draw.kind.copyhist.hint'], /剪贴板/);
  assert.match(zh['draw.kind.copyhist.hint'], /复制/);
  const DEV = /尚未实现|未实现|未接线|宿主|本构建|本宿主|本版本|具名拒绝|待定|稳定原因|\bpending\b|\bADR\b|unsupported-runtime:|\.unsupported:/i;
  for (const key of ['draw.kind.copyhist', 'draw.kind.copyhist.hint']) {
    assert.doesNotMatch(en[key], DEV, `en ${key} uses development wording`);
    assert.doesNotMatch(zh[key], DEV, `zh-CN ${key} uses development wording`);
  }
});
