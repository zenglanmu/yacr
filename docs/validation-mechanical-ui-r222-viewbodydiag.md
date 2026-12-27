# 机械设计域能力复刻第 222 轮：工程图视图对实体体可见性的诊断（lane `viewbodydiag`，2026-12-28）

`DRAWVIEW`、`DRAWVIEW STANDARD` 与 `DETAILVIEW` 之前对 `BodyExact::Unavailable` 体与
`Unsupported`/退化精确边是静默跳过（不复制且无提示）。本轮为其增加显式诊断，保持
不回退 display mesh/edges 的诚实语义：

- `drawing.view_body_unavailable`：模型源 `Body3d` 的 `exact` 不是 `BodyExact::Exact` 时，
  每个体计 1（不按边计）；不统计非 `Body3d`、非模型空间或图纸复制图层上的实体。
- `drawing.view_body_edges_skipped`：`Exact` 体 shell/face/loop/edge 遍历中 `convert_edge`
  返回 `None` 的次数（每个边出现计 1；共享边去重丢弃的不计；非模型源/复制层过滤发生在
  展开之前，不计数）。
- 仅在计数 > 0 时追加，先 unavailable 后 skipped；无跳过时诊断集与旧完全一致。
- 消息前缀即命令名：`DRAWVIEW:`、`DRAWVIEW STANDARD:`、`DETAILVIEW:`（两个诊断码共用）。
- 固定英文消息：
  - `"{command}: {n} body(ies) without exact B-rep edges were not projected; the view does not fall back to display mesh geometry"`
  - `"{command}: {n} exact B-rep edge(s) were skipped (unsupported curve or degenerate after placement)"`
- 顺序：普通 `DRAWVIEW` 为 `[view_created, unavailable?, skipped?]`；`STANDARD` 为
  `[view_created, unavailable?, skipped?]` 且整条命令只展开一次共享模型源，因此每个跳过只报
  一次（不 ×3）；`DETAILVIEW` 为 `[detail_created, detail_approx?, unavailable?, skipped?]`。
- 错误路径（`drawing.view_empty` / `drawing.detail_empty` 等 `Err`）不加诊断；零写入与错误
  文案不变。
- `diagnostics.object` 仍为 `None`。未改 schema/minor/命令 ID/i18n/前端/插件/依赖；无 display
  回退。`BodyExact` 当前只有 `Exact` 与 `Unavailable` 两个变体（`let BodyExact::Exact ... else`
  捕获一切非 `Exact` 体）。

