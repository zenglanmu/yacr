# 概念域 SketchUp 风格 UI 第八十二轮（2026-12-24）

本轮 1 个 worktree lane：Preferences > Files 补充真实 `pdfIncludeLayers`（PDF 可选内容层）
与 `importMaxMeshEdges`（导入边段上限）。主控合并、修复 5 处旧测试字面量/hook import
期望，另在真实 Linux 截图发现导入上限输入框过窄（8 位数被裁切）并加宽 CSS 后复测。
运行前端测试/构建/门禁与 cargo build。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + P620 的 1920×1011 合成整窗截图
人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它
平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮
无 Rust 改动，未运行 Rust 定向测试；无真实 DOM 点击/写入验收。

## 1. Files PDF 图层/导入上限（files-io-defaults）

- 新增 `preferences-draft-io-defaults.ts`（177 行）：`PDF_INCLUDE_LAYERS_SETTING=
  'pdfIncludeLayers'`、`IMPORT_MAX_MESH_EDGES_SETTING='importMaxMeshEdges'`；范围从
  `options/import-fields.ts` 的 `IMPORT_FIELDS` 运行期派生（min=100000, max=100000000）；
  严格 snapshot 读取 PDF boolean / import 整数范围（缺失/非法→null）；seed/keep/same/
  stage；`parseImportMaxMeshEdges` 复用 `parseIntegerText`；only-changed 写计划（PDF 先于
  import；非法文本返回 `invalid_import_max_mesh_edges` 且 plan writes=[]）。
- `preferences-draft-defaults.ts`：新增两个 key 常量、Settings/Draft/Staged 字段、Write
  union 两 case、Plan error `invalid_import_max_mesh_edges`；Options 表/helper 未改。
- `preferences-draft-settings`/`transitions`/`draft` 接线（export defaults 写后接 io
  writes；adopt/seed/Reset keep）；draft 698 行（split 后 699<700 测试上限）；未新增导出
  行，靠展开 helper。`preferences-settings.ts` readback 新 case 严格 bool/整数比较。
- `useConceptPreferencesDialog`：EMPTY_SETTINGS 两个 null；错误映射
  `invalid_import_max_mesh_edges → options.error.settings.invalid_value`（复用既有中性
  key）；controls 两回调；唯一 writeSetting/settle 路径不变。PageContent 转发；Dialog
  传参无需改。
- `ConceptPreferencesFilesPage.tsx`：
  * 导出默认值组 ACIS 后新增真实 checkbox `concept-preferences-pdf-include-layers`
    （htmlFor/aria-label/checked 严格 `===true`/disabled 缺值或 busy；不可用 neutral
    `concept.preferences.unavailable`；label/title/help 复用
    `pdf_options.option.include_layer_information` 与 `pdf_options.reason.layers_setting`）；
  * 其后新增“导入默认值”组，number 输入 `concept-preferences-import-max-mesh-edges`
    （type=number/inputMode/aria-label/min/max 来自 IMPORT_FIELDS/step=1/单位
    `options.unit.segments`/严格 `importMaxMeshEdgesText` 可用性与 busy 禁用/label+help
    复用 options.field/help.importMaxMeshEdges）；无新 CSS（主控另加宽输入框，见下）。
- i18n：zh-CN/en 仅新增 1 个 `concept.preferences.files.import_defaults`（"导入默认值"/
  "Import defaults"），两目录各 10564 keys，键集/占位一致。
- 测试：新增 `concept-preferences-files-io-defaults.test.ts`（809 行：Options 范围来源、
  严格 bool/int 边界与缺失/非法/旧宿主、parse 严格、seed/stage/only-changed/不写、
  非法输入 neutral error 不写、写 key/值类型、readback 负例、settle waiting-ok-stale-
  failed、失败保留/Cancel/X、Reset keep/clear、页面 id/aria/disabled/unavailable/顺序、
  旧 Files+export defaults 回归、i18n 复用与仅 1 新 key、纯 helper/无 IPC 存储/CSS、
  行数/品牌开发词）。既有测试更新字面量/精确 import 集合/controls 列表（未删/放宽语义）：
  settings.test.ts 保持 980 行；dialog/workspace-prefs/draft-settings/draft-split/
  dialog-hook/pages-split。
- **主控测试修复**：首跑 FAIL 5：① `concept-preferences-dialog-hook.test.ts` 精确 import
  集需加 `./preferences-draft-io-defaults.ts`；② settings.test.ts 4 处 draft 字面量误写
  `importMaxMeshEdges: null`（draft 字段应为 `importMaxMeshEdgesText: null`，snapshot
  helper 的 `importMaxMeshEdges: null` 保留）→按 draft 上下文修正；复跑 5121/0，未删/
  放宽其它断言。
- **主控截图布局修复**：首次真实截图“导入边段上限”值 16000000 在 52px 短输入框中被裁切
  （只显示开头几位）；给 Files 页该输入改用新 `concept-preferences__input--wide`
  （width 96px，CSS 新增规则，保持前缀），复测显示完整 `16000000` 与“段”；无新文案/
  行为；复跑 5121/0、build/cargo 重新通过。

## 2. 真实 Linux 宿主截图

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具、首选项→文件并滚动到底部，产出 1920×1011 合成整窗截图（不提交）：
- 导出默认值：PDF、DXF 版本 2010、ACIS 载体版本 7.0 均可用；新增“包括图层信息”未勾选
  checkbox（中性灰）及 PDF 可选内容 help；导入默认值：导入边段上限输入完整显示
  `16000000`、单位“段”、范围 100000–100000000 help；确定/取消正常，布局未溢出。
- 未点击确定/未写 host/未重启。合成 DOM 截图非真实键盘鼠标；真实 checkbox/数字输入
  修改、非法文本、OK 写入、回读、重启保持均未人工验收，仍 NOT VERIFIED；无参考图逐像素
  diff。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑 FAIL 5（hook 精确 import / 4 处 draft 字段名）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 5121 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Cux6oL7i.css 710,201 B；index-3WV6rudy.js 4,455,259 B）

python3 scripts/check-i18n.py       PASS: 10564 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6706 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 5121/0；构建/cargo 在宽输入 CSS 调整后重新运行通过。新增/更新测试：
`concept-preferences-files-io-defaults.test.ts` 及上述既有 Preferences 测试的 import/
字面量/controls 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；`pdfIncludeLayers` 与
`importMaxMeshEdges` 复用既有 host key/快照/Rust，无新命令/IPC/存储；snapshot 缺失/非法
禁用不猜；非法导入文本保留草稿并显示中性错误、OK 不写任何 key；readback 严格 bool/
整数；未做真实 DOM 点击/输入/写入/重启验收；本轮无 Rust 改动，未运行全量 Rust/clippy/
wasm 门禁。
