import { readFile, readdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const SRC = new URL('../src/', import.meta.url);

async function collect(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const url = new URL(`${entry.name}${entry.isDirectory() ? '/' : ''}`, dir);
    if (entry.isDirectory()) files.push(...await collect(url));
    else if (/\.(ts|tsx)$/.test(entry.name)) files.push(url);
  }
  return files;
}

/** Header carried by every split sibling: parent filename + original piece order. */
function splitHeader(text) {
  const nl = text.indexOf('\n');
  const first = nl >= 0 ? text.slice(0, nl) : text;
  const match = /^\/\/ Split out of `([^`]+)`(?: \(piece (\d+)\))? to keep both files within the 500-line gate\./.exec(first);
  return match ? { parent: match[1], piece: match[2] ? Number(match[2]) : 0 } : null;
}

/** Remove the generated import/export scaffold from a split sibling module. */
function stripChunkScaffold(text) {
  const lines = text.split('\n');
  let start = 0;
  if (lines[start]?.startsWith('// Split out of `')) start++;
  while (start < lines.length) {
    const trimmed = lines[start].trim();
    if (trimmed === '') {
      start++;
      continue;
    }
    if (trimmed.startsWith('import ')) {
      while (start < lines.length && !lines[start].trimEnd().endsWith(';')) start++;
      start++;
      continue;
    }
    break;
  }
  let end = lines.length;
  while (end > start && lines[end - 1].trim() === '') end--;
  while (end > start && /^export (type )?\{ .* \};$/.test(lines[end - 1])) end--;
  return lines.slice(start, end).join('\n');
}

/** Remove generated imports/re-exports of split siblings from the main module. */
function stripMainScaffold(text, chunkNames) {
  if (chunkNames.size === 0) return text;
  return text.split('\n').filter(line => {
    if (!/^(?:import|export)\b/.test(line)) return true;
    const match = /\bfrom ["']([^"']+)["'];$/.exec(line);
    if (!match) return true;
    const base = match[1].split('/').pop() ?? '';
    return !chunkNames.has(base);
  }).join('\n');
}

const chunkDirCache = new Map();

/** Discover split siblings in one directory, keyed by parent filename. */
function chunksInDir(dirUrl) {
  const key = dirUrl.href;
  if (!chunkDirCache.has(key)) {
    const promise = (async () => {
      const byParent = new Map();
      let entries;
      try {
        entries = await readdir(dirUrl, { withFileTypes: true });
      } catch {
        return byParent;
      }
      for (const entry of entries) {
        if (!entry.isFile() || !/\.[cm]?[jt]sx?$/.test(entry.name)) continue;
        const text = await readFile(new URL(entry.name, dirUrl), 'utf8');
        const header = splitHeader(text);
        if (!header) continue;
        if (!byParent.has(header.parent)) byParent.set(header.parent, []);
        byParent.get(header.parent).push({ name: entry.name, piece: header.piece, text });
      }
      for (const list of byParent.values()) list.sort((a, b) => a.piece - b.piece);
      return byParent;
    })();
    chunkDirCache.set(key, promise);
  }
  return chunkDirCache.get(key);
}

/** Read one logical module: the main file plus its split siblings in piece order. */
async function logicalModuleText(url) {
  const rawMain = await readFile(url, 'utf8');
  const name = url.pathname.split('/').pop() ?? '';
  const dir = new URL('./', url);
  const chunks = (await chunksInDir(dir)).get(name) ?? [];
  const main = stripMainScaffold(rawMain, new Set(chunks.map(chunk => chunk.name)));
  if (chunks.length === 0) return main;
  const parts = [main];
  for (const chunk of chunks) parts.push(stripChunkScaffold(chunk.text));
  return parts.join('\n');
}

