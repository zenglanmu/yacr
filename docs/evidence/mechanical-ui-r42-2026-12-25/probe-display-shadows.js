(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return (b.getAttribute('title') || '') === '显示管理器'; });
    if (tab) tab.click();
    await sleep(450);
    var shadows = Array.from(document.querySelectorAll('.sw-display-manager__tab')).find(function (b) { return b.textContent.trim() === '阴影'; });
    if (shadows) shadows.click();
    await sleep(700);
    box.tabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return b.textContent.trim(); });
    box.shadowsPage = !!document.querySelector('.concept-displaypanels');
    return 'r42-b-probe';
  })();
})();
