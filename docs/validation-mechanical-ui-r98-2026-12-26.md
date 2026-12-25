# 机械设计域 UI / 能力复刻第 98 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 行数/格式/文案/测试问题并验收。本轮交付：

1. **真实 `MATE TANGENT`**（圆柱 B-Rep 面 + 平面 B-Rep 面的相切配合；两种选择顺序；`.ymodel`
   minor **79**；配合面板不再有 pending 类型）（`afc6cd5aa`）。
2. **工程图视图比例 `DRAWVIEW <DIR> [SCALE <factor>]`** + View Palette“视图比例”输入
   （`ec9ee31a1`）。
3. **ConfigurationManager `Tree Order`**：数字自然排序 / 字面 / 手动拖放+上下移 / 历史，
   chrome-local 持久化（`82407ab60`）。
4. **真实“插入零部件”面板**：列出文档命名块定义 → 选块 + X/Y → `INSERTCOMPONENT <name> <x> <y>`
   （`38cfd7334`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `afc6cd5aa` | **`MATE TANGENT`**：`MateKind::Tangent`（无标量）；`MateRef::Axis` 加 `radius`（圆柱半径，按 `placement.scale.abs()` 缩放）；新 `crates/cad-app/src/assembly/mate_tangent.rs`：Face+Axis 与 Axis+Face 两顺序的旋转（轴/平面法向转到平行/垂直，含确定性回退）与沿法向平移（轴到平面距离 = 半径，保持当前侧；顺序 B 平移 `n'*(signed - target_dist)` 反号）；滑动自由度保留、二次求解 no-op；`apply_mate` 拒绝整组件/平面-平面/边-边/轴-轴/面-边/混合（`assembly.mate.tangent_reference`）、带标量（`assembly.mate.value`）；`MATEFLIP` 拒绝 tangent；`.ymodel` minor **79**（`has_mate_tangent()`、`FORMAT_MINOR_TANGENT_MATE`、`document_minor` 在 concentric 前判定、minor 链/读 gate/`FORMAT_MINOR` 78→79 测试）；`MATE TANGENT` 语法；前端 `argument-assembly-grammar.ts`、`mate-types.ts`（tangent 真实行、pending 置空、面板条件渲染 pending 句）、`MateList.tsx`、i18n（`assembly.item.mate_tangent`、`assembly.mate.tangent`、更新 pending/more_mates 文案）；测试 `assembly_tangent_mate.rs`（7）、`mate_tangent_minor.rs`（4）、cad-domain/cad-ui-core/前端。 |
