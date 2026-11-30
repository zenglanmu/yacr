/*
 * Focused Linux-client evidence for the document texture library (ADR-0111):
 * `cad_textures` lists the base-colour textures an importer stored in the open
 * document. Synthetic DOM input is not needed; this read is host content.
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
    var textures = await invoke('cad_textures');
    var materials = await invoke('cad_materials');
    box.textures = textures;
    box.materials = materials;
    box.ok = Boolean(textures && Array.isArray(textures.textures));
    return box.ok ? 'materials-linux-ok' : 'materials-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
