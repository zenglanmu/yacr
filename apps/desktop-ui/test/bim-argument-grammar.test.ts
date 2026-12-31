// The BIM architecture/framing typed-command grammars.
//
// These predicates are the chrome's local **syntax** gate only; the host owns
// every semantic refusal. The contracts pin the shapes so a typed `WALL …` /
// `BEAM …` / `COLUMN …` line is not refused locally before it can reach the
// router, while a malformed line still stops in the chrome.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';

function parse(selector: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[selector];
  assert.ok(spec, `${selector} is registered`);
  return spec.parse(argument);
}

test('WALL takes six decimals and an optional name', () => {
  assert.equal(parse('WALL', '0 0 10 0 0.2 3'), true);
  assert.equal(parse('WALL', '0 0 10 0 0.2 3 Wall A'), true);
  assert.equal(parse('WALL', '-1.5 +2 3 4 0.5 2.5'), true);
  assert.equal(parse('WALL', '0 0 10 0 0.2'), false);
  assert.equal(parse('WALL', '0 0 10 0 0.2 nope'), false);
});

test('FLOOR/ROOF take at most one thickness', () => {
  for (const selector of ['FLOOR', 'ROOF']) {
    assert.equal(parse(selector, '0.2'), true);
    assert.equal(parse(selector, ''), false);
    assert.equal(parse(selector, '0.2 extra'), false);
  }
});

test('DOOR/WINDOW keep their exact arity', () => {
  assert.equal(parse('DOOR', '0.5 0.9 2.1'), true);
  assert.equal(parse('DOOR', '0.5 0.9'), false);
  assert.equal(parse('WINDOW', '0.5 1.2 1.5 0.9'), true);
  assert.equal(parse('WINDOW', '0.5 1.2 1.5'), false);
});

test('OPENING keeps the wall arity, accepts explicit slab hosts and refuses non-rectangular profiles', () => {
  assert.equal(parse('OPENING', '0.5 0.2 0.6 0.0'), true);
  assert.equal(parse('OPENING', '-1 +2 1.25 -0.5'), true);
  assert.equal(parse('OPENING', '0.5 0.2 0.6'), false);
  assert.equal(parse('OPENING', '0.5 0.2 0.6 0.0 0.1'), false);
  assert.equal(parse('OPENING', '0.5 0.2 0.6 nope'), false);
  // Explicit slab-host forms: `OPENING FLOOR|ROOF <x> <y> <width> <depth>`.
  assert.equal(parse('OPENING', 'FLOOR 1.5 2 2.5 1.0'), true);
  assert.equal(parse('OPENING', 'floor -1 +2 1.25 0.5'), true);
  assert.equal(parse('OPENING', 'ROOF 0 0 4 3'), true);
  assert.equal(parse('OPENING', 'FLOOR 1.5 2 2.5'), false, 'slab host needs four numbers');
  assert.equal(parse('OPENING', 'FLOOR 1.5 2 2.5 1.0 0.1'), false);
  assert.equal(parse('OPENING', 'FLOOR 1.5 2 2.5 nope'), false);
  assert.equal(parse('OPENING', 'WALL 0.5 0.2 0.6 0.0'), false, 'walls use the bare offset form');
  // Shaped/arched/elliptical/custom profiles are not modelled yet: a profile
  // keyword is outside the rectangular grammar, never reinterpreted.
  assert.equal(parse('OPENING', '0.5 0.2 0.6 0.0 ARCH'), false);
  assert.equal(parse('OPENING', '0.5 0.2 0.6 0.0 ELLIPSE'), false);
  assert.equal(parse('OPENING', '0.5 0.2 0.6 0.0 PROFILE'), false);
  assert.equal(parse('OPENING', 'FLOOR 1.5 2 2.5 1.0 CIRCLE'), false);
});

test('LEVEL/GRIDLINE take a numeric prefix and an optional name', () => {
  assert.equal(parse('LEVEL', '3'), true);
  assert.equal(parse('LEVEL', '3 Level 1'), true);
  assert.equal(parse('LEVEL', 'nope'), false);
  assert.equal(parse('GRIDLINE', '0 0 10 0'), true);
  assert.equal(parse('GRIDLINE', '0 0 10 0 A'), true);
  assert.equal(parse('GRIDLINE', '0 0 10'), false);
});

