# 机械设计域 UI / 能力复刻第 104 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **草图圆角 `SKETCHFILLET <radius>`**（2D 两条相连直线倒圆：裁剪两线 + 新增 ARC；新命令
   ID；Sketch 页签“草图圆角”行 + 新托盘面板）（`cd9e6faa2`）。
2. **`REVOLVE` 支持以选中的构造线（中心线）为旋转轴**（`aece54bc2` → `d11010048`）。
3. **`WELDSYMBOL ... [LEADER <x> <y>]`** 可选纸张引线与 V 形箭头；符号面板加两个可选引线输入
   （`2fb96c300`）。
4. **Customize 对话框管理自定义页签的已添加命令**（列表 + 移除）（`5b62277fc`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `cd9e6faa2` | **草图圆角**（lane `sketchfillet`）：新 `CommandId::SketchFillet`（Work-only）+ `CommandPayload::SketchFillet(f64)`；新 `crates/cad-app/src/app_drawing/sketch_fillet.rs`：选中恰好两条顶层模型空间 LINE（同 XY 平行平面、共享角点、不共线、同 layer；r 有限正）；几何 `dirA/dirB` 从角点 P 指向两端，`θ=acos(dot)`，`t=r/tan(θ/2)`，`O=P+normalize(dirA+dirB)·r/sin(θ/2)`，`T_A=P+dirA·t`、`T_B=P+dirB·t`；两 LINE 的 P 端替换为切点（另端不变），新增 `AcDbArc { center: O, normal:+Z, radius:r, start:atan2(T_A−O), sweep:signed }`（layer 同两线，`draw_order`=max+1，`SpaceId::Model`）；一事务/一步撤销（两 line patch + arc add）；`outcome.objects=[line1,line2,arc]`；拒绝码 `sketchfillet.{payload,radius,selection,layer,plane,not_connected,collinear,too_large}`；Viewer `PermissionDenied`。语法 `SKETCHFILLET <radius>`（`draw3_arguments.rs`/`draw3_grammar.rs`：`parse_positive_decimal`，typed 线拒绝缺参/多参/非数字/非正/非有限/带符号/指数 → `sketchfillet.argument`；直接负载宿主拒绝 `sketchfillet.radius`）；`ARGUMENT_SELECTORS`/`COMMAND_TABLE`/`point_style/argument_command` 注册；前端 `argument-commands.ts` SKETCHFILLET 本地 parse、`catalog.ts`（`draw.kind.sketchfillet`、icon fillet）、`command-domains.ts` mechanical 表、`helpers-host-names-a.ts`；新 `sketch-fillet.ts` + `SketchFilletPanel.tsx`（半径默认空、本地校验、单 `invoke('cad_command')`、宿主拒绝原文 `role=alert`、无文档禁用）；接线 `SHELL_ACTIONS.sketchFillet`/`panel-actions`/tray 末尾 `sketch.fillet`/`slots`/`tray-body`/`registry`/Sketch 页签 `SKETCH_MODIFY` 新行 `mechanical.sketch_fillet`；i18n 7 对键；计数同步：`draw.kind` 标签 881→882（摘要 zh `50c96d49…7a290` / en `75baa769…a999d`，按测试算法重算）、帮助中心 160→161（candidate 126→127、hidden 117→118，explicit 34/backed 9/visible 43 不变）、`EXPECTED_COMMAND_COUNT` 365→366、三个 `ARGUMENT_COMMANDS` 键序快照、tray 位置断言；`ids.rs` 保持 1000（合并两处 doc 注释）、`command_payload.rs` 998→1000；测试 `crates/cad-app/src/tests/drawing/sketch_fillet.rs`（9：直角/斜角几何、端点裁剪、弧参数、layer/draw_order、撤销、拒绝、Viewer）、`draw3_arguments` 5、`mechanical-sketch-fillet.test.ts`。 |
| `d11010048` | **REVOLVE 构造线轴**（lane `revolveaxis`）：`crates/cad-app/src/app_revolve.rs` 在 `ProfileRefs` 中识别顶层模型空间构造 LINE：恰好 1 条 → `origin=line.start`、`axis=normalize(end−start)`（非有限/零长 `revolve.axis_invalid`），**忽略** `RevolveAxis` 工具参数（不校验）；0 条 → 旧世界轴语义/校验顺序逐字不变；>1 条 → `revolve.axis_ambiguous`；轴端点 z 与轮廓平面 z 差 >1e-9 → `revolve.axis_plane`；子元素/instance/外文档 ref 不作轴候选（交 `profile_from_refs` 既有拒绝）；成功诊断区分 `the selected construction line`/`the world axis`；`SolidOperation::RevolveProfile { profile, origin, axis, angle }`（kernel 已转发任意 origin/axis；真实内核任意轴位置支持 NOT VERIFIED）。核查：`gating-selection.ts` REVOLVE `count:1` 为最小值无类型过滤，`begin_draw`/`draw_selection_snapshot`/`draw_intent_create` 原样传 `ProfileRefs(selection)`，构造线不会被剔除（无前端逻辑改动，仅 i18n `draw.kind.revolve.hint` 更新两目录）。新测试 `crates/cad-app/src/tests/drawing/revolve.rs`（10：竖轴 360°、斜轴归一化、平移轴、无构造线旧 0/1/2 行为、非法参数 `revolve.axis_invalid`、双轴 ambiguous、不共面 axis_plane、零长 axis_invalid、非构造 LINE 仍 `extrude.profile_not_closed`、Viewer 零写入），FakeRevolveModeler 记录请求参数。 |
| `2fb96c300` | **WELDSYMBOL 引线**（lane `weldleader`）：语法 `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`（3/6 token，LEADER 大小写不敏感；错误 `weldment.payload` 消息含 `[LEADER <x> <y>]`）；`WeldSymbolInput.leader: Option<[f64;2]>`（`payload_extra/arch.rs`）；宿主 `app_weldment/end_trim.rs`：`Some([lx,ly])` 校验坐标有限（`weldment.symbol_leader`）且与锚点 `(35, anchor)` 距离 >0.5 mm（`weldment.symbol_leader`）；同一事务追加纸张 LINE（锚点→目标，layer 0、`SpaceId::Paper(layout)`、`draw_order` 890）+ 目标点 V 形箭头两条腿（3 mm、±15°、891/892，方向按 DRAWNOTE 引线算法）；TEXT 900 不变；`objects` 无 leader 1、有 leader 4；一步撤销覆盖全部；`WeldSymbol`/`session.weld_symbols`/`tables/weldment-symbols.json` 行仍 `{member,kind,length,angle}`（minor 53 不变；引线为静态纸张几何，重开不重建）；诊断去掉“leaders NOT IMPLEMENTED”，保留“an interactive arrow-placement editor is NOT IMPLEMENTED”。前端 `symbols.ts`/`mechanical/weldment.ts` 的 `weldSymbolCommand(..., leaderX='', leaderY='')`（旧 3 token 保持；半填/非递减/非法 → null）；`SymbolsPanel.tsx` 焊缝区加两个可选输入（i18n `drawing.symbols.weld_leader_x/y`，hint/weld_hint/weld_invalid 更新）；测试 `weldment/structuralmember_welds_axis_aligned_x_and_y_line.rs` 扩 2 个（几何/撤销/JSON 4 字段/拒绝）、`weldment_symbols.rs`、`weldsymbol_leader_arguments.rs`（4）、`drawing-symbols-panel.test.ts`。 |
| `5b62277fc` | **Customize 管理自定义页签命令**（lane `customtabmanage`，仅前端）：`CommandManagerCustomizeDialog.tsx`（974 行）导入 `removeCommandFromCustomTab`，新 `removeCustomCommandFromTab(tabId, token)`（以 `commands.indexOf(token)` 取索引后调用模型 `(state, tabId, index)`，`setCustomTabs` 写回）；Commands 页在目标为自定义页签时渲染 `.cm-customize__custom-additions`（`activeCustomTargetTab !== null`）：逐条命令（catalog 标签、未知 token `<code>`、`data-added-command`）、每行“移除”按钮（`ribbon.customize_remove_from_tab`），空时 `ribbon.customize_builtin_empty`；移除后目标不变、最后一条移除后页签保留为空；内置目标分支未动；CSS 共享机械作用域规则；i18n 未改（复用既有键）；测试 `custom-tabs.test.ts`/`builtin-tab-additions.test.ts` 扩展。 |
| `4e93f2810` | 主控修复：`mechanical-simplified-commandmanager.test.ts` 的帮助中心条目计数 160→161（另一处 `MECHANICAL_HELP_ENTRIES.length` 断言）；`crates/cad-app/src/tests/drawing/sketch_fillet.rs` 去掉多余 `mut`（clippy `unused_mut`）；`crates/cad-ui-core` 的 golden `ARGUMENT_SELECTORS` 列表在 `"SLOT"` 后加 `"SKETCHFILLET"`；`cargo fmt`（`tests/drawing/mod.rs` 模块排序等）；`plugins/ai-agent` 子模块 `command-ownership.ts` 的 `MECHANICAL_COMMANDS` 加 `SKETCHFILLET`（子模块提交 `948b5d3`，**本地 only，未推送**）并更新 main gitlink。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r104-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r104-sketchfillet.md`、
`docs/validation-mechanical-ui-r104-revolveaxis.md`、
`docs/validation-mechanical-ui-r104-weldleader.md`、
`docs/validation-mechanical-ui-r104-customtabmanage.md`。

## 2. 本轮用户可见变化

- Sketch 页签“修改”面板新增“草图圆角”行，打开“草图圆角”托盘面板：选中两条相连直线，输入
  半径，点“圆角” → 两线裁剪并在角处加圆弧。
- 旋转凸台（REVOLVE）：如果选择里有一条**构造线**，它被用作旋转轴（不再用 X/Y/Z 世界轴）；
  无构造线时保持旧行为。
- 图纸符号面板的“焊缝符号”区新增“引线目标 X（可选）/引线目标 Y（可选）”输入；带引线时
  `WELDSYMBOL` 写出从注记锚点到目标的引线与 V 形箭头。
- Customize → 命令：目标页签为自定义页签时，显示“已添加的命令”列表，可逐条移除（页签保留）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib --locked                              PASS 4706 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1462 passed / 0 failed / 1 ignored
cargo test -p cad-app --lib sketch_fillet --locked                PASS 9 passed
cargo test -p cad-app --lib revolve --locked                      PASS 10 passed
cargo test -p cad-app --lib weldsymbol --locked                   PASS 4 passed
cargo test -p cad-ui-core draw3_arguments --locked               PASS 5 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-app --test weldment_symbols --locked            PASS 1 passed
cargo test -p cad-ui-core weldsymbol_leader_arguments --locked    PASS 4 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6392 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10900 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7118 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r104-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r104-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r104-sketch-fillet.png/.log`（probe `probe-r104-sketchfillet.js`，`/tmp/sw26-r94-a.ymodel`） | 点“草图”页签 → 点“草图圆角”行 → 面板输入半径 5 → 点“圆角”（未选线） | `ribbonButton=true`、`panel=true`、`input=true`、`applyButton=true`；状态栏 `InvalidInput("sketchfillet.selection: select exactly two connected model-space lines (expected 2 selected lines, got 0)")`。 |
| `r104-weld-leader.png/.log`（probe `probe-r104-weldleader.js`，`drawing-mechanical.ymodel`） | 点 Sheet1 → 点“工程图符号” → 焊缝区填入引线目标 120/100 → 点“插入焊缝符号”（未选焊缝） | `leaderInputs={x:true,y:true}`、`weldButton=true`；状态栏 `InvalidInput("weldment.symbol_selection: WELDSYMBOL needs exactly one selected weld bead")`。 |
| `r104-custom-tab-manage.png/.log`（probe `probe-r104-customtabmanage.js`，`/tmp/sw26-r94-a.ymodel`） | 右键页签 → 自定义 → 新建页签重命名“我的工具” → 命令页（默认目标“我的工具”）添加“直线” → 移除该命令 → 关闭 → 点“我的工具”页签 | `targetDefault="我的工具"`、`addButton=true`、`rowsAfterAdd=["直线移除"]`、`removeButton=true`、`rowsAfterRemove=[]`、`customTab=true`、`customButtons=[]`（页签保留但为空）。 |

