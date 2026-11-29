// Shared inline metrics for the popup overlay and its dialogs.
//
// The implementations live in the two sibling modules (the dialog chrome and the
// Options surfaces); this file stays the module's public entry point so every
// existing importer keeps compiling.
export * from './popup-layout-dialog.ts';
export * from './popup-layout-options.ts';