test('ROOM needs a name and ELEVATION needs a known direction', () => {
  assert.equal(parse('ROOM', 'Office 101'), true);
  assert.equal(parse('ROOM', '   '), false);
  assert.equal(parse('ELEVATION', 'North FRONT'), true);
  assert.equal(parse('ELEVATION', 'North front'), true);
  assert.equal(parse('ELEVATION', 'North SIDE'), false);
  assert.equal(parse('ELEVATION', 'North'), false);
});

test('BEAM/BRACE take eight decimals and COLUMN a height', () => {
  for (const selector of ['BEAM', 'BRACE']) {
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 0.4'), true);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 0.4 Beam A'), true);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2'), false);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 nope'), false);
  }
  assert.equal(parse('COLUMN', '3'), true);
  assert.equal(parse('COLUMN', '3 Column A'), true);
  assert.equal(parse('COLUMN', 'tall'), false);
});

test('CEILING takes exactly one signed decimal', () => {
  assert.equal(parse('CEILING', '0.2'), true);
  assert.equal(parse('CEILING', '-0.15'), true);
  assert.equal(parse('CEILING', ''), false);
  assert.equal(parse('CEILING', '0.2 0.3'), false);
  assert.equal(parse('CEILING', 'thick'), false);
});

test('STAIR takes seven tokens with an integer riser count and optional name', () => {
  assert.equal(parse('STAIR', '0 0 4 0 1.2 12 0.18'), true);
  assert.equal(parse('STAIR', '0 0 4 0 1.2 12 0.18 Stair A'), true);
  assert.equal(parse('STAIR', '0 0 4 0 1.2 12'), false, 'riser height is required');
  assert.equal(parse('STAIR', '0 0 4 0 1.2 12.5 0.18'), false, 'risers must be digits');
  assert.equal(parse('STAIR', '0 0 4 0 1.2 -3 0.18'), false);
  assert.equal(parse('STAIR', '0 0 4 0 1.2 0 0.18'), true, 'zero is left to the host');
});

test('RAMP and FOOTING take decimal prefixes and optional names', () => {
  assert.equal(parse('RAMP', '0 0 5 0 1.5 1.0'), true);
  assert.equal(parse('RAMP', '0 0 5 0 1.5 1.0 Ramp A'), true);
  assert.equal(parse('RAMP', '0 0 5 0 1.5 wide'), false);
  assert.equal(parse('RAMP', '0 0 5 0 1.5'), false);
  assert.equal(parse('FOOTING', '1 2 1.5 1.5 0.6'), true);
  assert.equal(parse('FOOTING', '1 2 1.5 1.5 0.6 Footing A'), true);
  assert.equal(parse('FOOTING', '1 2 1.5 1.5'), false);
  assert.equal(parse('FOOTING', '1 2 1.5 1.5 wide'), false);
});

test('DUCT/CABLETRAY take eight decimals and PIPE/CONDUIT seven, with optional names', () => {
  for (const selector of ['DUCT', 'CABLETRAY']) {
    assert.equal(parse(selector, '0 0 0 4 0 2 0.6 0.4'), true);
    assert.equal(parse(selector, '0 0 0 4 0 2 0.6 0.4 Run A'), true);
    assert.equal(parse(selector, '0 0 0 4 0 2 0.6'), false);
    assert.equal(parse(selector, '0 0 0 4 0 2 0.6 wide'), false);
  }
  for (const selector of ['PIPE', 'CONDUIT']) {
    assert.equal(parse(selector, '0 0 0 4 0 2 0.1'), true);
    assert.equal(parse(selector, '0 0 0 4 0 2 0.1 Run A'), true);
    assert.equal(parse(selector, '0 0 0 4 0 2'), false);
    assert.equal(parse(selector, '0 0 0 4 0 2 wide'), false);
  }
});

test('BIMAREA and BIMSPACE need a trimmed non-empty name', () => {
  for (const selector of ['BIMAREA', 'BIMSPACE']) {
    assert.equal(parse(selector, 'Office 101'), true);
    assert.equal(parse(selector, '   '), false);
    assert.equal(parse(selector, ''), false);
  }
});

