(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.stored = localStorage.getItem('yacr.mechanical.managerActive');
    box.active = Array.from(document.querySelectorAll('.sw-tray__tab')).filter(function (b) { return b.classList.contains('is-active'); }).map(function (b) { return b.getAttribute('title') || ''; });
    box.displayVisible = !!document.querySelector('.sw-display-manager');
    return 'r33-p2';
  })();
})();
