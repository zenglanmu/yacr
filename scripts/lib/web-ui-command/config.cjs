'use strict';

/*
 * Paths and pinned expectations of `scripts/web-ui-command-case.cjs`, kept in its
 * own module so every code file stays under the 500-line bound.
 *
 * `REPO_ROOT` is the repository the entry script lives in: this file sits at
 * `scripts/lib/web-ui-command/`, three levels below it.
 */

const path = require('node:path');

const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');

/** The desktop viewport this case runs at (the command line exists there). */
const COMMAND_VIEWPORT = Object.freeze({ width: 1280, height: 800 });

/**
 * The zoom step the `ZOOMIN` selector applies
 * (`cad_ui_core::session::ZOOM_IN_FACTOR`), mirrored here only to predict the
 * measured scale.
 */
const ZOOM_IN_FACTOR = 1.25;

/**
 * The drawing the `OPEN` case picks, as an **absolute** path (Playwright's
 * `setInputFiles` never resolves relative paths).
 *
 * `fixtures/dwg/synthetic-four-lines.dwg` is the only DWG in the repository
 * (20 755 bytes, four LINE entities). The production page now starts on its
 * start panel with no document, so this case opens that fixture once through the
 * real picker before the command assertions. That is deliberate: the case then
 * proves the *command* path
 * (picker -> bytes -> `open_bytes` -> replaced document) without depending on an
 * external sample, and `importCount` is what distinguishes the re-open of the same
 * bytes from no open at all.
 */
const OPEN_DWG = path.join(REPO_ROOT, 'fixtures', 'dwg', 'synthetic-four-lines.dwg');

/** The label the session reports after opening {@link OPEN_DWG}. */
const OPEN_DWG_LABEL = path.basename(OPEN_DWG);

/** The four LINE entities that fixture holds (`app-web`'s shell tests say 4). */
const OPEN_DWG_ENTITY_COUNT = 4;

/**
 * Where the two `LINE` picks land, as fractions of the CAD partition.
 *
 * Inside the canvas, away from the corners: a pick outside the viewport would be
 * clamped by the session (or refused), and the point of the step is the accepted
 * click, not the clamp.
 */
const LINE_PICKS = Object.freeze([
  Object.freeze({ fx: 0.40, fy: 0.45 }),
  Object.freeze({ fx: 0.62, fy: 0.55 }),
]);

const FIELD_ID = 'cad-command';

module.exports = {
  REPO_ROOT,
  COMMAND_VIEWPORT,
  ZOOM_IN_FACTOR,
  OPEN_DWG,
  OPEN_DWG_LABEL,
  OPEN_DWG_ENTITY_COUNT,
  LINE_PICKS,
  FIELD_ID,
};