/** Read one source file, following Rust `include!("...")` chunks in place. */
export async function readSplitSource(url) {
  const text = await readFile(url, 'utf8');
  if (!url.pathname.endsWith('.rs')) return text;
  const includes = [...text.matchAll(/include!\(\s*"([^"]+)"\s*\)/g)].map(match => match[1]);
  if (includes.length === 0) return text;
  const dir = new URL('./', url);
  const parts = [text];
  for (const include of includes) parts.push(await readSplitSource(new URL(include, dir)));
  return parts.join('\n');
}

/** Merge raw file URLs into logical modules (chunks fold into their parent). */
async function collectLogical(dir) {
  const files = (await collect(dir)).sort((a, b) => a.pathname.localeCompare(b.pathname));
  const texts = new Map();
  for (const url of files) texts.set(url.pathname, await readFile(url, 'utf8'));
  const present = new Set(files.map(url => url.pathname));
  const groups = new Map();
  const order = [];
  for (const url of files) {
    const text = texts.get(url.pathname);
    const header = splitHeader(text);
    let parentUrl = url;
    let isChunk = false;
    if (header) {
      const candidate = new URL(header.parent, new URL('./', url));
      if (present.has(candidate.pathname)) {
        parentUrl = candidate;
        isChunk = true;
      }
    }
    if (!groups.has(parentUrl.pathname)) {
      groups.set(parentUrl.pathname, { url: parentUrl, chunks: [] });
      order.push(parentUrl.pathname);
    }
    if (isChunk) groups.get(parentUrl.pathname).chunks.push({ url, piece: header.piece });
  }
  const out = [];
  for (const key of order) {
    const group = groups.get(key);
    group.chunks.sort((a, b) => a.piece - b.piece);
    const chunkNames = new Set(group.chunks.map(chunk => chunk.url.pathname.split('/').pop() ?? ''));
    const parts = [stripMainScaffold(texts.get(group.url.pathname), chunkNames)];
    for (const chunk of group.chunks) parts.push(stripChunkScaffold(texts.get(chunk.url.pathname)));
    out.push({ path: fileURLToPath(group.url), text: parts.join('\n') });
  }
  return out;
}

/** Concatenated source of every shipped module under `src/` (`.ts` / `.tsx`). */
export async function readAppSource() {
  const files = await collectLogical(SRC);
  const parts = files.map(entry => `\n/* ${entry.path} */\n${entry.text}`);
  return parts.join('');
}

/**
 * `App.tsx` plus every seam under `shell/`, concatenated in that order.
 *
 * The composition root keeps the state and the JSX; the funnels it wires (the
 * command submit, the shortcuts, the session lane, the shell value) live in
 * `shell/`. A contract about *where* a write sits in that wiring must read the
 * whole seam, not just the entry file.
 */
export async function readShellSource() {
  const files = await collectLogical(new URL('shell/', SRC));
  const app = await logicalModuleText(new URL('App.tsx', SRC));
  const parts = [app, ...files.map(entry => entry.text)];
  return parts.join('\n');
}

/** Concatenated source of the rendered region components only. */
export async function readComponentsSource() {
  const files = await collectLogical(new URL('components/', SRC));
  return files.map(entry => entry.text).join('\n');
}

/**
 * Source text of one file under `src/`, by its src-relative path with the real
 * extension (`'App.tsx'`, `'components/Ribbon.tsx'`, `'cad/cad.ts'`). No extension
 * normalisation: a wrong name fails with ENOENT, which is the honest signal that
 * the file was renamed or never existed.
 */
export async function readModule(name) {
  // A module larger than the 500-line gate may have dependency-closed pieces
  // moved into sibling files that carry a `Split out of` header. Source-scanning
  // tests read the logical module, so concatenate the main file and its split
  // siblings in piece order (without the generated import/export scaffold);
  // unknown names still fail with ENOENT from readFile.
  return logicalModuleText(new URL(name, SRC));
}

export async function readCss() {
  let css = await readFile(new URL('style.css', SRC), 'utf8');
  for (const name of ['properties-palette.css', 'layers-palette.css']) {
    const marker = `/* @yacr-import ${name} */`;
    const part = await readFile(new URL(name, SRC), 'utf8');
    css = css.replace(marker, part);
  }
  return css;
}

/**
 * Every compact-layout stylesheet, concatenated in load order (`main.tsx` order):
 * `mobile.css`, then `mobile-commandbar.css`.
 *
 * The compact bundle became two files when `mobile.css` reached the 1000-line
 * code-file ceiling (the command bar and its upward sheet moved out). A test that
 * asserts on "the compact stylesheet" must read this, not one half: a rule that
 * moved to the second file would otherwise stop being covered without any failure.
 */
export async function readMobileCss() {
  const files = await Promise.all([
    readModule('mobile.css'),
    readModule('mobile-commandbar.css'),
  ]);
  return files.join('\n');
}

export function catalogPath(locale) {
  return new URL(`../../../crates/cad-ui-core/i18n/${locale}.json`, import.meta.url);
}

export async function readCatalog(locale) {
  return JSON.parse(await readFile(catalogPath(locale), 'utf8'));
}
