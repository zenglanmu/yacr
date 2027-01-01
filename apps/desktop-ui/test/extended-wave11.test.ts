// The 2026-11-09 Wave 11 batch: twenty-five 3D/mesh/surface names.
//
// 3D is deliberately lower priority. Every name is advertised so the command
// line can complete it and admitted only with an open drawing. Twenty-two are
// answered by a stable named refusal in Rust; `3DORBIT`/`3DPAN` are real aliases
// of the ORBIT/PAN camera handlers (same typed payloads, same refusals), and
// `3DALIGN` graduated (Round 62) to a real bounded 3D point-frame alignment.
// This suite pins the chrome surface only.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText, isSupportedCommand, setCommandCatalog,
} from '../src/commands/commands.ts';
import { CAPABILITY_GATES, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const BATCH = [
  '3DALIGN', '3DARRAY', '3DCLIP', '3DCORBIT', '3DDISTANCE', '3DDWF', '3DEDITBAR',
  '3DFACE', '3DFLY', '3DFORBIT', '3DMESH', '3DMOVE', '3DORBIT', '3DORBITCTR',
  '-3DOSNAP', '3DOSNAP', '3DPAN', '3DPOLY', '3DPRINT', '3DPRINTSERVICE',
  '3DROTATE', '3DSCALE', '3DSWIVEL', '3DWALK', '3DZOOM',
];

// The two names that graduated from a named refusal to a real camera alias.
const CAMERA_ALIASES = ['3DORBIT', '3DPAN'];

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

setCommandCatalog(HOST_NAMES);

async function iconNames() {
  const map = (await readModule('icons.tsx')).match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map);
  return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
}

function labelSlug(id) {
  return `draw.kind.${id.startsWith('-') ? `dash${id.slice(1)}` : id}`.toLowerCase();
}

test('every Wave 11 command is catalogued once with real keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const glyphs = await iconNames();
  for (const id of BATCH) {
    const rows = COMMAND_CATALOG.filter(command => command.id === id);
    assert.equal(rows.length, 1, id);
    const [row] = rows;
    assert.equal(row.labelKey, labelSlug(id), id);
    assert.ok(glyphs.has(row.icon), `${id} icon`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[row.labelKey], 'string', `${locale} ${row.labelKey}`);
      assert.equal(typeof catalog[`${row.labelKey}.hint`], 'string', `${locale} ${row.labelKey}.hint`);
    }
    assert.equal(HOST_NAMES.includes(id), true, id);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, id);
    assert.equal(CAPABILITY_GATES[id], undefined, id);
    const hint = en[`${labelSlug(id)}.hint`];
    if (CAMERA_ALIASES.includes(id)) {
      // The graduated pair is a real camera alias, so the hint names its target
      // instead of claiming a missing feature.
      assert.match(hint, /ORBIT|PAN/, `${id} must name its alias target`);
      assert.doesNotMatch(hint, /Named refusal/i, `${id} is a real alias`);
    } else if (id === '3DALIGN') {
      // 3DALIGN is a real bounded 3D alignment command now: the hint must
      // describe what it does instead of claiming the feature is unavailable.
      assert.match(hint, /3D|rotation|three/i, `${id} must describe the real 3D alignment`);
      assert.doesNotMatch(
        hint,
        /not supported|unavailable|not available|Named refusal/i,
        `${id} is a real command`,
      );
    } else {
      assert.match(
        hint,
        /not available|unavailable|not supported|^no |\bno\b|unsupported|refused|cannot|owned by|does not|is not|are not/i,
        `${id} must state its unavailability`,
      );
    }
  }
});

test('the Wave 11 names are admitted with a drawing and refused without one', () => {
  for (const id of BATCH) {
    assert.equal(isSupportedCommand(id), true, id);
    assert.deepEqual(admitCommandText(id, { status: DOC }), { kind: 'admitted', command: id, reasonKey: null }, id);
    const noDoc = admitCommandText(id, { status: NO_DOC });
    assert.equal(noDoc.kind, 'unavailable', id);
    assert.equal(noDoc.reasonKey, 'plot.no_document', id);
  }
});