| `ec9ee31a1` | **`DRAWVIEW ... SCALE <factor>`**：`CommandPayload::DrawingView(String)` → `DrawingView(crate::DrawingViewInput { direction, scale })`（`DrawingViewInput` 定义并在 `app_drawing_view.rs` 导出/重导出；更新 ~8 处构造点）；`fit_transform_scaled`：`paper_per_model *= scale`（scale==1.0 不乘，逐位同旧实现）；方向形式作用于新侧视口 `viewports[1]`，`STANDARD` 作用于三个视口；视图居中 clip 中心、投影副本几何不变；存储 `model_to_paper` 实为 paper→model 映射故 `SCALE 2` 时对角项 ×0.5（测试/文档已澄清）；解析 `drawing.view_scale`（非数字/NaN/inf/≤0/>1000）、`drawing.view_argument`、未知方向 `drawing.view_unsupported`；应用层再次校验；前端 `viewPaletteCommand(direction, scaleText)`、`VIEW_PALETTE_ITEMS` 带 `direction`，`ViewPalette.tsx` 加“视图比例”输入（本地错误 `drawing.view_palette.scale_invalid`，不派发）；i18n 2 键；测试 `drawing_projected_view.rs` 新增 scale 用例、`command_normalization_covers_every_variant.rs`、`view-palette.test.ts`/`drawing-view-palette.test.ts`。 |
| `82407ab60` | **ConfigurationManager `Tree Order`**：新 `configuration-order.ts`（`ConfigurationOrderMode = numeric|literal|history|manual`；`orderConfigurations`：numeric 自然排序（C2<C10）、literal UTF-16 码元序、history 恒等、manual 先列表后追加未知/新行；`reorderManual`）；新 `configuration-order-store.ts`（单 key `yacr.mechanical.configurationOrder` `{version:1,mode,manual}`，默认 mode=`history` 保持现顺序；安全 hydrate/订阅/持久化/reset）；`ConfigurationManager.tsx`：按 `orderConfigurations` 渲染，工具栏 `Tree Order` 菜单（严格四项，`menuitemradio` + `aria-checked`，**无 Design Table 行**），manual 模式初始化并支持 HTML5 拖放 + 键盘可访问上移/下移；机械域 CSS；i18n 8 对键；测试 `mechanical-configuration-order.test.ts`。 |
| `38cfd7334` | **Insert Component 面板**：新 `insert-component.ts`（`insertComponentCommand(name,xText,yText)` 生成 `INSERTCOMPONENT <name> <x> <y>`、命名块过滤/去重/排序、校验 key）；新 `InsertComponentPanel.tsx`（读 `blocksOf(shell.status)`：无文档/无命名块空态、命名块列表含成员数/基点、选中 `aria-pressed`、X/Y 输入默认 0、本地校验、`invoke('cad_command')` 派发、宿主拒绝原文 `role=alert`）；`SHELL_ACTIONS.insertComponent` + `panel-actions` `focusTrayPanel('assembly.insert')`；`ribbon.ts` 的 `mechanical.insert_component` 与 `mechanical.basic.insert_component` 从裸命令改 action；tray 追加 `assembly.insert`/kind `assemblyInsert`；`slots.ts`/`registry.ts`/`tray-body.tsx` 接线；`mechanical-insert-component.css`；i18n 12 键；测试 `mechanical-insert-component.test.ts` 及 `assembly-domain`/`mechanical-simplified-commandmanager`/`mechanical-help-simplified` 同步、fixture tray 追加。无后端改动。 |
| `03ba90ca4` | 主控修复：`cargo fmt --all`（viewscale 的 `app_drawing_view.rs`/`drawing_projected_view.rs`）；`mechanical-configuration-order.test.ts` 把 `'cad_…'` 匹配改为 distinct 集合检查（面板本来就有 `send`/`activate` 两处既有 `cad_command`，lane 测试误要求只出现一次）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r98-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r98-tangent.md`、
`docs/validation-mechanical-ui-r98-viewscale.md`、
`docs/validation-mechanical-ui-r98-configorder.md`、
`docs/validation-mechanical-ui-r98-insertcomponent.md`。

## 2. 本轮用户可见变化

- 装配配合面板新增真实“相切配合”（圆柱面 + 平面面，任意选择顺序）；原“相切暂不支持”提示
  消失，配合面板所有类型均为真实实现；`.ymodel` 含相切配合时写 minor 79。
- 图纸 `DRAWVIEW` 支持 `SCALE <factor>`（0<k≤1000）：方向形式放大/缩小新侧视图，`STANDARD`
  同时作用三视图；View Palette 新增“视图比例”输入（本地校验，非法不派发）。
- ConfigurationManager 工具栏出现 `Tree Order` 菜单：数字（C2 在 C10 前）、字面、手动（拖放，
  可键盘上下移）、历史；模式与手动顺序持久化在浏览器本地；无 Design Table 行（无设计表模型）。
- 装配体“插入零部件”不再是裸 `INSERTCOMPONENT` 直接插入第一个块：打开真实面板，列出
  文档命名块（成员数、基点），选块并填 X/Y 后插入；无名块不列、空/无文档有明确提示。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-domain --lib assembly --locked                  PASS 14 passed
cargo test -p cad-app --lib --locked                              PASS 4647 passed / 0 failed / 3 ignored
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 21 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 7 passed
cargo test -p cad-db --lib snapshot --locked                      PASS 120 passed
cargo test -p cad-store-zip --test mate_tangent_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test mate_concentric_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test mate_alignment_minor --locked  PASS 5 passed
cargo test -p cad-store-zip --lib minor --locked                  PASS
cargo test -p cad-ui-core --lib --locked                          PASS 1437 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6277 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10737 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7057 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r98-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r98-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r98-insert-panel.png/.log`（probe `probe-r98-insert.js`，`assembly-mechanical.ymodel`） | 装配体文档，点功能区“插入零部件”→ 面板列出 PART_A/B/C → 选 PART_A → 点“插入” | `beforeKind="assembly"`、`ribbonButton=true`、`panel=true`、`rows=["PART_A","PART_B","PART_C"]`、`insertButton=true`、`beforeEntities=12` → `afterEntities=13`、`afterError=null`、`alert=null`。 |
| `r98-config-order.png/.log`（probe `probe-r98-order.js`，`/tmp/sw26-r94-a.ymodel`） | `-PARAMETERS CONFIGNEW C10/C2/Alpha` → 左管理器 ConfigurationManager → `Tree Order` 菜单依次选数字/字面/手动 → 点“下移” | `acks=[accepted×3]`；`historyOrder=["基础（无配置）","Alpha","C10","C2"]`；菜单 `options=["数字","字面","手动（拖放）","✓历史"]`；`numericOrder=[…,"Alpha","C2","C10"]`；`literalOrder=[…,"Alpha","C10","C2"]`；`manualOrder` 同字面序；点下移后 `afterMove=["基础（无配置）","C10","Alpha","C2"]`。 |
| `r98-view-scale.png/.log`（probe `probe-r98-scale.js`，`drawing-mechanical.ymodel`） | 点底部 `Sheet1` → `cad_command` `DRAWVIEW FRONT SCALE 2` | `layoutTab=true`、`kind="drawing"`、Sheet1 `viewportCount` `before=1`、`ack={"accepted":true}`、`after=2`、`error=null`。 |

