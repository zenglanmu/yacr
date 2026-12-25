(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return (b.getAttribute('title') || '') === '显示管理器'; });
    if (tab) tab.click();
    await sleep(500);
    box.tabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return b.textContent.trim(); });
    var shadows = Array.from(document.querySelectorAll('.sw-display-manager__tab')).find(function (b) { return b.textContent.trim() === '阴影'; });
    if (shadows) shadows.click();
    await sleep(700);
    box.shadowsPage = !!document.querySelector('.concept-displaypanels');
    box.shadowsText = (document.querySelector('.sw-display-manager__panel') || {}).innerText ? document.querySelector('.sw-display-manager__panel').innerText.replace(/\s+/g, ' ').trim().slice(0, 180) : null;
    var fog = Array.from(document.querySelectorAll('.sw-display-manager__tab')).find(function (b) { return b.textContent.trim() === '雾'; });
    if (fog) fog.click();
    await sleep(700);
    box.fogPage = !!document.querySelector('.concept-displaypanels');
    box.fogText = (document.querySelector('.sw-display-manager__panel') || {}).innerText ? document.querySelector('.sw-display-manager__panel').innerText.replace(/\s+/g, ' ').trim().slice(0, 180) : null;
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }));
    await sleep(600);
    var input = document.querySelector('.sw-help-center__search-input');
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, 'SKETCH');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(400);
    }
    box.helpRows = Array.from(document.querySelectorAll('.sw-help-center__row-label')).map(function (e) { return e.textContent.trim(); });
    box.helpCount = document.querySelectorAll('.sw-help-center__item').length;
    return 'r42-a-probe';
  })();
})();