分支 `solidworks/r222-viewbodydiag`，基于 main `297fd8e6b`（含前 221 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，
并对改动文件运行了 `rustfmt --edition 2021 --check`（纯格式检查，通过）。主控验证命令见 §5。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_view_body.rs` | 新增 `SourceExpansionStats { unavailable_bodies, skipped_edges }`（`Default/Clone/Copy/PartialEq/Eq/Debug`）与 `accumulate`；`expand_source_with_stats`（替换原 `expand_source`，所有调用者已更新）；`view_source_entities_with_stats`（替换原 `view_source_entities`）；私有 `body_source_edges_with_stats`；`body_source_edges` 保留为 `#[cfg(test)]` 包装（生产已无调用者，避免 dead_code 警告）；新增 `push_source_expansion_diagnostics(diagnostics, command, stats)` 统一生成两条诊断；模块文档补统计/诊断语义。 |
| `crates/cad-app/src/app_drawing_view.rs` | `draw_view` 与 `draw_standard_views` 改用 `view_source_entities_with_stats`（STANDARD 在共享源收集处取一次 stats）；`view_created` 诊断改为先建 `Vec`，再调用 `push_source_expansion_diagnostics(&mut diagnostics, "DRAWVIEW" / "DRAWVIEW STANDARD", stats)`。 |
| `crates/cad-app/src/app_drawing_detail_body.rs` | `add_model_sources` 返回 `SourceExpansionStats`，改用 `expand_source_with_stats` 并在每个源上累加；文档说明返回计数。 |
| `crates/cad-app/src/app_drawing_detail.rs` | 捕获 `add_model_sources` 的 stats；在 `detail_approx` 之后调用 `push_body_diag(&mut diagnostics, "DETAILVIEW", expansion_stats)`（短别名 import，行数控制在 998）。 |
| `crates/cad-app/src/tests/drawing/view_body_diagnostics.rs` | 新测试文件（441 行）：统计单测 + 命令级诊断矩阵（见 §3/§4）。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod view_body_diagnostics;`（2 行注释 + 1 行 mod）。 |
| `AGENTS.md` | `DRAWVIEW` 句与 `DETAILVIEW` 句补两条诊断及 `STANDARD` 每命令一次、`DETAILVIEW:` 前缀。 |
| `docs/validation-mechanical-ui-r222-viewbodydiag.md` | 本文件（验证 NOT RUN）。 |

未改：`app_drawing_detail_curves.rs`（`Copies` 等）、`app_drawing_view_curves.rs`、schema/minor、
命令 ID/词表、i18n、前端、插件、依赖、`docs/compatibility.md`/`docs/mechanical-command-target.md`
（主控负责）、无跳过路径的诊断文案/顺序。

## 2. 统计与诊断实现要点

- `expand_source_with_stats(entity)`：
  - `Body3d(body)` → `body_source_edges_with_stats`：`BodyExact::Exact` 走原 shell→face→loop→edge
    遍历，`convert_edge` 为 `None` 时 `skipped_edges += 1` 并 continue（在去重检查之前）；
    非 `Exact` 时 `unavailable_bodies += 1` 并返回空行。
  - `copyable(geometry)` → 原实体克隆，stats 默认值。
  - 其它 → 空 + stats 默认值（不可复制几何旧行为静默，不在本轮统计范围）。
- `view_source_entities_with_stats(drawing)`：先按 `space == Model` 与 `is_model_source_layer`
  过滤，再对每个模型源调用 `expand_source_with_stats` 并 `accumulate`；复制层上的 `Body3d`
  整体排除且不计数。
- `add_model_sources(drawing, boundary, copies)`：对同一过滤后的模型源逐个展开、累加 stats，
  原始裁剪/近似逻辑不变；`DETAILVIEW` 在 `copies.is_empty()` 早退错误之前不会用到 stats，
  错误路径零诊断。
- `push_source_expansion_diagnostics`：按固定顺序 push；`count == 0` 不 push，因此干净精确体
  模型的诊断列表与旧版逐项相等。
- `DRAWVIEW STANDARD`：三个方向共享同一次 `view_source_entities_with_stats(&candidate)` 的
  `source` 与 `stats`，诊断只在末尾追加一次，n=1 不 ×3。
- `DETAILVIEW`：诊断顺序 `detail_created`、`detail_approx?`、`unavailable?`、`skipped?`。

## 3. 既有测试同步（旧 → 新）

**无需同步任何既有测试的断言**：逐个核对了所有使用 `BodyExact::Unavailable` 或
`BrepCurve::Unsupported` 且执行 `DRAWVIEW`/`DETAILVIEW` 的测试文件：

- `view_body_curves.rs`：`DRAWVIEW FRONT`（exact 体含 1 条 Unsupported）只断言 rows/objects，
  不断言 `diagnostics`；无变化。
- `view_body_edges.rs`：精确 box 视图断言 `diagnostics.len() == 1` 且 code `view_created`
  （无跳过，保持不变）；Unavailable / 全 Unsupported 用例是 `Err(view_empty)`，无诊断列表；
  混合 section 用例只断言 rows。
- `view_source_filter.rs`：`drawview_after_sectionview_matches_the_control_without_section_copies`
  用 Unavailable 体 + LINE + CIRCLE，成功路径只断言 drawing 行，不断言 `diagnostics`。旧断言
  一行未改；新诊断在该成功路径按事实新增（行为变化，非断言同步）。
- `detail_source_filter.rs`、`multisheet.rs`、`section.rs`、`sheet_view_region.rs`：同样只断言
  几何/图层/视口或错误分支，无 `diagnostics` 列表断言。
- `detail_body_edges.rs`：精确体用例诊断数为 1/2 且无跳过；Unavailable / 全 Unsupported 用例
  为 `Err(detail_empty)`；混合用例无跳过。全部不变。
- `section_hatch_angle.rs` / `section_hatch_scale.rs` / `detail_projected_curves.rs` /
  `detail_curves.rs` / `view_body_curves.rs` 的 diagnostics 断言均不涉及被跳过的体/边。

因此没有“旧断言 → 新断言”条目；无放宽。

## 4. 新增测试矩阵（`view_body_diagnostics.rs`，441 行）

| 测试 | 覆盖 |
|---|---|
| `expand_stats_count_unavailable_bodies_and_skipped_edges_without_dedupe_noise` | 直接调用 `expand_source_with_stats`：Unavailable 体 1 体 0 skipped/0 行；合法 exact 1 行/0/0；exact 含 Unsupported 1 行/0 unavailable/1 skipped；共享线双向重复（去重）1 行/0 skipped。 |
| `drawview_reports_a_mixed_unavailable_body_and_projects_only_the_exact_body` | `DRAWVIEW FRONT`：精确 LINE 体 + Unavailable（带 display edge）→ objects=2、两视图层各 1 行且只有精确体 LINE；诊断精确 `[view_created, view_body_unavailable]`（n=1，`DRAWVIEW` 前缀完整消息）。 |
| `drawview_reports_skipped_exact_edges_and_keeps_the_valid_edge` | exact 体 LINE + Unsupported → 两视图各 1 行；`[view_created, view_body_edges_skipped]`（n=1 完整消息）。 |
| `drawview_reports_unavailable_bodies_before_skipped_edges` | 同时发生时固定顺序 `[view_created, unavailable, skipped]`，计数分别 1。 |
| `drawview_clean_exact_model_keeps_the_old_single_diagnostic` | 仅精确 LINE 体 → 诊断仍只有 `view_created`（回归旧 diagnostics）。 |
| `drawview_standard_reports_each_skip_once_per_command_not_per_view` | `DRAWVIEW STANDARD`：对角 LINE exact 体（带 Unsupported）+ Unavailable → 三视图各 1 行；`[view_created, DRAWVIEW STANDARD: unavailable, DRAWVIEW STANDARD: skipped]` 各恰好一次（不 ×3）。 |
| `detailview_rect_poly_and_circle_report_an_unavailable_body_after_detail_created` | RECT / POLY / CIRCLE 三种边界：精确 LINE + Unavailable → `[detail_created, view_body_unavailable]`，`DETAILVIEW:` 完整消息。 |
| `detailview_reports_skipped_exact_edges_with_the_detailview_prefix` | RECT + exact 体含 Unsupported → `[detail_created, view_body_edges_skipped]`，`DETAILVIEW:` 前缀。 |
| `detailview_orders_approx_then_unavailable_then_skipped` | 跨边界 XY 体圆（触发 approx）+ Unsupported + Unavailable → 精确顺序 `[detail_created, detail_approx(1), unavailable, skipped]`，三条消息精确匹配。 |
| `unavailable_body_only_still_refuses_as_empty_without_writing` | 仅 Unavailable 体：`DRAWVIEW` 仍 `drawing.view_empty`、`DETAILVIEW` 仍 `drawing.detail_empty`，revision/实体数不变、无 `VIEW_`/`DETAIL_` 层（诊断不改变错误路径）。 |

## 5. 主控验证命令（本 lane 未运行，均为 NOT RUN）

```text
cargo test -p cad-app --lib view_body
cargo test -p cad-app --lib detail_body
cargo test -p cad-app --lib drawing
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

