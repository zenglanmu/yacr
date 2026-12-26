// The `DRAWNOTE` write line used by the panel and its tests.
//
// Paper coordinates plus free text, with an optional leader target
// (`LEADER <tx> <ty>`). The host owns the layer/style defaults and the leader
// geometry; the panel rejects empty or oversized text, non-finite coordinates,
// and half-filled or non-numeric leader targets up front.
export function drawNoteCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const position = [x, y].map(value => (typeof value === 'number' ? value : Number(value)));
  if (position.some(value => !Number.isFinite(value))) return null;
  const note = text.trim();
  if (note === '' || note.length > 256 || /[\u0000-\u001f]/.test(note)) return null;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) {
    return `DRAWNOTE ${position[0]} ${position[1]} ${note}`;
  }
  if (!hasLeaderX || !hasLeaderY) return null;
  const target = [leaderX, leaderY].map(value =>
    typeof value === 'number' ? value : Number(value.trim()),
  );
  if (target.some(value => !Number.isFinite(value))) return null;
  return `DRAWNOTE ${position[0]} ${position[1]} LEADER ${target[0]} ${target[1]} ${note}`;
}
