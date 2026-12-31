// Inline color-icon set for the desktop chrome. One component, one name map,
// so every region renders icons the same way (24px grid, 1.6px strokes, and an
// explicit light/dark palette per glyph). The color vocabulary follows the tool
// families: blue for file/view, teal and green for modify/snap, amber and orange
// for dimensions and highlights, red for destructive actions, purple for
// annotation and grey for neutral chrome. Every paint is written on the element
// (or a wrapping group); no glyph falls back to `currentColor`, and nothing
// loads an external image or raster art.
import React from 'react';
import type { ReactNode, SVGProps } from 'react';

const P = {
  app: <><path d="M12 3 20 7.5v9L12 21 4 16.5v-9z" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M12 7.6l4 2.3v4.6l-4 2.3-4-2.3V9.9z" fill="#e8dcc8" stroke="#7a4a24" /></>,
  new: <><path d="M6 3h7l5 5v13H6z" fill="#eef3f7" stroke="#4a6e91" /><path d="M13 3v5h5" fill="none" stroke="#3f6fa8" /><path d="M12 12v6M9 15h6" fill="none" stroke="#3e8e5a" strokeWidth="1.7" /></>,
  open: <><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M3 11h18" fill="none" stroke="#3f6fa8" /></>,
  save: <><path d="M5 3h11l3 3v15H5z" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M8 3v6h7V3" fill="none" stroke="#4a6e91" /><path d="M8 21v-7h8v7" fill="#fff8dd" stroke="#8a6208" /></>,
  // Export writes a copy in another format, so it is a tray with the drawing
  // leaving it — deliberately not a second `save` glyph beside SAVE.
  export: <><path d="M4 14v4.5A1.5 1.5 0 0 0 5.5 20h13a1.5 1.5 0 0 0 1.5-1.5V14" fill="#eef3f7" stroke="#4a6e91" /><path d="M12 14V3.5" fill="none" stroke="#d9822b" strokeWidth="1.8" /><path d="M7.5 8 12 3.5 16.5 8" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  undo: <><path d="M4 12h11a5 5 0 0 1 0 10h-4" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9 7l-5 5 5 5" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  redo: <><path d="M20 12H9a5 5 0 0 0 0 10h4" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M15 7l5 5-5 5" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  fit: <><path d="M4 9V5h4M20 9V5h-4M4 15v4h4M20 15v4h-4" fill="none" stroke="#2f8f9d" strokeWidth="1.7" /><rect x="8.5" y="8.5" width="7" height="7" rx=".6" fill="#e8dcc8" stroke="#d9822b" /></>,
  zoomIn: <><circle cx="11" cy="11" r="6" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 20l-4.4-4.4" fill="none" stroke="#7a4a24" strokeWidth="2.2" /><path d="M11 8.5v5M8.5 11h5" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  zoomOut: <><circle cx="11" cy="11" r="6" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 20l-4.4-4.4" fill="none" stroke="#7a4a24" strokeWidth="2.2" /><path d="M8.5 11h5" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  zoomWindow: <><rect x="4" y="4" width="10" height="8" rx=".8" fill="#e8dcc8" stroke="#7a4a24" /><circle cx="15" cy="15" r="4.5" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M20 20l-3-3" fill="none" stroke="#7a4a24" strokeWidth="2" /></>,
  // Previous view: the zoom family's lens with a left chevron inside it — the
  // same lens stroke as `zoomIn`/`zoomOut`, so the three read as one set and the
  // mark says "one view back" without borrowing the edit `undo` glyph.
  zoomPrevious: <><circle cx="11" cy="11" r="6" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 20l-4.4-4.4" fill="none" stroke="#7a4a24" strokeWidth="2.2" /><path d="M13.3 8.6 10.9 11l2.4 2.4" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  pan: <><path d="M12 3v18M3 12h18" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  orbit: <><circle cx="12" cy="12" r="8" fill="#d6ecf8" stroke="#3f6fa8" /><ellipse cx="12" cy="12" rx="8" ry="3.4" fill="none" stroke="#d9822b" /><path d="M12 4v16" fill="none" stroke="#6b5ba6" /></>,
  // The generic view cube and the isometric standard view share the axonometric
  // motif; the isometric glyph keeps the three visible faces distinct so the
  // standard view still reads as volume rather than a face-on plane.
  view: <><path d="M12 3 20 7.5v9L12 21 4 16.5v-9z" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M12 12 20 7.5M12 12v9M12 12 4 7.5" fill="none" stroke="#7f9ab3" /></>,
  // Standard-view family: one motif — the view plane with a sight line entering
  // it from the side the camera looks from. The seven glyphs differ only in
  // direction, so the direction has to carry the whole silhouette at the
  // ribbon's 16px small icon size. Blue shafts and orange chevrons keep the
  // opening readable at 16px; front/back use the 45-degree corners.
  viewTop: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M12 1.2v4.6" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M10.8 3.7 12 5.8 13.2 3.7" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewBottom: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M12 22.8v-4.6" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M10.8 20.3 12 18.2 13.2 20.3" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewFront: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M1.4 22.6 6.3 17.7" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M3.7 18.2 6.3 17.7 5.9 20.3" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewBack: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M22.6 1.4 17.7 6.3" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M20.3 5.8 17.7 6.3 18.1 3.7" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewLeft: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M1.2 12h4.6" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M3.7 10.8 5.8 12 3.7 13.2" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewRight: <><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M22.8 12h-4.6" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M20.3 10.8 18.2 12 20.3 13.2" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  viewIsometric: <><path d="M12 3 20 7.5v9L12 21 4 16.5v-9z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M12 12 20 7.5M12 12v9M12 12 4 7.5" fill="none" stroke="#3f6fa8" /></>,
  grid: <><rect x="4" y="4" width="16" height="16" rx="1" fill="#eef3f7" stroke="#3f6fa8" /><path d="M4 9.3h16M4 14.6h16M9.3 4v16M14.6 4v16" fill="none" stroke="#7f9ab3" /></>,
  axes: <><path d="M6 18V6" fill="none" stroke="#3e7c5a" strokeWidth="1.7" /><path d="M6 18h12" fill="none" stroke="#a2443a" strokeWidth="1.7" /><path d="M6 6l-2.2 2.2M6 6l2.2 2.2" fill="none" stroke="#3e7c5a" strokeWidth="1.6" /><path d="M18 18l-2.2-2.2M18 18l-2.2 2.2" fill="none" stroke="#a2443a" strokeWidth="1.6" /></>,
  snap: <><path d="M12 3v6M12 15v6M3 12h6M15 12h6" fill="none" stroke="#2f8f9d" strokeWidth="1.7" /><rect x="9" y="9" width="6" height="6" rx=".6" fill="#f2c94c" stroke="#8a6208" /></>,
  line: <><circle cx="5" cy="19" r="2" fill="#fff8dd" stroke="#8a6208" /><circle cx="19" cy="5" r="2" fill="#fff8dd" stroke="#8a6208" /><path d="M6.6 17.4 17.4 6.6" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /></>,
  // Construction captures (XLINE / RAY) keep `line`'s diagonal: xline marks
  // both captured ends with perpendicular ticks, ray keeps one origin dot and
  // replaces the far dot with a direction chevron.
  xline: <><path d="M4.4 19.6 19.6 4.4" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M2.4 17.6 6.4 21.6M17.6 2.4 21.6 6.4" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  ray: <><circle cx="5" cy="19" r="2" fill="#f2c94c" stroke="#8a6208" /><path d="M6.8 17.2 20.6 3.4" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20.6 3.4 15.9 4.3M20.6 3.4 19.7 8.1" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  circle: <><circle cx="12" cy="12" r="8" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><circle cx="12" cy="12" r="1.4" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  arc: <><path d="M4 18A14 14 0 0 1 20 18" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><circle cx="4" cy="18" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="20" cy="18" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  move: <><path d="M12 3v18M3 12h18" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Push/Pull: a face lifted off its body, with an outward arrow. Distinct from
  // `move` (four-way translation) and `offset` (parallel curve), because this
  // tool changes the body's volume.
  pushPull: <><path d="M4 10v7l8 4 8-4v-7" fill="#c9d8e6" stroke="#3f5f7e" /><path d="M4 10 12 6l8 4-8 4z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M12 6V1.5" fill="none" stroke="#d9822b" strokeWidth="1.8" /><path d="M9 4l3-2.5L15 4" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  copy: <><rect x="8" y="8" width="12" height="12" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 16V4h12" fill="none" stroke="#7a4a24" /></>,
  trim: <><circle cx="6" cy="7" r="2.2" fill="#f2c08b" stroke="#9a5b2e" /><circle cx="6" cy="17" r="2.2" fill="#f2c08b" stroke="#9a5b2e" /><path d="M8 8.4 20 18M8 15.6 20 6" fill="none" stroke="#4f6e8a" strokeWidth="1.8" /></>,
  extend: <><path d="M4 12h9" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M10.5 9 13.5 12l-3 3" fill="none" stroke="#d9822b" strokeWidth="1.8" /><path d="M20 5v14" fill="none" stroke="#3e7c5a" strokeWidth="1.8" /></>,
  rotate: <><path d="M20 12a8 8 0 1 1-2.4-5.7" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 4v4h-4" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  scale: <><path d="M4 20V9h11" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M15 4h5v5" fill="none" stroke="#2f8f9d" strokeWidth="1.8" /><path d="M4.5 19.5 20 4" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  mirror: <><path d="M12 3v18" fill="none" stroke="#6b5ba6" strokeDasharray="3 3" /><path d="M9 6 4 12l5 6z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M15 6l5 6-5 6z" fill="#cfe6ea" stroke="#2f8f9d" /></>,
  offset: <><path d="M4 17a13 13 0 0 1 16 0" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M8 17a9 9 0 0 1 8 0" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  chamfer: <><path d="M4 20V10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M10 4h10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M4 10 10 4" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  fillet: <><path d="M4 20V10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M10 4h10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M4 10a6 6 0 0 1 6-6" fill="none" stroke="#2f8f9d" strokeWidth="1.8" /></>,
  arrayrect: <><rect x="3.5" y="3.5" width="6" height="6" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="14.5" y="3.5" width="6" height="6" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="3.5" y="14.5" width="6" height="6" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="14.5" y="14.5" width="6" height="6" rx="1" fill="#d6ecf8" stroke="#3e78b2" /></>,
  arraypolar: <><circle cx="12" cy="12" r="2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="12" cy="3.5" r="1.6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.2" /><circle cx="19.4" cy="16" r="1.6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.2" /><circle cx="4.6" cy="16" r="1.6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.2" /><path d="M12 5.1V10M18 15.2l-4.4-1.7M6 15.2l4.4-1.7" fill="none" stroke="#7f9ab3" strokeWidth="1.4" /></>,
  align: <><circle cx="4.5" cy="18" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="10.5" cy="18" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="13.5" cy="6" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="19.5" cy="6" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><path d="M4.5 18 13.5 6" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M10.5 18 19.5 6" fill="none" stroke="#2f8f9d" strokeWidth="1.7" /></>,
  stretch: <><rect x="3.5" y="8" width="6" height="8" rx=".8" fill="#d6ecf8" stroke="#3e78b2" /><rect x="14.5" y="8" width="6" height="8" rx=".8" fill="#f4efe4" stroke="#7a4a24" strokeDasharray="2 2" /><path d="M10 12h4M12.5 10l2 2-2 2" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  erase: <><path d="M9 20.5H6.9l-3.3-3.3a1.8 1.8 0 0 1 0-2.5l8.9-8.9a1.8 1.8 0 0 1 2.5 0l3.3 3.3a1.8 1.8 0 0 1 0 2.5L11.5 20.5z" fill="#f3c6c0" stroke="#a2443a" /><path d="M7.2 13.8 12.2 18.8" fill="none" stroke="#7d2f27" strokeWidth="1.5" /><path d="M4 20.5h16" fill="none" stroke="#4a6e91" strokeWidth="1.7" /></>,
  explode: <><circle cx="12" cy="12" r="2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><path d="M12 6.5V3M12 21v-3.5M6.5 12H3M21 12h-3.5M8.1 8.1 5.6 5.6M18.4 18.4l-2.5-2.5M15.9 8.1l2.5-2.5M8.1 15.9l-2.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Match properties: a paint brush — the command "paints" one object's display
  // properties onto the others. The closed outline keeps the whole brush as one
  // object (a separate head read as a lollipop at 16px), and the filled bristle
  // face is the paint the brush carries, which keeps a solid wide foot at the
  // ribbon's 16px small size. The flare separates it from `pencil` and `erase`.
  matchprop: <><path d="M17.2 3.5 20.5 6.8 13.8 13.5 10.1 20.5 3.5 13.9 10.5 10.2z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M5.5 11.8 3.5 13.9 10.1 20.5 12.2 18.5z" fill="#f2c94c" stroke="#a67c1a" strokeWidth="1.2" /></>,
  distance: <><path d="M4 8v8M20 8v8" fill="none" stroke="#3f6fa8" /><path d="M4 12h16" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M7 9 4 12l3 3M17 9l3 3-3 3" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  // Linear dimension: two vertical extension lines, a horizontal dimension line
  // between them and outward arrowheads. The aligned variant is the same shape
  // rotated 45 degrees, so the pair reads as one dimension family in two
  // orientations.
  dimlinear: <><path d="M5 5v14M19 5v14" fill="none" stroke="#3f6fa8" /><path d="M5 12h14" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  dimaligned: <><g transform="rotate(-45 12 12)"><path d="M5 5v14M19 5v14" fill="none" stroke="#3f6fa8" /><path d="M5 12h14" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.6" /></g></>,
  // Radial dimension family: the arc/circle target drawn with the linear pair's
  // dimension vocabulary (a dimension line plus outward arrowheads), so the whole
  // dimension set reads as one. Radius = a leader from the centre to the arc with
  // one arrowhead; diameter = a through-centre dimension line with an arrowhead at
  // each end. The centre mark is plain geometry, not a dimension.
  dimradius: <><circle cx="12" cy="12" r="7" fill="#eef6fb" stroke="#3e78b2" /><path d="M12 12 17 7" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M16.4 9.6 17 7 14.4 7.6z" fill="#d9822b" stroke="#8f4f1a" strokeWidth="1.2" /></>,
  dimdiameter: <><circle cx="12" cy="12" r="7" fill="#eef6fb" stroke="#3e78b2" /><path d="M5 12h14" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  dimcenter: <><circle cx="12" cy="12" r="7" fill="#eef6fb" stroke="#3e78b2" /><path d="M12 8.5v7M8.5 12h7" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  // Angular dimension (two-line form): two diverging rays, with the dimension
  // family's arrowheads on the arc the pick selects. Both rays run past the arc
  // and there is no vertex dot and no third ray.
  dimangular: <><path d="M5 19h15" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M5 19 13 5.1" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M17 19A12 12 0 0 0 11 8.6" fill="none" stroke="#d9822b" strokeWidth="1.6" /><path d="M15.8 17.6 17 19l1.2-1.4" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M11.6 10.3 11 8.6 12.8 8.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /></>,
  // Ordinate dimension: the feature point with a leader leaving it at 45 degrees,
  // a horizontal landing line and the short end tick that anchors the value.
  dimordinate: <><circle cx="5.2" cy="18.2" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><path d="M6.6 16.9 12.9 10.6 19.5 10.6" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M19.5 8.2v4.8" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Baseline dimension: one tall shared extension line and two dimension rows
  // at different lengths, each with the family's arrowhead pointing back into
  // that shared line.
  dimbaseline: <><path d="M4 4.5v15" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M4 9h11M4 16h15" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M7 6.7 4 9l3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M7 13.7 4 16l3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /></>,
  // Continue dimension: one row cut into chained segments by three shared
  // extension lines (the joint line runs past the two outer ends), with an
  // outward arrowhead at each outer end.
  dimcontinue: <><path d="M4 7v10M11 4.5v15M20 7v10" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M4 12h16" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M7 9.7 4 12l3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M17 9.7 20 12l-3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /></>,
  // Rotated linear dimension: the linear pair's vocabulary at 30 degrees plus a
  // small rotation arc under the left extension line.
  dimrotated: <><g transform="rotate(30 12 12)"><path d="M5 5v14M19 5v14" fill="none" stroke="#3f6fa8" /><path d="M5 12h14" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.6" /></g><path d="M3.4 20.1a7.4 7.4 0 0 1 2-4.2" fill="none" stroke="#6b5ba6" strokeWidth="1.7" /></>,
  // Space dimensions: two stacked rows sharing their extension lines, with a
  // vertical double-headed arrow between them for the equal gap.
  dimspace: <><path d="M4 4.5v15M16 4.5v15" fill="none" stroke="#3f6fa8" /><path d="M4 7h12M4 17h12" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M20 8v8" fill="none" stroke="#3e7c5a" strokeWidth="1.7" /><path d="M18.4 9.6 20 8l1.6 1.6M18.4 14.4 20 16l1.6-1.6" fill="none" stroke="#3e7c5a" strokeWidth="1.5" /></>,
  polyline: <><path d="M4 18 9 8l5 6 6-10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><circle cx="4" cy="18" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="9" cy="8" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="20" cy="4" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  rectang: <><rect x="4" y="6" width="16" height="12" rx=".6" fill="#f4efe4" stroke="#3f6fa8" /><circle cx="4" cy="6" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="20" cy="18" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  ellipse: <><ellipse cx="12" cy="12" rx="9" ry="5.2" fill="#d6ecf8" stroke="#3f6fa8" /><circle cx="12" cy="12" r="1.3" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="3" cy="12" r="1.5" fill="#d9822b" stroke="#8f4f1a" strokeWidth="1.2" /><circle cx="21" cy="12" r="1.5" fill="#d9822b" stroke="#8f4f1a" strokeWidth="1.2" /></>,
  polygon: <><path d="M12 3.5 19.5 9l-2.9 8.8H7.4L4.5 9z" fill="#e8dcc8" stroke="#3f6fa8" /><circle cx="12" cy="12" r="1.3" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="12" cy="3.5" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  // Hatch: a rounded closed boundary holding three parallel diagonal fill
  // strokes; no dimension line, tick or arrowhead.
  hatch: <><rect x="4" y="4" width="16" height="16" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><path d="M4 10 10 4" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M4 18 18 4" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M10 20 20 10" fill="none" stroke="#d9822b" strokeWidth="1.5" /></>,
  // Single-line text: a capital A standing on a baseline; the baseline says
  // "text on a line" rather than a generic letterform.
  text: <><path d="M8 14.5 12 4.5l4 10" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9.6 11h4.8" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M4 19.5h16" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  // Font manager: a capital A and a lowercase a on one baseline — the picture
  // of a typeface, not of a piece of text.
  font: <><path d="M3 18 6.6 7h1.2L11.4 18" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M4.7 14h4.8" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><circle cx="17.2" cy="14.8" r="2.6" fill="#f2c94c" stroke="#8a6208" /><path d="M19.8 12.2V18" fill="none" stroke="#8a6208" /><path d="M2 20.5h20" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Multiline text: the same capital A over two baselines, the second shorter.
  mtext: <><path d="M8 12.5 12 3.5l4 8.5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9.6 9h4.8" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M4 16h16M4 20h10" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  // Multileader: an arrowhead at the measured feature, a straight leader
  // running up to its landing and two text lines waiting above that landing.
  mleader: <><path d="M7.9 18.7 4.4 19.6 5.3 16.1z" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><path d="M4.4 19.6 12.6 11.4h7.4" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><g stroke="#6b5ba6" strokeWidth="1.6"><path d="M13.8 7.6h5.6M13.8 4.4h3.4" /></g></>,
  point: <><circle cx="12" cy="12" r="2.2" fill="#f2c94c" stroke="#8a6208" /><path d="M12 4v4M12 16v4M4 12h4M16 12h4" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /></>,
  spline: <><path d="M3 16c3-7 6 7 9 0s6-7 9 0" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><circle cx="3" cy="16" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="12" cy="16" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="21" cy="16" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  angle: <><path d="M4 19h16" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M4 19 16 5" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M12 19a8 8 0 0 0-2-5.3" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  area: <><path d="M5 6h14l-2 12H7z" fill="#e4f0e2" stroke="#3e7c5a" strokeWidth="1.7" strokeDasharray="3 2" /></>,
  layers: <><path d="M12 4 3 9l9 5 9-5z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 13.5 12 18l8-4.5" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M4 9.5 12 14l8-4.5" fill="none" stroke="#2f8f9d" strokeWidth="1.4" /></>,
  // BIM components: a storeyed building outline with a door, not a stack of
  // sheets (that is `layers`) and not a parameter list (that is `properties`).
  bim: <><path d="M5 20V6l7-3 7 3v14" fill="#eef3f7" stroke="#3f6fa8" /><path d="M5 10h14M5 15h14" fill="none" stroke="#7f9ab3" /><path d="M10 20v-5h4v5" fill="#f2c94c" stroke="#8a6208" /></>,
  // A funnel: the property-filter disclosure, three tapering rules.
  filter: <><path d="M4 6h16" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M7 12h10" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M10 18h4" fill="none" stroke="#8a9bab" strokeWidth="1.7" /></>,
  properties: <><path d="M4 7h8M4 12h13M4 17h6" fill="none" stroke="#3f6fa8" /><circle cx="17" cy="7" r="1.9" fill="#f2c94c" stroke="#8a6208" /><circle cx="15" cy="17" r="1.9" fill="#f2c94c" stroke="#8a6208" /></>,
  // The idle pointer: an outlined arrow, the one glyph a Select state needs.
  select: <><path d="M6 3.5 18.5 12 12 13.6 9 20z" fill="#e8dcc8" stroke="#3f6fa8" /><path d="M12 13.6 17 19" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /></>,
  selectAll: <><path d="M4 4h6M14 4h6M4 20h6M14 20h6M4 4v6M4 14v6M20 4v6M20 14v6" fill="none" stroke="#3f6fa8" /><path d="M9 12.5l2.4 2.4L16 10" fill="none" stroke="#3e8e5a" strokeWidth="1.8" /></>,
  clearSelection: <><circle cx="12" cy="12" r="8" fill="none" stroke="#3f6fa8" strokeDasharray="3 2" /><path d="M9 9l6 6M15 9l-6 6" fill="none" stroke="#a2443a" strokeWidth="1.8" /></>,
  diagnostics: <><path d="M3 12h3.5" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M6.5 12l2-5.5L12 18l2-7 1.5 1H21" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Audit: a document checked against validity rules; the page silhouette keeps
  // it in the file family while the check distinguishes it from diagnostics.
  audit: <><path d="M5 3h9l5 5v13H5z" fill="#eef3f7" stroke="#4a6e91" /><path d="M14 3v5h5" fill="none" stroke="#3f6fa8" /><path d="M8.5 14.5l2 2 4-4" fill="none" stroke="#3e8e5a" strokeWidth="1.8" /></>,
  // Recover: the same document with a restoring arrow — a report that reads
  // what can still be salvaged, never the correction itself.
  recover: <><path d="M5 3h9l5 5v13H5z" fill="#f4efe4" stroke="#7a4a24" /><path d="M14 3v5h5" fill="none" stroke="#3f6fa8" /><path d="M9 17a3 3 0 1 1 2.6-4.5" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M9 12.8v2.4h2.4" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Drawing status: a report sheet with a waveform, distinct from the live
  // diagnostics trace and from the checked audit page.
  report: <><rect x="5" y="4" width="14" height="16" rx="1" fill="#eef3f7" stroke="#4a6e91" /><path d="M8 3h5v2H8z" fill="#d9a441" stroke="#7a5a1e" strokeWidth="1.2" /><path d="M8 12h2.5l1.2-3 2 6 1.1-2H16" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /></>,
  // Plugins: a plug, the conventional "this extends the application" mark.
  plugins: <><path d="M9 3v5M15 3v5" fill="none" stroke="#4a6e91" /><path d="M6.5 8h11v3.5a5.5 5.5 0 0 1-11 0z" fill="#d6ecf8" stroke="#2f6f96" /><path d="M12 17v4" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Action recorder: the conventional record disc, distinct from the gear.
  record: <><circle cx="12" cy="12" r="8.5" fill="#eef3f7" stroke="#3f6fa8" /><circle cx="12" cy="12" r="3.5" fill="#a2443a" stroke="#7d2f27" strokeWidth="1.2" /></>,
  // SQL console: a database cylinder, not a properties-list glyph.
  sql: <><ellipse cx="12" cy="6" rx="7" ry="3" fill="#eef3f7" stroke="#3f6fa8" /><path d="M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6" fill="none" stroke="#3f6fa8" /><path d="M5 12c0 1.7 3.1 3 7 3s7-1.3 7-3" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  // Application-domain switch: two arrows exchanging positions.
  swap: <><path d="M4 8h13l-3-3" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 16H7l3 3" fill="none" stroke="#4c9f70" strokeWidth="1.8" /></>,
  // File information: a circled "i" for document details.
  info: <><circle cx="12" cy="12" r="8.5" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M12 11v6M12 7.6h.01" fill="none" stroke="#d9822b" strokeWidth="1.9" /></>,
  // Bulleted list: the read-only LIST report.
  list: <><path d="M8.5 6.5h11M8.5 12h11M8.5 17.5h11" fill="none" stroke="#3f6fa8" /><circle cx="4.5" cy="6.5" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="4.5" cy="12" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><circle cx="4.5" cy="17.5" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  // Draw order: two sheets with the front one marked, plus the raise arrow.
  draworder: <><rect x="3.5" y="11" width="9" height="7" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="11" y="8" width="9" height="7" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><path d="M12 5.5V2M9.5 4.5 12 2l2.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Selection count: the hash/tally mark.
  count: <><path d="M6 3.5v17M18 3.5v17" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M3.5 9h17M3.5 15h17" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Mass properties: the solid cube with a measurement bracket.
  massprop: <><path d="M12 3 20 7.5v9L12 21 4 16.5v-9z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M12 12 20 7.5M12 12v9M12 12 4 7.5" fill="none" stroke="#7f9ab3" /><path d="M2.5 19v-3M2.5 19H5M21.5 5V8M21.5 5H19" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  // Group: one outlined object inside a dashed selection box.
  group: <><rect x="3.5" y="6" width="10" height="8" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="10.5" y="10" width="10" height="8" rx="1" fill="#f4f1ea" stroke="#d9822b" strokeDasharray="2 2" /></>,
  // Table: a ruled grid, the annotation table's own shape.
  table: <><rect x="3.5" y="5" width="17" height="14" rx="1" fill="#f4f1ea" stroke="#3f5f7e" /><path d="M3.5 10h17M9.5 5v14M15 5v14" fill="none" stroke="#7f9ab3" /></>,
  // Clipboard cut/paste: scissors and a pasted sheet.
  cut: <><circle cx="6" cy="6" r="2" fill="#f2c08b" stroke="#9a5b2e" /><circle cx="6" cy="18" r="2" fill="#f2c08b" stroke="#9a5b2e" /><path d="M8 7.5 20 18M8 16.5 20 6" fill="none" stroke="#4f6e8a" strokeWidth="1.8" /></>,
  paste: <><rect x="6" y="5" width="12" height="16" rx="1.5" fill="#f4f1ea" stroke="#7a4a24" /><path d="M9.5 5V3.5h5V5" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M12 9v6M9.5 12.5 12 15l2.5-2.5" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /></>,
  reference: <><path d="M10 13a5 5 0 0 0 7.1 0l2-2a5 5 0 0 0-7.1-7.1l-1.1 1.1" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M14 11a5 5 0 0 0-7.1 0l-2 2A5 5 0 0 0 12 20.1l1.1-1.1" fill="none" stroke="#4c9f70" strokeWidth="1.7" /></>,
  settings: <><circle cx="12" cy="12" r="3" fill="#f2c94c" stroke="#8a6208" /><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6l1.4 1.4M17 17l1.4 1.4M18.4 5.6 17 7M7 17l-1.4 1.4" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /></>,
  search: <><circle cx="11" cy="11" r="6" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 20l-4.4-4.4" fill="none" stroke="#7a4a24" strokeWidth="2.2" /></>,
  close: <><path d="M6 6l12 12" fill="none" stroke="#a2443a" strokeWidth="1.9" /><path d="M18 6 6 18" fill="none" stroke="#d9822b" strokeWidth="1.9" /></>,
  plus: <><path d="M5 12h14" fill="none" stroke="#4c9f70" strokeWidth="1.9" /><path d="M12 5v14" fill="none" stroke="#3e8e5a" strokeWidth="1.9" /></>,
  minus: <><path d="M5 12h7" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M12 12h7" fill="none" stroke="#7f9ab3" strokeWidth="1.9" /></>,
  chevronDown: <><path d="M6 9.5l6 6" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M12 15.5l6-6" fill="none" stroke="#2f8f9d" strokeWidth="1.9" /></>,
  chevronUp: <><path d="M6 14.5l6-6" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M12 8.5l6 6" fill="none" stroke="#2f8f9d" strokeWidth="1.9" /></>,
  chevronRight: <><path d="M9.5 5l7 7" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M16.5 12l-7 7" fill="none" stroke="#2f8f9d" strokeWidth="1.9" /></>,
  chevronLeft: <><path d="M14.5 5l-7 7" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M7.5 12l7 7" fill="none" stroke="#2f8f9d" strokeWidth="1.9" /></>,
  launcher: <><path d="M6 6h13v13H6z" fill="none" stroke="#8a9bab" opacity=".35" /><path d="M14 14h5v5" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M19 14 9 4" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  cleanScreen: <><path d="M9 4H4v5M15 4h5v5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M9 20H4v-5M15 20h5v-5" fill="none" stroke="#2f8f9d" strokeWidth="1.8" /></>,
  terminal: <><rect x="3.5" y="5" width="17" height="14" rx="1" fill="#eef3f7" stroke="#4a6e91" /><path d="M7 10l3 2-3 2" fill="none" stroke="#3f6fa8" strokeWidth="1.7" /><path d="M12.5 14h4" fill="none" stroke="#4c9f70" strokeWidth="1.7" /></>,
  palette: <><rect x="4" y="5" width="16" height="14" rx="1" fill="#eef3f7" stroke="#4a6e91" /><path d="M10 5v14" fill="none" stroke="#3f6fa8" /></>,
  // Clipboard: the body plus the clip prongs, the conventional mark for the
  // contextual Modify tab.
  clipboard: <><rect x="6" y="5" width="12" height="16" rx="1.5" fill="#f4f1ea" stroke="#7a4a24" /><path d="M9.5 5V3.5h5V5" fill="none" stroke="#d9822b" strokeWidth="1.7" /><path d="M9 9.5h6M9 13h6M9 16.5h4" fill="none" stroke="#3f6fa8" strokeWidth="1.5" /></>,
  language: <><circle cx="12" cy="12" r="8" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M4 12h16M12 4a12 12 0 0 1 0 16 12 12 0 0 1 0-16z" fill="none" stroke="#2f8f9d" /></>,
  // Theme switch: a sun and a moon on the same 24px grid, one ray/disc stroke
  // weight so the toggle does not jump in optical size when it changes target.
  sun: <><circle cx="12" cy="12" r="4" fill="#f2c94c" stroke="#b8860b" /><path d="M12 2.6v2.4M12 19v2.4M2.6 12H5M19 12h2.4M5.3 5.3l1.7 1.7M17 17l1.7 1.7M18.7 5.3 17 7M7 17l-1.7 1.7" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  moon: <><path d="M20.4 14.7A8.6 8.6 0 0 1 9.3 3.6a8.6 8.6 0 1 0 11.1 11.1z" fill="#d6e4f0" stroke="#3f6fa8" strokeWidth="1.6" /></>,
  // ViewCube Home: the conventional house outline, distinct from `view`.
  home: <><path d="M4 11 12 4l8 7" fill="none" stroke="#c9704f" strokeWidth="1.8" /><path d="M6 10v10h12V10" fill="#e8dcc8" stroke="#3f6fa8" /><path d="M10 20v-5h4v5" fill="#f2c94c" stroke="#8a6208" /></>,
  // Plot / print: a page feeding through a body with the output tray below.
  printer: <><path d="M7 8V4h10v4" fill="#fff8dd" stroke="#7a4a24" /><rect x="4" y="8" width="16" height="8" rx="1" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M7 16h10v4H7z" fill="#fff8dd" stroke="#7a4a24" /></>,
  // Current-view capture: a framed picture with a light and a horizon line.
  image: <><rect x="3" y="5" width="18" height="14" rx="2" fill="#eef3f7" stroke="#3f6fa8" /><circle cx="8.5" cy="10" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /><path d="M21 16l-5-5-8 8" fill="none" stroke="#4c9f70" strokeWidth="1.7" /></>,
  more: <><circle cx="6" cy="12" r="1.6" fill="#3f6fa8" stroke="#2f5f8a" strokeWidth="1.2" /><circle cx="12" cy="12" r="1.6" fill="#d9822b" stroke="#8f4f1a" strokeWidth="1.2" /><circle cx="18" cy="12" r="1.6" fill="#3f6fa8" stroke="#2f5f8a" strokeWidth="1.2" /></>,
  // The mobile menu toggle: three rules; drawn rather than typed so it keeps the
  // stroke language of every glyph.
  menu: <><path d="M4 7h16" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /><path d="M4 12h16" fill="none" stroke="#2f8f9d" strokeWidth="1.9" /><path d="M4 17h16" fill="none" stroke="#3f6fa8" strokeWidth="1.9" /></>,
  start: <><path d="M4 11 12 4l8 7" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M6 10v10h12V10" fill="#e8dcc8" stroke="#7a4a24" /></>,
  drawing: <><rect x="4" y="5" width="16" height="14" rx="1" fill="#eef3f7" stroke="#3f6fa8" /><path d="M4 16l4-4 3 3 3-4 6 6" fill="none" stroke="#4c9f70" strokeWidth="1.7" /></>,
  // Pushpin (start page Pinned column): a head over a shaft.
  pin: <><path d="M9 3h6l-1 5 3 3v2H7v-2l3-3z" fill="#f2c94c" stroke="#8a6208" /><path d="M12 13v8" fill="none" stroke="#4a6e91" strokeWidth="1.8" /></>,
  // Dock (Task Pane title bar): a window outline with its docked right column.
  dock: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><path d="M14.5 4.5v15" fill="none" stroke="#3f6fa8" /><path d="M17.2 9.5v5" fill="none" stroke="#d9822b" strokeWidth="1.7" /></>,
  alert: <><path d="M12 4 21 20H3z" fill="#f2c94c" stroke="#a2443a" strokeWidth="1.7" /><path d="M12 10v5M12 17.6h.01" fill="none" stroke="#a2443a" strokeWidth="1.9" /></>,
  spinner: <><path d="M12 4a8 8 0 0 1 8 8" fill="none" stroke="#3f6fa8" strokeWidth="2" /><path d="M20 12a8 8 0 0 1-16 0" fill="none" stroke="#d9822b" strokeWidth="2" /></>,
  // Quick View refresh: the conventional circular arrow.
  refresh: <><path d="M20 11a8 8 0 1 0-2.3 6.3" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M20 4v7h-7" fill="none" stroke="#d9822b" strokeWidth="1.8" /></>,
  check: <><path d="M5 13l4.5 4.5" fill="none" stroke="#3e8e5a" strokeWidth="2" /><path d="M9.5 17.5L19 7" fill="none" stroke="#2f6f4a" strokeWidth="2" /></>,
  dot: <><circle cx="12" cy="12" r="2.5" fill="#3f6fa8" stroke="#2f5f8a" strokeWidth="1.2" /></>,
  // Layer visibility (Layers palette): an eye for "on", and the same eye dimmed
  // behind a slash for "off". Both keep the identical outline, so toggling a row
  // never changes the glyph's size or shifts the name next to it.
  eye: <><path d="M2.6 12S6 6.2 12 6.2 21.4 12 21.4 12 18 17.8 12 17.8 2.6 12 2.6 12z" fill="#fff8dd" stroke="#3f6fa8" /><circle cx="12" cy="12" r="2.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1.2" /></>,
  eyeOff: <><path d="M2.6 12S6 6.2 12 6.2 21.4 12 21.4 12 18 17.8 12 17.8 2.6 12 2.6 12z" fill="#eef3f7" stroke="#8a9bab" opacity=".5" /><path d="M4.2 4.2 19.8 19.8" fill="none" stroke="#a2443a" strokeWidth="1.8" /></>,
  // Layer status table (Layers palette): a lightbulb for the On column, a
  // snowflake/sun for Freeze, a padlock for Lock.
  lightbulb: <><path d="M9 17.5h6" fill="none" stroke="#4a6e91" strokeWidth="1.6" /><path d="M10 20.5h4" fill="none" stroke="#4a6e91" strokeWidth="1.6" /><path d="M12 3.5a5.8 5.8 0 0 0-3.4 10.5c.6.5 1 1.2 1 2v.5h4.8V16c0-.8.4-1.5 1-2A5.8 5.8 0 0 0 12 3.5z" fill="#f2c94c" stroke="#8a6208" /></>,
  lightbulbOff: <><path d="M9 17.5h6" fill="none" stroke="#4a6e91" strokeWidth="1.6" /><path d="M10 20.5h4" fill="none" stroke="#4a6e91" strokeWidth="1.6" /><path d="M12 3.5a5.8 5.8 0 0 0-3.4 10.5c.6.5 1 1.2 1 2v.5h4.8V16c0-.8.4-1.5 1-2A5.8 5.8 0 0 0 12 3.5z" fill="#f2c94c" stroke="#8a6208" opacity=".45" /><path d="M4.2 4.2 19.8 19.8" fill="none" stroke="#a2443a" strokeWidth="1.8" /></>,
  snowflake: <><path d="M12 2.5v19M3.8 7.2l16.4 9.6M20.2 7.2 3.8 16.8" fill="none" stroke="#3f8fbf" strokeWidth="1.6" /><path d="M9.5 4.2 12 6.5l2.5-2.3M9.5 19.8 12 17.5l2.5 2.3" fill="none" stroke="#2f8f9d" strokeWidth="1.5" /><path d="M4.4 9.8 7.3 11.3 6 14.4M17 9.8l-2.9 1.5L15.3 14.4" fill="none" stroke="#2f8f9d" strokeWidth="1.5" /></>,
  lock: <><rect x="5" y="10.5" width="14" height="9.5" rx="1.5" fill="#f2c94c" stroke="#8a6208" /><path d="M8.5 10.5V7.5a3.5 3.5 0 0 1 7 0v3" fill="none" stroke="#4a6e91" strokeWidth="1.7" /></>,
  unlock: <><rect x="5" y="10.5" width="14" height="9.5" rx="1.5" fill="#f2c94c" stroke="#8a6208" /><path d="M8.5 10.5V7.5a3.5 3.5 0 0 1 6.7-1.4" fill="none" stroke="#4a6e91" strokeWidth="1.7" /></>,
  // Layer row actions (Layers palette): a sheared pencil with a ferrule band and
  // a trash can with a lid, handle, two tapering walls and two slats.
  pencil: <><path d="M16.5 3.5a2.4 2.4 0 0 1 3.4 0l.6.6a2.4 2.4 0 0 1 0 3.4L7.6 20.3 3 21l.7-4.6z" fill="#f2c08b" stroke="#9a5b2e" /><path d="M14.6 5.4 18.6 9.4" fill="none" stroke="#7a4a24" strokeWidth="1.6" /></>,
  trash: <><path d="M6.5 7l.9 12.2a1.8 1.8 0 0 0 1.8 1.7h5.6a1.8 1.8 0 0 0 1.8-1.7L17.5 7" fill="#f3c6c0" stroke="#a2443a" /><path d="M4 7h16" fill="none" stroke="#a2443a" strokeWidth="1.8" /><path d="M9.5 4.4h5" fill="none" stroke="#a2443a" strokeWidth="1.8" /><path d="M10.2 11v6M13.8 11v6" fill="none" stroke="#7d2f27" strokeWidth="1.6" /></>,
  // AI agent: one large four-point spark plus two small sparks.
  sparkles: <><path d="M11 3.5 12.7 8.3 17.5 10 12.7 11.7 11 16.5 9.3 11.7 4.5 10 9.3 8.3z" fill="#f2c94c" stroke="#8a6208" /><path d="M18.5 14.5 19.3 16.7 21.5 17.5 19.3 18.3 18.5 20.5 17.7 18.3 15.5 17.5 17.7 16.7z" fill="#e5a93d" stroke="#8a6208" strokeWidth="1.2" /><path d="M5.2 15.2 5.8 16.9 7.5 17.5 5.8 18.1 5.2 19.8 4.6 18.1 2.9 17.5 4.6 16.9z" fill="#6b5ba6" stroke="#4a3d7a" strokeWidth="1.2" /></>,

  // BIM ribbon artwork (original, hand-drawn for this build): the same 24x24
  // grid and stroke vocabulary as the shared chrome set above, with each tool
  // family carrying its own tinted fill, darker outline and one accent. Every
  // color is written on the element itself, so it overrides the wrapper's
  // inherited text-color stroke and no-fill default; nothing here loads an
  // external image or traces another product's artwork.

  // Architecture: masonry + openings (beige/blue), circulation (grey-blue),
  // slabs/roof (beige, brown-red), rooms/areas (green, amber) and datum marks.
  bimWall: <><rect x="3" y="6" width="18" height="12" rx="1" fill="#e8dcc8" stroke="#3f6fa8" /><path d="M3 10h18M3 14h18M9 6v4M15 6v4M6 10v4M12 10v4M18 10v4M9 14v4M15 14v4" stroke="#a08c6c" strokeWidth="1.1" /></>,
  bimDoor: <><path d="M4 20V4h6v16" fill="#e6c08c" stroke="#7a4a24" /><path d="M10 4a10 10 0 0 1 10 10" fill="none" stroke="#3f6fa8" strokeDasharray="2 2" /><path d="M3 20h18" stroke="#7a4a24" /><circle cx="8" cy="12" r="1" fill="#3f6fa8" stroke="#3f6fa8" /></>,
  bimWindow: <><rect x="3.5" y="4" width="17" height="14" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><path d="M12 4v14M3.5 11h17" stroke="#3e78b2" /><path d="M4 20.5h16" stroke="#7a4a24" strokeWidth="1.6" /></>,
  bimStair: <><path d="M3 20v-4h5v-4h5V8h5V4h3v16z" fill="#c9d6e3" stroke="#4a6e91" /><path d="M5 18h6M10 14h5M15 10h5" stroke="#eef3f8" strokeWidth="1.1" /></>,
  bimRamp: <><path d="M3 19 21 8v11z" fill="#d7e3ec" stroke="#4a6e91" /><path d="M6 17.2 17.5 10.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /><path d="M14 10 18 9.8l-2 4z" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".6" /></>,
  bimRailing: <><path d="M4 8h16M4 19h16" stroke="#8a5a34" strokeWidth="2" /><path d="M6 8v11M10 8v11M14 8v11M18 8v11" stroke="#3f6fa8" strokeWidth="1.4" /></>,
  bimFloor: <><path d="M12 4 21 9l-9 5-9-5z" fill="#e8dfcc" stroke="#3f6fa8" /><path d="M3 9v4l9 5 9-5V9" fill="#c9bca3" stroke="#3f6fa8" /></>,
  bimCeiling: <><path d="M3 8 12 4l9 4-9 4z" fill="#eef1f4" stroke="#6c8aa6" /><path d="M3 8v2.2l9 4 9-4V8" fill="#d7e0e8" stroke="#6c8aa6" /><path d="M7.5 6 16.5 10M16.5 6 7.5 10" stroke="#a9bccd" strokeWidth="1.1" /></>,
  bimRoof: <><path d="M5.5 12.5v7h13v-7" fill="#efe6da" stroke="#7a3e2b" /><path d="M2.5 13 12 4.5 21.5 13z" fill="#c9704f" stroke="#7a3e2b" /><path d="M7.5 8.5h9M5.5 10.8h13" fill="none" stroke="#e0a080" strokeWidth="1.1" /></>,
  bimOpening: <><rect x="3" y="5" width="18" height="14" rx="1" fill="#e0d3bc" stroke="#3f6fa8" /><rect x="8.5" y="8.5" width="7" height="7" fill="#fbfcfd" stroke="#3f6fa8" strokeDasharray="2 1.5" /></>,
  bimRoom: <><rect x="3.5" y="4.5" width="17" height="15" rx="1" fill="#e4f0e2" stroke="#3e7c5a" /><circle cx="12" cy="12" r="4" fill="#fff4c9" stroke="#b8860b" strokeWidth="1.4" /><path d="M9.7 10.8h4.6M9.7 13.2h4.6" stroke="#8a6508" strokeWidth="1.1" /></>,
  bimArea: <><path d="M3.5 6.5 20.5 5l-1 13.5L4.5 19z" fill="#f7efd2" stroke="#b8860b" strokeDasharray="3 2" /><path d="M6.5 16 13 7.5M10 18 17 9" stroke="#4c9f70" strokeWidth="1.2" /></>,
  bimColorScheme: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="#f4f1ea" stroke="#5b5b66" /><rect x="6" y="6.6" width="4" height="2.8" rx=".6" fill="#e5a93d" stroke="#a67c1a" strokeWidth=".7" /><rect x="6" y="10.6" width="4" height="2.8" rx=".6" fill="#4c9f70" stroke="#2f6f4a" strokeWidth=".7" /><rect x="6" y="14.6" width="4" height="2.8" rx=".6" fill="#4c7fb8" stroke="#2f5f8a" strokeWidth=".7" /><path d="M12.5 8h5.5M12.5 12h4.5M12.5 16h5" stroke="#8a8a95" strokeWidth="1.1" /></>,
  bimLevel: <><path d="M3 17h18" stroke="#6b5ba6" strokeWidth="1.4" strokeDasharray="3 2" /><path d="M12 4v8" stroke="#6b5ba6" /><path d="M7.5 12h9l-4.5 5z" fill="#f2c94c" stroke="#a67c1a" /></>,
  bimGrid: <><path d="M7 5.6V20M17 5.6V20M4 7h16M4 17h16" stroke="#3f6fa8" strokeWidth="1.3" /><circle cx="7" cy="3.8" r="2.1" fill="#dce9f7" stroke="#3f6fa8" strokeWidth="1.1" /><circle cx="17" cy="3.8" r="2.1" fill="#dce9f7" stroke="#3f6fa8" strokeWidth="1.1" /></>,
  bimReferencePlane: <><path d="M4 17 9.5 6h10.5L14.5 17z" fill="#e0f2f2" stroke="#2f8f9d" strokeDasharray="3 2" /><path d="M6.5 15.5 11 7.5" stroke="#7fc4c9" strokeWidth="1.2" /></>,

  // Structure: steel framing (blue-grey), foundations (concrete grey),
  // reinforcement (dark steel + copper ties) and steel connections (gold bolts).
  bimBeam: <><path d="M3 7h18v3h-7v4h7v3H3v-3h7v-4H3z" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M5.5 8.5h13M5.5 15.5h13M12 10v4" stroke="#6c8aa6" strokeWidth="1" /></>,
  bimBrace: <><path d="M14.6 3.6 20.4 9.4 9.4 20.4 3.6 14.6z" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M6.5 16 16 6.5" stroke="#eef2f6" strokeWidth="1.1" /></>,
  bimColumn: <><rect x="8" y="5" width="8" height="14" fill="#afc0d0" stroke="#3f5f7e" /><rect x="5.5" y="2.8" width="13" height="2.2" rx=".4" fill="#8fa3b5" stroke="#3f5f7e" /><rect x="5.5" y="19" width="13" height="2.2" rx=".4" fill="#8fa3b5" stroke="#3f5f7e" /><path d="M12 5v14" stroke="#7a94ad" strokeWidth="1.1" /></>,
  bimTruss: <><path d="M3 19 12 5l9 14z" fill="#e7eef5" stroke="#3f5f7e" /><path d="M7.5 19 12 12l4.5 7M12 5v7" fill="none" stroke="#6c8aa6" strokeWidth="1.2" /><circle cx="12" cy="12" r="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".5" /></>,
  bimIsolatedFoundation: <><path d="M12 10 21 14l-9 4.5L3 14z" fill="#d6d1c7" stroke="#6f6a61" /><path d="M3 14v3l9 4.5 9-4.5v-3" fill="#b3ada2" stroke="#6f6a61" /><path d="M8.5 6h7v6h-7z" fill="#e3ded5" stroke="#6f6a61" /></>,
  bimWallFoundation: <><path d="M3 12h18v6H3z" fill="#b3ada2" stroke="#6f6a61" /><path d="M7 12V6h10v6" fill="#e3ded5" stroke="#6f6a61" /><path d="M7 15h10" stroke="#8a857c" strokeWidth="1.1" /></>,
  bimPileFoundation: <><path d="M4 5h16v4H4z" fill="#d6d1c7" stroke="#6f6a61" /><path d="M7 9v10M12 9v10M17 9v10" stroke="#5a6b7c" strokeWidth="2.4" /><path d="M5 19.5h4M10 19.5h4M15 19.5h4" stroke="#3f4f5e" strokeWidth="1.4" /></>,
  bimRebar: <><path d="M4 18.5 19 5.5" stroke="#3e4348" strokeWidth="3" strokeLinecap="round" /><path d="M7.3 13.2 9.7 16M10.3 10.6 12.7 13.4M13.3 8 15.7 10.8" stroke="#8a9199" strokeWidth="1.1" /><path d="M4 18.5 6.5 20.5" stroke="#3e4348" strokeWidth="2.4" strokeLinecap="round" /></>,
  bimRebarSet: <><path d="M6 5v14M10 5v14M14 5v14M18 5v14" stroke="#3e4348" strokeWidth="2" /><path d="M4.5 8h15M4.5 16h15" stroke="#a65a3a" strokeWidth="1.4" /></>,
  bimCover: <><rect x="4" y="4.5" width="16" height="15" rx="1" fill="#d6d1c7" stroke="#6f6a61" /><rect x="9" y="8.5" width="7" height="7" rx="2.5" fill="none" stroke="#3e4348" strokeWidth="2" /><path d="M4.8 12h3.5M5.8 10.6 4.4 12l1.4 1.4M8.2 10.6 9.6 12l-1.4 1.4" fill="none" stroke="#3f6fa8" strokeWidth="1.1" /></>,
  bimConnection: <><rect x="3" y="9.5" width="11" height="5" fill="#b8c7d6" stroke="#3f5f7e" /><rect x="14" y="4" width="6" height="16" fill="#9fb0c0" stroke="#3f5f7e" /><rect x="11" y="8" width="5" height="8" rx="1" fill="#cfd8e0" stroke="#3e556b" /><circle cx="13.5" cy="10.2" r="1.1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><circle cx="13.5" cy="13.8" r="1.1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /></>,
  bimModifyConnection: <><rect x="4" y="5" width="11" height="10" rx="1" fill="#b8c7d6" stroke="#3f5f7e" /><circle cx="7.5" cy="8.5" r="1.2" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><circle cx="11.5" cy="11.5" r="1.2" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><path d="M13.5 17.5 20 11l1.8 1.8-6.5 6.5-2.6.8z" fill="#e5a93d" stroke="#8a6208" /></>,
  bimStructuralConnection: <><rect x="9" y="3.5" width="6" height="17" fill="#9fb0c0" stroke="#3f5f7e" /><rect x="3" y="10" width="18" height="4" fill="#b8c7d6" stroke="#3f5f7e" /><rect x="8" y="8.5" width="8" height="7" rx="1" fill="#cfd8e0" stroke="#3e556b" /><circle cx="10.2" cy="10.8" r="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><circle cx="13.8" cy="10.8" r="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><circle cx="10.2" cy="13.2" r="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /><circle cx="13.8" cy="13.2" r="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".6" /></>,
  bimPlate: <><path d="M4 9 12 5l8 4-8 4z" fill="#c4d1de" stroke="#3f5f7e" /><path d="M4 9v7l8 4 8-4V9" fill="#9fb0c0" stroke="#3f5f7e" /><circle cx="9.5" cy="9" r="1" fill="#f2f6fa" stroke="#3f5f7e" strokeWidth=".7" /><circle cx="14.5" cy="9" r="1" fill="#f2f6fa" stroke="#3f5f7e" strokeWidth=".7" /></>,
  bimBolts: <><path d="M12 3.5 17 6.3v5.4L12 14.5 7 11.7V6.3z" fill="#d9a441" stroke="#7a5a1e" /><circle cx="12" cy="9" r="2.4" fill="#f2c94c" stroke="#7a5a1e" strokeWidth="1" /><path d="M12 14.5v5.5M8.8 20h6.4" stroke="#5b636b" strokeWidth="1.8" /></>,
  bimWelds: <><rect x="3.5" y="7" width="8" height="10" fill="#9fb0c0" stroke="#3f5f7e" /><rect x="12.5" y="7" width="8" height="10" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M12 6v12" stroke="#d9822b" strokeWidth="2.2" strokeDasharray="2 1.3" /><path d="M9 4.5 7.5 3M15 4.5 16.5 3" stroke="#f2c94c" strokeWidth="1.2" /></>,

  // Precast concrete (warm grey + blue lifting loop, dark rebar, gold pins).
  bimPrecastElement: <><rect x="5" y="6" width="14" height="14" rx="1" fill="#cfcac0" stroke="#6f6a61" /><path d="M5 10.8h14M5 15.4h14" stroke="#a8a297" strokeWidth="1.1" /><path d="M9.5 6V3.8a2.5 2.5 0 0 1 5 0V6" fill="none" stroke="#3f6fa8" strokeWidth="1.4" /></>,
  bimPrecastRebar: <><rect x="5" y="9.5" width="14" height="10.5" rx="1" fill="#cfcac0" stroke="#6f6a61" /><path d="M8 9.5V6.5a4 4 0 0 1 8 0v3" fill="none" stroke="#3e4348" strokeWidth="2" /><path d="M8 14h8" stroke="#3e4348" strokeWidth="2" /><path d="M9.5 12v4M14.5 12v4" stroke="#8a9199" strokeWidth="1" /></>,
  bimPrecastConnection: <><rect x="3" y="7" width="7" height="11" rx="1" fill="#cfcac0" stroke="#6f6a61" /><rect x="14" y="7" width="7" height="11" rx="1" fill="#cfcac0" stroke="#6f6a61" /><path d="M10 12h4" stroke="#3f5f7e" strokeWidth="2.4" /><circle cx="10.5" cy="12" r="1.6" fill="#e5a93d" stroke="#7a5a1e" strokeWidth=".8" /><circle cx="13.5" cy="12" r="1.6" fill="#e5a93d" stroke="#7a5a1e" strokeWidth=".8" /></>,
  bimSegmentation: <><rect x="3.5" y="5" width="17" height="14" rx="1" fill="#cfcac0" stroke="#6f6a61" /><path d="M9 5v14M15 5v14" stroke="#d9822b" strokeWidth="1.6" strokeDasharray="2.6 1.6" /><path d="M5.5 12h1.5M12 12h1.5" stroke="#8a857c" strokeWidth="1" /></>,

  // Systems: air (grey-blue), water (copper), cable/conduit (blue), electrical
  // (yellow flash), light (warm yellow) and system-browser checks (green).
  bimDuct: <><rect x="3" y="8" width="18" height="8" rx="1.5" fill="#c5d2dc" stroke="#4f6e8a" /><path d="M8 8v8M16 8v8" stroke="#7f9ab3" strokeWidth="1.1" /><path d="M10.5 12h4.5M13.5 10.5 15.5 12l-2 1.5" fill="none" stroke="#3f8fbf" strokeWidth="1.2" /></>,
  bimDuctFitting: <><path d="M3 6h9a6 6 0 0 1 6 6v8h-6v-8H3z" fill="#c5d2dc" stroke="#4f6e8a" /><path d="M6 6v6M12 17h6" stroke="#7f9ab3" strokeWidth="1.1" /></>,
  bimMechanicalEquipment: <><rect x="4" y="5" width="16" height="14" rx="1.5" fill="#afc4d6" stroke="#3f607c" /><circle cx="9.5" cy="12" r="3" fill="#e8f3fa" stroke="#3f607c" strokeWidth="1.2" /><path d="M9.5 12c.9-1.8 2-2 3-3M9.5 12l-2 1.6M9.5 12l1-2.6" fill="none" stroke="#5c8fb8" strokeWidth="1.1" /><path d="M14 8.5h4M14 11.5h4M14 14.5h4" stroke="#7f9ab3" strokeWidth="1.1" /></>,
  bimHvacZone: <><path d="M3.5 6.5 20.5 5l-1 13.5L4.5 19z" fill="#d8eef0" stroke="#2f8f9d" /><path d="M7 10c2-1.5 4 1.5 6 0s4 1.5 6 0M7 14c2-1.5 4 1.5 6 0s4 1.5 6 0" fill="none" stroke="#3f8fbf" strokeWidth="1.2" /></>,
  bimPipe: <><rect x="3" y="9.5" width="18" height="5" rx="2.5" fill="#f2c08b" stroke="#9a5b2e" /><path d="M7 9.5v5M17 9.5v5" stroke="#b06a36" strokeWidth="1.2" /><path d="M10 12h4" stroke="#fdf0dc" strokeWidth="1" /></>,
  bimPipeFitting: <><path d="M5 7h4a4 4 0 0 1 4 4v6" fill="none" stroke="#9a5b2e" strokeWidth="5" strokeLinecap="round" strokeLinejoin="round" /><path d="M5 7h4a4 4 0 0 1 4 4v6" fill="none" stroke="#f2c08b" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" /><path d="M7 4.5v5M10.5 15h5" stroke="#8f4f24" strokeWidth="1.3" /></>,
  bimPlumbingFixture: <><path d="M4 9h16v4a6 6 0 0 1-6 6h-4a6 6 0 0 1-6-6z" fill="#f7fafc" stroke="#4f7ea6" /><path d="M9 5.5h6M12 5.5v3.5" fill="none" stroke="#5b7b9a" strokeWidth="1.6" /><path d="M12 9v3" stroke="#5ba8d6" strokeWidth="1.3" /><circle cx="12" cy="15.5" r="1" fill="#a9c4d8" stroke="#a9c4d8" strokeWidth=".6" /></>,
  bimCableTray: <><path d="M3 8.5h18l-1.5 9h-15z" fill="#c9d8e6" stroke="#3f6fa8" /><path d="M6.5 8.5 5.9 17.5M12 8.5v9M17.5 8.5l.6 9" stroke="#7f9ab3" strokeWidth="1.1" /><path d="M4.3 11.1h15.4" stroke="#d9822b" strokeWidth="1.3" /><path d="M4.4 14.4h15.2" stroke="#4c9f70" strokeWidth="1.3" /></>,
  bimConduit: <><path d="M4 18 12 8l8 6" fill="none" stroke="#3f6fa8" strokeWidth="3.6" strokeLinecap="round" strokeLinejoin="round" /><path d="M4 18 12 8l8 6" fill="none" stroke="#d5dee6" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" /><rect x="9.3" y="4" width="5.4" height="5.4" rx="1" fill="#e5a93d" stroke="#8a6208" /></>,
  bimElectricalEquipment: <><rect x="5" y="3.5" width="14" height="17" rx="1.5" fill="#bfcedc" stroke="#3f5f7e" /><path d="M12.6 6.4 9 12.4h3l-1 5.2 4-6.5h-3z" fill="#f2c94c" stroke="#a67c1a" strokeWidth="1" /><path d="M7.2 18h3M13.8 18h3" stroke="#7f9ab3" strokeWidth="1.2" /></>,
  bimLightingFixture: <><path d="M12 3v5.5" stroke="#5b5b66" strokeWidth="1.4" /><path d="M7 8.5h10l-2.2 6h-5.6z" fill="#f2c94c" stroke="#b8860b" /><circle cx="12" cy="17" r="2.1" fill="#fce9a8" stroke="#b8860b" strokeWidth="1.1" /><path d="M4.2 11 2.6 12M19.8 11l1.6 1M5 15.5 3.5 17M19 15.5l1.5 1.5M8.5 20.3l-1 1.2M15.5 20.3l1 1.2" fill="none" stroke="#f2c94c" strokeWidth="1.3" /></>,
  bimSystemBrowser: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><path d="M7.5 9h4.5M12 9v6M12 12h5M12 15h4" stroke="#7f9ab3" strokeWidth="1.1" /><circle cx="7.5" cy="9" r="1.5" fill="#4c9f70" stroke="#2f6f4a" strokeWidth=".6" /><circle cx="17" cy="12" r="1.5" fill="#e5a93d" stroke="#8a6208" strokeWidth=".6" /><circle cx="16" cy="15" r="1.5" fill="#4c7fb8" stroke="#2f5f8a" strokeWidth=".6" /></>,
  bimCheckSystems: <><rect x="4" y="4" width="16" height="16" rx="1.5" fill="#e6ecf2" stroke="#4a6e91" /><path d="M7 9l1.6 1.6L11.6 7.6M7 15l1.6 1.6 3-3" fill="none" stroke="#3e8e5a" strokeWidth="1.5" /><path d="M13.5 9h3.5M13.5 15h3.5" stroke="#8a9bab" strokeWidth="1.1" /></>,

  // Annotate + Massing & Site: yellow tags, purple annotation symbol, amber
  // land / green terrain, cyan massing volume, teal-gold add-in puzzle.
  bimTag: <><path d="M4 4h7l9 9-7 7-9-9z" fill="#f2d16b" stroke="#a67c1a" /><circle cx="7.5" cy="7.5" r="1.2" fill="#fff8dd" stroke="#a67c1a" strokeWidth=".8" /><path d="M11 9.5 14.5 13M9.5 11.5 12 14" stroke="#6b5a2a" strokeWidth="1.1" /></>,
  bimMaterialTag: <><path d="M3.5 5h6L18 13.5l-4.5 4.5L3.5 9z" fill="#f2d16b" stroke="#a67c1a" /><circle cx="7" cy="8" r="1.1" fill="#fff8dd" stroke="#a67c1a" strokeWidth=".7" /><circle cx="17" cy="17" r="3.7" fill="#c9a66b" stroke="#6f5a2e" /><path d="M17 13.3v7.4M13.3 17h7.4" stroke="#6f5a2e" strokeWidth="1" /><circle cx="17" cy="17" r="1.2" fill="#f2d16b" stroke="#6f5a2e" strokeWidth=".6" /></>,
  bimSymbol: <><path d="M12 4 19 12l-7 8-7-8z" fill="#e8d9f2" stroke="#6b3f8a" /><circle cx="12" cy="12" r="2.4" fill="#e5a93d" stroke="#8a6208" strokeWidth="1" /><path d="M12 7.2v2.4M12 14.4v2.4M8.4 12H6M18 12h-2.4" stroke="#6b3f8a" strokeWidth="1" /></>,
  bimColorFillLegend: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="#f4f1ea" stroke="#4b4b55" /><rect x="6" y="7" width="4" height="4" rx=".6" fill="#e5a93d" stroke="#a67c1a" strokeWidth=".7" /><rect x="6" y="13" width="4" height="4" rx=".6" fill="#4c7fb8" stroke="#2f5f8a" strokeWidth=".7" /><path d="M12 8.6h5.5M12 10.4h4M12 14.6h5.5M12 16.4h4" stroke="#8a8a95" strokeWidth="1.1" /></>,
  bimMassInsitu: <><path d="M12 4 20 8.5 12 13 4 8.5z" fill="#cdeaf0" stroke="#2f7f96" /><path d="M4 8.5v8l8 4.5 8-4.5v-8" fill="#a6d5e0" stroke="#2f7f96" /><path d="M12 13v8" stroke="#5aa9bd" strokeWidth="1.1" /></>,
  bimToposurface: <><path d="M3 18.5c2-4 4-6 7-5s4 3 6 1 3-4 5-3v7z" fill="#cfe3b8" stroke="#4c8a4a" /><path d="M3 20.5c2-3 4-4 6-3s4 2 6 0 4-2 6-1v1.5z" fill="#c9b27a" stroke="#7a5a2e" strokeWidth="1.2" /><path d="M6.5 15.5c1.5-1.5 3-1.5 4.5-.8M14 13.5c1.2-.8 2.5-.8 3.5-.2" fill="none" stroke="#7a5a2e" strokeWidth="1" /></>,
  bimBuildingPad: <><path d="M2.5 14.5 12 9l9.5 5.5L12 20z" fill="#a8d5b0" stroke="#4c8a4a" /><path d="M6 14.5 12 11l6 3.5-6 3.5z" fill="#e3dccb" stroke="#8a7b66" strokeWidth="1.1" /></>,
  bimSiteSplit: <><path d="M2.5 15 12 9.5l9.5 5.5-9.5 5.5z" fill="#cfe3b8" stroke="#4c8a4a" /><path d="M11.2 10.4 12.6 19.8" stroke="#f4f1ea" strokeWidth="3.2" /><path d="M11.2 10.4 12.6 19.8" stroke="#d9822b" strokeWidth="1.8" strokeDasharray="2.4 1.6" /><path d="M7 13.2 9 17.5M17 13.2l-2 4.3" stroke="#4c8a4a" strokeWidth="1.1" /></>,
  bimAddin: <><path d="M4 5h6v1a2 2 0 1 0 4 0V5h6v6h-1a2 2 0 1 1 0 4h1v4h-6v-1a2 2 0 1 0-4 0v1H4v-4h1a2 2 0 1 0 0-4H4z" fill="#8ec6e0" stroke="#2f6f96" /><circle cx="12" cy="12" r="1.6" fill="#e5a93d" stroke="#8a6208" strokeWidth=".7" /></>,

  // Round-10 BIM ribbon artwork (original, hand-drawn for this build): the
  // remaining primary tool rows — Modify, Annotate/Detail, View/Graphics/
  // Create, Insert, Collaborate, Manage, Analyze, Massing & Site and Steel.
  // Same 24x24 grid and beige/blue/amber/teal palette as the first set, with
  // explicit per-element fill/stroke, no `currentColor` and no external image.

  // Modify: four-way move, duplicated sheets, rotate arc, mirror pair, array
  // grid, aligned bars, trim scissors, offset arcs, eraser and paint brush.
  bimMove: <><path d="M12 3v18M3 12h18" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M12 2.4 14.6 5.4h-5.2zM12 21.6 9.4 18.6h5.2zM2.4 12 5.4 9.4v5.2zM21.6 12 18.6 14.6V9.4z" fill="#c9d8e6" stroke="#2f5f8a" strokeWidth=".7" /><circle cx="12" cy="12" r="2" fill="#e5a93d" stroke="#8a6208" strokeWidth=".8" /></>,
  bimCopy: <><rect x="8" y="8" width="12" height="12" rx="1.2" fill="#d6ecf8" stroke="#3e78b2" /><rect x="4" y="4" width="12" height="12" rx="1.2" fill="#f4efe4" stroke="#8a7b66" /><path d="M7 8h5M7 11h3" stroke="#7a6a50" strokeWidth="1" /></>,
  bimRotate: <><path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3" fill="none" stroke="#3f6fa8" strokeWidth="2" /><path d="M19.8 3.6v4.6h-4.6z" fill="#e5a93d" stroke="#8a6208" strokeWidth=".7" /><circle cx="12" cy="12" r="2.2" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.1" /></>,
  bimMirror: <><path d="M12 2.5v19" stroke="#6b5ba6" strokeWidth="1.4" strokeDasharray="2.4 2" /><path d="M9.5 6 4.5 12l5 6z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M14.5 6l5 6-5 6z" fill="#cfe6ea" stroke="#2f8f9d" /></>,
  bimArrayRect: <><rect x="3.5" y="3.5" width="7" height="7" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="13.5" y="3.5" width="7" height="7" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="3.5" y="13.5" width="7" height="7" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="13.5" y="13.5" width="7" height="7" rx="1" fill="#d6ecf8" stroke="#3e78b2" /></>,
  bimAlign: <><path d="M5 3v18" stroke="#d9822b" strokeWidth="1.8" strokeDasharray="2 1.6" /><rect x="7" y="5.5" width="12" height="4" rx="1" fill="#c9d8e6" stroke="#3f5f7e" /><rect x="7" y="14.5" width="8" height="4" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M11 7.5h6M11 16.5h4" stroke="#8a9bab" strokeWidth="1" /></>,
  bimTrim: <><path d="M8 8.6 19.5 18M8 15.4 19.5 6" stroke="#4f6e8a" strokeWidth="2" strokeLinecap="round" /><circle cx="6" cy="7" r="2.3" fill="#f2c08b" stroke="#9a5b2e" /><circle cx="6" cy="17" r="2.3" fill="#f2c08b" stroke="#9a5b2e" /><circle cx="6" cy="7" r=".9" fill="#fdf0dc" stroke="#9a5b2e" strokeWidth=".5" /><circle cx="6" cy="17" r=".9" fill="#fdf0dc" stroke="#9a5b2e" strokeWidth=".5" /></>,
  bimOffset: <><path d="M4 17a13 13 0 0 1 16 0" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M8 17a9 9 0 0 1 8 0" fill="none" stroke="#d9822b" strokeWidth="1.8" strokeDasharray="2.4 1.6" /><path d="M12 8.5v3.2" stroke="#6c8aa6" strokeWidth="1.2" /></>,
  bimErase: <><path d="M9 20.5H6.9l-3.3-3.3a1.8 1.8 0 0 1 0-2.5l8.9-8.9a1.8 1.8 0 0 1 2.5 0l3.3 3.3a1.8 1.8 0 0 1 0 2.5L11.5 20.5z" fill="#f3c6c0" stroke="#a2443a" /><path d="M7.2 13.8 12.2 18.8" stroke="#7d2f27" strokeWidth="1.3" /><path d="M4 20.5h16" stroke="#3f5f7e" strokeWidth="1.6" /><path d="M12.2 9.4 15 6.6" stroke="#f7ebe9" strokeWidth="1.1" /></>,
  bimMatchProp: <><path d="M17.2 3.5 20.5 6.8 13.8 13.5 10.1 20.5 3.5 13.9 10.5 10.2z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M5.5 11.8 3.5 13.9 10.1 20.5 12.2 18.5z" fill="#f2c94c" stroke="#a67c1a" strokeWidth=".8" /><path d="M12.5 8.2 15.2 10.9" stroke="#8fb8d8" strokeWidth="1.2" /></>,

  // Annotate + Detail: gold dimension line on blue extension lines, the
  // leader, detail line, hatch and revision cloud.
  bimDimLinear: <><path d="M5 5v14M19 5v14" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M5 12h14" stroke="#d9822b" strokeWidth="1.6" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /></>,
  bimDimAligned: <><g transform="rotate(-45 12 12)"><path d="M5 5v14M19 5v14" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M5 12h14" stroke="#d9822b" strokeWidth="1.6" /><path d="M8.5 9.5 5 12l3.5 2.5M15.5 9.5 19 12l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /></g></>,
  bimDimAngular: <><path d="M5 19h15M5 19 13 5.1" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M17 19A12 12 0 0 0 11 8.6" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M15.8 17.6 17 19l1.2-1.4M11.6 10.3 11 8.6l1.8-.3" fill="none" stroke="#d9822b" strokeWidth="1.3" /></>,
  bimDimRadius: <><circle cx="12" cy="12" r="7" fill="#eef6fb" stroke="#3e78b2" strokeWidth="1.5" /><path d="M12 12 17 7" stroke="#d9822b" strokeWidth="1.6" /><path d="M16.4 9.6 17 7l-2.6.6z" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".5" /><circle cx="12" cy="12" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimDimBaseline: <><path d="M4 4.5v15" stroke="#3f6fa8" strokeWidth="1.5" /><path d="M4 9h11M4 16h15" stroke="#d9822b" strokeWidth="1.5" /><path d="M7 6.7 4 9l3 2.3M7 13.7 4 16l3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.3" /></>,
  bimDimContinue: <><path d="M4 7v10M11 4.5v15M20 7v10" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M4 12h16" stroke="#d9822b" strokeWidth="1.5" /><path d="M7 9.7 4 12l3 2.3M17 9.7 20 12l-3 2.3" fill="none" stroke="#d9822b" strokeWidth="1.3" /></>,
  bimLeader: <><path d="M7.9 18.7 4.4 19.6 5.3 16.1z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /><path d="M4.4 19.6 12.6 11.4h7.4" fill="none" stroke="#3f6fa8" strokeWidth="1.5" /><path d="M13.8 7.4h5.6M13.8 4.2h3.4" stroke="#6b5ba6" strokeWidth="1.6" /></>,
  bimDetailLine: <><path d="M6 18 18 6" stroke="#3f6fa8" strokeWidth="2" strokeLinecap="round" /><circle cx="5" cy="19" r="2" fill="#f2c94c" stroke="#8a6208" /><circle cx="19" cy="5" r="2" fill="#f2c94c" stroke="#8a6208" /></>,
  bimHatch: <><rect x="4" y="4" width="16" height="16" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><path d="M4 10 10 4M4 18 18 4M10 20 20 10" stroke="#d9822b" strokeWidth="1.4" /></>,
  bimRevCloud: <><path d="M5 16a3 3 0 0 1 .6-5.9A3.6 3.6 0 0 1 12 8.2a3.2 3.2 0 0 1 5.4 1.6A2.9 2.9 0 0 1 18 15.4a2.5 2.5 0 0 1-2.4 3.1H7.4A2.5 2.5 0 0 1 5 16z" fill="#e8d9f2" stroke="#6b3f8a" strokeWidth="1.6" strokeDasharray="2.4 1.6" /><path d="M8.5 13.5h7M9.5 16h5" stroke="#a58bc0" strokeWidth="1.1" /></>,

  // View + Graphics + Create: axonometric overview, floor plan, split visual
  // style cube, projection pair, camera, section cut, plan view, elevation
  // facade and callout bubble.
  bimViewOverview: <><path d="M12 3 20 7.5 12 12 4 7.5z" fill="#d6ecf8" stroke="#3f5f7e" /><path d="M4 7.5 12 12v9L4 16.5z" fill="#e8dcc8" stroke="#3f5f7e" /><path d="M20 7.5 12 12v9l8-4.5z" fill="#b8c7d6" stroke="#3f5f7e" /></>,
  bimViewPlan: <><rect x="3.5" y="4" width="17" height="16" rx="1" fill="#f4efe4" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M3.5 12h6M14 4v5" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M12.5 12.5a4 4 0 0 1 4 4" fill="none" stroke="#d9822b" strokeWidth="1.3" /><rect x="6" y="14" width="4.5" height="3.5" rx=".6" fill="#cfe6ea" stroke="#2f8f9d" strokeWidth="1" /></>,
  bimVisualStyle: <><path d="M12 3 20 7.5v9L12 21 4 16.5v-9z" fill="#cfcac0" stroke="#5b5b66" /><path d="M12 3 20 7.5v9L12 21z" fill="#a8d5e0" stroke="#2f7f96" /><path d="M12 12 4 7.5M12 12v9M12 12l8-4.5" fill="none" stroke="#3f5f7e" strokeWidth="1" /></>,
  bimProjection: <><rect x="3" y="4" width="7" height="9" rx=".8" fill="#d6ecf8" stroke="#3e78b2" /><rect x="14" y="11" width="7" height="9" rx=".8" fill="#e8dcc8" stroke="#7a4a24" /><path d="M10 8.5 14 15.5" fill="none" stroke="#6b5ba6" strokeWidth="1.4" strokeDasharray="2.2 1.6" /><circle cx="10" cy="8.5" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimCamera: <><rect x="3" y="7" width="13" height="10" rx="2" fill="#c9d8e6" stroke="#3f5f7e" /><path d="M16 11 21 8.2v7.6L16 13z" fill="#7f9ab3" stroke="#3f5f7e" /><circle cx="8.5" cy="12" r="2.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /><circle cx="18.8" cy="4.5" r="1.4" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".5" /></>,
  bimSection: <><rect x="4" y="5" width="13" height="14" rx="1.2" fill="#e8dcc8" stroke="#7a4a24" /><path d="M17 3v18" stroke="#d9822b" strokeWidth="1.8" strokeDasharray="2.6 1.8" /><path d="M17 12h5" stroke="#d9822b" strokeWidth="1.4" /><path d="M19.5 10 22 12l-2.5 2" fill="none" stroke="#d9822b" strokeWidth="1.3" /><path d="M8 9h6M8 13h4" stroke="#a08c6c" strokeWidth="1.1" /></>,
  bimPlanView: <><rect x="3.5" y="4.5" width="17" height="15" rx="1" fill="#eef3f7" stroke="#3f6fa8" /><path d="M3.5 9.5h17M3.5 14.5h17M9 4.5v15M15 4.5v15" stroke="#a9bccd" strokeWidth="1" /><path d="M12 6.5 14 14h-4z" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".6" /></>,
  bimElevation: <><path d="M5 20V9l7-4 7 4v11" fill="#d6ecf8" stroke="#3f6fa8" /><rect x="8" y="11" width="3" height="3.5" fill="#fff8dd" stroke="#3e78b2" strokeWidth=".9" /><rect x="13" y="11" width="3" height="3.5" fill="#fff8dd" stroke="#3e78b2" strokeWidth=".9" /><path d="M11 20v-4h3v4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /><path d="M3 20h18" stroke="#7a4a24" strokeWidth="1.6" /></>,
  bimCallout: <><rect x="3" y="4.5" width="13" height="11" rx="1.2" fill="none" stroke="#3f6fa8" strokeWidth="1.6" strokeDasharray="2.8 1.6" /><path d="M16 10.5h4" stroke="#6b5ba6" strokeWidth="1.4" /><circle cx="19.5" cy="15.5" r="3.2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /><path d="M18.4 15.5h2.2M19.5 14.4v2.2" stroke="#8a6208" strokeWidth="1.1" /><rect x="5.5" y="7" width="8" height="6" rx=".8" fill="#eef3f7" stroke="#9fb3c6" strokeWidth="1" /></>,

  // Insert + Collaborate: linked models, IFC sheet, CAD attach, load-family
  // folder (one type), family block/insert/edit/wblock, copy-monitor check,
  // coordination review, worksets, sync and reload-latest.
  bimLinkRevit: <><path d="M4 20V8l6-3 6 3v12" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M4 11h12M4 15h12M10 20v-5h3v5" stroke="#3f6fa8" strokeWidth="1.1" /><path d="M17 14h2.4a2.6 2.6 0 0 1 0 5.2H17M17 19.2h-2.4a2.6 2.6 0 0 1 0-5.2H17" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  bimLinkIfc: <><path d="M5 3.5h8l5 5v12H5z" fill="#eef3f7" stroke="#3f5f7e" /><path d="M13 3.5v5h5" fill="#d6ecf8" stroke="#3f5f7e" /><path d="M8 12h7M8 15h5" stroke="#7f9ab3" strokeWidth="1.2" /><circle cx="17.5" cy="17.5" r="3.6" fill="#e5a93d" stroke="#7a5a1e" strokeWidth="1" /><path d="M15.9 17.5l1.1 1.1 2.1-2.2" fill="none" stroke="#fff8dd" strokeWidth="1.4" /></>,
  bimLinkCad: <><rect x="3.5" y="4.5" width="15" height="15" rx="1" fill="#f4efe4" stroke="#7a4a24" /><path d="M6 15 9.5 10l3 3.5L15.5 8" fill="none" stroke="#3f6fa8" strokeWidth="1.4" /><circle cx="17.5" cy="17.5" r="3.6" fill="#4c9f70" stroke="#2f6f4a" strokeWidth="1" /><path d="M16 17.5h3M17.5 16v3" stroke="#eef7f0" strokeWidth="1.3" /></>,
  bimLoadFamily: <><path d="M3 8a1.5 1.5 0 0 1 1.5-1.5h4.2l1.8 1.8h8A1.5 1.5 0 0 1 20 9.8V18a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3 18z" fill="#f4efe4" stroke="#7a4a24" /><path d="M12 10.5v5M9.8 13.3 12 15.5l2.2-2.2" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><rect x="15.5" y="10" width="3" height="3" rx=".6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,
  bimLoadFamilyType: <><path d="M3 8a1.5 1.5 0 0 1 1.5-1.5h4.2l1.8 1.8h8A1.5 1.5 0 0 1 20 9.8V18a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3 18z" fill="#f4efe4" stroke="#7a4a24" /><rect x="7" y="11" width="4" height="5.5" rx=".6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth=".9" /><rect x="13" y="11" width="4" height="5.5" rx=".6" fill="#cfe6ea" stroke="#2f8f9d" strokeWidth=".9" /></>,
  bimBlock: <><rect x="3.5" y="5" width="17" height="14" rx="1.2" fill="#f4f1ea" stroke="#6b5ba6" strokeDasharray="2.6 1.8" /><rect x="7" y="8.5" width="4.5" height="4.5" fill="#d6ecf8" stroke="#3e78b2" /><circle cx="15" cy="14" r="2.6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /></>,
  bimInsertBlock: <><rect x="4" y="4" width="16" height="16" rx="1.5" fill="#f4f1ea" stroke="#5b5b66" /><path d="M12 6v6M9.5 9.5 12 12l2.5-2.5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" /><rect x="8" y="13.5" width="8" height="4.2" rx=".6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1" /></>,
  bimBedit: <><rect x="3.5" y="4" width="11" height="11" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><path d="M13 17 20.5 9.5l2 2L15 19l-2.7.7z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /><path d="M18.6 11.4 20.6 13.4" stroke="#8a6208" strokeWidth="1" /></>,
  bimWblock: <><path d="M5 3h11l3 3v15H5z" fill="#c9d8e6" stroke="#3f5f7e" /><path d="M8 3v6h7V3" fill="#eef3f7" stroke="#3f5f7e" /><rect x="8" y="13" width="8" height="5" rx=".6" fill="#f2c94c" stroke="#a67c1a" strokeWidth=".9" /></>,
  bimCopyMonitor: <><rect x="3" y="5" width="7" height="9" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="14" y="10" width="7" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><path d="M11 9.5h3M12.5 8 14 9.5l-1.5 1.5" fill="none" stroke="#4c9f70" strokeWidth="1.5" /><circle cx="17.5" cy="5.5" r="2.4" fill="#4c9f70" stroke="#2f6f4a" strokeWidth=".8" /><path d="M16.4 5.5l.8.8 1.5-1.6" fill="none" stroke="#eef7f0" strokeWidth="1.1" /></>,
  bimCoordinationReview: <><rect x="5" y="4.5" width="14" height="16" rx="1.2" fill="#eef3f7" stroke="#4a6e91" /><rect x="9" y="2.8" width="6" height="3.2" rx="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".9" /><path d="M8.5 11l2 2 4-4" fill="none" stroke="#3e8e5a" strokeWidth="1.5" /><path d="M8.5 16h7" stroke="#8a9bab" strokeWidth="1.2" /></>,
  bimWorksets: <><path d="M12 4 3 9l9 5 9-5z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 13 12 17.5l8-4.5" fill="none" stroke="#7f9ab3" strokeWidth="1.4" /><path d="M4 16.5 12 21l8-4.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /><circle cx="8" cy="9" r="1.4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimSync: <><path d="M19.5 12a7.5 7.5 0 0 1-12.8 5.3" fill="none" stroke="#3f6fa8" strokeWidth="2" /><path d="M4.5 12a7.5 7.5 0 0 1 12.8-5.3" fill="none" stroke="#4c9f70" strokeWidth="2" /><path d="M19.8 8.5V13h-4.5zM4.2 15.5V11h4.5z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimReloadLatest: <><path d="M5 3.5h8l5 5v12H5z" fill="#eef3f7" stroke="#3f5f7e" /><path d="M13 3.5v5h5" fill="#d6ecf8" stroke="#3f5f7e" /><path d="M11.5 15.5a3.2 3.2 0 1 0-1-2.3" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M11.6 11.4v2.4H9.2z" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".5" /></>,

  // Manage + Analyze + Spaces + Massing & Site + Steel: ruler, phase bars,
  // schedule table, space and zone, extrude/revolve/sweep/loft, by-face
  // wall/roof/curtain, steel automation, corner cut, cope, shorten and miter.
  bimUnits: <><rect x="3" y="7" width="18" height="10" rx="1.2" fill="#e8dcc8" stroke="#7a4a24" /><path d="M7 7v3.5M11 7v5M15 7v3.5M19 7v5" stroke="#7a4a24" strokeWidth="1.2" /><path d="M6 14h12" stroke="#3f6fa8" strokeWidth="1.3" /></>,
  bimPhasing: <><rect x="3" y="5" width="9" height="4" rx="1" fill="#e8dcc8" stroke="#7a4a24" /><rect x="10" y="10.5" width="11" height="4" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="5" y="16" width="12" height="4" rx="1" fill="#cfe6ea" stroke="#2f8f9d" /><path d="M6 7h4M12 12.5h6M7 18h6" stroke="#8a9bab" strokeWidth="1" /></>,
  bimSchedule: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.2" fill="#f4f1ea" stroke="#3f5f7e" /><rect x="3.5" y="4.5" width="17" height="4" rx="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".9" /><path d="M3.5 11h17M3.5 14.8h17M10 8.5v11" stroke="#8a9bab" strokeWidth="1" /></>,
  bimSpace: <><rect x="3.5" y="4.5" width="17" height="15" rx="1" fill="#e4f0e2" stroke="#3e7c5a" strokeDasharray="2.6 1.8" /><path d="M7 9h10M7 12.5h7M7 16h8" stroke="#4c9f70" strokeWidth="1.3" /><circle cx="16.5" cy="16" r="2.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,
  bimZone: <><rect x="3" y="4" width="18" height="16" rx="1.5" fill="none" stroke="#3f8fbf" strokeDasharray="2.8 1.8" /><rect x="5.5" y="7" width="5.5" height="10" rx=".8" fill="#d6ecf8" stroke="#3e78b2" /><rect x="13" y="7" width="5.5" height="10" rx=".8" fill="#e8dcc8" stroke="#7a4a24" /><path d="M6.5 9.5h3.5M14 9.5h3.5M14 14.5h3.5" stroke="#8a9bab" strokeWidth=".9" /></>,
  bimExtrude: <><path d="M4 14 12 10l8 4-8 4z" fill="#e8dcc8" stroke="#7a4a24" /><path d="M4 14v4l8 4 8-4v-4" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M12 10V3.5M9.4 6.2 12 3.6l2.6 2.6" fill="none" stroke="#d9822b" strokeWidth="1.6" /></>,
  bimRevolve: <><path d="M12 2.5v19" stroke="#6b5ba6" strokeWidth="1.2" strokeDasharray="2.4 2" /><ellipse cx="12" cy="7.5" rx="6.5" ry="2.6" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /><path d="M5.5 7.5v8c0 1.5 3 2.7 6.5 2.7s6.5-1.2 6.5-2.7v-8" fill="#c9d8e6" stroke="#3f5f7e" /><path d="M5.5 7.5c0 1.5 3 2.7 6.5 2.7s6.5-1.2 6.5-2.7" fill="none" stroke="#3f5f7e" strokeWidth="1" /></>,
  bimSweep: <><path d="M3 17c3-8 6 6 9-1s6-8 9-3" fill="none" stroke="#d9822b" strokeWidth="2.6" strokeLinecap="round" /><rect x="4.5" y="4" width="5" height="5" rx=".8" fill="#d6ecf8" stroke="#3e78b2" /><path d="M7 9v3" stroke="#3f6fa8" strokeWidth="1.2" strokeDasharray="1.6 1.4" /></>,
  bimLoft: <><ellipse cx="12" cy="17" rx="7" ry="2.8" fill="#d6ecf8" stroke="#3e78b2" /><ellipse cx="12" cy="7" rx="4.2" ry="2" fill="#cfe6ea" stroke="#2f8f9d" /><path d="M5 17 7.8 7M19 17l-2.8-10" fill="none" stroke="#7f9ab3" strokeWidth="1.2" /></>,
  bimWallByFace: <><path d="M4 5c5 2 11 2 16 0v14c-5 2-11 2-16 0z" fill="#e8dcc8" stroke="#3f6fa8" /><path d="M4 10c5 2 11 2 16 0M4 14.5c5 2 11 2 16 0M12 6v12" fill="none" stroke="#a08c6c" strokeWidth="1.1" /><path d="M19 15l2 1-2 1" fill="none" stroke="#d9822b" strokeWidth="1.4" /></>,
  bimRoofByFace: <><path d="M3 20c4-3 8-4 12-2l6 3z" fill="#cfe3b8" stroke="#4c8a4a" /><path d="M2.5 12 12 5l9.5 7z" fill="#c9704f" stroke="#7a3e2b" /><path d="M6 12v6M12 12v7M18 12v6" stroke="#7a3e2b" strokeWidth="1" /></>,
  bimCurtainByFace: <><path d="M4 4c5 2 11 2 16 0v16c-5 2-11 2-16 0z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 9c5 2 11 2 16 0M4 14c5 2 11 2 16 0M9 5v14M15 5v14" fill="none" stroke="#d9822b" strokeWidth="1.2" /></>,
  bimSteelAutomation: <><circle cx="12" cy="12" r="6.4" fill="#d9a441" stroke="#7a5a1e" strokeWidth="1.3" /><path d="M12 2.2v3.4M12 18.4v3.4M2.2 12h3.4M18.4 12h3.4M5.1 5.1l2.4 2.4M16.5 16.5l2.4 2.4M18.9 5.1l-2.4 2.4M7.5 16.5l-2.4 2.4" stroke="#b8c7d6" strokeWidth="2" strokeLinecap="round" /><circle cx="12" cy="12" r="2.4" fill="#eef3f7" stroke="#3f5f7e" strokeWidth="1.1" /></>,
  bimCornerCut: <><rect x="4" y="6" width="16" height="12" rx="1" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M20 6 13 13V6z" fill="#f4f1ea" stroke="#d9822b" strokeWidth="1.2" strokeDasharray="2 1.5" /><path d="M13 6 20 13" stroke="#d9822b" strokeWidth="1.6" /></>,
  bimCope: <><rect x="5" y="7" width="15" height="10" rx="1" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M5 12h4v5H5" fill="#f4f1ea" stroke="#d9822b" strokeWidth="1.4" /><path d="M2.5 7v10" stroke="#d9822b" strokeWidth="1.6" strokeDasharray="2 1.6" /></>,
  bimShorten: <><rect x="5" y="9" width="14" height="6" rx="1" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M3 12h3M18 12h3" stroke="#d9822b" strokeWidth="1.6" /><path d="M7 9.5 4.5 12 7 14.5M17 9.5 19.5 12 17 14.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /><path d="M5 9v6M19 9v6" stroke="#7a94ad" strokeWidth="1.1" strokeDasharray="1.6 1.4" /></>,
  bimMiter: <><path d="M4 4h8v8h8v8H4z" fill="#b8c7d6" stroke="#3f5f7e" /><path d="M12 12 20 20" stroke="#d9822b" strokeWidth="2.2" /><path d="M5.5 6.5h5M5.5 17.5h11" stroke="#7a94ad" strokeWidth="1" /></>,

  // Round-12 BIM ribbon artwork (original, hand-drawn for this build): the
  // remaining selection, text/annotation, measurement, view/navigation and
  // view-management rows. Same 24x24 grid and beige/blue/amber/teal palette
  // with explicit per-element fill/stroke, no `currentColor`, no external image.

  // Selection + edit: marquee, properties card, matching shapes, funnel with
  // check, inspector sheet and the hidden-eye over a selection.
  bimSelect: <><rect x="3.5" y="4" width="14" height="12" rx="1" fill="#eef3f7" stroke="#3f6fa8" strokeWidth="1.4" strokeDasharray="2.6 1.8" /><path d="M13.5 11.5 20.5 14.5 17.2 15.8 16 19.2z" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /></>,
  bimSelectProperties: <><rect x="3" y="4" width="8" height="8" rx="1" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.3" strokeDasharray="2.2 1.6" /><rect x="9" y="10" width="12" height="10" rx="1.2" fill="#f4f1ea" stroke="#4a6e91" /><path d="M11.5 13.2h7M11.5 16.2h5" stroke="#8a9bab" strokeWidth="1.1" /><circle cx="7" cy="8" r="1.4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimSelectSimilar: <><rect x="3.5" y="4" width="8" height="8" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><rect x="12.5" y="12" width="8" height="8" rx="1" fill="#cfe6ea" stroke="#2f8f9d" /><path d="M11.5 8h3.5M13.5 6.5 15.5 8l-2 1.5" fill="none" stroke="#d9822b" strokeWidth="1.4" /><circle cx="7.5" cy="8" r="1.4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimQuickSelect: <><path d="M4 5h16l-6 7v6.5l-4 1.8V12z" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M8.5 8.5h7" stroke="#d9822b" strokeWidth="1.3" /><circle cx="17.5" cy="16.5" r="3.4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".9" /><path d="M16.1 16.5l1 1 1.8-1.9" fill="none" stroke="#6b4a08" strokeWidth="1.2" /></>,
  bimProperties: <><rect x="4" y="3.5" width="16" height="17" rx="1.5" fill="#f4f1ea" stroke="#4a6e91" /><rect x="4" y="3.5" width="16" height="4" rx="1" fill="#d6ecf8" stroke="#4a6e91" strokeWidth="1" /><path d="M7 11h7M7 14.5h10M7 18h6" stroke="#8a9bab" strokeWidth="1.2" /><rect x="15" y="10" width="3" height="2" rx=".5" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimHideSelection: <><rect x="3" y="9" width="9" height="9" rx="1" fill="#d6ecf8" stroke="#3e78b2" strokeWidth="1.3" strokeDasharray="2.2 1.6" /><path d="M11.4 7S13.6 4.4 16.4 4.4 21.4 7 21.4 7s-2.2 2.8-5 2.8S11.4 7 11.4 7z" fill="#eef3f7" stroke="#3f6fa8" strokeWidth="1.2" /><path d="M12.4 5 20.4 9.4" stroke="#a2443a" strokeWidth="1.7" strokeLinecap="round" /><circle cx="16.4" cy="7" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /></>,

  // Text + annotation: letter A on the baseline, paragraph card with a
  // scale mark, arrowed quick leader and the dimension-style gear.
  bimText: <><path d="M5 19 12 5l7 14" fill="none" stroke="#3f6fa8" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" /><path d="M8.2 14h7.6" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M3 21h18" stroke="#d9822b" strokeWidth="1.4" strokeDasharray="2.2 1.8" /><rect x="17.5" y="15.5" width="3" height="4.5" rx=".5" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,
  bimMtext: <><rect x="3.5" y="4" width="17" height="16" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><path d="M6.5 8h11M6.5 11.5h11M6.5 15h7" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M17 14.2 18.5 18M15.8 18h5.4" fill="none" stroke="#d9822b" strokeWidth="1.3" /><circle cx="18.5" cy="12.2" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimQleader: <><path d="M4 19.5 10.5 12h7" fill="none" stroke="#3f6fa8" strokeWidth="1.6" /><path d="M4 19.5 7 18.6 5.9 16.6z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /><path d="M13 7.5h6.5M13 4.5h4.5" stroke="#6b5ba6" strokeWidth="1.5" /><path d="M11 10.2h8" stroke="#d9822b" strokeWidth="1.2" strokeDasharray="1.8 1.4" /></>,
  bimDimStyle: <><path d="M5 5v14M19 5v14" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M5 10h14" stroke="#d9822b" strokeWidth="1.6" /><path d="M8.5 7.5 5 10l3.5 2.5M15.5 7.5 19 10l-3.5 2.5" fill="none" stroke="#d9822b" strokeWidth="1.3" /><circle cx="17.5" cy="17.5" r="3.2" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /><path d="M17.5 16v1.5l1.2.8" fill="none" stroke="#8a6208" strokeWidth="1" /></>,

  // Measure: ruled ruler with a double arrow, hatched area and angle arc.
  bimMeasureDistance: <><rect x="3" y="8" width="18" height="8" rx="1.2" fill="#e8dcc8" stroke="#7a4a24" /><path d="M7 8v3M11 8v4M15 8v3M19 8v4" stroke="#7a4a24" strokeWidth="1.2" /><path d="M6.5 13.5h11" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M6.5 13.5 8.5 12.2M6.5 13.5 8.5 14.8M17.5 13.5 15.5 12.2M17.5 13.5 15.5 14.8" fill="none" stroke="#3f6fa8" strokeWidth="1.1" /></>,
  bimMeasureArea: <><path d="M4 6.5 19.5 5l1 12.5L5 19z" fill="#e4f0e2" stroke="#3e7c5a" strokeWidth="1.4" /><path d="M7 16.5 13 7.5M10.5 18 17 8.5M15 17.5 19.5 11" stroke="#d9822b" strokeWidth="1.1" /><circle cx="12" cy="12" r="1.4" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimMeasureAngle: <><path d="M5 19h15M5 19 13 5.5" fill="none" stroke="#3f6fa8" strokeWidth="1.5" /><path d="M17 19A11.5 11.5 0 0 0 11.4 9" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M15.8 17.5 17 19l1.1-1.5M11.4 9l1.8-.4" fill="none" stroke="#d9822b" strokeWidth="1.2" /><circle cx="5" cy="19" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,

  // View + navigation: four colored face-on views with their sight arrows,
  // orbit globe, pan hand, zoom lens family, fit brackets, 2D/3D switch,
  // grid toggle and clean-screen frame.
  bimViewFront: <><rect x="7.5" y="7" width="10" height="10" rx="1" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.5" /><path d="M9.8 10h5.4M9.8 12.8h5.4M9.8 15.6h3" stroke="#7f9ab3" strokeWidth="1.1" /><path d="M2.5 21.5 7.1 16.9" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" /><path d="M4.7 17.3 7.1 16.9 6.7 19.3" fill="none" stroke="#d9822b" strokeWidth="1.2" strokeLinejoin="round" /></>,
  bimViewBack: <><rect x="6.5" y="7" width="10" height="10" rx="1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1.5" /><path d="M8.8 10h5.4M8.8 12.8h5.4M8.8 15.6h3" stroke="#a08c6c" strokeWidth="1.1" /><path d="M21.5 2.5 16.9 7.1" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" /><path d="M19.3 6.7 16.9 7.1 17.3 4.7" fill="none" stroke="#d9822b" strokeWidth="1.2" strokeLinejoin="round" /></>,
  bimViewLeft: <><rect x="7" y="6.5" width="10" height="10" rx="1" fill="#e0f2f2" stroke="#2f8f9d" strokeWidth="1.5" /><path d="M9.3 9.5h5.4M9.3 12.3h5.4M9.3 15.1h3" stroke="#7fc4c9" strokeWidth="1.1" /><path d="M1.8 11.5h4.4" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" /><path d="M4.1 10.1 6.2 11.5 4.1 12.9" fill="none" stroke="#d9822b" strokeWidth="1.2" strokeLinejoin="round" /></>,
  bimViewRight: <><rect x="7" y="6.5" width="10" height="10" rx="1" fill="#f7efd2" stroke="#b8860b" strokeWidth="1.5" /><path d="M9.3 9.5h5.4M9.3 12.3h5.4M9.3 15.1h3" stroke="#c9a94f" strokeWidth="1.1" /><path d="M22.2 11.5h-4.4" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" /><path d="M19.9 10.1 17.8 11.5 19.9 12.9" fill="none" stroke="#d9822b" strokeWidth="1.2" strokeLinejoin="round" /></>,
  bimOrbit: <><circle cx="12" cy="12" r="7.5" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.5" /><ellipse cx="12" cy="12" rx="7.5" ry="3.2" fill="none" stroke="#d9822b" strokeWidth="1.4" /><path d="M12 4.5v15" stroke="#6b5ba6" strokeWidth="1.2" strokeDasharray="2 1.6" /><path d="M18.6 9.8 20 12l-2.2 1.6" fill="none" stroke="#d9822b" strokeWidth="1.3" /><circle cx="12" cy="12" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimPan: <><rect x="6.8" y="4.6" width="2.3" height="9" rx="1.1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1" /><rect x="9.6" y="3.2" width="2.3" height="10" rx="1.1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1" /><rect x="12.4" y="3.8" width="2.3" height="9.4" rx="1.1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1" /><rect x="15.2" y="5.6" width="2.3" height="8" rx="1.1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1" /><path d="M6.8 11.4h10.7a4.2 4.2 0 0 1-4.2 8.6h-2.6A4.6 4.6 0 0 1 6.1 15.4v-4z" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1.1" /><path d="M7 19.3h8.5" stroke="#3f6fa8" strokeWidth="1.4" strokeLinecap="round" /></>,
  bimZoomIn: <><circle cx="10.5" cy="10.5" r="6.2" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M19.8 19.8 15.2 15.2" stroke="#7a4a24" strokeWidth="2.2" strokeLinecap="round" /><path d="M10.5 7.5v6M7.5 10.5h6" stroke="#d9822b" strokeWidth="1.8" strokeLinecap="round" /></>,
  bimZoomOut: <><circle cx="10.5" cy="10.5" r="6.2" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M19.8 19.8 15.2 15.2" stroke="#7a4a24" strokeWidth="2.2" strokeLinecap="round" /><path d="M7.5 10.5h6" stroke="#d9822b" strokeWidth="1.8" strokeLinecap="round" /></>,
  bimFit: <><path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" /><rect x="8" y="8" width="8" height="8" rx="1" fill="#e8dcc8" stroke="#d9822b" strokeWidth="1.5" /><circle cx="12" cy="12" r="1.6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,
  bimZoomPrevious: <><circle cx="10.5" cy="10.5" r="6.2" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.8" /><path d="M19.8 19.8 15.2 15.2" stroke="#7a4a24" strokeWidth="2.2" strokeLinecap="round" /><path d="M12.3 7.9 9.6 10.5l2.7 2.6" fill="none" stroke="#d9822b" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" /></>,
  bimSwitch2d3d: <><rect x="3" y="4" width="6.5" height="6.5" rx="1" fill="#eef3f7" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M15 6 20 8.5v8L15 19l-5-2.5v-8z" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.3" /><path d="M15 12.5 20 8.5M15 12.5V19M15 12.5 10 8.5" fill="none" stroke="#6c8aa6" strokeWidth="1" /><path d="M4 15.5h4.5M6.5 13.8 8.5 15.5 6.5 17.2" fill="none" stroke="#d9822b" strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" /></>,
  bimGridToggle: <><rect x="4" y="4" width="16" height="16" rx="1" fill="#eef3f7" stroke="#3f6fa8" strokeWidth="1.4" /><path d="M4 9.4h16M4 14.6h16M9.4 4v16M14.6 4v16" stroke="#7f9ab3" strokeWidth="1.1" /><circle cx="17" cy="17" r="3.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".9" /><path d="M15.6 17l1 1 1.8-1.9" fill="none" stroke="#6b4a08" strokeWidth="1.2" /></>,
  bimCleanScreen: <><path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" /><rect x="7.5" y="7.5" width="9" height="9" rx="1" fill="#e8dcc8" stroke="#7a4a24" strokeWidth="1.2" /><path d="M12 9.5v5M9.5 12h5" stroke="#d9822b" strokeWidth="1.3" strokeLinecap="round" /></>,

  // Manage + Insert + View management: purge can, layer stack, variable
  // console and the PDF import page with its amber arrow.
  bimPurge: <><path d="M4.5 7h15" stroke="#4f6e8a" strokeWidth="1.8" strokeLinecap="round" /><path d="M9.5 4.2h5" stroke="#4f6e8a" strokeWidth="1.6" strokeLinecap="round" /><path d="M6.5 7l.9 12a1.8 1.8 0 0 0 1.8 1.7h5.6a1.8 1.8 0 0 0 1.8-1.7L17.5 7z" fill="#f3c6c0" stroke="#a2443a" strokeWidth="1.3" /><path d="M10.2 10.5v6.5M13.8 10.5v6.5" stroke="#a2443a" strokeWidth="1.2" /><path d="M19 3.5 19.6 5.4 21.5 6 19.6 6.6 19 8.5 18.4 6.6 16.5 6 18.4 5.4z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /></>,
  bimLayers: <><path d="M12 4 3 8.5 12 13l9-4.5z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 12l8 4.5 8-4.5" fill="none" stroke="#d9822b" strokeWidth="1.5" /><path d="M4 16l8 4.5 8-4.5" fill="none" stroke="#2f8f9d" strokeWidth="1.5" /></>,
  bimSystemVariables: <><rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="#eef3f7" stroke="#3f5f7e" /><rect x="3.5" y="4.5" width="17" height="3.6" rx="1" fill="#d6ecf8" stroke="#3f5f7e" strokeWidth="1" /><path d="M6.5 12l2.6 2-2.6 2M11 16h4.5" fill="none" stroke="#3f6fa8" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" /><circle cx="17.5" cy="14.5" r="2.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,
  bimImportPdf: <><path d="M5 3.5h9l5 5v12H5z" fill="#eef3f7" stroke="#3f5f7e" /><path d="M14 3.5v5h5" fill="#d6ecf8" stroke="#3f5f7e" /><path d="M8.5 11h4M8.5 13.5h5.5" stroke="#7f9ab3" strokeWidth="1.1" /><path d="M12 15.5v4.5M9.8 17.8 12 20l2.2-2.2" fill="none" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" /><rect x="15.5" y="13.5" width="4.5" height="5.5" rx=".6" fill="#f3c6c0" stroke="#a2443a" strokeWidth=".8" /></>,

  // Round-13 BIM ribbon artwork (original, hand-drawn for this build): the last
  // shared-chrome rows still borrowing monochrome line glyphs — model line,
  // work-plane set/show, import image, attach DGN, project browser, material
  // takeoff, link-model variants, walkthrough, duplicate view, viewports,
  // domain tray, visibility, isolate/unhide, parameters and block list. Same
  // 24x24 grid and beige/blue/amber/teal palette as the rest, explicit
  // per-element fill/stroke, no `currentColor`, no external image.

  // Model line: a beige plan sheet with a diagonal baseline, amber endpoints.
  bimModelLine: <><rect x="3" y="4" width="18" height="16" rx="1.2" fill="#f4efe4" stroke="#4a6e91" /><path d="M4.6 8h14.8M4.6 12h14.8M4.6 16h14.8M9 5v14M15 5v14" stroke="#d9c9ad" strokeWidth=".9" /><path d="M6.5 17 17.5 7" stroke="#3f6fa8" strokeWidth="2" strokeLinecap="round" /><circle cx="6.5" cy="17" r="1.8" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /><circle cx="17.5" cy="7" r="1.8" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /></>,

  // Work plane: a teal dashed plane with a blue datum cross; set adds an amber
  // pencil, show adds the visibility eye.
  bimWorkPlaneSet: <><path d="M3.5 16.5 9 6h11.5l-5.5 10.5z" fill="#e0f2f2" stroke="#2f8f9d" strokeWidth="1.4" strokeDasharray="2.6 1.8" /><path d="M12 8.4v8.4M8.8 12.6h6.4" stroke="#3f6fa8" strokeWidth="1.6" /><circle cx="12" cy="12.6" r="1.8" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /><path d="M17.2 18.4 20.4 15.2l1.2 1.2-3.2 3.2-2 .6z" fill="#e5a93d" stroke="#8a6208" strokeWidth=".7" /></>,
  bimWorkPlaneShow: <><path d="M3.5 15.5 9 5.5h11.5l-5.5 10z" fill="#e0f2f2" stroke="#2f8f9d" strokeWidth="1.4" strokeDasharray="2.6 1.8" /><path d="M11 9.6v6.2M8.7 12.7h4.6" stroke="#3f8fbf" strokeWidth="1.3" /><path d="M5.2 18.6S7.7 15.4 11 15.4s5.8 3.2 5.8 3.2-2.5 3.2-5.8 3.2-5.8-3.2-5.8-3.2z" fill="#fff8dd" stroke="#3f6fa8" strokeWidth="1.2" /><circle cx="11" cy="18.6" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,

  // Import image: a blue picture frame with a green ridge, amber down arrow.
  bimImportImage: <><rect x="3" y="4" width="15" height="11" rx="1.2" fill="#d6ecf8" stroke="#3e78b2" /><circle cx="7" cy="8" r="1.5" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /><path d="M18 13.5 14 9.5 9 14.5" fill="none" stroke="#4c9f70" strokeWidth="1.5" /><path d="M18.5 15.5v5M16.3 18.3 18.5 20.5l2.2-2.2" fill="none" stroke="#d9822b" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" /></>,

  // Attach DGN: a beige drawing sheet with teal linework and a blue clip.
  bimAttachDgn: <><rect x="3.5" y="4" width="14" height="15" rx="1.2" fill="#f4efe4" stroke="#7a4a24" /><path d="M6.5 8 9.5 12l3-4.5M6.5 15.5h8" fill="none" stroke="#2f8f9d" strokeWidth="1.3" /><rect x="14.5" y="12" width="6.5" height="8" rx="1" fill="#d6ecf8" stroke="#3e78b2" strokeWidth=".9" /><path d="M17.8 13.4v3.4a1.4 1.4 0 0 0 2.8 0v-2.2" fill="none" stroke="#3f6fa8" strokeWidth="1.1" strokeLinecap="round" /></>,

  // Project browser: a window whose tree rows carry green/amber nodes and a
  // small building preview on the right.
  bimBrowse: <><rect x="3" y="4" width="18" height="16" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><rect x="3" y="4" width="18" height="3.6" rx="1" fill="#d6ecf8" stroke="#4a6e91" strokeWidth=".9" /><path d="M6.5 11h4M6.5 14h6" stroke="#a08c6c" strokeWidth="1.1" /><path d="M9 10v5" stroke="#7f9ab3" strokeWidth="1" /><circle cx="6.2" cy="11" r="1" fill="#4c9f70" stroke="#2f6f4a" strokeWidth=".4" /><circle cx="6.2" cy="14" r="1" fill="#e5a93d" stroke="#8a6208" strokeWidth=".4" /><path d="M14.5 17V11l2.8-1.4L20 11v6" fill="#e8dcc8" stroke="#3f6fa8" strokeWidth="1.1" /><rect x="16.5" y="14" width="2" height="3" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /></>,

  // Material takeoff: a clipboard sheet with a gold clip, an amber check badge
  // and a small blue takeoff block.
  bimMaterialTakeoff: <><rect x="3.5" y="4" width="13" height="16.5" rx="1.2" fill="#f4f1ea" stroke="#4a6e91" /><rect x="6" y="2.8" width="8" height="3" rx="1" fill="#d9a441" stroke="#7a5a1e" strokeWidth=".8" /><path d="M6 9.5h8M6 12.3h5.5" stroke="#8a9bab" strokeWidth="1.1" /><path d="M15.5 18 21 15l.5 4-5.5 3z" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth=".9" /><path d="M6 15.5h3.5M6 18h2.5" stroke="#a08c6c" strokeWidth="1.1" /><circle cx="18" cy="10" r="3.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".9" /><path d="M16.7 10l1 1 1.7-1.8" fill="none" stroke="#6b4a08" strokeWidth="1.1" /></>,

  // Link-model variants: a mixed-grey two-module building with an amber chain,
  // and an IFC-style sheet feeding a beige model with a green arrow and spark.
  bimLinkRevitModel: <><rect x="3" y="9" width="8" height="11" rx=".8" fill="#d6ecf8" stroke="#3f6fa8" /><path d="M3 13h8M3 16.5h8M7 9v11" stroke="#7f9ab3" strokeWidth="1" /><rect x="10" y="4" width="7" height="9" rx=".8" fill="#e8dcc8" stroke="#7a4a24" /><path d="M10 7.5h7M10 10.5h7M13.5 4v9" stroke="#a08c6c" strokeWidth=".9" /><path d="M18.5 14.5h1.8a2.3 2.3 0 0 1 0 4.6h-1.8M18.5 19.1h-1.8a2.3 2.3 0 0 1 0-4.6h1.8" fill="none" stroke="#d9822b" strokeWidth="1.4" /><path d="M18.5 14.5v4.6" stroke="#8f4f1a" strokeWidth="1" /></>,
  bimLinkIfcModel: <><path d="M4 3.5h7.5l4 4v6H4z" fill="#d6ecf8" stroke="#3f5f7e" /><path d="M11.5 3.5v4h4" fill="#eef3f7" stroke="#3f5f7e" strokeWidth=".9" /><path d="M6.5 9h4.5M6.5 11.5h3" stroke="#7f9ab3" strokeWidth="1" /><path d="M9 18.5V13l5-2.5 5 2.5v5.5" fill="#e8dcc8" stroke="#3f6fa8" strokeWidth="1.1" /><rect x="12" y="15.5" width="3" height="3" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /><path d="M5 16.5h5.5M8.7 14.8 10.8 16.5 8.7 18.2" fill="none" stroke="#4c9f70" strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" /><path d="M19 4.5 19.5 6.1 21.1 6.6 19.5 7.1 19 8.7 18.5 7.1 16.9 6.6 18.5 6.1z" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /></>,

  // Walkthrough: a dashed camera path from an amber origin to a blue camera.
  bimWalkthrough: <><path d="M4 19c4-1 5-4 4.5-7S7 6 11 5" fill="none" stroke="#3f6fa8" strokeWidth="1.8" strokeDasharray="2.4 1.8" strokeLinecap="round" /><path d="M11 5l3.2 0-1.4 2.2 2.2 1.4" fill="none" stroke="#d9822b" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /><rect x="14" y="11" width="6.5" height="5" rx="1" fill="#c9d8e6" stroke="#3f5f7e" /><path d="M20.5 13 22.5 12v3.2L20.5 14z" fill="#7f9ab3" stroke="#3f5f7e" strokeWidth=".7" /><circle cx="16" cy="13.5" r="1.2" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /><circle cx="4" cy="19" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /></>,

  // Duplicate view: two overlapping view frames, the front one carrying a
  // gold plus badge.
  bimDuplicateView: <><rect x="3" y="4" width="11" height="9" rx="1" fill="#eef3f7" stroke="#3f6fa8" /><path d="M6 7h5M6 9.5h3" stroke="#7f9ab3" strokeWidth="1" /><rect x="9.5" y="10.5" width="11" height="9.5" rx="1" fill="#d6ecf8" stroke="#3e78b2" /><path d="M12.5 14h5M12.5 16.5h3.5" stroke="#3f6fa8" strokeWidth="1.1" /><circle cx="18.5" cy="17.8" r="2.6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /><path d="M18.5 16.6v2.4M17.3 17.8h2.4" stroke="#8a6208" strokeWidth="1" /></>,

  // Viewports: a sheet split into blue, beige and teal panes.
  bimViewports: <><rect x="3" y="4" width="18" height="16" rx="1.2" fill="#f4f1ea" stroke="#4a6e91" /><rect x="4.8" y="5.8" width="7" height="5.5" rx=".6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth=".9" /><rect x="12.8" y="5.8" width="6.4" height="5.5" rx=".6" fill="#e8dcc8" stroke="#7a4a24" strokeWidth=".9" /><rect x="4.8" y="12.5" width="14.4" height="5.8" rx=".6" fill="#cfe6ea" stroke="#2f8f9d" strokeWidth=".9" /><path d="M6.5 15.5h6" stroke="#2f8f9d" strokeWidth="1" /><circle cx="14.5" cy="8.4" r="1.3" fill="#f2c94c" stroke="#8a6208" strokeWidth=".5" /></>,

  // Domain tray: a window with a blue docked side column and an amber card.
  bimDomainTray: <><rect x="3" y="4.5" width="18" height="15" rx="1.5" fill="#eef3f7" stroke="#4a6e91" /><rect x="14" y="4.5" width="7" height="15" rx="1.2" fill="#d6ecf8" stroke="#3f6fa8" strokeWidth="1.1" /><path d="M16.5 9h2.5M16.5 12h2.5M16.5 15h2.5" stroke="#3f6fa8" strokeWidth="1.1" /><rect x="5.5" y="8" width="6" height="3.5" rx=".6" fill="#f2c94c" stroke="#8a6208" strokeWidth=".7" /><path d="M5.5 14.5h6" stroke="#7f9ab3" strokeWidth="1.2" /></>,

  // Visibility/Graphics: a blue layer stack with an amber-edged eye beneath.
  bimVisibility: <><path d="M12 3.5 3 7.7l9 4.2 9-4.2z" fill="#d6ecf8" stroke="#3e78b2" /><path d="M4 10.9l8 3.8 8-3.8" fill="none" stroke="#d9822b" strokeWidth="1.4" /><path d="M5.5 18.6S8 15.8 12 15.8s6.5 2.8 6.5 2.8-2.5 2.8-6.5 2.8-6.5-2.8-6.5-2.8z" fill="#fff8dd" stroke="#3f6fa8" strokeWidth="1.2" /><circle cx="12" cy="18.6" r="1.7" fill="#f2c94c" stroke="#8a6208" strokeWidth=".6" /></>,

  // Isolate selection: a dashed blue marquee holding one gold selected block
  // and a greyed neighbour.
  bimIsolateSelection: <><rect x="3" y="4" width="18" height="16" rx="1.2" fill="none" stroke="#3f6fa8" strokeWidth="1.4" strokeDasharray="2.6 1.8" /><rect x="5.5" y="7" width="6" height="4.5" rx=".7" fill="#c9d2da" stroke="#8a9bab" strokeWidth=".9" /><rect x="13" y="13.5" width="5.5" height="4.5" rx="1" fill="#f2c94c" stroke="#8a6208" strokeWidth="1" /><circle cx="15.7" cy="15.7" r="1" fill="#fff8dd" stroke="#8a6208" strokeWidth=".5" /><path d="M5.5 15.5h5" stroke="#a9bccd" strokeWidth="1.1" strokeDasharray="1.6 1.4" /></>,

  // Unhide all: the blue eye with an amber iris and a green check badge.
  bimUnhideAll: <><path d="M4.2 11.6S7.3 6.4 12 6.4s7.8 5.2 7.8 5.2S16.7 16.8 12 16.8 4.2 11.6 4.2 11.6z" fill="#eef3f7" stroke="#3f6fa8" strokeWidth="1.4" /><circle cx="12" cy="11.6" r="2.5" fill="#f2c94c" stroke="#8a6208" strokeWidth=".8" /><circle cx="17.8" cy="18" r="3.2" fill="#4c9f70" stroke="#2f6f4a" strokeWidth=".9" /><path d="M16.4 18l1 1 1.9-2" fill="none" stroke="#eef7f0" strokeWidth="1.3" /><path d="M4 20h8" stroke="#a9bccd" strokeWidth="1.3" strokeDasharray="2 1.6" /></>,

  // Parameters: a blue-headed window with two slider rows (blue and orange)
  // and a gold gear badge.
  bimParameters: <><rect x="3.5" y="4" width="17" height="15" rx="1.5" fill="#f4f1ea" stroke="#4a6e91" /><rect x="3.5" y="4" width="17" height="3.6" rx="1" fill="#d6ecf8" stroke="#4a6e91" strokeWidth=".9" /><path d="M6.5 11h8M6.5 14h8" stroke="#8a9bab" strokeWidth="1.1" /><circle cx="8.5" cy="11" r="1.4" fill="#3f6fa8" stroke="#2f5f8a" strokeWidth=".5" /><circle cx="12.5" cy="14" r="1.4" fill="#d9822b" stroke="#8f4f1a" strokeWidth=".5" /><circle cx="18.5" cy="16.5" r="3" fill="#f2c94c" stroke="#8a6208" strokeWidth=".9" /><path d="M18.5 14.4v1M18.5 17.6v1M16.4 16.5h1M19.6 16.5h1" stroke="#8a6208" strokeWidth="1" /></>,

  // Block list: a blue/teal block and a beige rounded block beside list rules.
  bimBlockList: <><rect x="3" y="4.5" width="18" height="15" rx="1.4" fill="#eef3f7" stroke="#4a6e91" /><rect x="5.5" y="7" width="5" height="4" rx=".6" fill="#d6ecf8" stroke="#3e78b2" strokeWidth=".9" /><rect x="5.5" y="13" width="5" height="4" rx="1.2" fill="#cfe6ea" stroke="#2f8f9d" strokeWidth="1" /><path d="M12.5 8h6M12.5 10h4M12.5 15h6M12.5 17h4" stroke="#8a9bab" strokeWidth="1.1" /></>,
};

/** Every icon the chrome can draw, derived from the name map above. */
export type IconName = keyof typeof P;

/** One chrome glyph: the name, its box size and an optional accessible title. */
export interface IconProps extends Omit<SVGProps<SVGSVGElement>, 'name' | 'title'> {
  /** A name from the icon set; an unknown name renders the `dot` fallback. */
  readonly name: IconName;
  /** Box size in CSS px (the grid is a 24 viewBox). */
  readonly size?: number;
  /** When set, the glyph is announced: it becomes `role="img"` with a title. */
  readonly title?: string;
}

export function Icon({ name, size = 20, className, title, ...rest }: IconProps) {
  const paths: ReactNode = P[name] ?? P.dot;
  return (
    <svg
      className={['icon', className].filter(Boolean).join(' ')}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden={title ? undefined : 'true'}
      role={title ? 'img' : undefined}
      focusable="false"
      {...rest}
    >
      {title ? <title>{title}</title> : null}
      {paths}
    </svg>
  );
}
