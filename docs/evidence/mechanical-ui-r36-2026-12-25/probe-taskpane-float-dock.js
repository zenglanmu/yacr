(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, x, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); if (dt) Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (x !== undefined) Object.defineProperty(ev, 'clientX', { value: x }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  function hsTitles() { return Array.from(document.querySelectorAll('.sw-headsup__button')).map(function (b) { return b.getAttribute('title') || ''; }); }
  return (async function () {
    await sleep(1500);
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(450);
    var head = document.querySelector('.sw-taskpane__drawer-head');
    box.head = !!head;
    if (head) head.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(450);
    var dock = document.querySelector('.sw-taskpane-dock');
    box.floatClass = dock ? dock.className : null;
    box.floatLeft = dock ? dock.style.left : null;
    box.floatTop = dock ? dock.style.top : null;
    var dockBtn = document.querySelector('.sw-taskpane__drawer-dock');
    box.dockBtn = !!dockBtn;
    if (dockBtn) dockBtn.click();
    await sleep(450);
    dock = document.querySelector('.sw-taskpane-dock');
    box.afterDockClass = dock ? dock.className : null;
    box.hsBefore = hsTitles();
    var first = document.querySelector('.sw-headsup__button');
    var dt = makeDT();
    if (first) fire(first, 'dragstart', dt);
    await sleep(150);
    if (first) fire(first, 'dragend', dt, 10, 10);
    await sleep(500);
    box.hsAfter = hsTitles();
    box.hsStored = localStorage.getItem('yacr.mechanical.headsupHidden');
    return 'r36-a-probe';
  })();
})();