test('RAILING, TRUSS and the two foundations take their numeric prefixes', () => {
  assert.equal(parse('RAILING', '0 0 4 0 1.0 0.1'), true);
  assert.equal(parse('RAILING', '0 0 4 0 1.0 0.1 Railing A'), true);
  assert.equal(parse('RAILING', '0 0 4 0 1.0'), false);
  assert.equal(parse('RAILING', '0 0 4 0 1.0 wide'), false);
  assert.equal(parse('TRUSS', '0 0 4 0 1.5 4'), true);
  assert.equal(parse('TRUSS', '0 0 4 0 1.5 4 Truss A'), true);
  assert.equal(parse('TRUSS', '0 0 4 0 1.5'), false, 'the panel count is required');
  assert.equal(parse('TRUSS', '0 0 4 0 1.5 4.5'), false, 'panels must be digits');
  assert.equal(parse('TRUSS', '0 0 4 0 1.5 -4'), false);
  assert.equal(parse('WALLFOUNDATION', '0 0 8 0 0.6 0.8'), true);
  assert.equal(parse('WALLFOUNDATION', '0 0 8 0 0.6 0.8 Wall Foundation A'), true);
  assert.equal(parse('WALLFOUNDATION', '0 0 8 0 0.6'), false);
  assert.equal(parse('WALLFOUNDATION', '0 0 8 0 0.6 wide'), false);
  assert.equal(parse('PILEFOUNDATION', '1 2 0.8 6'), true);
  assert.equal(parse('PILEFOUNDATION', '1 2 0.8 6 Pile A'), true);
  assert.equal(parse('PILEFOUNDATION', '1 2 0.8'), false);
  assert.equal(parse('PILEFOUNDATION', '1 2 0.8 deep'), false);
});

test('REBAR/REBARSET, the equipment boxes and the fittings take decimal prefixes', () => {
  assert.equal(parse('REBAR', '0 0 0.1 4 0 0.1 0.02'), true);
  assert.equal(parse('REBAR', '0 0 0.1 4 0 0.1 0.02 Rebar A'), true);
  assert.equal(parse('REBAR', '0 0 0.1 4 0 0.1'), false);
  assert.equal(parse('REBAR', '0 0 0.1 4 0 0.1 thick'), false);
  assert.equal(parse('REBARSET', '0 0 4 0 2 0.02 0.15'), true);
  assert.equal(parse('REBARSET', '0 0 4 0 2 0.02 0.15 Rebar Set A'), true);
  assert.equal(parse('REBARSET', '0 0 4 0 2 0.02'), false);
  assert.equal(parse('REBARSET', '0 0 4 0 2 0.02 wide'), false);
  for (const selector of [
    'MECHANICALEQUIPMENT', 'PLUMBINGFIXTURE', 'ELECTRICALEQUIPMENT', 'LIGHTINGFIXTURE',
  ]) {
    assert.equal(parse(selector, '1 2 0.8 0.6 2.1'), true, selector);
    assert.equal(parse(selector, '1 2 0.8 0.6 2.1 Unit A'), true, selector);
    assert.equal(parse(selector, '1 2 0.8 0.6'), false, selector);
    assert.equal(parse(selector, '1 2 0.8 0.6 tall'), false, selector);
  }
  assert.equal(parse('DUCTFITTING', '0 0 0.5 0.6 0.4 0.3'), true);
  assert.equal(parse('DUCTFITTING', '0 0 0.5 0.6 0.4 0.3 Fitting A'), true);
  assert.equal(parse('DUCTFITTING', '0 0 0.5 0.6 0.4'), false);
  assert.equal(parse('DUCTFITTING', '0 0 0.5 0.6 0.4 wide'), false);
  assert.equal(parse('PIPEFITTING', '0 0 0.5 0.2 0.3'), true);
  assert.equal(parse('PIPEFITTING', '0 0 0.5 0.2 0.3 Fitting A'), true);
  assert.equal(parse('PIPEFITTING', '0 0 0.5 0.2'), false);
  assert.equal(parse('PIPEFITTING', '0 0 0.5 0.2 wide'), false);
});

