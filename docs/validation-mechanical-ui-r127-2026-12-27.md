# 机械设计域 UI / 能力复刻第 127 轮验收（2026-12-27）

本轮 lane：`designtablebase`（Rust，参数基值 / 导出 BASE 修复）+ `designtablebasecol`（前端，
设计表只读基值列）；另启动的候选 lane `holefacerings`（HOLE FACE 外环分类精确化）在验收时未
合入（见 §6 备注）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `685acd6f4` | **参数基值 + DESIGNTABLEEXPORT BASE 修复**（lane `designtablebase`，11 文件）：`cad_param_list` 行新增 **`base: f64`**（参数基值：`database.parameters()` 求值，与活动配置无关；`value` 仍为活动配置有效值；wire `ParamListRow` 加 `#[serde(default)] pub base`（旧宿主缺字段解码 0.0）；host `param_list` 无条件求值基表并传播 `param.*` 错误）；`DESIGNTABLEEXPORT` 的 `BASE` 列改用 `row.base`（修：活动配置覆盖某参数时旧实现把活动有效值写进 BASE → r126 导入拒绝自身导出 CSV `design-table-import.base`）；配置列仍为各配置有效值；前端 `params.ts` `ParamRow` 加 `readonly base: number`（缺失/非有限 → 0）；边界：parent 继承子配置无自身覆盖时导出有效值、导入存为显式覆盖（数值一致、覆盖结构可能变显式）；suppressed 行导出回退基值、导入不触碰 suppression（文档化）；无 schema/minor；测试 host `param_list` 3（活动 small/large 下 base=20/value=12/30、抑制行、child 继承）+ host_read fixture/legacy 缺 base + `design_table_export` 活动配置精确 CSV 断言 + `design_table_import` 活动配置导出→导入/再导出；前端 parameters/design-table fixtures 补 base。 |
| `45257227b` | **设计表只读“基值”列**（lane `designtablebasecol`，9 文件，仅前端）：`design-table.ts` 新 `designTableColumns`/`formatDesignTableBase`/`formatDesignTableNumber`（复用 `formatParamNumber`；非有限 → `—` 不拼单位）；`DesignTable.tsx`（494 行）矩阵表头顺序 参数 → 基值（`th.design-table__base-head`，`configurations.design_table.base_column`=基值/Base）→ 配置列；每参数行在参数名后加只读 `td.design-table__base-cell`（内容 = `row.base` 格式化；无 input/button/事件）；列数 2+配置数；空配置且 `rows` 非空时渲染“参数+基值”两列矩阵（原仅提示不渲染表——行为变更）；`rows` 为空保持 `empty`/`empty_rows`；CSS `.design-table__base-head`/`__base-cell`；i18n `configurations.design_table.*` 31→32 键（总键 11005→11006；hint 未改）；`design-table.test.ts` 同步（expected 31→32 + `formatParamNumber(value)`）；`design-table-import.test.ts` 精确键清单 31→32 同步；新 `design-table-base-column.test.ts` 229 行。 |
| 本轮验证 | 本文件 + 2 份 lane 验证文档 + `docs/evidence/mechanical-ui-r127-2026-12-27/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r127-designtablebase.md`、
`docs/validation-mechanical-ui-r127-designtablebasecol.md`。

## 2. 本轮用户可见变化

- 当文档有一个活动配置（覆盖了某些参数）时，导出的设计表 CSV 的 `BASE` 列现在是参数**基值**（不再
  是活动配置的有效值），导出的 CSV 可以直接再导回同一文档。
- 设计表矩阵新增只读“基值”列（在参数名与各配置列之间），显示每个参数的基值；活动配置的单元格仍
  显示其有效值并带“已覆盖/编辑/清除覆盖”等操作。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-host -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4981 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1551 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo test -p cad-host --lib param_list --locked                  PASS 11 passed
cargo test -p cad-ui-core host_read --locked                      PASS 28 passed
cargo test -p cad-ui-core design_table_export --locked            PASS 8 passed
cargo test -p cad-ui-core design_table_import --locked            PASS 12 passed
cargo test -p cad-ui-core param_config --locked                   PASS 16 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && node --test test/design-table-base-column.test.ts test/design-table.test.ts test/design-table-import.test.ts test/design-table-import-command.test.ts test/design-table-export.test.ts test/mechanical-configuration-order.test.ts test/parameters.test.ts) PASS 72 passed
(cd apps/desktop-ui && npm test)                                  PASS 6547 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7328 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r127-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r127-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`）+ 输出文件 |
|---|---|---|
| `r127-design-table-base.png/.log`（probe `probe-r127-design-table-base.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → `CONFIGNEW large` → `CONFIGSET large r 30` → `-PARAMETERS CONFIG small`（激活 small）→ `DESIGNTABLEEXPORT /tmp/r127-export.csv` → `DESIGNTABLEIMPORT /tmp/r127-export.csv` → 打开配置管理器读 `.design-table__matrix tr` 前 3 行与 `.design-table__base-head`/`.design-table__base-cell` | `activeStatus="no error"`（激活 small）；导出 CSV = `PARAMETER,large,small,BASE` / `r,30,12,20`（**BASE=20 为参数基值**，修复前活动配置 small 时会写成 12）；`DESIGNTABLEIMPORT` 同一 CSV → `importStatus="DESIGNTABLEIMPORT: imported 1 parameter row(s), 0 new configuration(s), across 2 configuration column(s) from /tmp/r127-export.csv"`（修复前会 `design-table-import.base` 失败）；矩阵表头 `["参数","基值","large","small（活动）"]`；首行 `["r长度 (mm)","20 mm","30 mm已覆盖编辑清除覆盖","12 mm已覆盖编辑清除覆盖"]`；`baseHead="基值"`、`baseCell="20 mm"`。 |

未能验证：
- parent 继承子配置的导出→导入显式覆盖行为、suppressed 行导出/导入、旧宿主缺 `base` 字段的真实
  宿主解码（Rust：host/import/export 测试；未做 UI 探针）。
- 空配置且 `rows` 非空时的新“参数+基值”两列表格视觉（前端源码/测试断言；无截图对比）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 圆锥相切未做；
   镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧
   （非圆）；SYMMETRIC 仅 3 种形式；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 的环分类/跨环相交/简单性仍采样（面积/形心/边界距离/中心材料归属已精确；详见 §6 备注）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点；设计表导入/导出：配置按名称序（非表头
   顺序）、单元仅数字（无表达式）、不改基值/不删配置、parent 继承子配置会存显式覆盖；`DRAWTITLE`
   依赖底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动
   到选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；BOMROLLUP 只汇总“所有来源行
   一致”的额外列；旧读取器往返丢 rollup 行 values；闭合放样 ribbon 入口受既有 `LOFT {count:2}`
   门槛。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**33/100**；能力计数 141 → **142**）；`.ymodel` minor 保持 **97**。

**备注（候选 lane `holefacerings` 未合入）**：本轮另一候选 lane 把 `HOLE FACE` 外环分类改为
精确点-环内（对其它环的采样顶点），但验收发现外圆与其 64 边形之间 sliver 内的内环采样顶点
虽然精确在真圆内，其采样多边形却会与采样外环相交，随后 `hole.face_loops: an inner loop crosses
the outer loop`（采样跨环相交检查）仍会拒绝——只改分类没有用户可见收益且端到端测试无法通过。
该 lane 分支已丢弃（未进 main）；后续若要接受此类面，需同时把跨环相交判定精确化（曲线-曲线
求交/包含），记为剩余差距。

`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/
`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
