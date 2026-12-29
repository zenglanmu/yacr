// A source map for the reversible MTEXT model in `text-format-edit.ts`.
//
// `text-format-edit.ts` addresses the decoded plain text, but the dialog has two
// editable surfaces: the raw markup textarea and the read-only plain text
// textarea. A selection made on either surface has to be translated to the
// plain range the formatting writer understands, and a formatting edit has to
// put the selection back on the surface the person was using. This module owns
// that translation and nothing else.
//
// Every token records its UTF-16 start/end offsets on both sides and one kind:
//
//   * `text`    — one decoded literal character (1 or 2 UTF-16 units);
//   * `atomic`  — an escape or unknown code that decodes to fixed text
//                 (`\{`, `\~`, `%%d`, `\U+XXXX`, `^I`, `\Z`);
//   * `stack`   — one `\S…;` stack, whose plain text is `num<sep>den`;
//   * `break`   — one paragraph break (`\P`, `\p`, `\p;`, `\N`, `^J`, `\n`);
//   * `opaque`  — a zero-plain-width code (`\X`, `\T…;`, `\B…;`, `\p…;`, `^M`);
//   * `zero`    — a style/group token (`\L`, `\C…;`, `\f…;`, `{`, `}`).
//
// The grammar mirrors `text-format-edit.ts`'s scanner token for token so the
// two modules never disagree about where a token starts or ends. Malformed
// markup is reported, never guessed: a selection cannot be mapped through it.
//
// A selection that starts or ends inside a control code, an escape, a stack,
// an opaque token or a surrogate pair is refused with `split_atom` /
// `split_surrogate`; it is never expanded or shrunk to the nearest token. A
// selection with no plain text behind it is refused with `no_text_in_range`.
// Pure: no React, no host, no catalog.
import type { MtextStack } from './text-format.ts';
import { DECIMAL, INTEGER, integerInRange, parseDecimal, plainSelectionToRaw, rawSelectionToPlain, scanMtextSource, splitFraction, splitRelative, validateSpan } from "./token-kind.ts";
import type { MtextMapReason, MtextMapResult, MtextMapToken, MtextMapTokenKind, MtextSourceMap } from "./token-kind.ts";
export { plainSelectionToRaw, rawSelectionToPlain, scanMtextSource } from "./token-kind.ts";
export type { MtextMapReason, MtextMapResult, MtextMapToken, MtextMapTokenKind, MtextSourceMap } from "./token-kind.ts";
