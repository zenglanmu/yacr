// Shared test helpers: the app source (all shipped modules) and the catalogs.
//
// These suites are `.ts` files **by filename only**: the bodies are plain
// JavaScript, there is no type annotation anywhere, and no test is checked by
// `tsc` (`tsconfig.json` includes `src` and `vite-env.d.ts`, never `test`).
// What makes them run is Node's built-in type stripping (`node --test
// test/*.test.ts` on Node >= 22.18/24); TypeScript is *not* in the loop and
// these tests are therefore **not fully typed** — do not read the `.ts`
// extension as a typing guarantee.
//
// The source modules under `src/` are real TypeScript (`src/*.ts`,
// `src/**/*.tsx`). Tests read them as **text** and assert on their structure,
// so the assertions are string scans, not behavioural imports, unless a file
// imports the module directly. Every source path passed to `readModule()` must
// carry the real extension (`.ts` / `.tsx`): the helper does not guess, so a
// stale `x.mjs` / `X.jsx` request fails with ENOENT instead of silently reading
// the wrong file.
export * from './helpers-source.ts';
export * from './helpers-host-names.ts';