test('TAG takes no coordinates or two, and SYMBOL takes two plus a label', () => {
  assert.equal(parse('TAG', ''), true, 'bare TAG is placed from the selection');
  assert.equal(parse('TAG', '1.5 -2'), true);
  assert.equal(parse('TAG', '1'), false);
  assert.equal(parse('TAG', '1 2 3'), false);
  assert.equal(parse('TAG', 'wide 2'), false);
  assert.equal(parse('SYMBOL', '1 2'), true);
  assert.equal(parse('SYMBOL', '1 2 Exit A'), true);
  assert.equal(parse('SYMBOL', '1'), false);
  assert.equal(parse('SYMBOL', '1 two'), false);
});

test('the round-2 BIM selectors take their documented shapes', () => {
  assert.equal(parse('CALLOUT', '0 0 4 2'), true);
  assert.equal(parse('CALLOUT', '0 0 4 2 Callout A'), true);
  assert.equal(parse('CALLOUT', '0 0 4'), false);
  assert.equal(parse('CALLOUT', '0 0 4 wide'), false);
  assert.equal(parse('DUPLICATEVIEW', 'Level1 Copy1'), true);
  assert.equal(parse('DUPLICATEVIEW', 'Level 1'), true);
  assert.equal(parse('DUPLICATEVIEW', 'Level1'), false);
  assert.equal(parse('DUPLICATEVIEW', 'Level 1 Copy1'), false);
  assert.equal(parse('TOPOSURFACE', ''), true, 'a bare surface auto-names');
  assert.equal(parse('TOPOSURFACE', 'Site Surface A'), true);
  assert.equal(parse('BUILDINGPAD', '0 0 8 6 0.5'), true);
  assert.equal(parse('BUILDINGPAD', '0 0 8 6 0.5 Pad A'), true);
  assert.equal(parse('BUILDINGPAD', '0 0 8 6'), false);
  assert.equal(parse('BUILDINGPAD', '0 0 8 6 thick'), false);
  assert.equal(parse('BIMZONE', 'Zone A'), true);
  assert.equal(parse('BIMZONE', ''), false);
  assert.equal(parse('BIMZONE', '   '), false);
  assert.equal(parse('HVACZONE', 'HVAC Zone A'), true);
  assert.equal(parse('HVACZONE', ''), false);
  assert.equal(parse('MASSINSITU', '12.5'), true);
  assert.equal(parse('MASSINSITU', '12.5 Mass A'), true);
  assert.equal(parse('MASSINSITU', '-2'), true);
  assert.equal(parse('MASSINSITU', ''), false);
  assert.equal(parse('MASSINSITU', 'tall'), false);
  assert.equal(parse('MATERIALTAG', ''), true);
  assert.equal(parse('MATERIALTAG', '1.5 -2'), true);
  assert.equal(parse('MATERIALTAG', '1'), false);
  assert.equal(parse('MATERIALTAG', '1 2 3'), false);
  assert.equal(parse('COLORFILLLEGEND', '0 0'), true);
  assert.equal(parse('COLORFILLLEGEND', '0 0 Legend A'), true);
  assert.equal(parse('COLORFILLLEGEND', '0'), false);
  assert.equal(parse('COLORFILLLEGEND', 'x 2'), false);
});

test('PLATE, BOLTS and WELDS keep their arity and BOLTS needs an unsigned count', () => {
  assert.equal(parse('PLATE', '0 0 4 2 0.25'), true);
  assert.equal(parse('PLATE', '0 0 4 2 0.25 Plate A'), true);
  assert.equal(parse('PLATE', '0 0 4 2'), false);
  assert.equal(parse('PLATE', '0 0 4 x 0.25'), false);
  assert.equal(parse('BOLTS', '0 0 4 0 1 0.5 1 3'), true);
  assert.equal(parse('BOLTS', '0 0 4 0 1 0.5 1 3 Bolt row'), true);
  assert.equal(parse('BOLTS', '0 0 4 0 1 0.5 1'), false);
  assert.equal(parse('BOLTS', '0 0 4 0 1 0.5 1 -3'), false);
  assert.equal(parse('BOLTS', '0 0 4 0 1 0.5 1 x'), false);
  assert.equal(parse('WELDS', '0 0 0 2 0 0 0.5'), true);
  assert.equal(parse('WELDS', '0 0 0 2 0 0 0.5 Weld A'), true);
  assert.equal(parse('WELDS', '0 0 0 2 0 0'), false);
  assert.equal(parse('WELDS', '0 0 0 2 0 0 five'), false);
});

