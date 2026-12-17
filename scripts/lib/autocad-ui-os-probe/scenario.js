// Result collection for the OS-level input probe. Real X11 XTEST pointer and
// keyboard input is injected by `scripts/autocad-ui-os-probe.cjs`; this script
// only observes the real WebView events and host state, never synthesizes UI
// events itself.
(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var events = box.events = { pointerdown: 0, mousedown: 0, click: 0, keydown: 0 };
  window.addEventListener('pointerdown', function () { events.pointerdown += 1; }, true);
  window.addEventListener('mousedown', function () { events.mousedown += 1; }, true);
  window.addEventListener('click', function () { events.click += 1; }, true);
  window.addEventListener('keydown', function () { events.keydown += 1; }, true);

  function invoke(name, args) { return window.__TAURI_INTERNALS__.invoke(name, args); }
  var timeline = box.timeline = [];
  var lastActive = null;
  var lastGalleryTrigger = null;
  var polling = setInterval(function () {
    invoke('cad_layers').then(function (layers) {
      var active = layers && layers.active;
      if (active !== lastActive) {
        lastActive = active;
        timeline.push({ t: Date.now(), active: active });
      }
    }).catch(function () {});
    var trigger = document.querySelector('.ribbon-gallery__trigger');
    if (trigger) lastGalleryTrigger = (trigger.textContent || '').trim();
  }, 300);

  setTimeout(async function () {
    clearInterval(polling);
    try {
      var layers = await invoke('cad_layers');
      var states = await invoke('cad_layer_states');
      var status = await invoke('cad_status');
      box.final = {
        layerNames: (layers.layers || []).map(function (row) { return row.name; }),
        active: layers ? layers.active : null,
        stateNames: (states.states || []).map(function (row) { return row.name; }),
        stateRows: states.states || [],
        commandLine: !!document.querySelector('#cad-command'),
        qatMenuOpen: !!document.querySelector('.qat-customize-menu'),
        layerPalette: !!document.querySelector('.layers'),
        statesDialog: !!document.querySelector('.layer-states'),
        galleryTrigger: lastGalleryTrigger,
        galleryMenu: !!document.querySelector('.ribbon-gallery__menu'),
        visualStyle: status ? status.visualStyle : null,
        vstyleMenu: !!document.querySelector('.ribbon-vstyle__menu'),
        vstyleTrigger: (function () { var el = document.querySelector('.ribbon-vstyle__trigger'); return el ? (el.textContent || '').trim() : null; })(),
        commandLog: (status.commandLog || []).map(function (entry) { return entry.command; }),
      };
      box.done = true;
    } catch (error) {
      box.error = String(error && error.stack || error);
    }
  }, 15000);
  return 'os-scenario-started';
})();
