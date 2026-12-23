# 概念域 SketchUp 风格 UI 第七十五轮（2026-12-24）

本轮 2 个并发 worktree lane，均为新增用户功能：Scenes 面板本地搜索过滤、Materials 面板
本地搜索过滤（只过滤显示，不改文档/命令/选择/编辑状态）。主控合并、运行前端测试/构建/
门禁与 cargo build，并在真实 Linux 宿主用合成 DOM 探针验证 Scenes 搜索过滤与清除，另
截取 Scenes 搜索状态整窗截图人工审阅（截图不入库）。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Wayland + P620 合成 DOM 探针（非真实键盘/OS
输入）与 1920×1011 合成整窗截图审阅。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、
DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实
WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试；无真实 DOM 视觉验收。

## 1. Scenes 面板本地搜索（scenes-search）

- 新增 `sceneNameMatches`/`filteredSceneRows`（`scenes-panel.ts`）：仅匹配真实
  `SceneRow.name`（trim、大小写不敏感，空/空白 query 返回原引用；不搜索 Model/SHADED/
  space/style/3D 元数据）。
- `ScenesPanelHeader` 工具栏新增搜索框（Icon search/close、`role="search"`、type=search、
  placeholder/aria/title 使用新 i18n `concept.scenes.search`/`search_clear`、清除按钮仅在
  query 非空时显示；IME 守卫 `isComposing||keyCode229`；Escape 非空时 preventDefault+
  stopPropagation 清空；Enter 不拦截）；新 `concept.scenes.no_matches` 中性文案。
- `ConceptScenesPanel` 新增本地 `query` state（不持久化/不写 localStorage/host/IPC）；
  `filteredScenes = filteredSceneRows(scenes, query)` 传入 `ScenesPanelList`；`sceneCount`
  区分真实空列表，过滤后 0 且总数>0 显示 `no_matches`（role=status），loading/error/空态
  原分支保留。
- 完整 `scenes` 仍用于 activeInList/Update/Rename/重命名校验/playback/菜单模型/命令/
  保存/删除；query 改变时仅关闭被搜索隐藏行所属的临时 rename 编辑/删除确认/行菜单，
  不触碰 active/selection/播放/文档状态。行键盘导航读取 `.concept-scenespanel__list`
  中实际绘制可见按钮，因此只覆盖过滤后可见行；行菜单/删除确认/重命名等仍按完整
  scenes 模型，active 被隐藏时底部 Rename 仍按完整 scenes 启用（边界，测试已记录）。
- CSS 新增最小搜索样式（`concept-scenes-panel.css`），i18n 两文件各 +3（key 集合
  10557，含 Materials；本 lane +3）；无新 host/IPC/存储 key/持久化。
- 测试：新增 `concept-scenes-search.test.ts`（helper 大小写/trim/空/无匹配；过滤 rows
  传 list；行键盘仅可见行；no_matches/loading/error/empty；搜索 ARIA/IME/Escape/clear；
  临时 UI 清理；完整 scenes 命令边界；i18n/CSS/品牌/CJK）；更新 scenes-panel/chrome/
  menu-hook/rename-hook/row-arrows/row-split/data-hook 等源码扫描测试的 state 计数
  （panel 新增 query state）与列表传参（未删/放宽既有行为断言）。

## 2. Materials 面板本地搜索（materials-search）

- `materials-panel.ts` 新增 `materialNameMatches`/`filteredMaterialEntries`：trim、大小写
  不敏感、仅按材质名，空/空白 query 返回原 entries 同一引用；不搜颜色/透明度/纹理 key。
- 新增 `MaterialsSearch.tsx`（display-only）：`role="search"`、type=search、search/close
  Icon、placeholder/aria/title 使用新 i18n `concept.materials.search`/`search_clear`；
  query 非空才显示清除按钮；IME guard；Escape 非空时 preventDefault+stopPropagation 清空，
  `defaultPrevented` 早退；Enter 不做事。
- `MaterialsPanel` 新增本地 `query` state（不持久化/不写 localStorage/host/IPC）；
  `filteredEntries = filteredMaterialEntries(entries, query)`；`MaterialsGallery` 收到
  `entries={filteredEntries}`、`query`、`onSearch`、`noMatches`；`selectedEntry`/编辑/
  预览/新建/复制/删除/保存/取消/`PAINT` 命令仍读完整 entries；grid 方向键/Home/End 的
  `materialGridFocus` 使用 `filteredEntries.length`；`noMatches = entries.length>0 &&
  filteredEntries.length===0`，`showEmpty`/documentEmpty/no_document/loading 保持。
- `MaterialsGallery` 在 toolbar 与 grid 间渲染 `MaterialsSearch`；noMatches 时显示
  `concept.materials.no_matches` 中性状态（role=status）；grid 仍映射传入 entries。
  `concept-materials.css` 新增 search/searchInput/searchClear 规则（全部保持
  `.concept-tray--default .concept-tray__body .concept-materialsPanel` 前缀）；i18n 两
  文件各 +3（本 lane +3）。
- 测试：新增 `concept-materials-search.test.ts`（helper trim/大小写/空/无匹配/不搜元数据；
  filtered entries 传 Gallery；grid 键盘仅 filtered 计数；empty/loading/no-document/
  no-match；搜索 ARIA/clear/Escape/IME/Enter；选择/编辑/命令/预览仍完整 entries；无新
  host/IPC/存储；i18n/CSS scope/品牌/CJK/行数）；更新 materials-split/header-split/keys/
  edit-split/panel 的 state 计数（panel 6→7、panel+edit 7→8）、Gallery import 集与 props
  断言、grid filtered 断言、i18n key 读取（未删/放宽既有断言）。

## 3. 真实 Linux 宿主探针/截图

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具、切到 concept、保存 Alpha/Beta/Gamma 并打开 Scenes 托盘：
- 合成 DOM 探针结果：before=[AlphaModel · SHADED, BetaModel · SHADED, GammaModel · SHADED]；
  在 `.concept-scenespanel__search-input` 输入 `Al` 后 filtered=[AlphaModel · SHADED]；
  after 同 filtered；输入 `zzz` 后 noMatch 中出现 `没有匹配的场景`；在搜索框派发 Escape
  后 cleared 恢复 3 行。结果来自真实宿主 WebView 的合成 IPC/输入事件，不是真实键盘/
  OS 输入。
- 另用同脚本在 `YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗截图（不入库）人工
  审阅：Scenes 托盘顶部显示搜索框（值 Al + 清除按钮），列表只显示 Alpha 行；其它面板/
  顶部/布局正常。首次带截图运行因 capture exit 在 readback 前退出只得到截图；去掉
  capture exit 后 readback 得到上述 JSON。
- Materials 搜索未做真实截图/探针（仅 Node 契约/源码断言），NOT VERIFIED；真实 DOM
  搜索/IME/焦点/隐藏 selected tile 行为未验证。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5038 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-PiYo4WpQ.css 710,146 B；index-Di6DSBB6.js 4,436,450 B）

python3 scripts/check-i18n.py       PASS: 10557 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6688 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；搜索为本地会话态（切 Edit/
回 Select 保留 query，不跨文档重置；不写 host/IPC/存储）；Materials 搜索无真实宿主
探针/截图；隐藏 selected tile 不显示高亮但编辑/预览仍按完整 entries；行导航按 DOM
可见行；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
