# 机械设计域能力复刻第 282 轮：`mate_tangent.rs` / `max_entry_bytes.rs` 纯结构拆分（lane `splitlimits`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`cargo clippy` / `cargo fmt`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r282-splitlimits`；基线：`main` `ad5d1da85`（含第 281 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/assembly/mate_tangent.rs` | 1000→**477 行**：保留模块文档、`use`、全部辅助函数与 `tangent_is_plane_cylinder`/`tangent_pair_supported`/`tangent_delta` 实现（原 1–477 行）；仅把私有 `sub` 的可见性改为 `pub(super)` 供 sibling 测试模块引用；删除内嵌 `#[cfg(test)] mod tests` |
| `crates/cad-app/src/assembly/mate_tangent_tests.rs` | 新文件 **523 行**：承载原 `mate_tangent.rs` 第 479–1000 行的 `mod tests` 主体（原 481–999 行）并去掉一层模块缩进；测试辅助函数与全部 15 个 `#[test]` 函数体/断言逐字保留；`use super::*` 改为显式 `use super::assembly_mate::{dot, MateRef}; use super::mate_tangent::{sub, tangent_delta, tangent_pair_supported}; use cad_domain::{MateKind, Point3, Transform3};` |
| `crates/cad-app/src/assembly.rs` | 49→**51 行**：在 `mate_tangent_cone_pair_tests` 后新增 `#[cfg(test)] mod mate_tangent_tests;`；`pub(crate) use mate_tangent::{tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported};` 不变 |
| `crates/cad-store-zip/src/read/max_entry_bytes.rs` | 998→**230 行**：保留 `MAX_ENTRY_BYTES`、`ShardEntries`、`ResourceEntries`、`Parsed`、`ARCHIVE` 及 `entry_names`/`check_listed_entries`/`foreign_entries`/`parse_header`/`parse_classes`/`parse_models`/`parse_tables`（原 695–895 行）；新增 `pub(crate) use max_entry_bytes_gate::{gate, open, parse};` 与 `pub(crate) use max_entry_bytes_table::TABLE_ENTRIES;`，原项路径不变 |
| `crates/cad-store-zip/src/read/max_entry_bytes_gate.rs` | 新文件 **674 行**：承载原 `max_entry_bytes.rs` 第 3–17 行 `crate::minor` 导入、第 43–659 行 `parse`（含全部 lower-minor 门禁与解析顺序）和第 660–694 行 `open`/`gate`；逐字复制，仅文件头增加模块文档 |
| `crates/cad-store-zip/src/read/max_entry_bytes_table.rs` | 新文件 **109 行**：承载原 `max_entry_bytes.rs` 第 896–998 行 `TABLE_ENTRIES` 常量与文档注释（48 项，顺序/路径/类型逐字不变） |
| `crates/cad-store-zip/src/read.rs` | 274→**276 行**：在 `mod max_entry_bytes;` 后新增 `mod max_entry_bytes_gate;` 与 `mod max_entry_bytes_table;`；既有 `pub(crate) use max_entry_bytes::{... MAX_ENTRY_BYTES, TABLE_ENTRIES};` 及 `table_kind_for_entry` 重导出不变 |
| `docs/validation-mechanical-ui-r282-splitlimits.md` | 本文件（NOT RUN） |

未触碰其它 near-limit 文件（`mate_tangent_cone.rs` 990、`mate_tangent_cone_cylinder.rs` 761 等）；未改 `AGENTS.md`、`docs/compatibility.md`、`docs/mechanical-command-target.md`；无新命令 ID、schema/minor、插件、依赖、i18n。

## 2. 拆分映射 / 路径保持

### `cad-app::assembly::mate_tangent`

- 原 1–477 行（实现部分）留在 `mate_tangent.rs`：`tangent_is_plane_cylinder`、`tangent_pair_supported`、`tangent_delta`、`sphere_axis_geometry` 与 `sub`/`scale`/`perpendicular_to`/`projected_perpendicular`/`side_distance`/`target_distance`/`side_target` 的签名、数学与分支顺序逐字不变。
- 原 479–1000 行测试整体迁入 `mate_tangent_tests.rs`；`crate::assembly::mate_tangent::{tangent_delta, tangent_pair_supported, tangent_is_plane_cylinder}` 等路径与签名不变；`mate_tangent_cone.rs`/`mate_tangent_cone_cylinder.rs`/`mate_tangent_cone_pair.rs` 对本模块的引用无需修改。
- `sub` 仅由测试使用，可见性由私有改为 `pub(super)`（仍限于 `assembly` 模块树内，不改变外部 API）。
- 新模块不含 `part<数字>` 路径段。

### `cad-store-zip::read::max_entry_bytes`

