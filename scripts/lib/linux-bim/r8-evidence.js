/*
 * Round-8 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode comes from window.__YACR_R8_MODE:
 *   - `filter`: click the BIM status bar selection-filter item (FILTER);
 *   - `colorscheme`: 建筑 tab → 颜色方案 opens the color scheme panel.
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
  function setInput(el, value) {
    if (!el) return false;
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }
  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R8_MODE === 'string') ? window.__YACR_R8_MODE : 'filter';
  box.mode = mode;

  if (mode === 'filter') {
    var items = Array.from(document.querySelectorAll('.domain-statusbar__item'));
    box.statusItems = items.map(function (el) {
      return { text: (el.textContent || '').trim(), title: el.getAttribute('title') };
    });
    var item = items.find(function (el) {
      var text = (el.textContent || '').trim();
      var title = el.getAttribute('title') || '';
      return text.indexOf('选择过滤器') >= 0 || title.indexOf('对象选择过滤器') >= 0 || text.indexOf('Select Filter') >= 0;
    });
    if (item) { item.click(); box.clickedStatusItem = true; }
    await sleep(900);
    box.filterDialogPresent = document.querySelector('.selection-filter') !== null;
    var dialog = document.querySelector('.selection-filter');
    box.filterDialogText = dialog ? (dialog.textContent || '').slice(0, 200) : null;
  } else {
    var ack = await invoke('cad_command', { command: 'COLORSCHEME Small 0 10 #3C6E9A' });
    box.commandAck = String(JSON.stringify(ack)).slice(0, 160);
    clickTab('建筑');
    await sleep(500);
    clickButton('颜色方案');
    await sleep(900);
    var panel = document.querySelector('.bim-colorscheme');
    box.colorPanelPresent = panel !== null;
    box.colorPanelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    if (panel && typeof panel.scrollIntoView === 'function') { panel.scrollIntoView({ block: 'center' }); }
    await sleep(300);
    setInput(document.querySelector('.bim-colorscheme__label'), 'Small');
    setInput(document.querySelector('.bim-colorscheme__min'), '0');
    setInput(document.querySelector('.bim-colorscheme__max'), '10');
    setInput(document.querySelector('.bim-colorscheme__color'), '#3C6E9A');
    await sleep(350);
    var btn = document.querySelector('.bim-colorscheme .concept-panel__action');
    if (btn) { btn.click(); box.clickedApply = true; }
    await sleep(500);
  }
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
