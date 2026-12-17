// Status-bar Workspace Switching control contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the status bar exposes the chrome-local WORKSPACE selector', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes("useStatusBarItems, useWorkspaceSnapshot"));
  assert.ok(bar.includes("from '../chrome/use-chrome-store.ts'"));
  assert.ok(bar.includes("import { workspaceName, workspacePreset } from '../chrome/workspaces.ts'"));
  assert.ok(bar.includes('className="statusbar__workspace-switch"'));
  assert.ok(bar.includes('icon="swap"'));
  assert.ok(bar.includes("label={t('status.workspace')}"));
  assert.ok(bar.includes("title={`${t('status.workspace')}: ${workspaceLabel} (WORKSPACE)`}"));
  assert.ok(bar.includes("onClick={() => shell.runCommand('WORKSPACE')}"));
  assert.ok(bar.includes('const workspaceSnapshot = useWorkspaceSnapshot();'));
  assert.ok(bar.includes('workspacePreset(workspaceSnapshot.currentId)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(bar), false, 'no hardcoded CJK');
  for (const key of ['status.workspace', 'workspace.title', 'workspace.drafting_annotation']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});

test('the workspace switching control fits the 26px status row', async () => {
  const css = await readCss();
  assert.match(css, /\.statusbar__workspace-switch\s*\{[^}]*width:\s*22px/);
  assert.match(css, /\.statusbar__workspace-switch\s*\{[^}]*height:\s*20px/);
  assert.match(css, /\.statusbar__workspace-switch:hover:not\(:disabled\)\s*\{[^}]*background:\s*var\(--hover\)/);
});
