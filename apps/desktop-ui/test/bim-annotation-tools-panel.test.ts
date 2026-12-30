// The BIM annotation-tools panel: pure command construction + component source
// contract. The host owns the annotation geometry, the document semantics and
// every semantic refusal; these tests pin only the line the panel emits per
// group, the input gates, the keynote key contract and the source-level facts
// a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ANNOTATION_TOOLS_INVALID_KEY,
  ANNOTATION_TAG_NAME_MAX_CHARS,
  KEYNOTE_KEY_MAX_CHARS,
  annotationTagCommand,
  annotationTagInputError,
  annotationTagName,
  areaBoundaryCommand,
  areaBoundaryInputError,
  areaTagCommand,
  areaTagInputError,
  isSignedDecimal,
  keynoteCommand,
  keynoteInputError,
  keynoteKey,
  keynoteLeaderCommand,
  keynoteLeaderInputError,
  propertyLineCommand,
  propertyLineInputError,
  roomSeparatorCommand,
  roomSeparatorInputError,
  roomTagCommand,
  roomTagInputError,
  spaceTagCommand,
  spaceTagInputError,
  spotCoordinateCommand,
  spotCoordinateInputError,
} from '../src/domains/bim/annotation-tools-model.ts';
import { readModule } from './helpers.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '1e-3', '.5', '1.',
  '--1', '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

const PANEL_KEYS = [
  'bim.annotationtools.title',
  'bim.annotationtools.hint',
  'bim.annotationtools.roomseparator',
  'bim.annotationtools.areaboundary',
  'bim.annotationtools.propertyline',
  'bim.annotationtools.keynote',
  'bim.annotationtools.x1',
  'bim.annotationtools.y1',
  'bim.annotationtools.x2',
  'bim.annotationtools.y2',
  'bim.annotationtools.x',
  'bim.annotationtools.y',
  'bim.annotationtools.width',
  'bim.annotationtools.height',
  'bim.annotationtools.key',
  'bim.annotationtools.apply',
  'bim.annotationtools.dx',
  'bim.annotationtools.dy',
  'bim.annotationtools.name',
  'bim.annotationtools.invalid',
];

const SECTION_TITLE_KEYS = [
  'bim.item.keynote_leader',
  'bim.item.spot_coordinate',
  'bim.item.area_tag',
  'bim.item.space_tag',
  'bim.item.room_tag',
];

test('signed decimal validation matches the grammar and rejects non-finite text', () => {
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0', '999999.999']) {
    assert.equal(isSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isSignedDecimal(bad), false, JSON.stringify(bad));
  }
});

