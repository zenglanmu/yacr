// The frozen `cad_status` snapshot: its wire types, the runtime validator the
// chrome runs on every poll, and the import-progress/cancel affordances. The
// implementations live in the sibling modules below; this file stays the module's
// public entry point so every existing importer keeps compiling.
//
// The types are the host's own wire shape (`cad_ui_core::session::status`,
// serialized with `camelCase` except the two documented snake_case overrides
// `tool.awaiting_text` and `tool.text_prefill`). The validator is deliberately
// **narrower** than the type: it enforces exactly the fields the chrome cannot
// proceed without, and tolerates the additive blocks an older host may omit, so
// those are typed optional; a malformed payload throws `CAD_STATUS_INVALID`.
export type {
  CadImportProgress,
  CadOpenProgress,
  CadOpenSummary,
  ImportProgressView,
} from './open-progress.ts';
export type {
  CadActiveSpace,
  CadBomRow,
  CadDrawingBom,
  CadRevisionStatus,
  CadLayoutTab,
  CadStatusViewport,
  CadTitleField,
} from './drawing-status.ts';
export * from './cad-status-types.ts';
export * from './cad-status-drawing.ts';
export * from './cad-status-shape.ts';
export * from './quick-properties-config.ts';
export * from './cad-status-parse.ts';
export * from './cad-status-import.ts';
export type { CadSceneLoad, SceneLoadView } from './scene-load.ts';
export { parseSceneLoad, sceneLoadView } from './scene-load.ts';
export type { CadMake2DProgress, Make2DProgressView } from './make2d-progress.ts';
export { parseMake2DProgress, make2dProgressView } from './make2d-progress.ts';
export type {
  CadPointCloudAttachProgress,
  PointCloudAttachProgressView,
} from './pointcloud-progress.ts';
export {
  parsePointCloudAttachProgress,
  pointCloudAttachProgressView,
} from './pointcloud-progress.ts';