人工看图（多模态）确认：`r98-insert-panel.png` 左托盘显示“插入零部件”面板（PART_A/B/C 行含
成员数/基点、选中高亮、插入点 X/Y、插入按钮），普通 CommandManager 仅装配体相关页签
（装配体/草图/评估/视图/选项），状态栏“编辑装配体”。

未能验证：
- 真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/iOS 运行时。
- `MATE TANGENT` 在真实 GUI 中选择圆柱面+平面面并点击配合面板“相切”的端到端（后端用真实
  B-Rep 圆柱/平面夹具测试；面板仅模型/源码断言）。
- `DRAWVIEW ... SCALE` 的真实视觉放大（探针只验证命令接受与视口数 1→2；矩阵数值由 Rust
  测试断言）；View Palette 输入框在真实宿主里的键盘输入未点验。
- Tree Order 的 HTML5 拖放（探针验证菜单/数字/字面/历史/手动与“下移”按钮；拖放仅源码/模型测试）。
- ConfigurationManager 的 manual 顺序在刷新后的持久化回读（store 测试覆盖；探针未重启）。
- 大列表滚动/窄屏布局/像素 diff。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Lights / Decals 真实数据（Cameras 已是命名视图）。
2. 配合：`CONCENTRIC` 只支持圆柱 B-Rep 面、`TANGENT` 只支持圆柱面+平面面（球/圆锥/圆边、
   圆柱–圆柱相切未支持）；Quick Mates 菜单仍只有重合/平行/更多配合面板。
3. 普通 CommandManager 页签子集基于派生 `documentKind`；Markup/Layout 等页签未实现；
   3DEXPERIENCE / Design Library 等联网内容按用户要求不实现。
4. 插入零部件面板只列文档命名块（无法点选视口/拖放/设置 Z 或旋转）；Configuration Tree
   Order 无 Design Table；Hole Wizard 完整能力、草图构造几何、BOM 派生列等仍缺。
5. 真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`MATE`/`DRAWVIEW` 沿用），
插件 `ai-agent` 命令归属镜像无需更新。
