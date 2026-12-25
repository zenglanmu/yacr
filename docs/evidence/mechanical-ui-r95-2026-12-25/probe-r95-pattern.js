(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function labelOf(el) { return (el.getAttribute('aria-label') || el.getAttribute('title') || el.textContent || '').trim(); }
  function clickTab(name) {
    var tab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return t.textContent.trim() === name; })[0];
    if (tab) tab.click();
    return !!tab;
  }
  function findRibbon(label) {
    return Array.from(document.querySelectorAll('button.ribbon-button')).filter(function (b) { return labelOf(b) === label; })[0] || null;
  }
  return (async function () {
    await sleep(1000);
    box.assemblyTab = clickTab('装配体');
    await sleep(250);
    var b = findRibbon('线性零部件阵列');
    box.componentPatternButton = !!b;
    if (b) b.click();
    await sleep(600);
    box.componentPatternPanel = !!document.querySelector('.assembly-mates');
    box.componentPatternText = box.componentPatternPanel ? document.querySelector('.assembly-mates').innerText.replace(/\s+/g, ' ').trim().slice(0, 200) : null;
    return 'done';
  })();
})();
