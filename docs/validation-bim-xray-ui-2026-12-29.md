# BIM 域视觉样式（线框/X-Ray）与 2026 界面还原（2026-12-29，总第 312 轮附带）

## 1. 用户问题与现状结论

- 用户问“现在的 BIM 应用域 UI 长得像 Revit 2026 吗”。**结论：已具备 2026 版式骨架（14 页签功能区、左侧属性/项目浏览器、下方视图控制栏与状态栏、选项栏），但不是逐像素复刻。** 本轮按 2026 帮助文档截图做了一轮颜色/比例/层次还原，仍存在可见差距（官方彩色图标未复制、项目浏览器顶部交互与官方树形过滤行不同、精确像素/字体/图标间距未回归验证、移动布局等）。
- 用户要求“支持改成线框，还有啥 X-Ray 的显示”。线框此前只有 `VSCURRENT WIREFRAME`；本轮把 **X-Ray** 从待办卡改为真实显示样式，并保留线框与着色。

## 2. 视觉样式：Wireframe / X-Ray

| 样式 | 命令值 | 后端行为 | 前端 |
|---|---|---|---|
| Shaded（默认） | `VSCURRENT SHADED` | 填充网格 + 存储边 overlay，`body_wireframe=false`, `body_xray=false` | 样式卡 live，viewbar 循环 |
| Wireframe | `VSCURRENT WIREFRAME`（另接受 `2DWIREFRAME`/`2D`） | body 只画边（存储边或三角形派生边），`body_wireframe=true`、`body_xray=false`，wireframe 优先于 xray | 样式卡 live；viewbar 可循环 |
| X-Ray | `VSCURRENT XRAY`（另接受 `X-RAY`，大小写不敏感） | body 填充网格 alpha=`XRAY_BODY_ALPHA=0.25`（复用现有透明 mesh 管线）+ 独立不透明边线 overlay；`body_xray=true`、`body_wireframe=false`；`EDGES OFF` 可关边线，`EDGECOLOR` 生效；wireframe 与 xray 同时为真时 wireframe 优先 | 样式卡 xray 从 pending 改 live（`VSCURRENT XRAY`）；BIM viewbar 循环改为 `SHADED → WIREFRAME → XRAY → SHADED`，readout/tooltip 支持 X-Ray（复用既有 `view.gallery.visual_styles.xray` 键，未新增 i18n 键，仍 11297） |

- 后端改动：`VisualStyleToken::XRay`；`RepresentationContext::body_xray`/`with_body_xray`；`DisplaySettings`/`SceneVersion` 的 `body_xray` 字段与重建比较；`cad-representation` body 片段在 X-Ray 下拆为透明填充 mesh + 不透明 edges；`cad-scene` 透明 mesh batch 与非透明 line batch 拆分；`SceneVisualStyle::XRay` 与场景保存/恢复/JSON 往返；`expand_entity` 保留 X-Ray alpha 与实体透明度叠加。
- 既有 wireframe/shaded 行为与测试保持不变；原先断言 XRAY 被拒绝的测试改为接受，并保留 `REALISTIC/CONCEPTUAL/HIDDEN/SKETCHY` 等未实现风格仍被 `vscurrent.style_not_implemented` 拒绝。
- 诚实边界：透明路径依赖项目既有 mesh alpha blending（已有透明 mesh 测试覆盖 alpha=0.5 合成；本轮未做新的像素黄金图）；带面材质涂刷/`XCLIP` 时填充批次可能在透明 mesh 内派生淡边线（独立的不透明存储边 overlay 仍在），需真实 GPU 目视复核；概念域 Styles 面板仍只保留其原有两种内置样式契约。

## 3. 2026 界面还原（本轮实际改动）