- `parse`/`open`/`gate` 迁入 `max_entry_bytes_gate.rs`；原文件通过 `pub(crate) use max_entry_bytes_gate::{gate, open, parse};` 重导出，`read.rs` 的 `pub(crate) use max_entry_bytes::{...}` 逐字不变，因此：
  - `crate::read::max_entry_bytes::parse`（模块内路径）仍可解析；
  - `crate::read::{parse, open, gate, MAX_ENTRY_BYTES, TABLE_ENTRIES, Parsed, ...}` 由 `read.rs` 重导出，路径不变；
  - `MAX_ENTRY_BYTES = 1 << 30`、1 GiB 门禁、错误码 `markers::UNSUPPORTED_MINOR`/`UNSUPPORTED_VERSION`/`malformed` 与消息文本逐字不变。
- `TABLE_ENTRIES` 迁入 `max_entry_bytes_table.rs`，经 `max_entry_bytes.rs` 重导出；48 项 `TableKind`/路径顺序与 doc 注释不变。
- 读取其它逻辑（`check_listed_entries` 的长度门禁、CRC/`len_c`/`Codec` 校验、`foreign_entries`、各 parse 函数）留在 `max_entry_bytes.rs`，未改一字。
- 未新增/删除公开项或可见性；新模块沿用既有 gate 文件模式 `#![allow(unused_imports, unused_macros)] use super::*;`，不含 `part<数字>` 路径段。

## 3. 测试与旧引用同步

- `mate_tangent.rs` 内嵌测试全量迁入 sibling `mate_tangent_tests.rs`：全部 15 个 `#[test]` 名称与断言不变；测试模块路径由 `assembly::mate_tangent::tests::<name>` 变为 `assembly::mate_tangent_tests::<name>`（`cargo test -p cad-app --lib tangent` 过滤器仍匹配全部测试；若主控需要旧完整路径，可按测试名定位）。
- 全仓 grep：`mate_tangent::`/`tangent_delta`/`tangent_pair_supported` 引用均在 `crates/cad-app/src/assembly.rs` 与 `mate_tangent_cone*`/`mate_tangent_cone_pair_tests` 中，路径未变；无其它同步。
- `max_entry_bytes` 原本无内嵌 `#[cfg(test)]`；`crates/cad-store-zip/tests/container.rs` 使用公开行为（`MAX_ENTRY_BYTES = 1 << 30` 本地常量）与 `read.rs` 内既有测试，均不改动；`TABLE_ENTRIES` 测试经 `read.rs` 重导出读取，路径不变。
- 未删除/改弱/新增任何断言；历史验证文档中的旧行数记录保留。

## 4. 验证命令（主控执行，本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib tangent
cargo test -p cad-store-zip --locked
cargo check -p cad-app -p cad-store-zip --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

全部结果：**NOT RUN**。

## 5. 风险点

- `mate_tangent_tests.rs` 从 `mod tests` 子模块改为 `assembly` 的 sibling 模块：通过 `pub(super) fn sub` 访问原私有辅助；测试模块全路径变化（测试函数名不变）。
- `max_entry_bytes_gate.rs`/`max_entry_bytes_table.rs` 依赖 `read.rs` 既有重导出经 `use super::*` 解析（与既有 `drawing_view_rotations_gate.rs` 等 sibling gate 同一模式）；新增的 `max_entry_bytes` → gate/table 重导出与 `read.rs` 的 `pub(crate) use max_entry_bytes::{...}` 形成模块间重导出链，需主控 `cargo check`/`clippy` 确认无 glob/import 循环告警。
- `parse`/`open`/`gate` 与 `TABLE_ENTRIES` 为逐行搬运，无行为/错误码/归档语义变化；仅新增文件头模块文档与 `read.rs` 两行 `mod` 声明。
- 未运行 `cargo fmt`：新文件沿用原缩进；主控 `cargo fmt --all -- --check` 若报告格式差异（例如测试模块去缩进后的多行调用布局），为纯格式化，不改语义。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib tangent` 77 passed / 1 ignored；`cargo test -p cad-store-zip --locked` 全部通过；`cargo check -p cad-app -p cad-store-zip --all-targets --locked` 通过；`cad-app --lib` 5611 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored；10-crate clippy、fmt、门禁（i18n 11123、file-size 7568、architecture 42、file-naming、command-docs 0 mismatches）通过；`cargo fmt --all` 已格式化 `mate_tangent_tests.rs`。
- 主控真实宿主证据：`scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点特征页签“孔”打开 Hole 面板，读回 `holeButton=true`、螺纹下拉 5 个 optgroup（公制 26/英制 23/BSPP 9/BSPT 9/NPT 9，共 76 标准 + 自定义共 77 option）、error=no error；产出 `docs/evidence/mechanical-ui-r282-2026-12-29/r282-hole-panel.png`（1600×931，222461 bytes）与日志；截图显示 Hole 面板提示与上方工具；下拉在折叠区下方由读回确认。
