// The ViewCube's 2D-canvas geometry: project the six standard-view directions
// onto the AutoCAD-style cube (with its compass ring) using the host camera
// basis, pick the face under a point, and paint it. The earlier orientation
// sphere is re-exported below for the legacy sphere helpers/tests.
//
// This module is **DOM-free**: it takes a `CanvasRenderingContext2D` (a plain
// value, so tests can pass a recorder), a literal-colour palette and draw
// state, and it never reads a CSS token or a host field itself. The component
// owns the element, the device-pixel transform, the clear and the theme read;
// this file owns only the maths.
//
// The cube is drawn in **CSS pixels inside a `sizePx × sizePx` box** and the
// caller must already have applied its device-pixel transform. Depth arrives
// from the basis (`cad/viewcube.ts`) — no camera is invented here; the host's
// depth is used for culling, ordering, shading and compass projection.

export * from './viewcube-sphere.ts';
export * from './viewcube-cube.ts';