test('round-5 precast and site split grammars keep their arity', () => {
  assert.equal(parse('PRECASTELEMENT', '0 0 4 0 0.25 3'), true);
  assert.equal(parse('PRECASTELEMENT', '0 0 4 0 0.25 3 Precast A'), true);
  assert.equal(parse('PRECASTELEMENT', '0 0 4 0 0.25'), false, 'height is required');
  assert.equal(parse('PRECASTELEMENT', '0 0 4 0 0.25 tall'), false);
  assert.equal(parse('PRECASTREBAR', '0 0 0 4 0 0 0.02'), true);
  assert.equal(parse('PRECASTREBAR', '0 0 0 4 0 0 0.02 Bar A'), true);
  assert.equal(parse('PRECASTREBAR', '0 0 0 4 0 0'), false, 'diameter is required');
  assert.equal(parse('PRECASTREBAR', '0 0 0 4 0 0 thick'), false);
  assert.equal(parse('PRECASTCONNECTION', '1 2 3 0.5'), true);
  assert.equal(parse('PRECASTCONNECTION', '1 2 3 0.5 Joint A'), true);
  assert.equal(parse('PRECASTCONNECTION', '1 2 3'), false, 'size is required');
  assert.equal(parse('PRECASTCONNECTION', '1 2 3 wide'), false);
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 3 0.25 1.5'), true);
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 3 0.25 1.5 Seg A'), true);
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 3 0.25'), false, 'height is required');
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 x 0.25 1.5'), false, 'count must be digits');
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 -3 0.25 1.5'), false);
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 0 0.25 1.5'), true,
    'zero is left to the host');
  assert.equal(parse('PRECASTSEGMENT', '0 0 4 0 3 0.25 wide'), false);
  assert.equal(parse('SITESPLIT', '0 0 4 0'), true);
  assert.equal(parse('SITESPLIT', '0 0 4 0 Site A'), true);
  assert.equal(parse('SITESPLIT', '0 0 4'), false);
  assert.equal(parse('SITESPLIT', '0 0 4 wide'), false);
});

test('round-6 cover, face-based elements and work-plane grammars keep their arity', () => {
  assert.equal(parse('COVER', '30'), true);
  assert.equal(parse('COVER', '30 Concrete A'), true);
  assert.equal(parse('COVER', '25.5'), true);
  assert.equal(parse('COVER', ''), false, 'distance is required');
  assert.equal(parse('COVER', 'wide'), false);
  assert.equal(parse('WALLBYFACE', '0.25'), true);
  assert.equal(parse('WALLBYFACE', '0.25 Wall A'), true);
  assert.equal(parse('WALLBYFACE', ''), false, 'thickness is required');
  assert.equal(parse('WALLBYFACE', 'thick'), false);
  assert.equal(parse('ROOFBYFACE', '0.3'), true);
  assert.equal(parse('ROOFBYFACE', '0.3 Roof A'), true);
  assert.equal(parse('ROOFBYFACE', ''), false, 'thickness is required');
  assert.equal(parse('ROOFBYFACE', 'thick'), false);
  assert.equal(parse('WORKPLANESET', 'X 10'), true);
  assert.equal(parse('WORKPLANESET', 'y -2.5'), true);
  assert.equal(parse('WORKPLANESET', 'Z +0.25'), true);
  assert.equal(parse('WORKPLANESET', 'Q 1'), false, 'axis must be X/Y/Z');
  assert.equal(parse('WORKPLANESET', 'X'), false, 'offset is required');
  assert.equal(parse('WORKPLANESET', 'X nope'), false);
  assert.equal(parse('WORKPLANESET', 'X 1 2'), false, 'exactly two tokens');
  assert.equal(parse('WORKPLANESHOW', ''), true, 'bare toggles');
  assert.equal(parse('WORKPLANESHOW', 'on'), true);
  assert.equal(parse('WORKPLANESHOW', 'OFF'), true);
  assert.equal(parse('WORKPLANESHOW', 'toggle'), true);
  assert.equal(parse('WORKPLANESHOW', 'MAYBE'), false);
  assert.equal(parse('WORKPLANESHOW', 'ON OFF'), false);
});

