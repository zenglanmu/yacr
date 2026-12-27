// The `DRAWNOTE` write line used by the panel and its tests.
//
// Paper coordinates plus free text, with an optional leader target
// (`LEADER <tx> <ty>`) and an optional rectangular border (`BORDER` after the
// selector). The host owns the layer/style defaults, the leader geometry and
// the border rectangle; the panel rejects empty or oversized text, non-finite
// coordinates, and half-filled or non-numeric leader targets up front.
export function drawNoteCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
  border = false,
): string | null {
  const position = [x, y].map(value => (typeof value === 'number' ? value : Number(value)));
  if (position.some(value => !Number.isFinite(value))) return null;
  const note = text.trim();
  if (note === '' || note.length > 256 || /[\u0000-\u001f]/.test(note)) return null;
  const selector = border ? 'DRAWNOTE BORDER' : 'DRAWNOTE';
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) {
    return `${selector} ${position[0]} ${position[1]} ${note}`;
  }
  if (!hasLeaderX || !hasLeaderY) return null;
  const target = [leaderX, leaderY].map(value =>
    typeof value === 'number' ? value : Number(value.trim()),
  );
  if (target.some(value => !Number.isFinite(value))) return null;
  return `${selector} ${position[0]} ${position[1]} LEADER ${target[0]} ${target[1]} ${note}`;
}
