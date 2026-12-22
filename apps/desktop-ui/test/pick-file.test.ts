// The shared local file-picker helper (`cad_pick_file`).
//
// Pinned here: the command name, the invoke argument shape, "cancel/no path is
// null while a refusal is thrown", local extension validation/normalisation,
// and the carrier gate (surface mode, never the build target).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAX_PICK_FILE_EXTENSIONS,
  PICK_FILE_COMMAND,
  canPickFile,
  pickFile,
  pickerAvailable,
} from '../src/files/pick-file.ts';
import { SHELL_ONLY_COMMANDS, invokeRoute } from '../src/host/invoke.ts';
import { readCatalog, readModule } from './helpers.ts';

function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    const answer = typeof handler === 'function' ? handler(command, args, calls.length) : handler;
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

test('the helper speaks the shared cad_pick_file command and exact arguments', async () => {
  assert.equal(PICK_FILE_COMMAND, 'cad_pick_file');
  const chosen = recordingInvoke('/projects/refs/base.dwg\n');
  assert.equal(
    await pickFile(chosen.invoke, {
      title: '  Select\nReference  ',
      extensions: [' DWG ', 'dxf', 'dwg'],
    }),
    '/projects/refs/base.dwg',
  );
  assert.deepEqual(chosen.calls, [{
    command: 'cad_pick_file',
    args: { title: 'Select Reference', extensions: ['dwg', 'dxf'] },
  }]);

  // With no options the shape still carries both keys: no title (undefined)
  // and an empty filter list.
  const bare = recordingInvoke('/tmp/plan.dxf');
  assert.equal(await pickFile(bare.invoke), '/tmp/plan.dxf');
  assert.equal(bare.calls[0].command, 'cad_pick_file');
  assert.equal(bare.calls[0].args.title, undefined);
  assert.deepEqual(bare.calls[0].args.extensions, []);
});

test('a cancelled dialog or an empty answer is null, never a refusal', async () => {
  for (const answer of [null, undefined, '', '   ']) {
    const cancelled = recordingInvoke(answer);
    assert.equal(await pickFile(cancelled.invoke), null, String(answer));
    assert.equal(cancelled.calls.length, 1);
    assert.equal(cancelled.calls[0].command, 'cad_pick_file');
  }
});

test('a host refusal throws unchanged and is never folded into null', async () => {
  for (const message of [
    'unsupported-runtime: pick_file',
    'pick_file.failed: portal unavailable',
    'pick_file.lost: the chooser stopped without an answer',
  ]) {
    const refused = recordingInvoke(() => new Error(message));
    await assert.rejects(() => pickFile(refused.invoke), (error) => {
      assert.equal(error.message, message, 'the host sentence is preserved verbatim');
      return true;
    });
  }
});

test('extensions are validated and normalised before any invoke', async () => {
  for (const bad of [
    ['.dwg'], ['dw-g'], ['dw_g'], ['dwg/'], ['toolongextension17'], ['é'],
    ['dwg', 7],
  ]) {
    const refused = recordingInvoke(null);
    await assert.rejects(
      () => pickFile(refused.invoke, { extensions: bad }),
      /pick_file\.invalid_filter/,
      JSON.stringify(bad),
    );
    assert.equal(refused.calls.length, 0, 'the IPC is not called for a local refusal');
  }
  const notArray = recordingInvoke(null);
  await assert.rejects(
    () => pickFile(notArray.invoke, { extensions: 'dwg' }),
    /pick_file\.invalid_filter/,
  );
  assert.equal(notArray.calls.length, 0);

  const nine = Array.from({ length: MAX_PICK_FILE_EXTENSIONS + 1 }, (_, index) => `e${index}`);
  const tooMany = recordingInvoke(null);
  await assert.rejects(
    () => pickFile(tooMany.invoke, { extensions: nine }),
    /pick_file\.invalid_filter/,
  );
  assert.equal(tooMany.calls.length, 0);

  // Eight distinct entries fit; duplicates do not count toward the cap.
  const eight = Array.from({ length: MAX_PICK_FILE_EXTENSIONS }, (_, index) => `E${index}`);
  const accepted = recordingInvoke(null);
  assert.equal(await pickFile(accepted.invoke, { extensions: [...eight, 'e0'] }), null);
  assert.deepEqual(accepted.calls[0].args.extensions, eight.map(value => value.toLowerCase()));
});

test('the picker gate is the reported surface mode, never the build target', async () => {
  assert.equal(pickerAvailable('native-below'), true);
  assert.equal(pickerAvailable('dom-canvas'), false);
  assert.equal(pickerAvailable('unknown'), false);
  assert.equal(canPickFile({ status: { hostProfile: { surfaceMode: 'native-below' } } }), true);
  assert.equal(canPickFile({ status: { hostProfile: { surfaceMode: 'dom-canvas' } } }), false);
  assert.equal(canPickFile({ status: { hostProfile: { surfaceMode: 'something-new' } } }), false);
  // A host with no profile yet is the historic `native-below` carrier (the same
  // absence rule as every other optional status field).
  assert.equal(canPickFile({ status: {} }), true);

  // The picker is NOT in the shell-only list: a `dom-canvas` carrier with a
  // bridge must send it to the wasm transport, whose refusal is the shared
  // `unsupported-runtime: pick_file` marker (never a native path picker).
  assert.equal(SHELL_ONLY_COMMANDS.includes('cad_pick_file'), false);
  assert.equal(invokeRoute('tauri', 'cad_pick_file', true, 'native-below'), 'tauri');
  assert.equal(invokeRoute('tauri', 'cad_pick_file', true, 'dom-canvas'), 'web');
  assert.equal(invokeRoute('web', 'cad_pick_file', false, 'dom-canvas'), 'web');

  const module = await readModule('files/pick-file.ts');
  assert.ok(module.includes("from '../host/invoke.ts'"), 'the helper uses the one transport seam');
  assert.ok(module.includes('surfaceModeFromShell(shell)'));
  assert.equal(module.includes('__YACR_RUNTIME__'), false, 'the gate is not the build target');
  assert.equal(module.includes('type="file"'), false, 'no browser file input is used as a path picker');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['references.attach.browse_title'], /reference/i);
  assert.match(zh['references.attach.browse_title'], /参照/);
});
