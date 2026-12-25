(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function firePD(el) {
    var ev;
    try { ev = new PointerEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }); }
    catch (e) { ev = new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }); }
    el.dispatchEvent(ev);
  }
  return (async function () {
    await sleep(1500);
    var pin = document.querySelector('.sw-taskpane__pin');
    box.pinFound = !!pin;
    box.pinBefore = pin ? pin.getAttribute('aria-pressed') : null;
    if (pin) pin.click();
    await sleep(350);
    pin = document.querySelector('.sw-taskpane__pin');
    box.pinAfter = pin ? pin.getAttribute('aria-pressed') : null;
    var canvas = document.querySelector('.workspace__canvas');
    box.canvas = !!canvas;
    if (canvas) firePD(canvas);
    await sleep(450);
    var dock = document.querySelector('.sw-taskpane-dock');
    box.dockAfterCanvas = dock ? dock.className : null;
    var toggle = document.querySelector('.sw-taskpane__toggle');
    if (toggle) toggle.click();
    await sleep(450);
    dock = document.querySelector('.sw-taskpane-dock');
    box.dockAfterToggle = dock ? dock.className : null;
    return 'r33-a-probe';
  })();
})();
