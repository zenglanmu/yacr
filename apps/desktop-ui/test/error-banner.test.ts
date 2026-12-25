// Contract for the chrome's transient error banner.
//
// On-device Android verification found a sticky one: a refused
// `cad_standard_view` (a standard-view cell that looked enabled on a carrier with
// no such channel) threw `unsupported-runtime: cad_standard_view` into `setError`,
// and nothing ever cleared it — the red line stayed up through a later successful
// `FIT` and only vanished on app restart. The host's own `status.error` was right
// to persist (the host is the authority on its own failures); the *chrome's* line
// must not outlive the attempt that produced it.
//
// This is a source contract on purpose. `App.tsx` owns that state, has no pure
// model behind it, and the rule is about **where** the write sits (before the
// attempt, and on admission), which a rendered-DOM test could not pin without a
// live host. The suite therefore asserts the ordering in the real source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readMobileCss, readModule, readShellSource } from './helpers.ts';

// The wiring was split into `shell/`: the entry file keeps the state, the
// funnel/shortcut/shell-value seams own the writes. Read the whole seam.
const source = await readShellSource();

/** The offset of `needle` at or after `from`; fails loudly when it is missing. */
function at(needle: string, from = 0): number {
  const offset = source.indexOf(needle, from);
  assert.notEqual(offset, -1, `the shell seam must still contain: ${needle}`);
  return offset;
}

test('the banner stays host-first until dismissed: status.error is never written', () => {
  // The precedence is the whole point: a host-reported failure outranks the
  // chrome's own line, which outranks a poll failure. Dismissal is a separate
  // presentation filter; it never rewrites the host's fact.
  assert.ok(
    source.includes("const rawDisplayError = status?.error || error || pollError || ''"),
    'the banner must keep `status.error` first, then the chrome line, then the poll failure',
  );
  assert.ok(
    source.includes("const displayError = rawDisplayError === dismissedError ? '' : rawDisplayError"),
    'a dismissed sentence hides only the exactly matching banner',
  );
  assert.ok(source.includes('displayedError: displayError'), 'the rendered banner reads that one derived value');
  // The chrome never writes the host's error back: it has no channel for it, and
  // a local clear of `status.error` would hide a real host failure.
  assert.equal(/status\.error\s*=/.test(source), false, 'the chrome must never assign status.error');
});

test('dismissing the mobile banner hides only that sentence until it changes', async () => {
  assert.ok(source.includes("const [dismissedError, setDismissedError] = useState('')"));
  assert.ok(
    source.includes('const dismissError = useCallback(() => setDismissedError(rawDisplayError), [rawDisplayError])'),
    'dismiss stores the current sentence, not the host state',
  );
  assert.ok(source.includes("if (rawDisplayError === '') setDismissedError('')"), 'a cleared error re-arms the banner');
  const shellValue = await readModule('shell/shell-value.ts');
  assert.ok(shellValue.includes('dismissError,'), 'the shell value carries the dismissal');
});

test('a new command attempt clears the chrome line, and admission clears it again', () => {
  const submit = at('const submitCommand = useCallback(');
  const queued = at('await queueCadCommand(', submit);
  const cleared = source.lastIndexOf("setError('')", queued);
  assert.ok(cleared > submit, 'the chrome line must be cleared before the command is queued');
  // Nothing between the clear and the queue call may re-introduce the old line.
  assert.equal(source.slice(cleared + "setError('')".length, queued).includes('setError('), false);

  const accepted = at("if (result.kind === 'accepted')", queued);
  const admission = accepted + "if (result.kind === 'accepted')".length;
  const clearedOnAdmission = source.indexOf("setError('')", admission);
  const historyPush = source.indexOf('commandHistory.appendCommand(', admission);
  assert.ok(clearedOnAdmission > admission, 'an admitted command must clear the chrome line');
  assert.ok(clearedOnAdmission < historyPush, 'the admission clear belongs to the same branch');
});

test('a standard-view attempt clears the chrome line before it is sent', () => {
  const runStandard = at('runStandardView: view =>');
  const sent = at('submitStandardView(', runStandard);
  const cleared = source.lastIndexOf("setError('')", sent);
  assert.ok(cleared > runStandard, 'a standard-view attempt must clear the previous sentence first');
  // Exactly one `submitStandardView` call site exists, and it is this one: a
  // second caller without the clear would bring the sticky banner back.
  assert.equal(source.split('submitStandardView({').length - 1, 1, 'one standard-view entry point');
});

