// The import-budget row of the Options control table.
//
// Split out of `options.ts` so both files stay inside the code-file gate. The
// table splices this list into the official Open and Save page (an import is a
// file-open step; the official Files page is support-file paths), so the
// rendering order is still declared in exactly one place.

import type { OptionField } from './unit-fields.ts';

/** The `openSave` tab's import rows, in rendering order. */
export const IMPORT_FIELDS: readonly OptionField[] = Object.freeze<OptionField[]>([
  {
    // The connector's stored edge-segment budget (ADR-0049 D5). One import may
    // emit this many 2-point edge segments before it is refused **by name**
    // (`import.skp.limits_exceeded`) rather than truncated. The host stores it
    // under `import.maxMeshEdges`; the write key and the snapshot field are the
    // same camelCase spelling, and the host re-validates the range.
    id: 'importMaxMeshEdges',
    tab: 'openSave',
    kind: 'number',
    wire: 'importMaxMeshEdges',
    key: 'importMaxMeshEdges',
    min: 100_000,
    max: 100_000_000,
    unitKey: 'options.unit.segments',
    labelKey: 'options.field.importMaxMeshEdges',
    helpKey: 'options.help.importMaxMeshEdges',
  },
]);
