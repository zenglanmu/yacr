// The layers palette's one error line and its non-table states, split out of
// `LayersPalette.tsx` so that file stays under the code-file ceiling: the first
// read's skeleton, the not-ready/empty/search-empty sentences and the single
// refusal affordance. All copy comes from the catalog; the host's raw words stay
// in the tooltip.
import React from 'react';
import { useI18n } from '../context.ts';
import { SKELETON_ROWS } from '../layers/layer-palette.ts';

export interface LayersPaletteStatusProps {
  /** The one worded refusal (a local blank name, a refused write, a failed read). */
  readonly message: string | null;
  /** The panel's own refusal code, when the message is its own sentence. */
  readonly draftError: string | null;
  /** The host's raw refusal, kept as the tooltip for a code with no sentence. */
  readonly errorReason: string | null;
  readonly firstRead: boolean;
  readonly phase: string;
  readonly rowCount: number;
}

export function LayersPaletteStatus({
  message,
  draftError,
  errorReason,
  firstRead,
  phase,
  rowCount,
}: LayersPaletteStatusProps) {
  const { t } = useI18n();
  return (
    <>
        {message ? (
          // One affordance for every refusal: a blank name this panel refused, a
          // write the host refused (its stable code, in the catalog's words) or a
          // failed read. A host refusal keeps its raw words in the tooltip, so a
          // code with no sentence is still reported verbatim.
          <p className="layers__error" role="alert" title={draftError ? undefined : errorReason ?? undefined}>
            {message}
          </p>
        ) : null}

        {firstRead ? (
          <div className="layers__skeleton" aria-hidden="true">
            {SKELETON_ROWS.map(index => <span key={index} />)}
          </div>
        ) : null}

        {!firstRead && phase === 'waiting' ? (
          <p className="palette__empty">{t('host.poll_not_ready')}</p>
        ) : null}

        {!firstRead && phase === 'empty' ? (
          <p className="palette__empty">{t('layers.empty')}</p>
        ) : null}

        {!firstRead && phase === 'ready' && rowCount === 0 ? (
          <p className="palette__empty">{t('layers.no_matches')}</p>
        ) : null}
    </>
  );
}
