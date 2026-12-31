// Seventh batch of user-visible copy cleanup: the 173 `draw.kind.*.hint`
// values that used to expose the generic named-refusal/development sentence now
// state only that the feature is unavailable in this version. Every `.label`
// stays untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const UNAVAILABLE_ZH = "此功能在当前版本中不可用。";
const UNAVAILABLE_EN = "This feature is not available in this version.";

const KEYS = [
  'draw.kind.actbasepoint.hint',
  'draw.kind.activityinsightsclose.hint',
  'draw.kind.activityinsightsopen.hint',
  'draw.kind.adjust.hint',
  'draw.kind.ameconvert.hint',
  'draw.kind.analysiscurvature.hint',
  'draw.kind.analysisdraft.hint',
  'draw.kind.analysisoptions.hint',
  'draw.kind.analysiszebra.hint',
  'draw.kind.anipath.hint',
  'draw.kind.appautoloader.hint',
  'draw.kind.appstore.hint',
  'draw.kind.assistantclose.hint',
  'draw.kind.assistantopen.hint',
  'draw.kind.attachurl.hint',
  'draw.kind.bdetect.hint',
  'draw.kind.blockicon.hint',
  'draw.kind.blocksdataoption.hint',
  'draw.kind.blockspalette.hint',
  'draw.kind.blockspaletteclose.hint',
  'draw.kind.blocktoxref.hint',
  'draw.kind.brep.hint',
  'draw.kind.browser.hint',
  'draw.kind.bsearch.hint',
  'draw.kind.centerdisassociate.hint',
  'draw.kind.centerreassociate.hint',
  'draw.kind.centerreset.hint',
  'draw.kind.checkstandards.hint',
  'draw.kind.churls.hint',
  'draw.kind.commandmacros.hint',
  'draw.kind.commandmacrosclose.hint',
  'draw.kind.compare.hint',
  'draw.kind.compareclose.hint',
  'draw.kind.compareexport.hint',
  'draw.kind.compareimport.hint',
  'draw.kind.compareinfo.hint',
  'draw.kind.compile.hint',
  'draw.kind.convertoldlights.hint',
  'draw.kind.convtomesh.hint',
  'draw.kind.convtonurbs.hint',
  'draw.kind.convtosolid.hint',
  'draw.kind.convtosurface.hint',
  'draw.kind.coordinationmodelattach.hint',
  'draw.kind.copyfromtrace.hint',
  'draw.kind.copylink.hint',
  'draw.kind.copym.hint',
  'draw.kind.countarea.hint',
  'draw.kind.countareaclose.hint',
  'draw.kind.countclose.hint',
  'draw.kind.countlist.hint',
  'draw.kind.countlistclose.hint',
  'draw.kind.countnavnext.hint',
  'draw.kind.countnavprev.hint',
  'draw.kind.counttable.hint',
  'draw.kind.cui.hint',
  'draw.kind.cuiexport.hint',
  'draw.kind.cuiimport.hint',
  'draw.kind.cuiload.hint',
  'draw.kind.cuiunload.hint',
  'draw.kind.customize.hint',
  'draw.kind.cvadd.hint',
  'draw.kind.cvhide.hint',
  'draw.kind.cvrebuild.hint',
  'draw.kind.cvremove.hint',
  'draw.kind.cvshow.hint',
  'draw.kind.dashcompare.hint',
  'draw.kind.dashdataextraction.hint',
  'draw.kind.dashdgnexport.hint',
  'draw.kind.dashdgnimport.hint',
  'draw.kind.dashdwfattach.hint',
  'draw.kind.dashgraphicsconfig.hint',
  'draw.kind.dashhyperlink.hint',
  'draw.kind.dashinsertcontent.hint',
  'draw.kind.dashinterfere.hint',
  'draw.kind.dashmarkupassist.hint',
  'draw.kind.dashmarkupimport.hint',
  'draw.kind.datalink.hint',
  'draw.kind.datalinkupdate.hint',
  'draw.kind.dbcclose.hint',
  'draw.kind.dbcconfigure.hint',
  'draw.kind.dbcdefinellt.hint',
  'draw.kind.dbcdefinelt.hint',
  'draw.kind.dbconnect.hint',
  'draw.kind.dcradius.hint',
  'draw.kind.dcvertical.hint',
  'draw.kind.delay.hint',
  'draw.kind.detachurl.hint',
  'draw.kind.detectclose.hint',
  'draw.kind.detectconvert.hint',
  'draw.kind.detectprimary.hint',
  'draw.kind.detectremove.hint',
  'draw.kind.detectreviewnext.hint',
  'draw.kind.detectreviewprev.hint',
  'draw.kind.dgnexport.hint',
  'draw.kind.dgnimport.hint',
  'draw.kind.dgnmapping.hint',
  'draw.kind.digitalsign.hint',
  'draw.kind.distantlight.hint',
  'draw.kind.downloadmanager.hint',
  'draw.kind.drawingrecovery.hint',
  'draw.kind.drawingrecoveryhide.hint',
  'draw.kind.dview.hint',
  'draw.kind.dwfadjust.hint',
  'draw.kind.dwfattach.hint',
  'draw.kind.dwfclip.hint',
  'draw.kind.dwflayers.hint',
  'draw.kind.edgesurf.hint',
  'draw.kind.editshot.hint',
  'draw.kind.explan.hint',
  'draw.kind.exportdwf.hint',
  'draw.kind.exportdwfx.hint',
  'draw.kind.expressmenu.hint',
  'draw.kind.expresstools.hint',
  'draw.kind.fademarkup.hint',
  'draw.kind.flatshot.hint',
  'draw.kind.freespot.hint',
  'draw.kind.freeweb.hint',
  'draw.kind.gccoincident.hint',
  'draw.kind.gccollinear.hint',
  'draw.kind.gcconcentric.hint',
  'draw.kind.gcequal.hint',
  'draw.kind.gcfix.hint',
  'draw.kind.gchorizontal.hint',
  'draw.kind.gcparallel.hint',
  'draw.kind.gcperpendicular.hint',
  'draw.kind.gcsmooth.hint',
  'draw.kind.gcsymmetric.hint',
  'draw.kind.gctangent.hint',
  'draw.kind.gcvertical.hint',
  'draw.kind.geographiclocation.hint',
  'draw.kind.geomap.hint',
  'draw.kind.geomapimage.hint',
  'draw.kind.geomapimageupdate.hint',
  'draw.kind.geomarklatlong.hint',
  'draw.kind.geomarkme.hint',
  'draw.kind.geomarkpoint.hint',
  'draw.kind.geomarkposition.hint',
  'draw.kind.georemove.hint',
  'draw.kind.georeorientmarker.hint',
  'draw.kind.gotourl.hint',
  'draw.kind.graphicsconfig.hint',
  'draw.kind.hide.hint',
  'draw.kind.hlsettings.hint',
  'draw.kind.hyperlink.hint',
  'draw.kind.insertobj.hint',
  'draw.kind.interfere.hint',
  'draw.kind.light.hint',
  'draw.kind.lightlist.hint',
  'draw.kind.lightlistclose.hint',
  'draw.kind.livesection.hint',
  'draw.kind.load.hint',
  'draw.kind.lsp.hint',
  'draw.kind.lspsurf.hint',
  'draw.kind.makelispapp.hint',
  'draw.kind.markup.hint',
  'draw.kind.markupassist.hint',
  'draw.kind.markupclose.hint',
  'draw.kind.markupimport.hint',
  'draw.kind.mkltype.hint',
  'draw.kind.mkshape.hint',
  'draw.kind.movebak.hint',
  'draw.kind.mslide.hint',
  'draw.kind.navsmotion.hint',
  'draw.kind.navsmotionclose.hint',
  'draw.kind.navswheel.hint',
  'draw.kind.newsheetset.hint',
  'draw.kind.newshot.hint',
  'draw.kind.oleconvert.hint',
  'draw.kind.olelinks.hint',
  'draw.kind.oleopen.hint',
  'draw.kind.olereset.hint',
  'draw.kind.olescale.hint',
  'draw.kind.opendwfmarkup.hint',
] as const;

