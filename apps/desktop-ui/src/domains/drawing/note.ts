// The `DRAWNOTE` write line used by the panel and its tests.
//
// Paper coordinates plus free text, with an optional leader target
// (`LEADER <tx> <ty>`), an optional rectangular border (`BORDER` after the
// selector) plus an optional text height (`HEIGHT <mm>`), an optional text
// rotation (`ANGLE <deg>`) and an optional horizontal text alignment
// (`JUSTIFY LEFT|CENTER|RIGHT`) plus an optional border padding
// (`PADDING <mm>`) and an optional border outline style
// (`BORDER BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON` right after the
// optional `BORDER`), all after the leader and before the text; the command
// line accepts the keywords in any order, each at most once, while this helper
// emits the canonical height-then-angle-then-justify-then-padding order. The
// host owns the layer/style defaults, the leader geometry and the border
// outline; the panel rejects empty or oversized text, non-finite coordinates,
// half-filled or non-numeric leader targets, a height outside (0, 1000] or
// non-finite, an angle that is not finite, a justification other than `left`,
// `center` or `right`, a padding outside [0, 1000] or non-finite, and a border
// style other than the six tokens (or a style without a border) up front.
//
// `TEXT` is the host's literal-text marker: because a plain note starting with
// `HEIGHT`, `ANGLE`, `JUSTIFY` or `PADDING` enters the keyword form and a bare
// `TEXT` would be eaten as the marker, this helper emits an extra `TEXT `
// prefix whenever the first word of the note (case-insensitive) is `HEIGHT`,
// `ANGLE`, `JUSTIFY`, `PADDING` or `TEXT`. Other notes keep their legacy
// output verbatim.
export function drawNoteCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
  border = false,
  height: string | number = '',
  angle: string | number = '',
  justify = '',
  padding: string | number = '',
  borderShape = '',
): string | null {
  const position = [x, y].map(value => (typeof value === 'number' ? value : Number(value)));
  if (position.some(value => !Number.isFinite(value))) return null;
  const note = text.trim();
  if (note === '' || note.length > 256 || /[\u0000-\u001f]/.test(note)) return null;
  const literal = /^(?:height|angle|justify|padding|text)(?:\s|$)/i.test(note) ? 'TEXT ' : '';
  const shape = borderShape.trim().toUpperCase();
  if (shape !== '' && !['BOX', 'CIRCLE', 'TRIANGLE', 'HEXAGON', 'DIAMOND', 'PENTAGON'].includes(shape)) {
    return null;
  }
  if (shape !== '' && !border) return null;
  const selector = border
    ? shape === '' || shape === 'BOX'
      ? 'DRAWNOTE BORDER'
      : `DRAWNOTE BORDER ${shape}`
    : 'DRAWNOTE';
  const hasHeight = !(typeof height === 'string' && height.trim() === '');
  let heightPart = '';
  if (hasHeight) {
    const value = typeof height === 'number' ? height : Number(height.trim());
    if (!Number.isFinite(value) || value <= 0 || value > 1000) return null;
    heightPart = ` HEIGHT ${value}`;
  }
  const hasAngle = !(typeof angle === 'string' && angle.trim() === '');
  let anglePart = '';
  if (hasAngle) {
    const value = typeof angle === 'number' ? angle : Number(angle.trim());
    if (!Number.isFinite(value)) return null;
    anglePart = ` ANGLE ${value}`;
  }
  let justifyPart = '';
  if (justify.trim() !== '') {
    const alignment = justify.trim().toUpperCase();
    if (alignment !== 'LEFT' && alignment !== 'CENTER' && alignment !== 'RIGHT') return null;
    justifyPart = ` JUSTIFY ${alignment}`;
  }
  const hasPadding = !(typeof padding === 'string' && padding.trim() === '');
  let paddingPart = '';
  if (hasPadding) {
    const value = typeof padding === 'number' ? padding : Number(padding.trim());
    if (!Number.isFinite(value) || value < 0 || value > 1000) return null;
    paddingPart = ` PADDING ${value}`;
  }
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) {
    return `${selector} ${position[0]} ${position[1]}${heightPart}${anglePart}${justifyPart}${paddingPart} ${literal}${note}`;
  }
  if (!hasLeaderX || !hasLeaderY) return null;
  const target = [leaderX, leaderY].map(value =>
    typeof value === 'number' ? value : Number(value.trim()),
  );
  if (target.some(value => !Number.isFinite(value))) return null;
  return `${selector} ${position[0]} ${position[1]} LEADER ${target[0]} ${target[1]}${heightPart}${anglePart}${justifyPart}${paddingPart} ${literal}${note}`;
}
