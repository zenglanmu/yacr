/*
 * Round-37 UI evidence probe: ViewCube context menu.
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
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var cube = document.querySelector('.viewcube');
  box.cubePresent = cube !== null;
  if (cube) {
    var rect = cube.getBoundingClientRect();
    box.rect = { x: Math.round(rect.x), y: Math.round(rect.y), w: Math.round(rect.width), h: Math.round(rect.height) };
    cube.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: rect.x + rect.width / 2, clientY: rect.y + rect.height / 2, button: 2 }));
    await sleep(700);
  }
  var menu = document.querySelector('.context-menu');
  box.menuPresent = menu !== null;
  box.menuRole = menu ? menu.getAttribute('role') : null;
  box.menuItems = menu ? Array.from(menu.querySelectorAll('[role^="menuitem"]')).map(function (el) { return { text: (el.textContent || '').trim(), disabled: el.getAttribute('aria-disabled') || null, title: el.getAttribute('title') || null }; }).slice(0, 14) : [];
  box.menuFocused = menu ? menu.contains(document.activeElement) : false;
  box.activeRole = document.activeElement ? document.activeElement.getAttribute('role') : null;
  reveal(menu || cube);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
