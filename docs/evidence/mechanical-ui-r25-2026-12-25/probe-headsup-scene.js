(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.headsup = Array.from(document.querySelectorAll('.sw-headsup button')).map(function (b) { return { title: b.getAttribute('title'), disabled: !!b.disabled }; });
    var scene = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '场景'; });
    box.sceneButton = !!scene;
    if (scene) scene.click();
    await sleep(800);
    box.managerTabs = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return { text: b.getAttribute('title') || b.textContent.trim(), active: b.classList.contains('is-active') }; });
    box.displayTabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return { text: b.textContent.trim(), active: b.classList.contains('is-active') }; });
    box.scenesPanel = !!document.querySelector('.concept-scenespanel');
    return 'r25-a-probe';
  })();
})();
