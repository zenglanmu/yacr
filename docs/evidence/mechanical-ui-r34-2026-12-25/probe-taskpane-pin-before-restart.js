(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var pin = document.querySelector('.sw-taskpane__pin');
    box.pinBefore = pin ? pin.getAttribute('aria-pressed') : null;
    if (pin) pin.click();
    await sleep(400);
    pin = document.querySelector('.sw-taskpane__pin');
    box.pinAfter = pin ? pin.getAttribute('aria-pressed') : null;
    box.stored = localStorage.getItem('yacr.mechanical.taskPanePinned');
    return 'r34-pin-p1';
  })();
})();
