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

/** Concatenated source of every shipped module under `src/` (`.ts` / `.tsx`). */
export async function readAppSource() {
  const files = await collect(SRC);
  const parts = await Promise.all(files.map(async url => `\n/* ${fileURLToPath(url)} */\n${await readFile(url, 'utf8')}`));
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
  const files = await collect(new URL('shell/', SRC));
  const parts = await Promise.all([
    readFile(new URL('App.tsx', SRC), 'utf8'),
    ...files.map(async url => readFile(url, 'utf8')),
  ]);
  return parts.join('\n');
}

/** Concatenated source of the rendered region components only. */
export async function readComponentsSource() {
  const files = await collect(new URL('components/', SRC));
  const parts = await Promise.all(files.map(async url => await readFile(url, 'utf8')));
  return parts.join('\n');
}

/**
 * Source text of one file under `src/`, by its src-relative path with the real
 * extension (`'App.tsx'`, `'components/Ribbon.tsx'`, `'cad/cad.ts'`). No extension
 * normalisation: a wrong name fails with ENOENT, which is the honest signal that
 * the file was renamed or never existed.
 */
export function readModule(name) {
  return readFile(new URL(name, SRC), 'utf8');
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
