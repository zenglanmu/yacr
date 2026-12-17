// Title-bar workspace combo contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readModule } from './helpers.ts';

test('TitleBar shows the current workspace and opens the shared WORKSPACE selector', async () => {
  const bar = await readModule('components/TitleBar.tsx');
  assert.ok(bar.includes('useChromeSurfaceState, useWorkspaceSnapshot'));
  assert.ok(bar.includes("import { workspaceName, workspacePreset } from '../chrome/workspaces.ts'"));
  assert.ok(bar.includes('const workspaceLabel = currentWorkspace === null'));
  assert.ok(bar.includes('className="titlebar__workspace"'));
  assert.ok(bar.includes('aria-haspopup="dialog"'));
  assert.ok(bar.includes('aria-expanded={chromeSurfaces.workspaceSelector}'));
  assert.ok(bar.includes("onClick={() => shell.runCommand('WORKSPACE')}"));
  assert.ok(bar.includes('className="titlebar__workspace-label"'));
  assert.ok(bar.includes('viewer || shell.mobile ? null : ('));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(bar), false, 'no hardcoded CJK');
});

test('the title-bar workspace combo fits the 30px title row', async () => {
  const css = await readCss();
  assert.match(css, /\.titlebar__workspace\s*\{[^}]*height:\s*22px/);
  assert.match(css, /\.titlebar__workspace\s*\{[^}]*max-width:\s*180px/);
  assert.match(css, /\.titlebar__workspace-label\s*\{[^}]*text-overflow:\s*ellipsis/);
});
