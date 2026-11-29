import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

// Source structure only: this does not mount the UI or verify runtime pixels.
test('the CAD affordance module is one entry point over leaf modules', async () => {
  const source = await readModule('cad/cad.ts');
  // `cad.ts` is the module's public entry point: it re-exports its own siblings
  // and holds no implementation of its own. Every re-export must be a sibling
  // `./x.ts` module, so the entry point can never reach back into another area.
  const reExports = [...source.matchAll(/\bexport\s+\*\s+from\s*['"]([^'"]+)['"]/g)].map(m => m[1]);
  assert.ok(reExports.length > 0, 'the entry point re-exports its siblings');
  for (const path of reExports) {
    assert.match(path, /^\.\/[a-z0-9-]+\.ts$/, `unexpected re-export source: ${path}`);
  }
  // Nothing but re-exports and comments: no declaration of its own.
  const declarations = source
    .split('\n')
    .filter(line => /\b(?:export\s+(?:const|let|function|class|interface|type|enum)\b|import\b)/.test(line));
  assert.deepEqual(declarations, [], 'the entry point owns no implementation');
  // The owners are leaves: none of them re-exports another module, so there is
  // never a second hop to follow.
  for (const path of reExports) {
    const sibling = await readModule(`cad/${path.slice(2)}`);
    assert.doesNotMatch(
      sibling,
      /\bexport\s+(?:type\s+)?(?:\*(?:\s+as\s+\w+)?|\{[^}]*\})\s+from\s*['"]/,
      `${path} must be a leaf module`,
    );
  }
});
