# BIM 域 R4 材质提取验证（2026-12-29）

范围：只读报告命令 `MATERIALTAKEOFF`（材质提取）。仿照 `SYSTEMBROWSER`/`CHECKSYSTEMS` 的命令行报告模式，
不新增停靠面板、持久化表、`.ymodel` minor、i18n key 或依赖，也不进入 Work-only 能力列表。

## 1. 命令行为与边界

| 命令 | 语法 | 行为 |
|---|---|---|
| `MATERIALTAKEOFF` | 无参数 | 读取文档全部 BIM 元素（`drawing.bim_elements()`，实体 id 升序）；为每个元素解析材质名并汇总该材质的构件数、总 `Area`、总 `Volume`。只读：无实体/事务/revision/undo 变化。 |

- 材质名解析顺序：`element.material` 非空且 `bim_definition(id)` 为 `BimDefinition::Material{name,..}` 时用其
  `name`；否则用 `element.material` 原始字符串；再否则取任意 pset 中第一个非空 `Material` 文本属性；
  仍无则归入固定英文标记 `(unassigned)`。
- 量：扫描元素全部 psets 中名为 `Area`/`Volume` 的 `BimValue::Real`，只累加有限实数；缺属性按 0 计。
  既无有限 `Area` 也无有限 `Volume` 的元素计入“缺量构件数”，其余计入“已计量构件数”。
- 诊断：`materialtakeoff.report`（材质数、已计量构件数、缺量构件数、总 Area、总 Volume），最多 8 条按材质名
  排序的 `materialtakeoff.material` 行（含 count/area/volume），超过 8 个材质时追加一条
  `materialtakeoff.truncated` 说明其余数量；空文档只输出 `materialtakeoff.empty`。
- `outcome.objects` 返回全部被汇总元素 id（升序）。非 `None` payload 按 `materialtakeoff.payload` 拒绝且零写入。
- 数值以 f64 正常格式化（不做单位换算）。
- 诚实边界：这是命令行文本报告，不是 Revit 式明细表对象/面板；不同 definition 但同名材质合并到一行；
  已通过 builder 校验的文档不允许悬空材质引用，原始字符串回退仅作为防御性分支保留。

## 2. 共享注册与前端

- cad-app：`CommandId` 新增只读 `MaterialTakeoff`；新模块 `app_arch/material_takeoff.rs`；`app_arch.rs` 声明
  `mod material_takeoff;`；`application_session_dispatch.rs` 只读分发；未加入 Work-only 列表。
- cad-ui-core：`command_table/base.rs` 新增 `("MATERIALTAKEOFF", CommandId::MaterialTakeoff)`；
  `command_vocabulary.rs` 新增 `MaterialTakeoff => "MATERIALTAKEOFF"`；
  `command_normalization.rs` 的 `EXPECTED_COMMAND_COUNT` 由 398 同步为 399；无 typed argument selector。
- desktop-ui：`bim-tabs.ts` Analyze > Schedules 的 `bim.material_takeoff` 由 pending 改为真实命令
  `MATERIALTAKEOFF`；`catalog-extended.ts` 新增 catalog 行（`bim.item.material_takeoff`/`properties`/`draw`）；
  `command-domains.ts` 与 `test/helpers-host-names-b.ts` 的 BIM/宿主镜像新增 `'MATERIALTAKEOFF'`；
  `test/fixtures/revit-2024-bim.json` 的 pendingTools 移除 `bim.material_takeoff`；`plugins/ai-agent` 的
  `src/domains/command-ownership.ts` 镜像同步（子模块工作区修改，未提交）。未新增 i18n key（仍 11289）。
- 测试：新 `crates/cad-app/src/tests/drawing/bim_r4_material.rs`（4 个用例，`tests/drawing/mod.rs` 注册），
  覆盖材质名解析、跨 pset Area/Volume 汇总、count、材质排序、未指定材质、缺量构件计数、空文档、非 None payload
  拒绝、只读（revision/entity/undo 不变）、真实 `WALL` 的 `Dimensions` pset 读取、outcome.objects 数量；
  新 `apps/desktop-ui/test/bim-r4-material-takeoff.test.ts` 覆盖 ribbon 不再 pending、catalog/domain/host/plugin
  注册、fixture 移除与双语标签存在。

## 3. 验证结果

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked` | 通过：5847 passed，0 failed，3 ignored（含新 4 个用例） |
| `cargo test -p cad-ui-core --lib --locked` | 通过：1685 passed，0 failed，1 ignored |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy -p cad-app -p cad-ui-core --lib --locked -- -D warnings -A clippy::module-inception` | 通过（exit 0） |
| `(cd apps/desktop-ui && npm test)` | 通过：tsc + 6884 tests，0 failed |
| `python3 scripts/check-i18n.py` | 通过：11289 keys，2 catalogs 一致 |
| `python3 scripts/check-file-size.py` | 通过：8638 files，limit 1000 |
| `python3 scripts/check-command-docs.py` | 通过：0 mismatches |
| `python3 scripts/check-architecture.py` | 通过（42 packages） |

## 4. NOT RUN

- 未运行 GUI 截图/视觉证据（按要求不占用 GUI）。
- 未运行 Windows/macOS/Android/Web 载体构建或运行验证（仅共享层契约与 Linux 本机测试）。
- 未运行全量 workspace 测试与 `cargo check --workspace`（仅本改动 crate 与断言范围）。
