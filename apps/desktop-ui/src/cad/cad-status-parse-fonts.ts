// Strict validation of the additive `cad_status.fonts` block.
//
// The block is the host's real font report in the exact `cad_fonts` answer
// shape (`FontsAnswer`), projected onto the status so the Text Style dialog
// reads one validated snapshot instead of a second IPC. It is optional: an
// older host omits it and the dialog keeps free-text font entry. When present
// it is validated exactly like `cad_fonts`, and a malformed block refuses the
// whole status instead of reaching the UI as a guessed font list.
import { parseFontsAnswer } from '../fonts/fonts.ts';

/** Validate one present `cad_status.fonts` block; throws `CAD_STATUS_INVALID`. */
export function parseStatusFonts(value: unknown): void {
  try {
    parseFontsAnswer(value);
  } catch {
    throw Error('CAD_STATUS_INVALID');
  }
}
