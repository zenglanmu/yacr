// The 2026-11-09 Wave 14 batch: 3D solid primitives (ADR-0036 phase C1 creates
// exact bodies), the three booleans (phase C2 runs a background job), and the
// remaining named refusals.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
// The seven primitive families create a body (explicit points, no prompt yet).
const PRIMITIVES = ['BOX','CONE','CYLINDER','SPHERE','TORUS','WEDGE','PYRAMID'];
// The booleans need at least two selected solid bodies and start a background job.
const BOOLEANS = ['INTERSECT','UNION','SUBTRACT'];
// CHAMFEREDGE (ADR-0036 P2.0) is a one-pick tool over exactly one selected body.
const CHAMFER_EDGE = 'CHAMFEREDGE';
// PRESSPULL (2026-11-25) is the same one-pick shape: one face of one body.
const PRESS_PULL = 'PRESSPULL';
// FILLETEDGE (ADR-0036 P2.1c-2) is the round's mirror of the one-pick chamfer.
const FILLET_EDGE = 'FILLETEDGE';
const ONE_PICK_SOLID = [CHAMFER_EDGE, PRESS_PULL, FILLET_EDGE];
// EXTRUDE (2026-11-25) is the zero-point pre-selection shape: the selected
// closed profile is the input and the distance is the typed channel.
const EXTRUDE = 'EXTRUDE';
// THICKEN (2026-12-02) is the zero-point shape over one planar sheet body.
const THICKEN = 'THICKEN';
// SWEEP (2026-12-02) is the zero-point shape over one profile + one straight path.
const SWEEP = 'SWEEP';
// LOFT (2026-12-02) is the zero-point shape over two parallel profiles.
const LOFT = 'LOFT';
const SELECTION_SOLID = [...ONE_PICK_SOLID, EXTRUDE, 'REVOLVE', THICKEN, SWEEP, LOFT];
// MIRROR3D / ROTATE3D (2026-12-14) are now real typed transforms: the host
// parses `MIRROR3D <X|Y|Z>` and `ROTATE3D <X|Y|Z> <deg>` and the frontend
// exposes them through the Transform3D tray panel, so they are no longer named
// refusals.
const TRANSFORM_3D = ['MIRROR3D','ROTATE3D'];
// Everything else in the batch is still a stable named refusal.
// SLICE (Round 58) is now a real three-point cutting-plane capture, so it is no
// longer a named refusal; the remaining five names stay refused.
const REFUSALS = ['POLYSOLID','IMPRINT','OFFSETEDGE','EDGE'];
const BATCH = [...PRIMITIVES, ...BOOLEANS, ...SELECTION_SOLID, ...REFUSALS, ...TRANSFORM_3D];
const DOC={documentLabel:'drawing.dwg',loading:false}; const NO_DOC={documentLabel:null,loading:false};
const SEL2={...DOC,selection:{count:2}};
setCommandCatalog(HOST_NAMES);
async function iconNames(){const map=(await readModule('icons.tsx')).match(/const P = \{([\s\S]*?)\n\};/);assert.ok(map);return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(m=>m[1]));}
const slug=id=>`draw.kind.${id.toLowerCase()}`;
test('every Wave 14 command is catalogued once with real keys', async()=>{
  const zh=await readCatalog('zh-CN'), en=await readCatalog('en'), glyphs=await iconNames();
  for(const id of BATCH){const rows=COMMAND_CATALOG.filter(c=>c.id===id);assert.equal(rows.length,1,id);const [row]=rows;
    assert.equal(row.labelKey,slug(id),id);assert.ok(glyphs.has(row.icon),`${id} icon`);
    for(const [loc,cat] of [['zh-CN',zh],['en',en]]){assert.equal(typeof cat[row.labelKey],'string');assert.equal(typeof cat[`${row.labelKey}.hint`],'string');}
    assert.equal(HOST_NAMES.includes(id),true,id);
    // A document alone is not the whole requirement for a selection-gated row,
    // so CHAMFEREDGE answers the no-document case through
    // SELECTION_REQUIREMENTS instead of the document-scoped list.
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id),!SELECTION_SOLID.includes(id),id);
    assert.equal(CAPABILITY_GATES[id],undefined,id);
    if(PRIMITIVES.includes(id)){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/Explicit points/i,id);
    } else if(BOOLEANS.includes(id)){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/at least two selected solid bodies/i,id);
      assert.match(en[`${slug(id)}.hint`],/background job/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:2,reasonKey:`${slug(id)}.hint`},id);
    } else if(id === CHAMFER_EDGE){
      // One exact solid body is the target; the click is the kernel's seed.
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/exact 3D solid body/i,id);
      assert.match(en[`${slug(id)}.hint`],/chamferDistanceA/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
      // The shared 0/0 channel default is legal for 2D CHAMFER but not for a 3D
      // set-back, so the distance hints and the step prompt must say so.
      for(const key of ['status.tool_parameter.chamfer_distance_a.hint','status.tool_parameter.chamfer_distance_b.hint']){
        assert.match(en[key],/CHAMFEREDGE/i,key);
        assert.match(en[key],/greater than 0/i,key);
      }
      assert.match(en['tool.prompt.chamferedge.pick_edge'],/greater than 0/i,'chamferedge prompt');
    } else if(id === EXTRUDE){
      // The selected closed profile is the input; the hint words the profile rule.
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/closed planar profile/i,id);
      assert.match(en[`${slug(id)}.hint`],/positive \+Z/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
      assert.match(en['status.tool_parameter.extrude_distance.hint'],/signed/i,'distance hint');
      assert.match(en['tool.prompt.extrude.profile'],/closed profile/i,'extrude prompt');
    } else if(id === 'REVOLVE'){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/revolveAxis/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
      assert.match(en['tool.prompt.revolve.profile'],/axis/i,'revolve prompt');
    } else if(id === THICKEN){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/sheet/i,id);
      assert.match(en[`${slug(id)}.hint`],/thickenDistance/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
    } else if(id === SWEEP){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/closed profile/i,id);
      assert.match(en[`${slug(id)}.hint`],/straight open path/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:2,reasonKey:`${slug(id)}.hint`},id);
    } else if(id === LOFT){
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/two closed planar profiles/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:2,reasonKey:`${slug(id)}.hint`},id);
    } else if(id === PRESS_PULL){
      // One exact solid body is the target; the click names the face and the
      // distance is the signed Measurements channel.
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/exact solid body/i,id);
      assert.match(en[`${slug(id)}.hint`],/positive pulls/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
      assert.match(en['status.tool_parameter.press_pull_distance.hint'],/signed/i,'distance hint');
      assert.match(en['tool.prompt.presspull.pick_face'],/face/i,'presspull prompt');
    } else if(id === FILLET_EDGE){
      // One exact solid body is the target; the click seeds the kernel's nearest
      // edge and the radius is the shared 2D `filletRadius` channel.
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/exact 3D solid/i,id);
      assert.match(en[`${slug(id)}.hint`],/filletRadius/i,id);
      assert.deepEqual({ ...SELECTION_REQUIREMENTS[id] },{count:1,reasonKey:`${slug(id)}.hint`},id);
      assert.match(en['tool.prompt.filletedge.pick_edge'],/filletRadius/i,'filletedge prompt');
    } else if(TRANSFORM_3D.includes(id)){
      // 2026-12-14: the pure-3D pair is a real typed transform now. The hint
      // names the world plane/axis form and never calls itself a refusal.
      assert.doesNotMatch(en[`${slug(id)}.hint`],/Named refusal/i,id);
      assert.match(en[`${slug(id)}.hint`],/world/i,id);
      assert.equal(SELECTION_REQUIREMENTS[id],undefined,id);
    } else {
      assert.match(
        en[`${slug(id)}.hint`],
        /not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|owned by|does not|is not|are not/i,
        id,
      );
      assert.equal(SELECTION_REQUIREMENTS[id],undefined,id);
    }}
});
test('the Wave 14 names are admitted with a drawing and refused without one',()=>{
  for(const id of BATCH){assert.equal(isSupportedCommand(id),true,id);
    assert.equal(admitCommandText(id,{status:NO_DOC}).kind,'unavailable',id);
    if(BOOLEANS.includes(id)){
      // A document alone is not the whole requirement: two selected bodies are required.
      assert.deepEqual(admitCommandText(id,{status:DOC}),{kind:'unavailable',command:id,reasonKey:`${slug(id)}.hint`},id);
      assert.deepEqual(admitCommandText(id,{status:SEL2}),{kind:'admitted',command:id,reasonKey:null},id);
    } else if(id === SWEEP || id === LOFT){
      // Two rows: SWEEP is profile + path, LOFT is two profiles.
      assert.deepEqual(admitCommandText(id,{status:DOC}),{kind:'unavailable',command:id,reasonKey:`${slug(id)}.hint`},id);
      assert.deepEqual(admitCommandText(id,{status:{...DOC,selection:{count:1}}}),{kind:'unavailable',command:id,reasonKey:`${slug(id)}.hint`},id);
      assert.deepEqual(admitCommandText(id,{status:SEL2}),{kind:'admitted',command:id,reasonKey:null},id);
      assert.equal(admitCommandText(id,{status:NO_DOC}).reasonKey,'plot.no_document',id);
    } else if(SELECTION_SOLID.includes(id)){
      // One selected body is the requirement (the hint is the refusal sentence).
      assert.deepEqual(admitCommandText(id,{status:DOC}),{kind:'unavailable',command:id,reasonKey:`${slug(id)}.hint`},id);
      assert.deepEqual(admitCommandText(id,{status:{...DOC,selection:{count:1}}}),{kind:'admitted',command:id,reasonKey:null},id);
      assert.equal(admitCommandText(id,{status:NO_DOC}).reasonKey,'plot.no_document',id);
    } else {
      assert.deepEqual(admitCommandText(id,{status:DOC}),{kind:'admitted',command:id,reasonKey:null},id);
      assert.equal(admitCommandText(id,{status:NO_DOC}).reasonKey,'plot.no_document',id);
    }}
});
test('MIRROR3D and ROTATE3D are typed transforms, not named refusals',()=>{
  for(const id of TRANSFORM_3D){
    assert.equal(REFUSALS.includes(id),false,`${id} must not be a named refusal`);
    assert.equal(admitCommandText(id,{status:DOC}).kind,'admitted',id);
  }
  for(const line of ['MIRROR3D X','mirror3d z','  MIRROR3D Y  ']){
    assert.equal(admitCommandText(line,{status:DOC}).kind,'admitted',line);
  }
  for(const line of ['ROTATE3D X 90','rotate3d z -45.5','  ROTATE3D y +30  ']){
    assert.equal(admitCommandText(line,{status:DOC}).kind,'admitted',line);
  }
  // Every other typed arity/axis is refused locally before IPC.
  for(const line of ['MIRROR3D X Y','MIRROR3D W','MIRROR3D 1',
    'ROTATE3D X','ROTATE3D X 90 1','ROTATE3D W 90','ROTATE3D X abc']){
    const admission = admitCommandText(line,{status:DOC});
    assert.equal(admission.kind,'unsupported',line);
    assert.equal(admission.reasonKey,'command.unsupported',line);
  }
});