本轮无前端/i18n/命令 ID/schema 变化，无需 `npm test`/`npm run build`；未新增截图或运行证据。

## 6. 行数、风险点与边界

- 行数：`app_drawing_view.rs` **901**、`app_drawing_detail.rs` **998**（极紧但 ≤1000）、
  `app_drawing_view_body.rs` **505**、`app_drawing_detail_body.rs` **218**、
  `view_body_diagnostics.rs` **441**、`tests/drawing/mod.rs` **657**。
- **NOT RUN**：本 lane 只编辑文件（并运行纯格式 `rustfmt --check`）；所有“应通过”判断来自
  源码与既有测试模式对照，未执行任何编译/测试。
- `app_drawing_detail.rs` 只剩 2 行余量：后续轮次再改该文件前应先压缩/拆分（本轮用 import
  别名与单行调用把 +3 行压在 998）。
- `body_source_edges` 在原生产路径被 `body_source_edges_with_stats` 取代，保留为 `#[cfg(test)]`
  包装给既有测试；若后续测试也不再使用可删除。
- 诊断是每个命令一条汇总（计数），不列出具体 body/边；`DRAWVIEW` 一次命令含 top+front 两视图
  展开同一共享源，统计按源一次（非按视图），`STANDARD` 同理按命令一次。
- `DETAILVIEW` 只统计通过裁剪前展开的模型源；边界外/裁剪掉的精确边仍属于已转换边，不计入
  `skipped_edges`（该计数只反映 `convert_edge` 的 `None`）。
- 非 `Body3d` 的不可复制几何（如 TEXT/INSERT）与复制层上的实体仍静默不复制、不计数（本轮
  范围外）；`BodyExact` 无单独的 `Unsupported` 变体，非 `Exact` 全部按 `unavailable_bodies`
  计 1。
- 无 display mesh/edges 回退；无隐藏线消除语义变化；错误路径零写入不变。
- `docs/compatibility.md` 与 `docs/mechanical-command-target.md` 未改（主控负责）。
