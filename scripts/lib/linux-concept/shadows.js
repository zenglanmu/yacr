/*
 * Focused Linux-client evidence for the document sun's cast-shadow flag
 * (ADR-0113): `SHADOWS CAST ON|OFF` writes the persisted `cast` field, the
 * `cad_display` read reports it, and it is independent of "use sun for shading".
 *
 * Native-below only: `dom-canvas` refuses `SHADOWS CAST ON` with
 * `unsupported-runtime: shadows.cast` (its renderer has no shadow pass), so a
 * refusal here would be reported, never silently ignored.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') return 'no-tauri-internals';
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function display() { return invoke('cad_display'); }
  async function command(text) {
    var ack = null;
    try {
      ack = await invoke('cad_command', { command: text });
    } catch (error) {
      ack = 'threw: ' + String(error);
    }
    await sleep(350);
    var state = await status();
    box.steps.push({ command: text, ack: ack, error: state && state.error });
    return state;
  }
  try {
    var base = null;
    for (var attempt = 0; attempt < 300; attempt += 1) {
      base = await status();
      if (base.documentLabel != null && base.documentReady) break;
      await sleep(100);
    }
    if (!base || base.documentLabel == null) return 'no document';
    box.base = { label: base.documentLabel, count: base.entityCount, domain: base.applicationDomain };
    await invoke('cad_set_application_domain', { domain: 'concept' });
    await sleep(400);

    box.before = await display();
    await command('SHADOWS ON');
    await command('SHADOWS SUN 135 45');
    await command('SHADOWS CAST ON');
    box.castOn = await display();

    await command('SHADOWS OFF');
    box.shadingOff = await display();

    await command('SHADOWS CAST OFF');
    box.castOff = await display();

    // Leave the document with cast on so a screenshot run can observe it.
    await command('SHADOWS ON');
    await command('SHADOWS CAST ON');
    box.final = await display();

    var row = function (answer) { return (answer && answer.shadows) || {}; };
    box.ok = Boolean(
      row(box.castOn).cast === true &&
      row(box.shadingOff).cast === true &&
      row(box.shadingOff).enabled === false &&
      row(box.castOff).cast === false &&
      row(box.final).cast === true &&
      row(box.final).enabled === true
    );
    return box.ok ? 'shadows-linux-ok' : 'shadows-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
