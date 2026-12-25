(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.pageStored = localStorage.getItem('yacr.mechanical.displayPage');
    box.managerActive = (document.querySelector('.sw-tray__tab.is-active') || {}).getAttribute ? document.querySelector('.sw-tray__tab.is-active').getAttribute('title') : null;
    box.tabs = Array.from(document.querySelectorAll('.sw-display-manager__tab')).map(function (b) { return { text: b.textContent.trim(), active: b.classList.contains('is-active') }; });
    return 'r45-p2';
  })();
})();
