// The pure Extruded Cut command line used by the part panel.
//
// `EXTRUDECUT` is the host's selection-based command: it extrudes the selected
// closed planar profile through the selected exact solid (through-all; the
// distance and direction come from the target's display bounds and the profile
// plane) and subtracts the cutter in one transaction. The host accepts no
// payload (`extrudecut.payload` refuses any argument), so this builder emits
// the bare command and has no depth parameter. A future host depth grammar
// extends this one function rather than adding a second IPC path.

/** The host `EXTRUDECUT` line: bare, because the current selection is the whole input. */
export function extrudeCutCommand(): string {
  return 'EXTRUDECUT';
}
