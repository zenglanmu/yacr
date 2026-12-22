// Pure reader for the Model Info > Credits page.
//
// The page lists only the document's real stored author string
// (`cad_status.documentProperties.author`). There is no fabricated account,
// e-mail or contributor list: a missing or blank author stays in the neutral
// empty state, and the claim button has no backing store. The author string is
// returned verbatim so the page never rewrites what the document stores.
import type { CadDocumentProperties } from '../../cad/cad-status-shape.ts';

/** The host fields the Credits page reads. */
export interface ModelInfoCreditsSource {
  readonly documentLabel?: string | null;
  readonly loading?: boolean;
  readonly documentProperties?: Pick<CadDocumentProperties, 'author'> | null;
}

export type ModelInfoCreditsState = 'loading' | 'no-document' | 'empty' | 'author';

export interface ModelInfoCreditsView {
  readonly state: ModelInfoCreditsState;
  /** The stored author string, verbatim; `null` when absent or blank. */
  readonly author: string | null;
}

function nonEmpty(value: string | null | undefined): boolean {
  return typeof value === 'string' && value.trim().length > 0;
}

function storedAuthor(value: unknown): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value : null;
}

/**
 * Resolve the Credits view from the real status.
 *
 * Order of precedence: a loading document reports `loading`; a missing
 * document label reports `no-document`; a stored non-blank author reports
 * `author` with the exact string; anything else (no properties block, a null
 * author or a blank author) reports `empty`.
 */
export function modelInfoCredits(
  source: ModelInfoCreditsSource | null | undefined,
): ModelInfoCreditsView {
  if (source?.loading === true) return { state: 'loading', author: null };
  if (!nonEmpty(source?.documentLabel)) return { state: 'no-document', author: null };
  const author = storedAuthor(source?.documentProperties?.author);
  return author === null
    ? { state: 'empty', author: null }
    : { state: 'author', author };
}