test('round-7 phasing, curtain-by-face and steel end-modifier grammars keep their arity', () => {
  assert.equal(parse('PHASING', 'Existing'), true);
  assert.equal(parse('PHASING', 'New Construction'), true);
  assert.equal(parse('PHASING', ''), false, 'name is required');
  assert.equal(parse('PHASING', '   '), false, 'a blank name is refused');
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2'), true);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 Curtain A'), true);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL 0.05'), true);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 panel 0.05 Curtain A'), true);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL 0.05 PANEL Glass'), true,
    'a PANEL after the thickness stays name text');
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 Curtain PANEL 0.05'), true,
    'a non-leading PANEL stays name text');
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1'), false, 'depth is required');
  assert.equal(parse('CURTAINBYFACE', '1.5 wide 0.2'), false);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL'), false,
    'PANEL needs a thickness token');
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL 0'), false);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL -0.05'), false);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL wide'), false);
  assert.equal(parse('CURTAINBYFACE', '1.5 0.1 0.2 PANEL Curtain'), false,
    'a leading PANEL name token is reserved for the keyword');
  assert.equal(parse('SHORTEN', 'END 12.5'), true);
  assert.equal(parse('SHORTEN', 'start +0.5'), true);
  assert.equal(parse('SHORTEN', 'MIDDLE 5'), false, 'end must be START or END');
  assert.equal(parse('SHORTEN', 'END'), false, 'distance is required');
  assert.equal(parse('SHORTEN', 'END wide'), false);
  assert.equal(parse('SHORTEN', 'END 5 6'), false, 'exactly two tokens');
  assert.equal(parse('MITER', 'START 45'), true);
  assert.equal(parse('MITER', 'end 22.5'), true);
  assert.equal(parse('MITER', 'TOP 45'), false, 'end must be START or END');
  assert.equal(parse('MITER', 'START'), false, 'angle is required');
  assert.equal(parse('MITER', 'START wide'), false);
  assert.equal(parse('MITER', 'START 45 90'), false, 'exactly two tokens');
});

