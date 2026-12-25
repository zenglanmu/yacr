(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function setInput(input, value) { var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; setter.call(input, value); input.dispatchEvent(new Event('input', { bubbles: true })); }
  return (async function () {
    await sleep(1500);
    var recent = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '最近文件'; });
    if (recent) recent.click();
    await sleep(700);
    var input = document.querySelector('.sw-taskpane__recent input[type="search"]');
    box.found = !!input;
    box.placeholder = input ? input.getAttribute('placeholder') : null;
    if (input) {
      setInput(input, 'r85-a');
      await sleep(300);
      box.matchText = document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 160);
      setInput(input, 'no-such-file-zzz');
      await sleep(300);
      box.emptyText = document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 160);
    }
    return 'r85-a-probe';
  })();
})();
