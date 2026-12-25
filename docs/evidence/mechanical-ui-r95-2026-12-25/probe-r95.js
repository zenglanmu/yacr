(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function labelOf(el) { return (el.getAttribute('aria-label') || el.getAttribute('title') || el.textContent || '').trim(); }
  return (async function () {
    await sleep(1200);
    var entries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button[data-entry-id]'));
    box.entryIds = entries.map(function (b) { return b.getAttribute('data-entry-id'); });
    var cp = entries.filter(function (b) { return b.getAttribute('data-entry-id') === 'custom_properties'; })[0];
    box.customPropertiesEntry = !!cp;
    if (cp) cp.click();
    await sleep(500);
    var body = document.querySelector('.sw-taskpane__custom-properties');
    box.customPropertiesBody = !!body;
    box.customPropertiesText = body ? body.innerText.replace(/\s+/g, ' ').trim().slice(0, 260) : null;

    function clickTab(name) {
      var tab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return t.textContent.trim() === name; })[0];
      if (tab) tab.click();
      return !!tab;
    }
    function findRibbon(label) {
      return Array.from(document.querySelectorAll('button.ribbon-button')).filter(function (b) { return labelOf(b) === label; })[0] || null;
    }

    box.assemblyTab = clickTab('装配体');
    await sleep(250);
    var cpBtn = findRibbon('线性零部件阵列');
    box.componentPatternButton = !!cpBtn;
    if (cpBtn) cpBtn.click();
    await sleep(500);
    var cpPanel = document.querySelector('.assembly-mates');
    box.componentPatternPanel = !!cpPanel;
    box.componentPatternText = cpPanel ? cpPanel.innerText.replace(/\s+/g, ' ').trim().slice(0, 160) : null;

    box.featuresTab = clickTab('特征');
    await sleep(250);
    var holeBtn = findRibbon('孔');
    box.holeButton = !!holeBtn;
    if (holeBtn) holeBtn.click();
    await sleep(500);
    var holePanel = document.querySelector('.drawing-fields');
    box.holePanel = !!holePanel;
    box.holeText = holePanel ? holePanel.innerText.replace(/\s+/g, ' ').trim().slice(0, 160) : null;

    box.drawingTab = clickTab('工程图');
    await sleep(250);
    var cutBtn = findRibbon('焊件切割清单');
    box.cutlistButton = !!cutBtn;
    if (cutBtn) cutBtn.click();
    await sleep(500);
    var pathInput = document.querySelector('input[aria-label="CSV 路径"]');
    box.cutlistExportInput = !!pathInput;
    box.cutlistExportButton = Array.from(document.querySelectorAll('button')).some(function (b) { return (b.textContent || '').trim() === '导出切割清单（CSV）'; });
    return 'r95-probe-done';
  })();
})();
