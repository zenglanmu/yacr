(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function style() { var b = document.querySelector('.domain-ribbon'); return b ? { left: b.style.left, top: b.style.top } : null; }
  return (async function () {
    await sleep(1500);
    openMenu(); await sleep(300);
    var f = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('浮动 CommandManager') >= 0; });
    if (f) f.click();
    await sleep(450);
    var h = document.querySelector('.ribbon-float-handle');
    box.initial = style();
    box.handle = !!h;
    if (h) {
      h.focus();
      h.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }));
      await sleep(150);
      box.afterRight = style();
      h.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', shiftKey: true, bubbles: true, cancelable: true }));
      await sleep(150);
      box.afterShiftDown = style();
      h.dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true, cancelable: true }));
      await sleep(150);
      box.afterHome = style();
    }
    return 'r60-a-probe';
  })();
})();
