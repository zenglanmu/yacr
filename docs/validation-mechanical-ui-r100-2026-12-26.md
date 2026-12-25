# 机械设计域 UI / 能力复刻第 100 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试/格式/clippy/所有权镜像问题并验收。本轮交付：

1. **草图构造几何线**（`CONSTRUCTION` 命令、`render_attributes.construction`、虚线显示、轮廓排除、
   `.ymodel` minor **81**）（`264ea3434`）。
2. **沉头孔**（`HOLE ... [CBORE <diameter> <depth>]`，两次布尔切除；Hole 面板沉头复选框/输入）
   （`995b06aa9`）。
3. **剖视/局部视图父视图标记**（`SECTIONVIEW` 的剖切线/箭头/“A”标签；`DETAILVIEW` 的边界圆/“A”
   标签）（`aae8ff43e` + 修复 `84770e1f8`）。
4. **Drawing 符号面板焊缝符号区**（六种真实类型 FILLET/SQUARE/V/BEVEL/U/J + 长度/角度 →
   `WELDSYMBOL`）（`382ff6967` + 修复 `d68b30e6d`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `264ea3434` | **构造几何线**（lane `construction`）：`EntityRenderAttributes.construction: bool`（仅 true 时写 `render_attributes.construction`；`crates/cad-db/src/snapshot/elements/{class,new}.rs` 读写，读侧布尔类型校验）；`DocumentSnapshot::has_construction_geometry()`；`.ymodel` minor **81**（`FORMAT_MINOR_CONSTRUCTION = 81`、`document_minor` 最前判定、`<81` 读 gate、`FORMAT_MINOR` 80→81、断言链/归档固定值、`crates/cad-store-zip/tests/construction_minor.rs`）。命令 `CONSTRUCTION`（Work-only 能力映射；`crates/cad-app/src/app_drawing/construction.rs`）：选中非空顶层模型空间 2D 草图曲线/点，全为构造则清除、否则全部置位，重复引用去重，一次事务/一步撤销（显示属性更新 API），不改几何；拒绝 `construction.selection_required`、`selection_changed`、`not_addressable`、`unsupported_entity`；Viewer 拒绝。轮廓排除：`profile_from_refs`（EXTRUDE/REVOLVE/EXTRUDECUT/SWEEP 等经它）、LOFT section、SWEEP 的 profile/path/guide 跳过构造实体（SWEEP 构造线暂不能作路径，见 lane 文档）。显示：`crates/cad-representation/src/provider/expand.rs` 在 `resolve_linetype` 后对 `construction` 替换为 `[4.0, -2.0]` 并保留解析出的线型比例（INSERT 成员同路径；conic 走 chord 虚线）。前端：Sketch 页签 `SKETCH_MODIFY` 末加“构造几何线”行（`CONSTRUCTION`，catalog `draw.kind.construction`、mechanical 域表、宿主词表）；i18n 双目录；按新事实更新 `draw.kind` 标签计数 880→881、帮助中心总行数 158→159（候选 124→125、隐藏候选 115→116）、`LABEL_DIGEST`（按测试算法重算）、`EXPECTED_COMMAND_COUNT` 364→365；新测试 `crates/cad-app/src/tests/construction.rs`、`crates/cad-representation/src/tests/construction.rs`、`crates/cad-store-zip/tests/construction_minor.rs`、`apps/desktop-ui/test/mechanical-construction.test.ts`。 |