const DEV_COPY =
  /具名拒绝|Named refusal|refused by name|未建模|未实现|未接线|尚未实现|本构建|本宿主|本版本|宿主|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|\.unsupported:/i;

test('the 173 batch-7 hints exist in both catalogs and state only unavailability', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(KEYS.length, 173);
  for (const key of KEYS) {
    assert.equal(zh[key], UNAVAILABLE_ZH, `zh-CN ${key}`);
    assert.equal(en[key], UNAVAILABLE_EN, `en ${key}`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
  // The old generic refusal sentence is gone from every hint in both catalogs.
  const OLD_ZH = '具名拒绝：本构建无对应模型或 API（稳定原因串见覆盖清单）。';
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('draw.kind.') || !key.endsWith('.hint')) continue;
      assert.notEqual(value, OLD_ZH, `${locale} ${key} still uses the old generic refusal`);
    }
  }
});

test('both catalogs declare the same key set and matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of KEYS) {
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    assert.deepEqual(a, [], `${key} must not add placeholders`);
  }
});

test('draw.kind labels stay unchanged and cross-lane hints use user language', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(
    zh["draw.kind.dimarc.hint"],
    "DIMARC 从选中的 ARC 实体创建真实的弧长标注，或使用键入形式 DIMARC <圆心x> <圆心y> <半径> <起始角_度> <终止角_度>。一条事务/一步撤销写入一个标注；无选择、非 ARC 选择或非法/退化参数按名拒绝且零写入。交互式拾取/位置提示暂不可用。",
  );
  assert.equal(
    en["draw.kind.dimarc.hint"],
    "DIMARC creates a real arc-length dimension from one selected ARC entity, or from the typed form DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>. It writes one dimension in one transaction / one undo step; no selection, a non-ARC selection or an invalid/degenerate argument is refused by name and nothing is written. The interactive pick/location prompts are not available.",
  );
  assert.equal(zh["draw.kind.cal.hint"], "当前版本没有表达式求值器；不写任何数据。");
  assert.equal(en["draw.kind.cal.hint"], "There is no expression evaluator; nothing is written.");
  assert.equal(zh["draw.kind.matbrowserclose.hint"], "MATBROWSERCLOSE 不会发送给应用：材质浏览器是界面本地对话框，没有应用会话；读取文档材质请用 MATERIALS。");
  assert.equal(en["draw.kind.matbrowserclose.hint"], "MATBROWSERCLOSE is not sent to the application: the Materials Browser is a local dialog with no application session; use MATERIALS for the document material report");
  assert.equal(zh["draw.kind.convertoldmaterials.hint"], "当前版本不支持旧版材质库转换。");
  assert.equal(en["draw.kind.convertoldmaterials.hint"], "Legacy material-library conversion is not supported in this version");
  assert.equal(zh['draw.kind.dimarc'], '弧长标注');
  assert.equal(en['draw.kind.dimarc'], 'Arc-length dimension');
  assert.equal(zh['draw.kind.cal'], '计算器');
  assert.equal(en['draw.kind.cal'], 'Calculator');
  assert.equal(zh['draw.kind.newsheetset'], 'NEWSHEETSET');
  assert.equal(en['draw.kind.newsheetset'], 'NEWSHEETSET');
});
