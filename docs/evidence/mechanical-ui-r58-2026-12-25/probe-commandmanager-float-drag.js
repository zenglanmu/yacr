(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() {
    var tab = document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 }));
  }
  return (async function () {
    await sleep(1500);
    openMenu();
    await sleep(300);
    var float = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('浮动 CommandManager') >= 0; });
    if (float) float.click();
    await sleep(450);
    var band = document.querySelector('.domain-ribbon');
    var handle = document.querySelector('.ribbon-float-handle');
    box.floating = !!band && band.className.indexOf('domain-ribbon--floating') >= 0;
    box.handle = !!handle;
    box.initialStyle = band ? { left: band.style.left, top: band.style.top } : null;
    if (handle) {
      var r = handle.getBoundingClientRect();
      var x = r.left + r.width / 2;
      var y = r.top + r.height / 2;
      try { handle.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true, pointerId: 1, button: 0, buttons: 1, clientX: x, clientY: y })); } catch (e) { box.downError = String(e); }
      await sleep(100);
      try { handle.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, cancelable: true, pointerId: 1, buttons: 1, clientX: x + 120, clientY: y + 60 })); } catch (e) { box.moveError = String(e); }
      await sleep(100);
      try { handle.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true, pointerId: 1, button: 0, buttons: 0, clientX: x + 120, clientY: y + 60 })); } catch (e) { box.upError = String(e); }
      await sleep(200);
    }
    box.finalStyle = band ? { left: band.style.left, top: band.style.top } : null;
    return 'r58-a-probe';
  })();
})();