- **功能区**（`apps/desktop-ui/src/domains/bim/ribbon.css`）：按帮助截图取样调整色板/尺寸：选项卡条 `#d9d9d9`、功能区带 `#f5f5f5`、面板线 `#e2e2e2`、选中按钮 `#ddeef6`/`#77c3e6`，活动选项卡改为页面填充无顶部蓝线、tab 26px、功能区 104px、tab 内边距 10px/字号 12px、文件块内缩 2px、面板标题 10.5px/`#666`、大按钮 padding 4/3、禁用态中性灰、标签 `#3c3c3c`。
- **选项栏**（`options-bar.css`/`BimOptionsBar.tsx`）：上下文/活动工具时加 `is-context` 淡绿 `#eaefe3` 底，标题/分隔/白底细边按钮 20px 高，空栏保持原高度；不新增按钮/动作。
- **左侧托盘**（`dock.css`/`properties-body.tsx`/`project-browser-rows.tsx`）：托盘标题栏 27→24px 灰底；项目浏览器白底；类别标题整行浅灰条 `#e6e6e6`；属性行 22px、列宽 48%、行线 `#e3e3e3`；类型选择器白底细边；搜索框 26px + 放大镜；树行选中中性灰、去掉蓝色左条、缩进 depth×16；Palette 加纯展示 `data-palette`。
- **状态栏**（`components/domain-statusbar.css`，仅 BIM 域使用）：高 26→24px、底色 `#f5f5f5`、文字 `#3c3c3c`、字号 11px、按钮 18px、禁用 `#a6a6a6`。
- **未做/仍差**：未复制官方彩色图标与截图；项目浏览器仍是文字页签（官方配图为图标过滤行，为避免改交互模型本轮只做样式）；未做逐像素/字体/图标间距回归；未重新设计功能区图标。UI 文案未出现参考产品名或开发说明，未新增 i18n 键（11297 不变）。

## 4. 验证（主控，Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked` | 5875 passed / 3 ignored |
| `cargo test -p cad-ui-core --lib --locked` | 1688 passed / 1 ignored |
| `cargo test -p cad-domain --lib --locked` | 403 passed |
| `cargo test -p cad-representation --lib --locked` | 427 passed |
| `cargo test -p cad-scene --lib --locked` | 103 passed |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | 750 passed（并行时既有 text3d 字体全局态用例偶发失败；串行通过） |
| `cargo test -p cad-render-wgpu --test wgsl_validation --offline --locked` | 19 passed |
| `(cd apps/desktop-ui && npm test)` | 6899 passed / 0 failed |
| `cargo fmt --all -- --check` / clippy（上述 crate，`-A clippy::module-inception`，-D warnings） | PASS（修复一处 `collapsible_if`） |
| `check-i18n.py`（11297）/ `check-file-size.py`（8671，limit 1000）/ `check-command-docs.py`（0 mismatches）/ `check-architecture.py`（42）/ `check-file-naming.py` / `check-fixture-manifest.py`（50） | PASS |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| 真实宿主 GUI 证据 | 3 张 PNG + 3 log + README，见 §5 |

## 5. 真实宿主 GUI 证据（合成 IPC/点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r5-2026-12-29/`：`01-shaded.png`、`02-wireframe.png`、`03-xray.png` 与对应 log；探针 `scripts/lib/linux-bim/r5-evidence.js`；`scripts/capture-full.sh --no-build`；真实 Wayland + Vulkan Quadro P620（discrete_gpu）。
- 三份日志：`cad command rejected=0`，`entityBefore=4`→`entityAfter=14`（PLATE/BOLTS/WELDS/MECHANICALEQUIPMENT/WALL），`visualStyle` 分别 `SHADED`/`WIREFRAME`/`XRAY`，`done:true`。
- 目视：`01-shaded.png` 实体为灰色明暗面（比旧版更接近官方浅色层次；功能区/左侧托盘/底栏按 §3 改版）；`02-wireframe.png` 实体只剩线框边线，视图控制栏显示“线框”；`03-xray.png` 实体为半透明浅灰并可透视内部/背面边线，视图控制栏显示“X射线”。
- 证据仅布局/行为证据；不做像素 diff、性能或全场景渲染验收。R5 新增 5 条命令未在 GUI 探针中逐一截图，由 Rust 契约测试覆盖。

## 6. 未运行 / NOT VERIFIED

- 全量 workspace 测试、wasm/Android/iOS/Windows/macOS 运行时：NOT RUN / NOT VERIFIED。
- X-Ray 透明混合的真实 GPU 像素黄金图：NOT RUN（仅目视截图与既有透明管线测试）；面材质涂刷/XCLIP 下的 X-Ray 边界未验证。
- 界面像素级复刻尚未达到“与官方截图逐像素一致”：未做截图 diff/字体/图标/间距回归；UI 保真工作后续继续。
