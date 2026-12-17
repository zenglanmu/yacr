// Middle-click on the drawing tab closes the open drawing through the funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('DocTabs closes the drawing on a middle-button auxclick', async () => {
  const component = await readModule('components/DocTabs.tsx');
  assert.ok(component.includes('onMouseDown={event => { if (event.button === 1) event.preventDefault(); }}'));
  assert.ok(component.includes('onAuxClick={event => {'));
  assert.ok(component.includes('if (event.button !== 1) return;'));
  assert.ok(component.includes('event.preventDefault();'));
  assert.ok(component.includes('event.stopPropagation();'));
  assert.ok(component.includes("shell.runCommand('CLOSE')"));
  // The middle-click path sits on the document tab, not the start tab or the
  // menu overlay.
  const docTab = component.indexOf('doc-tab doc-tab--document');
  const aux = component.indexOf('onAuxClick={event => {');
  const closeLabel = component.indexOf("label={t('doctabs.close')}");
  assert.ok(docTab > 0 && aux > docTab && aux < closeLabel, 'middle-click handler is on the document tab');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
});
