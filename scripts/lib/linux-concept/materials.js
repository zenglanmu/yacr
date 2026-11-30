/*
 * Focused Linux-client evidence for document material textures (ADR-0111 read
 * lane + the texture-assignment lane):
 *
 *   1. `cad_textures` lists the base-colour textures the SKP importer stored in
 *      the open document (content-addressed keys, byte sizes);
 *   2. a real `AcDbSubDMesh` row is selected from the host's `cad_outliner`
 *      projection and painted with `PAINT Red` (creating the document material);
 *   3. `MATERIAL "Red" TEXTURE <key>` points that material at a document
 *      texture, and `cad_materials` is re-read until it reports the key plus the
 *      painted entity id;
 *   4. `MATERIAL "Red" TEXTURE NONE` clears it again (read back as null), then
 *      the key is restored so the document ends textured.
 *
 * Everything is host content: no synthetic pointing is needed, and no number is
 * derived from the display representation. The evidence is command/read level;
 * whether the sampled texture looks right on screen is a representation test,
 * not a pixel/perf acceptance.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) {
    return internals.invoke(command, args || {});
  }
  function sleep(ms) {
    return new Promise(function (resolve) { setTimeout(resolve, ms); });
  }
  async function status() {
    return invoke('cad_status');
  }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await status();
      if (predicate(last)) return last;
      await sleep(120);
    }
    box.steps.push({ step: label, timeout: true, count: last && last.entityCount });
    return last;
  }
  async function readMaterials() {
    return invoke('cad_materials');
  }
  async function materialRow(name) {
    var answer = await readMaterials();
    return (answer.materials || []).find(function (row) { return row.name === name; }) || null;
  }
  async function waitMaterial(name, predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await materialRow(name);
      if (last && predicate(last)) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true, material: last });
    return last;
  }
  function entitiesOf(row) {
    return (row && Array.isArray(row.entities)) ? row.entities.map(Number) : [];
  }
  try {
    var base = null;
    for (var attempt = 0; attempt < 300; attempt += 1) {
      base = await status();
      if (base.documentLabel != null && base.documentReady) break;
      await sleep(100);
    }
    box.base = {
      label: base && base.documentLabel,
      count: base && base.entityCount,
      domain: base && base.applicationDomain,
      error: base && base.error
    };
    if (!base || base.documentLabel == null) return 'no document';
    await invoke('cad_set_application_domain', { domain: 'concept' });
    await waitFor(function (s) { return s.applicationDomain === 'concept'; }, 'concept domain', 5000);

    var textures = await invoke('cad_textures');
    box.textures = textures;
    var keys = (textures && textures.textures || []).map(function (row) { return row.key; });
    if (!keys.length) {
      box.ok = false;
      return 'materials-linux-not-ok';
    }
    var key = keys[0];

    // Only a mesh-carrying row is paintable. The house import lands as
    // `SkpPreviewMesh` rows (the concept domain's own swept bodies are
    // `AcDbSubDMesh`); the outliner label is `<type_key> #<id>`.
    var out = await invoke('cad_outliner');
    var meshes = (out.rows || []).filter(function (row) {
      return row.selectable && /^(SkpPreviewMesh|AcDbSubDMesh) #/.test(String(row.label));
    });
    meshes.sort(function (a, b) { return a.id - b.id; });
    var target = meshes.length ? meshes[meshes.length - 1] : null;
    box.target = target ? { id: target.id, label: target.label } : null;
    if (!target) {
      box.outlinerSample = (out.rows || []).slice(0, 16).map(function (row) {
        return { label: row.label, selectable: row.selectable, kind: row.kind };
      });
      box.ok = false;
      return 'materials-linux-not-ok';
    }
    var entityId = Number(target.id);
    await invoke('cad_select_entities', { entityIds: [entityId] });
    var selected = await waitFor(function (s) {
      return s.selection && s.selection.count === 1;
    }, 'select mesh row', 5000);
    var countBeforePaint = selected && selected.entityCount;

    await invoke('cad_command', { command: 'PAINT Red' });
    var painted = await waitMaterial('Red', function (row) {
      return entitiesOf(row).indexOf(entityId) >= 0;
    }, 'paint assignment', 10000);
    var afterPaint = await status();
    box.paint = {
      entity: entityId,
      material: painted ? painted.name : null,
      entities: entitiesOf(painted),
      faceAssignments: painted ? (painted.faces || []) : [],
      entityCountBefore: countBeforePaint,
      entityCountAfter: afterPaint && afterPaint.entityCount,
      error: afterPaint && afterPaint.error
    };
    if (!painted) {
      box.ok = false;
      return 'materials-linux-not-ok';
    }

    await invoke('cad_command', { command: 'MATERIAL "Red" TEXTURE ' + key });
    var textured = await waitMaterial('Red', function (row) {
      return row.texture === key;
    }, 'texture set', 10000);
    box.textureSet = {
      key: key,
      texture: textured ? textured.texture : null,
      entities: entitiesOf(textured),
      total: (await readMaterials()).total
    };
    if (!textured || entitiesOf(textured).indexOf(entityId) < 0) {
      box.ok = false;
      return 'materials-linux-not-ok';
    }

    await invoke('cad_command', { command: 'MATERIAL "Red" TEXTURE NONE' });
    var cleared = await waitMaterial('Red', function (row) {
      return row.texture == null;
    }, 'texture clear', 10000);
    box.textureClear = {
      texture: cleared ? (cleared.texture == null ? null : cleared.texture) : 'missing',
      entities: entitiesOf(cleared)
    };
    if (!cleared || cleared.texture != null) {
      box.ok = false;
      return 'materials-linux-not-ok';
    }

    await invoke('cad_command', { command: 'MATERIAL "Red" TEXTURE ' + key });
    var restored = await waitMaterial('Red', function (row) {
      return row.texture === key;
    }, 'texture restore', 10000);
    box.textureRestored = {
      texture: restored ? restored.texture : null,
      entities: entitiesOf(restored)
    };

    box.ok = Boolean(
      textures && Array.isArray(textures.textures) &&
      textures.total >= textures.textures.length &&
      box.paint.entityCountAfter === box.paint.entityCountBefore &&
      box.textureSet.texture === key &&
      box.textureSet.entities.indexOf(entityId) >= 0 &&
      box.textureClear.texture == null &&
      box.textureRestored.texture === key
    );
    return box.ok ? 'materials-linux-ok' : 'materials-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
