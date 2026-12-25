(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function item(prefix) { return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf(prefix) >= 0; }); }
  return (async function () {
    await sleep(1500);
    openMenu(); await sleep(250); var f = item('浮动 CommandManager'); if (f) f.click(); await sleep(350);
    var h = document.querySelector('.ribbon-float-handle');
    if (h) {
      var r = h.getBoundingClientRect(); var x = r.left + r.width / 2; var y = r.top + r.height / 2;
      h.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true, pointerId: 1, button: 0, buttons: 1, clientX: x, clientY: y }));
      await sleep(80);
      h.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, cancelable: true, pointerId: 1, buttons: 1, clientX: x + 120, clientY: y + 60 }));
      await sleep(80);
      h.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true, pointerId: 1, button: 0, buttons: 0, clientX: x + 120, clientY: y + 60 }));
      await sleep(200);
    }
    openMenu(); await sleep(250); var c = item('自定义 CommandManager'); if (c) c.click(); await sleep(400);
    var t = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; }); if (t) t.click(); await sleep(300);
    var l = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (el) { return el.textContent.trim().indexOf('锁定 CommandManager') >= 0; });
    var i = l ? l.querySelector('input') : null; if (i) i.click(); await sleep(300);
    var close = document.querySelector('.cm-customize__head button'); if (close) close.click(); await sleep(300);
    var band = document.querySelector('.domain-ribbon');
    box.stored = localStorage.getItem('yacr.mechanical.ribbonFloat');
    box.className = band ? band.className : null;
    box.style = band ? { left: band.style.left, top: band.style.top } : null;
    box.handle = !!document.querySelector('.ribbon-float-handle');
    return 'r59-p1';
  })();
})();
