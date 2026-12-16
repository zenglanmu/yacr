// Link the desktop UI's installed node_modules into the AI agent plugin directory
// so Node's ESM resolver can load `@earendil-works/pi-ai` from plugin tests.
// The link is inside git-ignored `node_modules/` and safe to recreate.

import { existsSync, lstatSync, mkdirSync, symlinkSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const target = path.join(root, 'apps/desktop-ui/node_modules');
const pluginDir = path.join(root, 'plugins/ai-agent');
const link = path.join(pluginDir, 'node_modules');

if (!existsSync(target)) {
  console.error(`link-plugin-deps: missing ${target} (run npm ci in apps/desktop-ui)`);
  process.exit(1);
}
let present = false;
try {
  present = lstatSync(link).isSymbolicLink() && existsSync(link);
} catch {
  present = false;
}
if (!present) {
  try { lstatSync(link); } catch { mkdirSync(pluginDir, { recursive: true }); }
  try {
    symlinkSync(path.relative(pluginDir, target), link, process.platform === 'win32' ? 'junction' : 'dir');
  } catch (error) {
    if (error?.code !== 'EEXIST') throw error;
  }
}
