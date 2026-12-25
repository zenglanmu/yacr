(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var pin = document.querySelector('.sw-taskpane__pin');
    box.pin = pin ? pin.getAttribute('aria-pressed') : null;
    box.stored = localStorage.getItem('yacr.mechanical.taskPanePinned');
    box.dock = (document.querySelector('.sw-taskpane-dock') || {}).className || null;
    return 'r34-pin-p2';
  })();
})();
