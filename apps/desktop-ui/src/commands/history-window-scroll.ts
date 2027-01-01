// Scroll arithmetic for the F2 command history text window.
//
// The window's `<pre>` is a plain scroll container; PageUp/PageDown/Home/End
// are handled explicitly so the keys move that container (not the page) even
// when the focus is on the window's title/close button. Pure numbers in, one
// next `scrollTop` out — no DOM, no React, so the clamping rules are testable
// without a browser.
export interface HistoryWindowScrollMetrics {
  readonly scrollTop: number;
  readonly scrollHeight: number;
  readonly clientHeight: number;
}

/**
 * The next `scrollTop` for one paging key, or `null` when the key is not a
 * paging key of this window.
 *
 * `max` is clamped to 0 so a short log (no overflow) is a stable no-op rather
 * than a negative offset. One page is 90% of the visible height, which keeps a
 * line of context on screen when the reader pages through a long log.
 */
export function commandHistoryScrollTarget(
  key: string,
  metrics: HistoryWindowScrollMetrics,
): number | null {
  const max = Math.max(0, metrics.scrollHeight - metrics.clientHeight);
  const page = Math.max(1, metrics.clientHeight * 0.9);
  if (key === 'Home') return 0;
  if (key === 'End') return max;
  if (key === 'PageUp') return Math.max(0, metrics.scrollTop - page);
  if (key === 'PageDown') return Math.min(max, metrics.scrollTop + page);
  return null;
}
