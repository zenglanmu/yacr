(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function makeDT() { var store = {}; return { effectAllowed: '', dropEffect: '', setData: function (k, v) { store[k] = v; }, getData: function (k) { return store[k] || ''; } }; }
  function fire(el, type, dt, y) { var ev = new Event(type, { bubbles: true, cancelable: true }); Object.defineProperty(ev, 'dataTransfer', { value: dt }); if (y !== undefined) Object.defineProperty(ev, 'clientY', { value: y }); el.dispatchEvent(ev); }
  return (async function () {
    await sleep(1500);
    box.managerBefore = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || ''; });
    var tabs = Array.from(document.querySelectorAll('.sw-tray__tab'));
    var first = tabs[0]; var last = tabs[tabs.length - 1];
    var dt = makeDT();
    fire(last, 'dragstart', dt);
    await sleep(120);
    var rect = first.getBoundingClientRect();
    fire(first, 'dragover', dt, rect.top + 2);
    await sleep(80);
    box.dropClass = first.className;
    fire(first, 'drop', dt, rect.top + 2);
    await sleep(500);
    box.managerAfter = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || ''; });
    box.managerActive = Array.from(document.querySelectorAll('.sw-tray__tab.is-active')).map(function (b) { return b.getAttribute('title') || ''; });
    box.managerStored = localStorage.getItem('yacr.mechanical.managerPaneTabs');
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(500);
    var dp = document.querySelector('.sw-taskpane__drawer-pin');
    box.drawerPin = !!dp;
    box.drawerPinBefore = dp ? dp.getAttribute('aria-pressed') : null;
    if (dp) dp.click();
    await sleep(350);
    dp = document.querySelector('.sw-taskpane__drawer-pin');
    var rp = document.querySelector('.sw-taskpane__pin');
    box.drawerPinAfter = dp ? dp.getAttribute('aria-pressed') : null;
    box.railPinAfter = rp ? rp.getAttribute('aria-pressed') : null;
    return 'r35-a-probe';
  })();
})();
