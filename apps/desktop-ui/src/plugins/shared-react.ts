// Share the host's single React instance with bundled UI plugins.
//
// A plugin ES module is evaluated in the same document; it must use the host's
// React so hooks resolve against the host's dispatcher. The plugin build aliases
// `react` / `react/jsx-runtime` to tiny shims that read these two globals.

import * as React from 'react';
import * as JsxRuntime from 'react/jsx-runtime';

interface ReactPluginGlobals {
  __YACR_REACT__?: typeof React;
  __YACR_JSX_RUNTIME__?: typeof JsxRuntime;
}

export function exposeHostReactForPlugins(): void {
  const globals = globalThis as ReactPluginGlobals;
  globals.__YACR_REACT__ = React;
  globals.__YACR_JSX_RUNTIME__ = JsxRuntime;
}
