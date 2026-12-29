/*
 * Round-5 BIM UI/visual-style evidence probe (evaluated by
 * `YACR_PROBE_CAD_SCRIPT_FILE` inside the real Linux WebView of `yacr`).
 *
 * Creates a small BIM solids scene, switches to the 3D view, sets the visual
 * style named by the runner prelude (`window.__YACR_R5_STYLE`: SHADED,
 * WIREFRAME or XRAY), clicks the ribbon tab named by `window.__YACR_R5_TAB`
 * (default 视图) and records the status visualStyle, command acks and canvas
 * geometry counts. All IPC/DOM interaction is synthetic (not an OS mouse);
 * the PNG is written by the app's own `cad_capture_full`.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await status();
      if (predicate(last)) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true });
    return last;
  }
  box.commands = [];
  async function run(command) {
    try {
      var ack = await invoke('cad_command', { command: command });
      box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 200) });
      return true;
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 300) });
      return false;
    }
  }

  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0
      && typeof s.entityCount === 'number' && s.entityCount >= 4;
  }, 'document', 25000);
  if (box.steps.length > 0) { box.failed = 'no-document'; return 'no-document'; }
  box.entityBefore = before.entityCount;
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);

  var commands = [
    'PLATE 0 0 4 2 0.25 Plate A',
    'BOLTS 0 0 4 0 1 0.5 1 3 Bolt row',
    'WELDS 0 0 0 2 0 0 0.5 Weld A',
    'MECHANICALEQUIPMENT 10 6 1 1 1 AHU 1',
    'WALL 0 8 6 8 0.2 3'
  ];
  for (var index = 0; index < commands.length; index += 1) {
    await run(commands[index]);
    await sleep(220);
  }
  var after = await waitFor(function (s) {
    return typeof s.entityCount === 'number' && s.entityCount > before.entityCount;
  }, 'entities created', 15000);
  box.entityAfter = after.entityCount;

  try { await invoke('cad_command', { command: 'SWITCH2D3D' }); } catch (error) {}
  await sleep(600);
  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
  await sleep(700);

  var style = (typeof window.__YACR_R5_STYLE === 'string') ? window.__YACR_R5_STYLE : 'SHADED';
  box.styleRequested = style;
  await run('VSCURRENT ' + style);
  await sleep(700);
  var styled = await status();
  box.visualStyle = styled.visualStyle || null;
  box.view = styled.view || null;

  var tab = (typeof window.__YACR_R5_TAB === 'string') ? window.__YACR_R5_TAB : '视图';
  var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
  box.ribbonTabs = tabs.map(function (el) { return (el.textContent || '').trim(); });
  var target = tabs.find(function (el) { return (el.textContent || '').trim() === tab; });
  if (target) { target.click(); box.clickedTab = tab; }
  await sleep(500);

  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
  await sleep(500);
  box.canvas = {
    canvasPresent: document.querySelector('canvas') !== null,
    nativeInput: document.querySelector('.native-input') !== null
  };
  box.done = true;
  return JSON.stringify(box);
})();
