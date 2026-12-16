// Bundle the AI agent plugin into one browser ES module.
//
// `scripts/build-ai-agent-plugin.sh` runs this script, then copies the bundle
// and stylesheet to `apps/desktop-ui/public/plugins/`. The bundle externalizes
// React through the host shims (one React instance in the page) and bundles
// pi-ai + all domain tools into a single file; the model configuration is never
// part of this build output.

import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
const desktopUi = path.join(root, 'apps/desktop-ui');
const rolldownEntry = path.join(desktopUi, 'node_modules/rolldown/dist/index.mjs');
const { rolldown } = await import(rolldownEntry);

const bundle = await rolldown({
  cwd: root,
  tsconfig: false,
  input: path.join(here, 'src/index.ts'),
  platform: 'browser',
  resolve: {
    alias: {
      'react/jsx-runtime': path.join(here, 'src/shims/jsx-runtime.ts'),
      react: path.join(here, 'src/shims/react.ts'),
    },
    modules: [path.join(desktopUi, 'node_modules'), 'node_modules'],
  },
  transform: {
    jsx: 'react-jsx',
    define: {
      'process.env.NODE_ENV': '"production"',
    },
  },
});

const output = await bundle.generate({
  format: 'esm',
  codeSplitting: false,
  minify: true,
});
const chunks = output.output.filter(item => item.type === 'chunk');
if (chunks.length !== 1) {
  throw new Error(`ai-agent plugin build produced ${chunks.length} chunks; expected one`);
}
const outDir = path.join(here, 'dist');
await mkdir(outDir, { recursive: true });
await writeFile(path.join(outDir, 'index.js'), chunks[0].code, 'utf8');
