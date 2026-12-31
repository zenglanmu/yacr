/*
 * Round-40 UI evidence probe: shared properties palette with selected lines.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') { box.failed = 'no-tauri-internals'; return 'no-tauri-internals'; }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) { last = await status(); if (predicate(last)) return last; await sleep(150); }
    return last;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await sleep(900);
  await invoke('cad_command', { command: 'SELECTALL' });
  await sleep(700);
  var propBtn = Array.from(document.querySelectorAll('.ribbon-button')).find(function (el) { return (el.textContent || '').trim() === '属性'; });
  if (propBtn) { propBtn.click(); await sleep(900); box.clicked = '属性'; }
  var palette = document.querySelector('.properties, [class*="properties"]');
  var root = document.querySelector('.properties__rows') ? document.querySelector('.properties__rows').closest('section, aside, div[class*="properties"]') : null;
  box.palettePresent = root !== null;
  var rows = root ? Array.from(root.querySelectorAll('.properties__row')) : [];
  box.rowCount = rows.length;
  box.rows = rows.map(function (el) { return (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 80); }).slice(0, 10);
  box.titles = rows.map(function (el) { var d = el.querySelector('dt'); return d ? (d.getAttribute('title') || '') : ''; }).slice(0, 10);
  box.inputs = root ? Array.from(root.querySelectorAll('input, select')).map(function (el) { return el.getAttribute('aria-label') || el.getAttribute('title') || ''; }).slice(0, 8) : [];
  box.selected = (await status()).selectedCount ?? null;
  reveal(root || palette);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
