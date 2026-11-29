// The router vocabulary the desktop contract tests load.
//
// Mirrors `cad_ui_core::session::admissible_names()` (canonical `CommandId`
// selectors, interaction-only measurement/zoom selectors, then aliases).
// NEW/SAVE/PLOT are present because the router accepts them, and so are their
// aliases — the chrome no longer excludes them: the host's `canNew`/`canSave`/
// `canPlot` booleans decide. CLOSE is the document-scoped "end this drawing"
// selector the doc tab, File tab and command line share (the Rust lane adds it
// to the router table; this mirror never proves the host advertises it). `SNAP`
// is **present**: it is AutoCAD's grid snap
// (F9), a real selector of its own (`CommandId::ToggleSnapGrid`) with the
// `SNAPUNIT` spacing sysvar. It is a different feature from object snap
// (`OSNAP`), which stays the F3 toggle.
import { HOST_NAMES_HEAD } from './helpers-host-names-a.ts';
import { HOST_NAMES_TAIL } from './helpers-host-names-b.ts';

export const HOST_NAMES: string[] = [...HOST_NAMES_HEAD, ...HOST_NAMES_TAIL];
