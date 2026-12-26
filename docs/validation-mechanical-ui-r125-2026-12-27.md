# 机械设计域 UI / 能力复刻第 125 轮验收（2026-12-27）

本轮 3 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`GEOMCONSTRAINT PIERCE` 的 ELLIPSE 按椭圆弧段**（部分椭圆落在 sweep 范围内；`.ymodel`
   **minor 97**）（`f69f260b1`）。
2. **`BOMROLLUP` 汇总一致额外列并渲染派生列**（rollup 行值持久化；`BOMEXPORT` 同步）
   （`96dd8757a`）。
3. **ribbon/menu 闭合放样入口**（分派 `LOFT CLOSED`）（`f31b2d320`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f69f260b1` | **PIERCE ELLIPSE 弧段**（lane `pierceellipse`，34 文件）：求解器新 `Constraint::PointOnEllipseArc { point, center, e1, e2, major, minor, start, sweep }`（椭圆常量、仅 point 变量；2 残差 `p − q`；q = 弧段最近点：局部坐标 `px/py`，驻点方程 `f(θ)=(a²−b²)sinθcosθ − a·px·sinθ + b·py·cosθ`（=−g'/2）；N=32 等分弧范围扫描 + 变号二分 40 次（|f|≤1e-9 视为根）；候选 = 根 + 两端端点 E(lo)/E(hi)，严格更小距离替换（平局 roots 优先、lo 先于 hi）；sweep 符号只定端点，`|sweep|≥2π−1e-12` 整圈 `[0,2π]`；零/极小 sweep → 端点；a=b 圆退化走 PointOnArc 规则；非有限或半轴 ≤1e-9 → `InvalidEllipse`）；`SelectedEllipse` 加 `start`/`sweep`，`ellipse_support` 透传并校验有限（非有限 start/sweep 现拒绝，TANGENT 也收紧）；`e2` 按 normal.z 符号：+Z `(−e1y,e1x)`、−Z `(e1y,−e1x)`，与实体参数化 `minor = cross(normal, major_axis)` 一致；PIERCE ELLIPSE 映射 `PointOnEllipseArc`（LINE/CIRCLE/ARC 不变）；写回仅 point、undo/conflict 零写入/DELCONSTRAINT/重开；**minor 97**：`FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT=97`、`FORMAT_MINOR=97`、`document_minor` 最先 `has_pierce_ellipse_constraint()`→97（复用 r119 谓词），再 pierce-arc 96→midpoint-arc 95→…；旧 91 分支移除（常量 91 保留在链中）；读门禁新 `read/pierce_ellipse_segment_gate.rs`（minor<97 且 pierce-on-ellipse → `unsupported_minor`；`max_entry_bytes.rs` 990→978 行；在 pierce-arc gate 前）；既有 12 个 minor/archive 测试同步（10 个 FORMAT_MINOR 96→97，`pierce_ellipse_minor.rs` tier 期望 91→97，pierce_arc 测试移除组合用例）；新 `pierce_ellipse_arc_minor.rs` 9 项；旧文档语义变化（minor 91..96 的 pierce-on-ellipse 被新读取器拒绝；整椭圆等价旧支撑椭圆；部分椭圆按弧段，例如半椭圆点 (0,−8) 现落端点 (10,0)，旧支撑椭圆 (0,−5)）；connector 现有导入/导出已保留 ELLIPSE start/sweep（`ACCONSTRAINEDELLIPSE` 只带 center/major/ratio，start/sweep 在实体上）→ 无源码改，新 `tests_export_constraints_pierce_ellipse_arc.rs`（DXF/DWG 部分椭圆 quarter + PIERCE 行往返）；connector 把负 sweep 归一到 (0,2π]（既有映射；负 sweep 由 app 测试覆盖）；solver `pierce_ellipse_arc_tests.rs` 9 + app `constraint_roundtrip_pierce_ellipse_arc.rs` 11（quarter 外点→(0,3)+持久化/重开/幂等/undo、内点 on-arc+局部最小、反向 sweep、tiny sweep 1e-6→端点、整椭圆回归、normal=−Z 弧到 (0,−3)、FIX conflict 零写入、Viewer、undo、DELCONSTRAINT）；旧 `constraint_roundtrip_pierce_ellipse.rs` 部分椭圆用例改弧段语义；i18n PIERCE hint 未提支撑/整椭圆 → 未改。 |
| `96dd8757a` | **BOMROLLUP 额外/派生列**（lane `bomrollupextra`，11 文件）：按 PART 组、对 `session.bom_columns` 每额外列：该零件所有来源行存在、trim 后非空且 trim 后相同 → rollup 行 `values[key]=trim 后值`；否则不带（空单元格）；派生列由共享 `render_rows(&session.bom_columns, &session.bom_derived)` 从 rollup 行 `QTY × values[source]` 计算（额外列同值时 = Σ 来源 qty×value；未带 → 空）；诊断 `drawing.bom_rollup_created` 改为 `... ; {e} extra column(s) rolled up where every source row agrees and {d} derived column(s) rendered`（移除旧 NOT IMPLEMENTED）；表模板仍 3 基础表头（额外/派生列头/列宽由 `render_rows` 追加；`BOM_Y_WIDE` 等布局沿用）；行仍只读（`BOMSET`/`BOMDELETE`/`BOMCLEAR`/`BOMRENUMBER`/`BOMINSERT`/`BOMTEMPLATE`/`BOMTEMPLATESAVE` 拒绝不变）；`app_drawing_bom_columns.rs::rebuild_every_table` 去掉 rollup 跳过（rollup 表随额外/派生列重排重绘）；持久化 `tables/bom-rollup.json`（minor 43 不变）rollup 行加**可选** `values` 对象（非空才写；`rollup_from_json` 读可选，缺省空；非对象/非字符串/非法 key → `drawing.bom_rollup_row: row {i} ...`）；`BomRow`/`DrawingBomTable::validate` 不变；**边界**：旧读取器忽略未知 `values` 仍可打开，新→旧→新往返会丢 rollup 行额外列值（打印文本仍在）；无 schema/minor；`BOMEXPORT` 的 rollup 分支去掉跳过额外/派生列（CSV 与打印一致）；测试新 `bom_rollup_columns.rs` 5 项（同值汇总+派生渲染+诊断计数+undo/JSON 往返/缺失空白冲突/只读拒绝+新图纸刷新）、`drawing_bom_rollup.rs` 扩展（values 保存/重开）、`column.rs` 旧断言同步、ui-core `bom_export.rs` rollup CSV 精确断言、store `drawing_bom_minor.rs` values 透传；`drawing_bom/validate.rs` 仅注释；AGENTS/兼容性文档描述同步。 |
| `f31b2d320` | **闭合放样 ribbon/menu 入口**（lane `loftclosedui`，9 文件，仅前端）：`ribbon.ts` Features `mechanical.feature.base` 在 `mechanical.loft` 后加 `mechanical.loft_closed`（`labelKey: mechanical.item.loft_closed`、`icon: polyline`、`command: 'LOFT CLOSED'`、`hintKey: draw.kind.loft.hint`，小按钮）；`menu.ts` Insert > Feature 在 `mechanical.menu.loft` 后加 `mechanical.menu.loft_closed`（同命令/hint）；i18n 两目录 `mechanical.item.loft_closed`=闭合放样 / Closed Loft（10999→11000 键；未新增 `draw.kind.*`，`ui-copy-clean-batch5/10` 886 键与 digest 不变）；无需改 `catalog.ts`（`LOFT` 已是共享基座 catalog 行；ribbon/menu 校验按首 token 查表，Help Center 按完整命令串去重，`LOFT CLOSED` 是新 Help 行但无新命令 ID/catalog 行）；分派 `Ribbon.tsx runItem` → `shell.runCommand(item.command)` → `submitCommand` → `queueCadCommand` → `admitCommandText(text,{domain})`（`commandOwnerDomains('LOFT CLOSED')` 取首 token `LOFT` 返回 `[]`，mechanical 允许）；gating 仍既有 `LOFT {count:2}`（≥3 截面由宿主 `loft.closed_sections` 判定；无选择点按钮被既有 gating 拦下不派发）；Help Center 条目 164→165、显式 hint 34→35、可见 hint 43→44、visible 列表 LOFT 后加 `command:LOFT CLOSED`（`mechanical-help-center.test.ts`/`mechanical-help-simplified.test.ts`/`mechanical-simplified-commandmanager.test.ts` 同步）；新 `mechanical-loft-closed.test.ts` 5 项。 |
| `c1e7c9a03` | 主控：`cargo fmt --all`（bom_rollup_columns.rs、constraint_roundtrip*.rs、constraint/lib.rs、store minor 文件等仅格式）。 |
| 本轮验证 | 本文件 + 3 份 lane 验证文档 + `docs/evidence/mechanical-ui-r125-2026-12-27/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r125-pierceellipse.md`、
`docs/validation-mechanical-ui-r125-bomrollupextra.md`、
`docs/validation-mechanical-ui-r125-loftclosedui.md`。

## 2. 本轮用户可见变化

- 草图“穿透”关系落在椭圆上时，点现在位于**椭圆弧段**上（部分椭圆 sweep 范围外的点落到最近弧
  端点），不再落到支撑整椭圆上；`.ymodel` 抬到 minor 97（整椭圆结果与之前一致）。
- `BOMROLLUP` 跨图纸汇总时，各来源行一致的额外列（如描述、材料）会带入汇总表，按 `QTY × 额外列`
  的派生列也会显示；不一致或缺失的额外列留空；`BOMEXPORT` 汇总表 CSV 与打印一致。
- 零件“特征”功能区与“插入 > 特征”菜单多了“闭合放样”按钮（分派 `LOFT CLOSED`）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4981 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1533 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-constraint pierce_ellipse_arc_tests --locked    PASS 9 passed
cargo test -p cad-store-zip --test pierce_ellipse_arc_minor --locked PASS 9 passed
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked  PASS 10 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-app --test constraint_roundtrip pierce --locked PASS 33 passed
cargo test -p cad-connector-acadrust partial_ellipse --locked     PASS 1 passed
cargo test -p cad-app --lib bomrollup --locked                    PASS 7 passed
cargo test -p cad-app --test drawing_bom_rollup --locked          PASS 2 passed
cargo test -p cad-ui-core bom_export --locked                     PASS 5 passed
cargo test -p cad-store-zip --test drawing_bom_minor --locked     PASS 7 passed
(cd apps/desktop-ui && node --test test/mechanical-loft-closed.test.ts test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts) PASS 82 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6532 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 11000 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7318 files, limit 1000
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
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r125-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r125-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r125-loft-closed-ribbon.png/.log`（probe `probe-r125-loft-closed-ribbon.js`，`/tmp/sw26-r94-a.ymodel`） | 读 `.ribbon-tab` 标签 → 点“特征”→ 枚举 `button.ribbon-button` → 找文案“闭合放样”并点击 → 读 `cad_status.error` | tabs `["特征","草图","评估","视图","选项"]`；特征页 31 个 ribbon 按钮；找到按钮 `闭合放样`（`loftClosedButton="闭合放样"`）；无选择时点击后 `cad_status.error` 为 `no error`——按钮受既有 `LOFT {count:2}` 选择门槛在派发前拦下（不派发；≥2 选择时才会派发 `LOFT CLOSED`；派发链路由前端 `mechanical-loft-closed.test.ts` 的 `admitCommandText('LOFT CLOSED')` + `runItem` 断言覆盖）。 |

