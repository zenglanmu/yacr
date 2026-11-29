// The orientation ball's 2D-canvas geometry: project the six standard-view
// directions onto an opaque sphere with the host camera basis, pick the cap
// under a point, and paint the ball.
//
// This module is **DOM-free**: it takes a `CanvasRenderingContext2D` (a plain
// value, so tests can pass a recorder), a [`SpherePalette`] of literal colours
// and a [`SphereDrawState`], and it never reads a CSS token or a host field
// itself. The component owns the element, the device-pixel transform, the clear
// and the theme read; this file owns only the maths.
//
// The ball is drawn in **CSS pixels inside a `sizePx × sizePx` box** and the
// caller must already have applied its device-pixel transform. Depth arrives from
// the basis (`cad/viewcube.ts`) — no camera is invented here. A projected sphere
// is orientation-independent in silhouette (it is a circle), so unlike the old
// cube it needs no perspective lens: the host's depth is used for culling and
// ordering only.

export * from './viewcube-sphere.ts';
export * from './viewcube-cube.ts';
