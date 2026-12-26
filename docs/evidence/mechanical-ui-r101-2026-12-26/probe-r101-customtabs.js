(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function tabTexts() {
    return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); });
  }
  return (async function () {
    await sleep(1400);
    box.tabsBefore = tabTexts();
    var firstTab = document.querySelector('.ribbon-tab');
    if (firstTab) {
      firstTab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    }
    await sleep(350);
    var customize = Array.from(document.querySelectorAll('.context-menu__label'))
      .filter(function (l) { return l.textContent.trim().indexOf('自定义 CommandManager') >= 0; })[0];
    box.customizeEntry = !!customize;
    if (customize) customize.closest('button').click();
    await sleep(500);
    box.dialog = !!document.querySelector('[role="dialog"][aria-modal="true"]');
    var newTab = document.querySelector('.cm-customize__new-tab');
    box.newTabButton = !!newTab;
    if (newTab) newTab.click();
    await sleep(500);
    var nameInput = document.querySelector('.cm-customize__name-input');
    box.nameInput = !!nameInput;
    if (nameInput) {
      setInput(nameInput, '我的工具');
      await sleep(200);
      var rename = document.querySelector('.cm-customize__rename');
      box.renameButton = !!rename;
      if (rename) rename.click();
      await sleep(500);
    }
    box.customRows = Array.from(document.querySelectorAll('.cm-customize__custom-row')).map(function (r) { return r.textContent.trim().slice(0, 40); });
    var cmdsTab = Array.from(document.querySelectorAll('.cm-customize__tab'))
      .filter(function (t) { return t.textContent.trim().indexOf('命令') >= 0; })[0];
    if (cmdsTab) cmdsTab.click();
    await sleep(400);
    var target = document.querySelector('.cm-customize__target select');
    box.targetSelect = !!target;
    if (target) {
      var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
      setter.call(target, target.options[0].value);
      target.dispatchEvent(new Event('change', { bubbles: true }));
      await sleep(200);
    }
    var addBtn = Array.from(document.querySelectorAll('button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '添加到页签 直线'; })[0];
    box.addButton = !!addBtn;
    if (addBtn) addBtn.click();
    await sleep(500);
    var close = Array.from(document.querySelectorAll('.cm-customize__backdrop button'))
      .filter(function (b) { return b.textContent.trim() === '关闭' || (b.getAttribute('aria-label') || '') === '关闭'; })[0];
    if (close) close.click();
    await sleep(500);
    box.tabsAfter = tabTexts();
    var custom = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '我的工具'; })[0];
    box.customTabAppended = !!custom;
    if (custom) {
      custom.click();
      await sleep(400);
      box.customButtons = Array.from(document.querySelectorAll('button.ribbon-button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); }).slice(0, 10);
    }
    return 'customtabs-probe';
  })();
})();