未能验证：
- 有选择 >=2/3 个闭合轮廓时点击“闭合放样”生成闭合放样实体（Rust：`loft_closed` 6、`loft` 18、
  前端分派测试；未做带选择的 UI 探针）。
- PIERCE 椭圆弧段、BOMROLLUP 额外/派生列的真实 GUI 选择/渲染（Rust：`pierce_ellipse_arc_tests`
  9、`constraint_roundtrip_pierce_ellipse_arc` 11、`pierce_ellipse_arc_minor` 9、connector 往返、
  `bomrollup` 7、`drawing_bom_rollup` 2、`bom_export` 5、`drawing_bom_minor` 7；未做 UI 选择探针）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 圆锥相切未做；
   镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 SPLINE/小轴直径/
   旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧（非圆）；SYMMETRIC 仅 3 种形式；
   PIERCE 已支持线/圆/弧段/椭圆弧段；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 的环分类/简单性仍采样（面积/形心/边界距离/中心材料归属已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表仅**导出** CSV（无导入、无 Design Table 文件/Excel 互操作）；`DRAWTITLE` 依赖
   底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动到
   选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；BOMROLLUP 只汇总“所有来源行
   一致”的额外列（不同值留空，不汇总 per-source 数量；旧读取器往返丢 rollup 行 values）；闭合
   放样 ribbon 入口受既有 `LOFT {count:2}` 门槛（3 截面由宿主校验）。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**32/100**；能力计数 136 → **139**）；`.ymodel` minor 96 → **97**（pierce ellipse segment tier）。
行为变更：PIERCE 的 ELLIPSE 按椭圆弧段（旧 minor 91..96 的 pierce-on-ellipse 被新读取器拒绝；
整椭圆不变，部分椭圆按弧段）；`BOMROLLUP` 现汇总一致额外列并渲染派生列（`bom-rollup.json` 行
可选 `values`，无 minor 变化）；ribbon/menu 新增“闭合放样”入口（`LOFT CLOSED`，无新命令 ID）。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`）
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