| `995b06aa9` | **沉头孔**（lane `holecbore`）：`HoleInput.counterbore: Option<HoleCounterbore{diameter,depth}>`；语法 `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]`（`crates/cad-ui-core/src/session/commands/hole_grammar.rs`：4 或 7 token，CBORE 大小写不敏感；token 错误 `hole.invalid_payload`，沉头值非数字/非有限/非正 `hole.counterbore_{diameter,depth}`）；宿主 `app_hole.rs` 校验：沉头直径须 > 主孔直径（`hole.counterbore_diameter`）、沉头深度有限正值 ≤ MAX（`hole.counterbore_depth`）、盲孔时沉头须浅于主孔（`hole.counterbore_depth`）；切割顺序：Extrude(cbore)→Subtract→Extrude(main)→Subtract（4 次 execute_solid，最终结果一次 patch/事务/撤销，中间结果不落库；无 CBORE 仍 1 Extrude + 1 Subtract）；抽出局部 `subtract_cylinder` helper。前端 `hole.ts` `holeCommand(..., counterbore?)`（空/未勾选输出旧文本；非空追加 ` CBORE <d> <depth>`）、`HolePanel.tsx` 加“沉头孔”复选框与“沉头直径/深度”输入（默认空，不造假；本地校验键 `hole.invalid.cbore`）、`ARGUMENT_COMMANDS.HOLE.parse` 同步 4/7 token；i18n 4 对键 + `hole.hint` 更新；测试 `crates/cad-app/src/tests/drawing/hole.rs`（FakeHoleModeler 记录 2 Extrude+2 Subtract 顺序/参数、拒绝零 kernel/零写、旧行为不变）、`hole_arguments.rs`、`mechanical-hole.test.ts`。无 schema/minor 变更。 |
| `aae8ff43e` + `84770e1f8` | **父视图标记**（lane `viewmarkers`）：`SECTIONVIEW` 成功时在父视图（`viewports[0]`）可见的 `CUTMARK_<n>` 模型图层写剖切线（沿输入线段、两端延伸 ≤6 模型单位且夹在原始 `model_bounds` 内）+ 每端 2 条 LINE 的 V 形箭头（腿长 6、张角 30°，指向剖视方向：X 向剖切→+Y、Y 向剖切→+X）+ 两个纸张 TEXT “A”（由重算后的父视口 `model_to_paper`（实际 paper→model，取 `.inverse()`）把端点映射后沿剖切轴外偏 2 mm）；`draw_order` 6100..6104 / 6110+。`DETAILVIEW` 成功时在 `DETAILMARK_<n>` 层写模型 CIRCLE(cx,cy,0,r) 与纸张 TEXT “A”（圆上 45° 点映射后外偏 2 mm），`draw_order` 9600 / 9610。标记层在父视口可见、在新剖视/局部视口及使用该图纸的其它视口被冻结（`layer_overrides` 显式隐藏）；`sheet_w.rs` 的 NEWSHEET 隐藏前缀清单加入 `CUTMARK_`/`DETAILMARK_`；`has_section` 仍只认 `SECTION_`。同一事务/一步撤销。`84770e1f8` 修复：纸张“A”标签 TEXT 的 `layer` 设为标记层（lane 测试与实现不一致，修复后测试通过）。更新/新增测试 `crates/cad-app/src/tests/drawing/{section,detail,multisheet}.rs`、`crates/cad-app/tests/drawing_{section,detail}_view.rs`。 |
| `382ff6967` + `d68b30e6d` | **焊缝符号 UI**（lane `weldsymbolui`，仅前端）：`symbols.ts` 导出 `WELD_SYMBOL_KINDS = ['FILLET','SQUARE','V','BEVEL','U','J']`（与 Rust `WeldSymbol::KINDS` 一致）与 `weldSymbolCommand(kind,length,angle)`（kind 规范化大写；length 普通十进制 (0,1000]；angle [0,90]；否则 null）；`mechanical/weldment.ts` 改为 re-export 同一 builder 避免重复；`SymbolsPanel.tsx` 末尾新增“焊缝符号”区：六类型下拉、长度（默认 40）、角度（默认 45）、“插入焊缝符号”按钮 → `WELDSYMBOL <KIND> <length> <angle>`，沿用既有 `run()`/`invoke('cad_command')` 单漏斗、`role=alert`、paper-only 禁用；i18n 新增 7 对键并更新 `drawing.symbols.hint`（不再称“没有符号库”，改为六种焊缝类型 + 其余仍静态）。`d68b30e6d` 修复测试对 `weld_invalid` 以参数形式传给 `run(...)` 的断言（同时接受 `t('key')` 或 `'key'`）。无 ribbon/命令表/后端改动。 |
| `84d2f384b` | 主控修复/整合：`crates/cad-app/src/tests/construction.rs` 用 `history.get(...).map(undo_depth).unwrap_or(0)`（空白 app 初无历史条目）；`crates/cad-representation/src/tests/construction.rs` 的 `construction_attrs` 改用 `ByLayer` 线型以验证解析出的 `linetype_scale`（`Explicit` 自带 scale 优先）；`app_hole.rs` clippy `neg_cmp_op_on_partial_ord` 改为 `counterbore.depth >= depth`；`cargo fmt --all`；`plugins/ai-agent` 子模块 `command-ownership.ts` 的 `MECHANICAL_COMMANDS` 加 `CONSTRUCTION`（子模块提交 `b8de27e`，**本地 only，未推送**）并更新 main gitlink。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r100-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r100-construction.md`、
`docs/validation-mechanical-ui-r100-holecbore.md`、
`docs/validation-mechanical-ui-r100-viewmarkers.md`、
`docs/validation-mechanical-ui-r100-weldsymbolui.md`。

## 2. 本轮用户可见变化

- Sketch 页签有“构造几何线”按钮：选中草图曲线/点后切换为构造线（虚线显示，不参与拉伸/旋转/
  放样/扫掠轮廓）；构造标记随文档保存（`.ymodel` minor 81）。
- Hole 面板新增“沉头孔”复选框及沉头直径/深度：`HOLE ... CBORE <d> <depth>` 切出沉头孔。
- 剖视图/局部视图现在在父（俯视）视图上画出剖切线+箭头+“A”标签 / 局部圆+“A”标签；标记只
  在父视图视口中可见（其它视图/新图纸冻结）。
- Drawing 符号面板末尾新增“焊缝符号”区：可在六种焊缝类型中选择并输入长度/角度，插入到选中
  焊缝的图纸标注。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-representation --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4665 passed / 0 failed / 3 ignored
cargo test -p cad-representation --lib --locked                   PASS 423 passed / 0 failed
cargo test -p cad-ui-core --lib --locked                          PASS 1445 passed / 0 failed / 1 ignored
cargo test -p cad-db --lib snapshot --locked                      PASS 120 passed
cargo test -p cad-db --lib render_attributes --locked             PASS 5 passed
cargo test -p cad-store-zip --test construction_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test drawing_revisions_minor --locked PASS 4 passed
cargo test -p cad-store-zip --test mate_tangent_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-app --test drawing_section_view --locked        PASS 1 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 1 passed
cargo test -p cad-app --test drawing_multisheet --locked          PASS 1 passed
# 定向：cad-app --lib construction 20 passed / hole 64 passed；cad-representation --lib construction 4 passed；
#       cad-app --lib drawing::section 26 / drawing::detail 6 / drawing::multisheet 4 passed；hole_arguments 4 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-representation --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6303 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10783 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7081 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r100-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r100-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r100-construction-ribbon.png/.log`（probe `probe-r100-construction.js`，`/tmp/sw26-r94-a.ymodel`） | 零件文档 → 点“草图”页签 → 读“构造几何线”按钮；`cad_command CONSTRUCTION`（无选择）；点击按钮 | `sketchTab=true`、`ribbonButton=true`；状态栏拒绝 `InvalidInput("construction.selection_required: select at least one sketch curve or point to toggle")`。人工看图确认 Sketch 页签“构造几何线”行。 |
| `r100-weld-symbol.png/.log`（probe `probe-r100-weld.js`，`drawing-mechanical.ymodel`） | 点 `Sheet1` → 点“工程图符号” → 读焊缝区；点“插入焊缝符号”（无选中焊缝） | `symbolsButton=true`、`weldButton=true`、`weldDisabled=false`；`options=["FILLET","SQUARE","V","BEVEL","U","J"]`；提示含“焊缝符号提供六种类型…”；状态栏拒绝 `InvalidInput("weldment.symbol_selection: WEL…")`。 |
| `r100-detail-marker.png/.log`（probe `probe-r100-marker.js`，`drawing-mechanical.ymodel`） | 点 `Sheet1` → `DETAILVIEW 60 0 10`（命中模型底线） | `accepted:true`、`entityCount=31`、`error=null`。人工看图确认父视图（左）出现局部边界圆与“A”标签，右侧出现局部视图与 `DETAIL A` 标签。 |

