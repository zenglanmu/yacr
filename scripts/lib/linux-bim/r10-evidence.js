/*
 * Round-10 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R10_MODE: `architecture` or `structure` ribbon tab.
 * Records computed geometry for the BIM chrome classes so the screenshot can be
 * paired with measured titlebar/tab/ribbon/dock values.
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
  function rect(selector) {
    var el = document.querySelector(selector);
    if (!el) return null;
    var r = el.getBoundingClientRect();
    var cs = getComputedStyle(el);
    return { w: Math.round(r.width), h: Math.round(r.height), bg: cs.backgroundColor, font: cs.fontSize };
  }
  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    box.tabs = tabs.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R10_MODE === 'string') ? window.__YACR_R10_MODE : 'architecture';
  box.mode = mode;
  clickTab(mode === 'structure' ? '结构' : '建筑');
  await sleep(700);
  box.coloredInline = document.querySelectorAll('.ribbon-button svg [fill^="#"], .ribbon-button svg [stroke^="#"]').length;
  box.ribbonButtons = Array.from(document.querySelectorAll('.ribbon-button'))
    .slice(0, 40).map(function (el) { return (el.textContent || '').trim(); });
  box.metrics = {
    titlebar: rect('.titlebar'),
    ribbon: rect('.ribbon'),
    activeTab: rect('.ribbon-tab[aria-selected="true"]'),
    firstPanel: rect('.ribbon-panel'),
    typeField: rect('.bim-dock__type-field'),
    paletteHead: rect('.bim-dock__palette-head'),
    paletteBody: rect('.bim-dock__palette-body'),
    browserHead: rect('.bim-dock__browser-tab'),
    statusbar: rect('.domain-statusbar'),
  };
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