test('a refusal still reaches the banner (clearing is not suppression)', () => {
  // `submitStandardView` reports the failure through `report`, which `App.tsx`
  // wires to `setError`: the clear happens first, the real refusal lands after it.
  assert.ok(
    source.includes('void submitStandardView({ invoke, view, t, report: setError })'),
    'a refused standard view must still be reported, not swallowed by the clear',
  );
});

test('the banner is the host\'s, and it is not a command-line refusal line', async () => {
  // The two things this suite pins are easy to confuse, so the split is asserted:
  // the **host banner** (`displayedError` → the status bar on desktop, the error
  // row on the mobile bar) stays, and the **command-line refusal line** under the
  // field is gone (the history is its only surface — see
  // `command-history.test.ts`). Removing the second must never take the first.
  assert.ok(source.includes('displayedError: displayError'), 'the one derived banner value is still published');
  assert.ok(source.includes('errorText: displayError'), 'the status bar still reads it');
  // Both presentations still paint that banner, each in its own slot.
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(statusbar.includes('className="statusbar__error"'), 'the desktop banner keeps its status-bar class');
  assert.ok(statusbar.includes('role="alert"'), 'the desktop banner is still an alert');
  assert.ok(statusbar.includes('<button'), 'the desktop banner is a real trigger for the copyable detail');
  assert.ok(statusbar.includes('{shell.errorText}'), 'the desktop banner reads the host sentence');
  assert.ok(
    statusbar.includes("reportError({ kind: 'host', message: shell.errorText"),
    'the desktop banner opens the host-kind error report',
  );
  const mobile = await readModule('components/MobileCommandBar.tsx');
  assert.ok(mobile.includes('{shell.displayedError}'), 'the mobile bar still shows the host sentence');
  assert.ok(mobile.includes('className="mobile-commandbar__message error"'), 'the mobile banner keeps its class');
  assert.ok(mobile.includes('<button'), 'the mobile banner is a real trigger too');
  assert.ok(
    mobile.includes("reportError({ kind: 'host', message: shell.displayedError"),
    'the mobile banner opens the same host-kind error report',
  );
  assert.ok(mobile.includes('className="mobile-commandbar__errorbar"'), 'the mobile error row owns its dismiss control');
  assert.ok(mobile.includes('shell.dismissError'), 'the close control dismisses through the shell');
  assert.ok(mobile.includes('icon="close"'), 'the dismiss control is a real close icon');
  assert.ok(mobile.includes("t('error.status.dismiss')"), 'the dismiss control has an accessible label');
  // ...and neither paints the command-line refusal that used to sit under the
  // input as a second copy of a history row.
  for (const [name, presentation] of [['StatusBar.tsx', statusbar], ['MobileCommandBar.tsx', mobile]]) {
    assert.equal(presentation.includes('shell.commandMessage'), false, `${name} paints no command refusal`);
    assert.equal(presentation.includes('line.messageText'), false, `${name} paints no command refusal`);
  }
});

test('the mobile error banner is one ellipsized line with a finger-sized dismiss button', async () => {
  const css = await readMobileCss();
  const start = css.indexOf('.mobile-commandbar__message {');
  assert.notEqual(start, -1, 'the mobile message rule exists');
  const block = css.slice(start, css.indexOf('}', start) + 1);
  assert.ok(block.includes('white-space: nowrap'), 'the sentence never wraps');
  assert.ok(block.includes('overflow: hidden'), 'the line cannot grow');
  assert.ok(block.includes('text-overflow: ellipsis'), 'long text is ellipsized');
  assert.ok(block.includes('height: 44px'), 'one fixed touch-height row, not a multiline block');
  assert.equal(block.includes('overflow-wrap: anywhere'), false, 'the old wrapping rule is gone');
  assert.ok(css.includes('.mobile-commandbar__message > span'), 'the text span owns the ellipsis');
  assert.ok(css.includes('.mobile-commandbar__errorbar {'), 'the message and dismiss share one row');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(en['error.status.dismiss'], 'Dismiss error');
  assert.equal(zh['error.status.dismiss'], '关闭错误提示');
});
