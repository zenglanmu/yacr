# 第 107 轮机械设计域：SWEEP 显式轮廓 + 开放链 + 构造 LINE 忽略

分支：`solidworks/r107-sweepclear`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r107-sweepclear`，基于 main
`2740c4940`，含第 106 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的两个 Rust 文件执行过
`rustfmt --edition 2021 --check`（无 diff 输出），未运行 `cargo fmt --all -- --check`。

## 1. 规则

`crates/cad-app/src/app_sweep_guide.rs` 的 `plan`（SWEEP 选择分类）在已取得显式
闭合轮廓（`profiles` 非空）后，按选中 `chains` / `lines` 决定路径：

| 选择组合（已有显式闭合轮廓） | 结果 |
|---|---|
| 开放链 1–2 条 + `lines` 全为构造 LINE | **成功**：构造 LINE 行直接忽略（`lines.clear()`），开放链决定角色（第 1 条 path，第 2 条 guide，沿用既有规则）；不再 `sweep.ambiguous` |
| 开放链 1–2 条 + `lines` 中存在任一非构造 LINE | 仍 `sweep.ambiguous`（码与消息逐字不变） |
| 无开放链 + `lines` 非空（任意构造/非构造混合） | 既有行为不变：全部 LINE 行连成一条链作 path（`open_line_chain`）；混合构造/非构造 LINE 保持旧规则 |
| 无开放链 + `lines` 为空 | 既有 `sweep.path_missing` 不变 |
| 无显式轮廓（`profiles` 为空） | 既有 `None` 分支整体不变：非构造 LINE 环作 profile，构造 LINE（无 chains 时）作 path；`sweep.profile_missing` / `sweep.profile_degenerate` / `sweep.path_missing` 等码不变 |

前置计数校验不变：`profiles.len() > 1` → `sweep.profile_multiple`；`chains.len() > 2`
→ `sweep.path_multiple`（均在 `lines` 角色判定之前）。构造 LINE 单独作 path（无
chains、只有构造 LINE）与 `chains.len() == 2` 的 path+guide 顺序规则均保持原样：
忽略构造 LINE 后开放链仍按 `chains` 顺序解码，第 1 条是 path，第 2 条是 guide。

本轮**未新增**错误码或诊断：忽略构造 LINE 是静默成功（不加
`sweep.construction_ignored`，使“构造 LINE + 显式轮廓 + 开放链”的成功结果与
只选开放链时结构一致）。仅“全部构造 LINE 且存在显式轮廓且存在开放链”这一种组合
放宽了 `sweep.ambiguous`；非构造 LINE 与开放链混选仍按原码拒绝；无显式轮廓的行为
未改。

## 2. 代码改动

- `crates/cad-app/src/app_sweep_guide.rs`（810 行）：
  - 模块头注释补充显式轮廓 + 开放链时全构造 LINE 被忽略、普通 LINE 混选仍
    `sweep.ambiguous`。
  - `plan` 中显式轮廓分支：原 `if !lines.is_empty() && !chains.is_empty()` 直接
    拒绝，改为先判断 `lines.iter().all(|(_, _, construction)| *construction)`：
    全构造则 `lines.clear()` 后继续；否则返回原 `sweep.ambiguous` 拒绝（消息文本
    逐字保持 `the selection mixes open chains with LINE rows, so the path cannot
    be told apart`）。
  - 未改动 `chains`/`lines` 收集、`open_line_chain`、guide 语义、曲线采样、
    station/ring 链、错误码集合。
- `crates/cad-app/src/tests/construction.rs`（916 行）：新增 `SWEEP_CENTER`（935）
  fixture 与 3 个 brep 读取 helper，新增 5 个 SWEEP 契约测试（见下）。
- 无新 `CommandId`/payload 变体、无新命令名、无 schema/`.ymodel` minor/持久化改动。
- 前端 i18n 未改：grep `draw.kind.sweep.hint`、`mechanical.item.sweep.hint`、
  `tool.prompt.sweep.*` 均未提及 ambiguous 或构造线角色，无需成对更新；无目录/
  帮助计数变化。

## 3. 契约测试（`crates/cad-app/src/tests/construction.rs`）

均为内存 `Application` / `SessionState` 上的合成测试（非真实 WebView/GPU/物理输入）：

1. `a_construction_centerline_is_ignored_when_an_open_chain_is_the_path`：闭合
   LWPOLYLINE 方形轮廓 + 构造 LINE（z 0→9）+ 开放 LWPOLYLINE 链（z 0→5）同选 →
   成功、一个 `AcDb3dSolid`、`sweep.applied`、revision +1、undo_depth 1、6 面
   （两盖 + 1 段 4 个四边形侧面）；brep 最大 z 为 5（path 是开放链而非 9 单位构造
   LINE）；构造标记保留。
2. `an_ordinary_line_mixed_with_an_open_chain_is_still_ambiguous`：同选择但 LINE
   非构造 → `sweep.ambiguous:`、零写入、undo_depth 0、无实体。
3. `a_construction_centerline_is_ignored_with_a_guide_chain`：轮廓 + 构造 LINE +
   开放链 path + 4 点共面开放链 guide → 成功、`sweep.guide_mapped`、6 面；brep
   含引导映射终点 `(3, 4, 5)`（第 2 条链作 guide、第 1 条链作 path），不含
   `(0, 0, 9)`（构造 LINE 不作 path）。
4. `a_single_construction_line_still_sweeps_without_open_chains`：显式轮廓 + 单条
   构造 LINE（无 chains）→ 既有行为成功、6 面、端点 `(2, 2, 5)`（回归）。
5. `an_open_chain_without_a_closed_profile_still_refuses_profile_missing`：无闭合
   轮廓、仅构造 LINE + 开放链 → `sweep.profile_missing` 不变、零写入。

已有的构造几何 SWEEP 用例（普通 LINE 环 + 构造 LINE path、闭合 polyline 轮廓 +
构造 LINE path、混合构造/非构造 LINE path、构造 guide、构造 ARC path、构造轮廓线
排除、纯构造轮廓排除）未修改，仍作为回归覆盖。

## 4. 主控验证命令（本 lane 未运行）

```bash
cargo check -p cad-app --all-targets --locked
cargo test -p cad-app --lib construction --locked
cargo test -p cad-app --lib sweep --locked
cargo test -p cad-app --lib --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
```

以上全部 **NOT RUN**（由主控统一运行）。无前端改动，`npm test`/`npm run build`/
`check-i18n.py` 非必需但可随主控全量门禁执行。

## 5. 风险点与边界

- 未编译验证：新增测试 helper 依赖 `BrepCurve`、`SemanticGeometry::Body3d`、
  `exact_brep()` 经 `construction.rs` 的 `use super::*;` 可用（`tests/mod.rs` 引入
  crate 根导出，`drawing/sweep.rs` 使用同一路径）；需主控 `cargo check`/`cargo
  test` 确认。
- `sweep_brep_points` 假设 swept 实体每个面的 `loops[0]` 存在 LINE 边（与
  `drawing/sweep.rs` 的 `brep_points` 同一假设）；若内核返回额外面结构导致面数
  断言不符，需按既有 sweep 测试的面数约定核对。
- 忽略构造 LINE 不产生新诊断（本轮选择静默成功），既有成功用例的诊断集合保持
  一致；若后续需要用户可见的“已忽略构造线”提示，应另加 additive 诊断而非改
  outcome。
- 仅放宽“显式闭合轮廓 + 开放链 + 全构造 LINE”一种组合；非构造 LINE 混选仍
  `sweep.ambiguous`，无 profile 路径（`None` 分支）与 guide 语义未改。
- 真实 GUI/GPU/Windows/macOS/Android/iOS 运行与文件级影响 **NOT VERIFIED**
  （本 lane 只编辑源码、测试与文档）。
