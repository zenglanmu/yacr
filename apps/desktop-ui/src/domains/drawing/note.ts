// The `DRAWNOTE` write line used by the panel and its tests.
//
// Paper coordinates plus free text. The host owns the layer/style defaults; the
// panel rejects empty or oversized text and non-finite coordinates up front.
export function drawNoteCommand(
  x: string | number,
  y: string | number,
  text: string,
): string | null {
  const position = [x, y].map(value => (typeof value === 'number' ? value : Number(value)));
  if (position.some(value => !Number.isFinite(value))) return null;
  const note = text.trim();
  if (note === '' || note.length > 256 || /[\u0000-\u001f]/.test(note)) return null;
  return `DRAWNOTE ${position[0]} ${position[1]} ${note}`;
}
