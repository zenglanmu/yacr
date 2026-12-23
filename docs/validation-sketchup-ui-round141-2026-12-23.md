# 概念域 SketchUp 风格 UI 第二十一轮（2026-12-23）

本轮 1 个 worktree lane（Tags 搜索过滤 + Dashes/线型真实编辑）；主控另做了真实 Linux
原型的 Tags 颜色写入与 View UCSICON 切换探针验证。合并、运行前端测试/构建/门禁，并在
真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图与合成 DOM/IPC 探针（非真实鼠标/键盘）。没有参考截图逐像素 diff、真实 OS
鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Tags 搜索过滤 + 线型真实编辑（tags-search-linetype）

- **搜索过滤**：`ConceptTagsPanel` 工具栏新增 `type=search` 输入框（aria-label/
  placeholder i18n、Esc 清空、清除按钮 title/aria）；仅本地过滤当前真实 LayerRow（名称
  trim、大小写不敏感 includes；空查询返回原数组），不改 host 数据/current/可见性；无匹配
  显示 role=status 中性空态；过滤隐藏正在编辑的行时关闭 rename/color/删除确认且不提交
  （纯 helper `conceptTagsHiddenEditors`）；文件夹按钮继续不显示（host 无 folder 来源，
  不造假）。新增 7 个 `concept.tags.search*`/`linetype*` i18n 中英键。
- **Dashes/线型真实编辑**：每行一个受控 `<select>`，选项来自
  `shell.status.currentProperties.linetypeOptions`，经 `conceptTagLinetypeOptions` 过滤
  `ByLayer`/`ByBlock`（大小写不敏感）、空项、重复项；状态表至少有一个可用表项时补入当前
  真实 linetype；当前为空显示禁用占位“无/None”，符号当前值显示只读 disabled option，
  不伪造选项；options 缺失/只有符号时禁用+中性 title。选择经 `conceptTagLinetypePlan`
  守卫（未改/无值/符号/空值 no-op），只调用 `store.setProperty(layer,'linetype',value)`
  （真实 `cad_set_layer_property`），busy 禁用+in-flight ref 防连点；成功由 store 重读
  刷新，失败原话 role=alert；未改不写/不乐观改本地行。
- 保持第 20 轮颜色 inline 编辑（ACI/RGB 分开）、创建/重命名/删除/当前标记/可见性/表格/
  行内重命名/确认删除/aria 全部行为；`layers.ts`/其它面板/Rust 未改。新增
  `concept-tags-search-linetype.test.ts`（443 行）并更新 color/manager 旧负向断言
  （只保留禁止 folder，不禁止 search；store.setProperty 计数 2 分别断言 color/linetype）。
- **边界**：搜索仅客户端视图过滤，不提供文件夹/分组；线型选项依赖 host `status.
  currentProperties.linetypeOptions`，缺失/仅符号禁用；当前值不在列表时仅在已有可用表项
  前提下补入；host 仍是最终权威；颜色/线型编辑均 inline/select，未做真实 DOM 点击验收。

## 2. 主控额外真实探针（本轮验证）

- **Tags 颜色端到端**：合成 DOM 打开“标记”面板→点击第一行色块→在真彩色输入填入
  `#336699`→应用；`cad_layers` 回读当前层 `color: { aci: null, rgb: "#336699" }`（真实
  `cad_set_layer_property` 写/重读；非真实鼠标）。测试文档未保存，仅内存。
- **View > UCS 图标端到端**：打开 View 菜单点击“UCS 图标…”，`cad_status.ucs.iconVisible`
  由 `false` → `true`（真实 `UCSICON` toggle）。
- 这两项证明第 20 轮颜色编辑与第 19 轮 UCSICON 菜单修复的真实写入/回读链路可用。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4519 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BtQmjA8O.css 701,545 B；index-lSOE91hw.js 4,321,723 B）

python3 scripts/check-i18n.py       PASS: 10489 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6527 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4519/0）。新增/更新测试：
`concept-tags-search-linetype.test.ts`、`concept-tags-color.test.ts`、
`concept-tags-manager.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本展开“标记”面板；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **Tags 面板**：工具栏显示“新标记名称”输入、“搜索标记”搜索框与加号；表头“名称/虚线”；
  行 0 有眼睛、色块、虚线列的真实下拉（当前显示 `Cont...`/Continuous 选项）、当前标记
  状态行；布局正常未溢出。
- 搜索输入/线型选择/Dashes 下拉实际交互未做真实 DOM 点击验收，由 Node 测试/源码断言
  覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Tags 搜索仅客户端视图过滤、
无 folder/分组；线型选项缺失/仅符号时禁用、当前值只在有可用选项时补入；颜色/线型
编辑未做真实 DOM 点击；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