test('round-8 color scheme, steel connection and copy-monitor grammars keep their arity', () => {
  assert.equal(parse('CORNERCUT', 'END 0.1'), true);
  assert.equal(parse('CORNERCUT', 'start +0.5'), true);
  assert.equal(parse('CORNERCUT', 'MIDDLE 0.1'), false, 'end must be START or END');
  assert.equal(parse('CORNERCUT', 'END'), false, 'leg is required');
  assert.equal(parse('CORNERCUT', 'END wide'), false);
  assert.equal(parse('CORNERCUT', 'END 0.1 0.2'), false, 'exactly two tokens');
  assert.equal(parse('COPE', 'START 0.1 0.5'), true);
  assert.equal(parse('COPE', 'end -0.5 +1.25'), true);
  assert.equal(parse('COPE', 'TOP 0.1 0.5'), false, 'end must be START or END');
  assert.equal(parse('COPE', 'END 0.1'), false, 'length is required');
  assert.equal(parse('COPE', 'END wide 0.5'), false);
  assert.equal(parse('COPE', 'END 0.1 wide'), false);
  assert.equal(parse('CONNECTION', 'end_plate 0.2 0.4 0.05'), true);
  assert.equal(parse('CONNECTION', 'end_plate 0.2 0.4 0.05 Base Plate'), true);
  assert.equal(parse('CONNECTION', 'EndPlate -0.2 +0.4 0.05 Base Plate'), true);
  assert.equal(parse('CONNECTION', 'end_plate 0.2 0.4'), false, 'thickness is required');
  assert.equal(parse('CONNECTION', 'end_plate wide 0.4 0.05'), false);
  assert.equal(parse('CONNECTION', 'end_plate 0.2 0.4 wide'), false);
  assert.equal(parse('MODIFYCONNECTION', '0.3 0.6 0.04'), true);
  assert.equal(parse('MODIFYCONNECTION', '0.3 0.6'), false, 'thickness is required');
  assert.equal(parse('MODIFYCONNECTION', '0.3 0.6 0.04 1'), false, 'exactly three tokens');
  assert.equal(parse('MODIFYCONNECTION', '0.3 wide 0.04'), false);
  assert.equal(parse('STRUCTURALCONNECTION', 'moment_frame'), true);
  assert.equal(parse('STRUCTURALCONNECTION', 'moment_frame Frame 1'), true);
  assert.equal(parse('STRUCTURALCONNECTION', ''), false, 'type is required');
  assert.equal(parse('STRUCTURALCONNECTION', '   '), false, 'a blank type is refused');
  assert.equal(parse('STEELAUTOMATION', '0.6 0.3 0.05 0.001'), true);
  assert.equal(parse('STEELAUTOMATION', '-1.5 +0.3 0.05 -0.001'), true);
  assert.equal(parse('STEELAUTOMATION', '0.6 0.3 0.05'), false, 'tolerance is required');
  assert.equal(parse('STEELAUTOMATION', '0.6 0.3 0.05 0.001 1'), false, 'exactly four tokens');
  assert.equal(parse('STEELAUTOMATION', '0.6 0.3 0.05 wide'), false);
  assert.equal(parse('COPYMONITOR', '1 -2 0.5'), true);
  assert.equal(parse('COPYMONITOR', '1 -2'), false, 'dz is required');
  assert.equal(parse('COPYMONITOR', '1 2 3 4'), false, 'exactly three tokens');
  assert.equal(parse('COPYMONITOR', '1 wide 3'), false);
  assert.equal(parse('COORDINATIONREVIEW', ''), true, 'bare review');
  assert.equal(parse('COORDINATIONREVIEW', '   '), true, 'whitespace is empty');
  assert.equal(parse('COORDINATIONREVIEW', 'extra'), false, 'no argument is admitted');
  assert.equal(parse('COORDINATIONREVIEW', 'START'), false);
  assert.equal(parse('COLORSCHEME', 'Small 0 10 #3C6E9A'), true);
  assert.equal(parse('COLORSCHEME', 'Small Room 0.5 12.5 00ff00'), true, 'spaced label');
  assert.equal(parse('COLORSCHEME', 'Office Area -1 +2 #AbCdEf'), true);
  assert.equal(parse('COLORSCHEME', 'Small'), false, 'min/max/color are required');
  assert.equal(parse('COLORSCHEME', 'Small 0 10'), false, 'color is required');
  assert.equal(parse('COLORSCHEME', 'Small 0 10 blue'), false, 'color must be hex');
  assert.equal(parse('COLORSCHEME', 'Small 0 10 #12345'), false, 'six hex digits');
  assert.equal(parse('COLORSCHEME', 'Small 0 10 #1234567'), false, 'six hex digits');
  assert.equal(parse('COLORSCHEME', 'Small 0 10 #GGGGGG'), false, 'non-hex digit');
  assert.equal(parse('COLORSCHEME', 'Small wide 10 #123456'), false);
  assert.equal(parse('COLORSCHEME', 'Small 0 wide #123456'), false);
});

test('WORKSETS takes a spaced name and an optional trailing ASSIGN; SYNC/RELOADLATEST are bare', () => {
  assert.equal(parse('WORKSETS', 'Architecture'), true);
  assert.equal(parse('WORKSETS', 'Team A'), true);
  assert.equal(parse('WORKSETS', 'Structural Team ASSIGN'), true);
  assert.equal(parse('WORKSETS', 'Structural Team assign'), true, 'ASSIGN is case-insensitive');
  assert.equal(parse('WORKSETS', 'mep'), true);
  assert.equal(parse('WORKSETS', ''), false, 'name is required');
  assert.equal(parse('WORKSETS', '   '), false);
  assert.equal(parse('WORKSETS', 'ASSIGN'), false, 'ASSIGN needs a name before it');
  assert.equal(parse('WORKSETS', 'assign'), false);
  for (const selector of ['SYNC', 'RELOADLATEST']) {
    assert.equal(parse(selector, ''), true, `${selector} is bare`);
    assert.equal(parse(selector, '   '), true, `${selector} bare whitespace`);
    for (const bad of ['extra', '1', 'NOW']) {
      assert.equal(parse(selector, bad), false, `${selector} ${bad} is refused`);
    }
  }
});