（先前在未命中模型线的圆 `DETAILVIEW 75 40 18` 等上得到 `drawing.detail_empty` 拒绝，探针已改为
命中底线 `(60,0)` 半径 10 的圆。）

未能验证：
- 构造几何线的**真实选择**切换/虚线显示 GUI 端到端（无选中时探针验证了命令存在与拒绝显示；
  切换/虚线/轮廓排除由 `cad-app` 20 项与 `cad-representation` 4 项 Rust 测试用真实 DB 夹具验证）。
- 沉头孔真实 solid kernel 布尔结果（cad-app 测试用 FakeHoleModeler 记录 2 Extrude+2 Subtract
  序列；真实 solidcore 上沉头与主孔共面/同轴布尔未验证）。
- 剖视图父视图切线/箭头（drawing fixture 无实体 body，无法生成剖视；由 `drawing::section` 26 项
  测试验证）；局部视图父圆/标签已探针点验。
- 焊缝符号对真实选中焊缝的写入（无选中焊缝 → 状态栏拒绝原文已见；成功路径由后端既有测试与 UI
  测试覆盖）。
- 修订行/配置顺序等前轮运行证据重跑未做（仅 Rust/前端测试覆盖）；真实 GPU/OS 输入/IME/DPI、
  Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Lights / Decals 真实数据（Cameras 为命名视图）。
2. 配合：`CONCENTRIC` 仅圆柱面、`TANGENT` 仅圆柱–平面与圆柱–圆柱外切（球/圆锥/圆边/内切未
   支持）；Quick Mates 无对称配合。
3. 构造几何：SWEEP 的构造线暂不能作路径/引导线；构造实体无右键“改为构造线”上下文入口（仅
   Sketch 页签按钮）；草图约束/尺寸不区分构造实体语义。
4. 孔：无草图点、面法向、沉头角度/锥形沉头、螺纹孔/标准规格（非 Hole Wizard）。
5. 剖视/局部视图：剖面线为固定线型、无阶梯/偏移剖、无关联更新；父视图箭头在贴 bbox 边时可能
   轻微超出 model_bounds（见 lane 文档）；`WELDSYMBOL` 引线/箭头与通用符号库仍缺。
6. 修订表静态（无日期/批准人/自定义列）；配置无描述/设计表；Markup/Layout 页签未实现；
   3DEXPERIENCE / Design Library 等联网内容按用户要求不实现；真实 GPU/OS 输入/像素 diff/跨平台
   运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增命令名 `CONSTRUCTION`；
`plugins/ai-agent` 子模块所有权镜像提交 `b8de27e`（及上一轮 `7972997`）**只在本地**，推送前必须
先在 `yacr-ai-agent` 远端发布，否则 CI 的子模块 checkout 会失败。