test('room separator emits ROOMSEPARATOR <x1> <y1> <x2> <y2>', () => {
  assert.equal(
    roomSeparatorCommand({ x1: '0', y1: '1', x2: '-2.5', y2: '+3' }),
    'ROOMSEPARATOR 0 1 -2.5 +3',
  );
  assert.equal(
    roomSeparatorCommand({ x1: ' 10 ', y1: ' -20.5 ', x2: ' 30 ', y2: ' 40.25 ' }),
    'ROOMSEPARATOR 10 -20.5 30 40.25',
  );
  assert.equal(
    roomSeparatorCommand({ x1: '-100.25', y1: '-0.5', x2: '+0', y2: '-0' }),
    'ROOMSEPARATOR -100.25 -0.5 +0 -0',
  );
  const base = { x1: '0', y1: '1', x2: '2', y2: '3' };
  for (const field of ['x1', 'y1', 'x2', 'y2']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(roomSeparatorCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('area boundary emits AREABOUNDARY <x1> <y1> <x2> <y2>', () => {
  assert.equal(
    areaBoundaryCommand({ x1: '1.5', y1: '-2', x2: '3', y2: '+4.25' }),
    'AREABOUNDARY 1.5 -2 3 +4.25',
  );
  assert.equal(
    areaBoundaryCommand({ x1: ' -0 ', y1: ' 0.5 ', x2: ' -10.25 ', y2: ' 20 ' }),
    'AREABOUNDARY -0 0.5 -10.25 20',
  );
  const base = { x1: '0', y1: '1', x2: '2', y2: '3' };
  for (const field of ['x1', 'y1', 'x2', 'y2']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(areaBoundaryCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('property line emits PROPERTYLINE <x> <y> <width> <height> with positive sizes', () => {
  assert.equal(
    propertyLineCommand({ x: '1', y: '-2.5', width: '3.25', height: '+4' }),
    'PROPERTYLINE 1 -2.5 3.25 +4',
  );
  assert.equal(
    propertyLineCommand({ x: ' 0 ', y: ' 0 ', width: ' 0.0001 ', height: ' 1000000 ' }),
    'PROPERTYLINE 0 0 0.0001 1000000',
  );
  const base = { x: '1', y: '2', width: '3', height: '4' };
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(propertyLineCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
  for (const field of ['width', 'height']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(propertyLineCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
    for (const nonPositive of ['0', '-0', '+0', '0.0', '-0.0', '-1', '-2.5', '-0.0001']) {
      assert.equal(
        propertyLineCommand({ ...base, [field]: nonPositive }),
        null,
        `${field}=${JSON.stringify(nonPositive)} must not be accepted`,
      );
    }
  }
});

test('keynote emits KEYNOTE <x> <y> <key> with a trimmed one-token key', () => {
  assert.equal(keynoteCommand({ x: '1.25', y: '-2.5', key: 'EW-1' }), 'KEYNOTE 1.25 -2.5 EW-1');
  assert.equal(keynoteCommand({ x: ' 0 ', y: ' -0 ', key: '  A1  ' }), 'KEYNOTE 0 -0 A1');
  // Letters, digits and punctuation are accepted unchanged (case preserved);
  // only whitespace and control characters split or poison the token.
  for (const key of ['A1', '1.2', 'EW-1', 'A/B:C', 'k_1', '(x)', '#42', 'a,b;c', '%', '+-#', '.', '/', '-', ',']) {
    assert.equal(keynoteCommand({ x: '1', y: '2', key }), `KEYNOTE 1 2 ${key}`, JSON.stringify(key));
  }
  // Length is counted in characters (code points), matching the host.
  assert.equal(KEYNOTE_KEY_MAX_CHARS, 64);
  assert.equal(keynoteKey('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(keynoteKey('a'.repeat(65)), null);
  assert.equal(keynoteKey('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(keynoteKey('😀'.repeat(65)), null, '65 astral characters are too long');
  // Blank, control characters and internal whitespace are refused.
  for (const bad of [
    '', '   ', '\t\n', 'EW 1', 'EW\t1', 'EW\n1', 'EW\r1', 'EW\u00a01',
    'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
  ]) {
    assert.equal(keynoteKey(bad), null, JSON.stringify(bad));
    assert.equal(keynoteCommand({ x: '1', y: '2', key: bad }), null, JSON.stringify(bad));
  }
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(keynoteCommand({ x: '1', y: '2', key: 'A1', [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('keynote leader emits KEYNOTELEADER <x> <y> <dx> <dy> <key> with a non-zero offset', () => {
  assert.equal(
    keynoteLeaderCommand({ x: '1.25', y: '-2.5', dx: '-10', dy: '+4.5', key: 'EW-1' }),
    'KEYNOTELEADER 1.25 -2.5 -10 +4.5 EW-1',
  );
  assert.equal(
    keynoteLeaderCommand({ x: ' 0 ', y: ' -0 ', dx: ' 3.5 ', dy: ' -0 ', key: ' A1 ' }),
    'KEYNOTELEADER 0 -0 3.5 -0 A1',
  );
  assert.equal(
    keynoteLeaderCommand({ x: '-100.25', y: '-0.5', dx: '+0', dy: '0.25', key: 'k_1' }),
    'KEYNOTELEADER -100.25 -0.5 +0 0.25 k_1',
  );
  // dx == 0 && dy == 0 is a zero-length leader, refused by the host as
  // `keynoteleader.offset`; the front end rejects the same shape.
  for (const [dx, dy] of [
    ['0', '0'], ['0', '-0'], ['-0', '0'], ['+0', '-0'], ['0.0', '0.0'], ['000', '-0.00'],
  ]) {
    assert.equal(
      keynoteLeaderCommand({ x: '1', y: '2', dx, dy, key: 'A1' }),
      null,
      `offset ${JSON.stringify(dx)},${JSON.stringify(dy)} must not be accepted`,
    );
  }
  for (const field of ['x', 'y', 'dx', 'dy']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        keynoteLeaderCommand({ x: '1', y: '2', dx: '3', dy: '4', key: 'A1', [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
  }
  // The key follows the same one-token contract as KEYNOTE.
  for (const key of ['A1', 'EW-1', 'A/B:C', '#42', '😀'.repeat(64)]) {
    assert.equal(
      keynoteLeaderCommand({ x: '1', y: '2', dx: '3', dy: '4', key }),
      `KEYNOTELEADER 1 2 3 4 ${key}`,
      JSON.stringify(key),
    );
  }
  for (const bad of [
    '', '   ', '\t\n', 'a'.repeat(65), '😀'.repeat(65), 'EW 1', 'EW\t1', 'EW\n1',
    'EW\u00a01', 'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
  ]) {
    assert.equal(
      keynoteLeaderCommand({ x: '1', y: '2', dx: '3', dy: '4', key: bad }),
      null,
      JSON.stringify(bad),
    );
  }
});

test('spot coordinate emits SPOTCOORDINATE <x> <y> with signed decimals', () => {
  assert.equal(spotCoordinateCommand({ x: '1.25', y: '-2.5' }), 'SPOTCOORDINATE 1.25 -2.5');
  assert.equal(spotCoordinateCommand({ x: ' 0 ', y: ' -0 ' }), 'SPOTCOORDINATE 0 -0');
  assert.equal(spotCoordinateCommand({ x: '+3', y: '+0.5' }), 'SPOTCOORDINATE +3 +0.5');
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(spotCoordinateCommand({ x: '1', y: '2', [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('area and space tags emit AREATAG/SPACETAG <x> <y> <name...> with signed decimals', () => {
  assert.equal(
    areaTagCommand('1.25', '-2.5', 'Open Office'),
    'AREATAG 1.25 -2.5 Open Office',
  );
  assert.equal(
    areaTagCommand(' +0 ', ' -0 ', '  Kitchen & Dining  '),
    'AREATAG +0 -0 Kitchen & Dining',
  );
  assert.equal(
    spaceTagCommand('-100.25', '+0.5', 'Space 1'),
    'SPACETAG -100.25 +0.5 Space 1',
  );
  assert.equal(
    spaceTagCommand(' 10 ', ' -20 ', '  Room A  '),
    'SPACETAG 10 -20 Room A',
  );
  assert.equal(
    annotationTagCommand('AREATAG', '3', '4', 'Kitchen   &   Dining'),
    'AREATAG 3 4 Kitchen & Dining',
    'internal whitespace runs collapse to one space like the host join',
  );
  assert.equal(
    annotationTagCommand('SPACETAG', '3', '4', 'Open\u00a0Office'),
    'SPACETAG 3 4 Open Office',
  );
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      const args: [string, string, string] = field === 'x' ? [bad, '2', 'Room'] : ['1', bad, 'Room'];
      assert.equal(areaTagCommand(...args), null, `AREATAG ${field}=${JSON.stringify(bad)}`);
      assert.equal(spaceTagCommand(...args), null, `SPACETAG ${field}=${JSON.stringify(bad)}`);
      assert.equal(annotationTagCommand('SPACETAG', ...args), null, `shared ${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('annotation tag names are 1..=64 characters with spaces and no control characters', () => {
  assert.equal(ANNOTATION_TAG_NAME_MAX_CHARS, 64);
  assert.equal(annotationTagName('Kitchen & Dining'), 'Kitchen & Dining');
  assert.equal(annotationTagName('  Open Office  '), 'Open Office');
  assert.equal(annotationTagName('EW-1'), 'EW-1');
  assert.equal(annotationTagName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(annotationTagName('a'.repeat(65)), null);
  assert.equal(annotationTagName('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(annotationTagName('😀'.repeat(65)), null, '65 astral characters are too long');
  // Blank names, control characters and over-long names are refused rather
  // than rewritten; internal spaces are allowed.
  for (const bad of [
    '', '   ', '\t\n', 'a'.repeat(65), '😀'.repeat(65),
    'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB',
  ]) {
    assert.equal(annotationTagName(bad), null, JSON.stringify(bad));
    assert.equal(areaTagCommand('1', '2', bad), null, `AREATAG ${JSON.stringify(bad)}`);
    assert.equal(spaceTagCommand('1', '2', bad), null, `SPACETAG ${JSON.stringify(bad)}`);
  }
  // Case and punctuation are preserved.
  for (const name of ['A1', 'EW-1', 'A/B:C', '(x)', '#42', 'a,b;c', 'R&D', '1.2']) {
    assert.equal(annotationTagName(name), name, JSON.stringify(name));
    assert.equal(areaTagCommand('1', '2', name), `AREATAG 1 2 ${name}`, JSON.stringify(name));
  }
});

test('area and space tag groups are quiet when empty and report the shared invalid key', () => {
  assert.equal(areaTagInputError('', '', ''), null);
  assert.equal(areaTagInputError('', '', '   '), null, 'blank-only name is still an empty group');
  assert.equal(spaceTagInputError('', '', ''), null);
  assert.equal(spaceTagInputError('  ', ' ', '   '), null);
  assert.equal(annotationTagInputError('AREATAG', '', '', ''), null);
  assert.equal(annotationTagInputError('SPACETAG', '', '', ''), null);

  assert.equal(areaTagInputError('1', '', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaTagInputError('', '', 'Kitchen'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spaceTagInputError('', '2', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spaceTagInputError('', '', 'Open Office'), ANNOTATION_TOOLS_INVALID_KEY);

  assert.equal(areaTagInputError('1', '2', 'Kitchen & Dining'), null);
  assert.equal(spaceTagInputError('-1', '+2.5', 'Open Office'), null);
  assert.equal(annotationTagInputError('AREATAG', '0', '0', 'Area'), null);
  assert.equal(annotationTagInputError('SPACETAG', '0', '0', 'Space'), null);

  assert.equal(areaTagInputError('NaN', '2', 'Room'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaTagInputError('1', '1e3', 'Room'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaTagInputError('1', '2', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaTagInputError('1', '2', 'a\tb'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaTagInputError('1', '2', 'a'.repeat(65)), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spaceTagInputError('1', 'Infinity', 'Room'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spaceTagInputError('1', '2', 'A\u009fB'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(annotationTagInputError('AREATAG', '1', '2', 'a'.repeat(65)), ANNOTATION_TOOLS_INVALID_KEY);
});

test('room tag emits ROOMTAG <x> <y> <name...> with signed decimals and a spaced name', () => {
  assert.equal(roomTagCommand('1.25', '-2.5', 'Room 101'), 'ROOMTAG 1.25 -2.5 Room 101');
  assert.equal(
    roomTagCommand(' +0 ', ' -0 ', '  Lobby  '),
    'ROOMTAG +0 -0 Lobby',
  );
  assert.equal(
    roomTagCommand('-100.25', '+0.5', 'Kitchen   &   Dining'),
    'ROOMTAG -100.25 +0.5 Kitchen & Dining',
    'internal whitespace runs collapse to one space like the host join',
  );
  assert.equal(
    roomTagCommand('3', '4', 'Open\u00a0Office'),
    'ROOMTAG 3 4 Open Office',
  );
  assert.equal(
    annotationTagCommand('ROOMTAG', '1', '2', 'Room 101'),
    'ROOMTAG 1 2 Room 101',
  );
  for (const field of ['x', 'y']) {
    for (const bad of BAD_DECIMALS) {
      const args: [string, string, string] = field === 'x' ? [bad, '2', 'Room'] : ['1', bad, 'Room'];
      assert.equal(roomTagCommand(...args), null, `ROOMTAG ${field}=${JSON.stringify(bad)}`);
      assert.equal(annotationTagCommand('ROOMTAG', ...args), null, `shared ROOMTAG ${field}=${JSON.stringify(bad)}`);
    }
  }
  // Names share the AREATAG/SPACETAG contract: 1..=64 characters, spaces
  // allowed, control characters and over-long names refused.
  assert.equal(roomTagCommand('1', '2', 'a'.repeat(64)), `ROOMTAG 1 2 ${'a'.repeat(64)}`);
  assert.equal(roomTagCommand('1', '2', 'a'.repeat(65)), null);
  assert.equal(roomTagCommand('1', '2', '😀'.repeat(64)), `ROOMTAG 1 2 ${'😀'.repeat(64)}`);
  assert.equal(roomTagCommand('1', '2', '😀'.repeat(65)), null);
  for (const bad of [
    '', '   ', '\t\n', 'a'.repeat(65), '😀'.repeat(65),
    'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB',
  ]) {
    assert.equal(roomTagCommand('1', '2', bad), null, `ROOMTAG ${JSON.stringify(bad)}`);
  }
  // Case and punctuation are preserved.
  for (const name of ['A1', 'EW-1', 'A/B:C', '(x)', '#42', 'a,b;c', 'R&D', '1.2']) {
    assert.equal(roomTagCommand('1', '2', name), `ROOMTAG 1 2 ${name}`, JSON.stringify(name));
  }
});

test('room tag group is quiet when empty and reports the shared invalid key', () => {
  assert.equal(roomTagInputError('', '', ''), null);
  assert.equal(roomTagInputError('  ', ' ', '   '), null);
  assert.equal(annotationTagInputError('ROOMTAG', '', '', ''), null);

  assert.equal(roomTagInputError('1', '', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('', '2', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('', '', 'Room 101'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('NaN', '2', 'Room'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('1', '1e3', 'Room'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('1', '2', ''), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('1', '2', 'a\tb'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('1', '2', 'a'.repeat(65)), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(roomTagInputError('1', '2', 'A\u009fB'), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(annotationTagInputError('ROOMTAG', '1', '2', 'a'.repeat(65)), ANNOTATION_TOOLS_INVALID_KEY);

  assert.equal(roomTagInputError('1', '2', 'Room 101'), null);
  assert.equal(roomTagInputError('-1', '+2.5', 'Open Office'), null);
  assert.equal(annotationTagInputError('ROOMTAG', '0', '0', 'Room'), null);
});

test('each annotation group is quiet when empty and reports the shared invalid key', () => {
  assert.equal(ANNOTATION_TOOLS_INVALID_KEY, 'bim.annotationtools.invalid');

  const emptyRoom = { x1: '', y1: '', x2: '', y2: '' };
  assert.equal(roomSeparatorInputError(emptyRoom), null);
  assert.equal(roomSeparatorInputError({ ...emptyRoom, x1: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(
    roomSeparatorCommand({ x1: '1', y1: '2', x2: '3', y2: '4' }),
    'ROOMSEPARATOR 1 2 3 4',
  );
  assert.equal(roomSeparatorInputError({ x1: '1', y1: '2', x2: '3', y2: '4' }), null);
  assert.equal(roomSeparatorInputError({ x1: 'NaN', y1: '2', x2: '3', y2: '4' }), ANNOTATION_TOOLS_INVALID_KEY);

  const emptyArea = { x1: '', y1: '', x2: '', y2: '' };
  assert.equal(areaBoundaryInputError(emptyArea), null);
  assert.equal(areaBoundaryInputError({ ...emptyArea, y2: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(areaBoundaryInputError({ x1: '1', y1: '2', x2: '3', y2: '4' }), null);
  assert.equal(areaBoundaryInputError({ x1: '1e2', y1: '2', x2: '3', y2: '4' }), ANNOTATION_TOOLS_INVALID_KEY);

  const emptyProperty = { x: '', y: '', width: '', height: '' };
  assert.equal(propertyLineInputError(emptyProperty), null);
  assert.equal(propertyLineInputError({ ...emptyProperty, width: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(propertyLineInputError({ x: '0', y: '0', width: '1', height: '1' }), null);
  assert.equal(propertyLineInputError({ x: '0', y: '0', width: '0', height: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(propertyLineInputError({ x: '0', y: '0', width: '1', height: '-1' }), ANNOTATION_TOOLS_INVALID_KEY);

  const emptyNote = { x: '', y: '', key: '' };
  assert.equal(keynoteInputError(emptyNote), null);
  assert.equal(keynoteInputError({ ...emptyNote, key: '   ' }), null, 'blank-only key is still an empty group');
  assert.equal(keynoteInputError({ ...emptyNote, x: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteInputError({ ...emptyNote, key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteInputError({ x: '1', y: '2', key: 'A1' }), null);
  assert.equal(keynoteInputError({ x: '1', y: '2', key: 'A 1' }), ANNOTATION_TOOLS_INVALID_KEY);

  const emptyLeader = { x: '', y: '', dx: '', dy: '', key: '' };
  assert.equal(keynoteLeaderInputError(emptyLeader), null);
  assert.equal(keynoteLeaderInputError({ ...emptyLeader, key: '   ' }), null, 'blank-only key is still an empty group');
  assert.equal(keynoteLeaderInputError({ ...emptyLeader, x: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ ...emptyLeader, dx: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '3', dy: '4', key: 'A1' }), null);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '0', dy: '0', key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '0', dy: '-0', key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '0', dy: '0.5', key: 'A1' }), null);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: 'NaN', dy: '4', key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '3', dy: 'Infinity', key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '3', dy: '4', key: 'A 1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '', y: '', dx: '0', dy: '0', key: '' }), ANNOTATION_TOOLS_INVALID_KEY);

  const emptySpot = { x: '', y: '' };
  assert.equal(spotCoordinateInputError(emptySpot), null);
  assert.equal(spotCoordinateInputError({ ...emptySpot, x: '1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spotCoordinateInputError({ ...emptySpot, y: '2' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spotCoordinateInputError({ x: '1', y: '2' }), null);
  assert.equal(spotCoordinateInputError({ x: '1e3', y: '2' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spotCoordinateInputError({ x: 'NaN', y: '2' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(spotCoordinateInputError({ x: '1', y: '-Infinity' }), ANNOTATION_TOOLS_INVALID_KEY);
});

test('the panel dispatches each group through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimAnnotationTools.tsx');
  assert.match(source, /export function BimAnnotationToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Every group builds its own command from the model and dispatches it on the
  // one command funnel; each button is gated by its own group's command.
  assert.match(source, /shell\.runCommand\(roomCommand\)/);
  assert.match(source, /shell\.runCommand\(areaCommand\)/);
  assert.match(source, /shell\.runCommand\(propertyCommand\)/);
  assert.match(source, /shell\.runCommand\(noteCommand\)/);
  assert.match(source, /shell\.runCommand\(leaderCommand\)/);
  assert.match(source, /shell\.runCommand\(spotCommand\)/);
  assert.match(source, /shell\.runCommand\(areaTagLine\)/);
  assert.match(source, /shell\.runCommand\(spaceTagLine\)/);
  assert.match(source, /shell\.runCommand\(roomTagLine\)/);
  assert.match(source, /disabled=\{roomCommand === null\}/);
  assert.match(source, /disabled=\{areaCommand === null\}/);
  assert.match(source, /disabled=\{propertyCommand === null\}/);
  assert.match(source, /disabled=\{noteCommand === null\}/);
  assert.match(source, /disabled=\{leaderCommand === null\}/);
  assert.match(source, /disabled=\{spotCommand === null\}/);
  assert.match(source, /disabled=\{areaTagLine === null\}/);
  assert.match(source, /disabled=\{spaceTagLine === null\}/);
  assert.match(source, /disabled=\{roomTagLine === null\}/);
  assert.match(source, /roomSeparatorCommand\(roomInput\)/);
  assert.match(source, /areaBoundaryCommand\(areaInput\)/);
  assert.match(source, /propertyLineCommand\(propertyInput\)/);
  assert.match(source, /keynoteCommand\(keynoteInput\)/);
  assert.match(source, /keynoteLeaderCommand\(leaderInput\)/);
  assert.match(source, /spotCoordinateCommand\(spotInput\)/);
  assert.match(source, /areaTagCommand\(areaTagX, areaTagY, areaTagName\)/);
  assert.match(source, /spaceTagCommand\(spaceTagX, spaceTagY, spaceTagName\)/);
  assert.match(source, /roomTagCommand\(roomTagX, roomTagY, roomTagName\)/);
  assert.match(source, /areaTagInputError\(areaTagX, areaTagY, areaTagName\)/);
  assert.match(source, /spaceTagInputError\(spaceTagX, spaceTagY, spaceTagName\)/);
  assert.match(source, /roomTagInputError\(roomTagX, roomTagY, roomTagName\)/);
  for (const key of PANEL_KEYS) {
    assert.ok(source.includes(`'${key}'`), `panel uses ${key}`);
  }
  // Only the contracted keys appear in the component; the invalid key lives in
  // the model and is rendered through `t(error)`.
  const referenced = new Set(
    [...source.matchAll(/bim\.annotationtools\.[a-z0-9]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [...PANEL_KEYS].sort());
  assert.match(source, /t\(roomError\)/);
  assert.match(source, /t\(areaError\)/);
  assert.match(source, /t\(propertyError\)/);
  assert.match(source, /t\(noteError\)/);
  assert.match(source, /t\(leaderError\)/);
  assert.match(source, /t\(spotError\)/);
  assert.match(source, /t\(areaTagError\)/);
  assert.match(source, /t\(spaceTagError\)/);
  assert.match(source, /t\(roomTagError\)/);
  // The tag sections reuse the existing item keys as their titles and the
  // existing offset/name labels as field labels; these are referenced by key
  // only (the component never depends on a catalog entry being present).
  for (const key of SECTION_TITLE_KEYS) {
    assert.ok(source.includes(`'${key}'`), `panel uses ${key}`);
  }
  assert.match(source, /t\('bim\.item\.keynote_leader'\)/);
  assert.match(source, /t\('bim\.item\.spot_coordinate'\)/);
  assert.match(source, /t\('bim\.item\.area_tag'\)/);
  assert.match(source, /t\('bim\.item\.space_tag'\)/);
  assert.match(source, /t\('bim\.item\.room_tag'\)/);
  assert.ok(source.includes("t('bim.annotationtools.name')"), 'panel uses bim.annotationtools.name');
  assert.match(source, /bim-annotationtools__group--leader/);
  assert.match(source, /bim-annotationtools__group--spot/);
  assert.match(source, /bim-annotationtools__group--areatag/);
  assert.match(source, /bim-annotationtools__group--spacetag/);
  assert.match(source, /bim-annotationtools__group--roomtag/);
  assert.equal((source.match(/<section /g) ?? []).length, 9, 'all nine annotation groups render');
  const model = await readModule('domains/bim/annotation-tools-model.ts');
  assert.ok(model.includes("'bim.annotationtools.invalid'"));
  assert.ok(model.includes('ANNOTATION_TOOLS_INVALID_KEY'));
  // No hard-coded copy, no product name, no shell status write and no local
  // I/O or claimed outcome; the host's command status owns the result.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest|writeFile/);
  // The component imports the model and stylesheet with explicit extensions.
  assert.match(source, /from '\.\/annotation-tools-model\.ts'/);
  assert.match(source, /import '\.\/annotation-tools\.css'/);
  // The model is pure: no imports, no I/O and no localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest|writeFile/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  // The CSS is scoped to the panel root.
  const css = await readModule('domains/bim/annotation-tools.css');
  assert.match(css, /\.bim-annotationtools\b/);
  assert.match(css, /\.bim-annotationtools__group--leader\b/);
  assert.match(css, /\.bim-annotationtools__group--spot\b/);
  assert.match(css, /\.bim-annotationtools__group--areatag\b/);
  assert.match(css, /\.bim-annotationtools__group--spacetag\b/);
  assert.match(css, /\.bim-annotationtools__group--roomtag\b/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = withoutComments
    .split('}')
    .map(chunk => chunk.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith('.bim-annotationtools'), `unscoped selector: ${part.trim()}`);
    }
  }
});