未能验证：
- 草图圆角的真实两条直线选择 + 弧/裁剪的 GUI 像素呈现（Rust 测试 9 项覆盖几何/端点/弧参数/
  撤销/拒绝；探针只验证面板与无选择拒绝）。
- `REVOLVE` 构造线轴的真实 kernel 旋转结果（FakeRevolveModeler 验证请求的 origin/axis/angle；
  真实 solidcore 仅测试过 origin=(0,0,0)、axis=(1,0,0)；任意轴位置 NOT VERIFIED）；真实 GUI
  中“轮廓+构造线”选择后启动旋转工具的端到端未点验（已静态核查 gating/ProfileRefs 不剔除构造线）。
- 焊缝符号带引线的真实写入后的图纸视觉（无选中焊缝 → 状态栏拒绝 witnessed；成功路径由 Rust
  测试覆盖）。
- 自定义页签命令移除后的 localStorage 刷新回读（store/模型测试覆盖；探针未重启）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；配合：同心仅圆柱、相切仅圆柱–平面/外切、
   对称仅平面面。
2. 草图：无草图倒角（sketch chamfer）；圆角只支持两条 LINE 角点（不支持多段线拐点/相切/保留
   原线选项）；构造线不能作 LOFT 轴；无草图右键“改为构造线”；SWEEP 构造线+显式轮廓+开放链
   同选仍 `sweep.ambiguous`。
3. 孔：无孔面法向/螺纹/标准规格；`HOLE POINT` 忽略点 z；修订表 4 列宽固定；DATE/APPROVED
   末尾语法歧义。
4. 焊件面板不列出已有型材/构件；`WELDSYMBOL` 引线不持久化关联（重开不重建）、无交互箭头
   编辑器；内置页签只能追加 catalog 命令；自定义页签命令管理无拖拽排序。
5. Design Table、Markup/Layout 页签未实现；真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍
   NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增命令名 `SKETCHFILLET`；
`plugins/ai-agent` 子模块所有权镜像提交 `948b5d3`（以及此前本地提交 `7972997`/`b8de27e`）
**只在本地**，推送前必须先在 `yacr-ai-agent` 远端发布，否则 CI 的子模块 checkout 会失败。
