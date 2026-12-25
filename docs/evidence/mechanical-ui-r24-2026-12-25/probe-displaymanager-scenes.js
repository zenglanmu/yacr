(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.managerTabs = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || b.textContent.trim(); });
    var tab = Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return (b.getAttribute('title') || b.textContent).indexOf('显示管理器') >= 0; });
    box.foundDisplayTab = !!tab;
    if (tab) tab.click();
    await sleep(700);
    box.displayManager = !!document.querySelector('.sw-display-manager');
    box.displayTabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return { text: b.textContent.trim(), active: b.classList.contains('is-active'), selected: b.getAttribute('aria-selected') }; });
    box.materialsInitial = !!document.querySelector('.sw-display-manager__appearance');
    var sceneTab = Array.from(document.querySelectorAll('.sw-display-manager__tab')).find(function (b) { return b.textContent.trim() === '场景'; });
    if (sceneTab) sceneTab.click();
    await sleep(700);
    box.scenesTab = !!document.querySelector('.concept-scenespanel');
    box.scenesText = (document.querySelector('.sw-display-manager__panel') || {}).innerText ? document.querySelector('.sw-display-manager__panel').innerText.replace(/\s+/g, ' ').trim().slice(0, 220) : null;
    box.tabsAfter = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return { text: b.textContent.trim(), active: b.classList.contains('is-active') }; });
    return 'r24-a-probe';
  })();
})();
