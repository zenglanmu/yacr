# 验证记录：机械设计域第 170 轮 — SheetList“应用到所有图纸”复选框样式 + 陈旧注释/文档同步（lane `polishdocs`）

分支：`solidworks/r170-polishdocs`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r170-polishdocs`，基于 main `4b2bc934d`，
含第 169 轮全部工作）。

**本 lane 的全部测试、构建、检查、fmt 与截图命令均为 NOT RUN**：只编辑了 CSS、测试源扫描、
Rust 注释与 `AGENTS.md`，所有验证由主控统一运行。运行事实一律 **NOT VERIFIED**。
本 lane 未改任何行为逻辑、命令 ID、数据 schema、`.ymodel` minor、i18n 目录或前端组件逻辑；
未新增 i18n 键（目录键总数保持 **11009**）。

## 1. 改动清单

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/style.css` | 在既有 `:root[data-domain="mechanical"] .drawing-sheet-format` 段（约 5492–5530 行）新增 2 条 scoped 规则：`.drawing-sheet-format__apply`（`display:inline-flex; align-items:center; gap:4px; color:var(--text-muted); font-size:10px; white-space:nowrap; cursor:pointer`）与 `.drawing-sheet-format__apply input { margin: 0; }`，沿用相邻 `__label` 的 10px 弱化色风格与容器 2px gap；未改旧规则。 |
| `apps/desktop-ui/test/drawing-sheet-apply-all.test.ts` | 新增 1 条源扫描断言：`style.css` 含上述两条机械作用域选择器；旧断言未放宽。 |
| `crates/cad-app/src/command_id/ids.rs` | `SheetFormat` 注释由 `` `SHEETFORMAT <A4|A3|A2|A1|A0>`：change the active drawing sheet's paper format `` 更新为 `` `SHEETFORMAT <A4|A3|A2|A1|A0> [ALL]` ... or migrate every paper layout with `ALL` ``。 |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | `SHEETFORMAT` 注释同步补 `[ALL]`。 |
| `crates/cad-app/src/feature_edit.rs` | 模块注释由“仅 `extrude` 重建、cut/shell 均按 `feature.edit_unsupported` 拒绝”更新为当前事实：`extrude`/`boolean_subtract`/`shell` 均重建（盲切保留记录深度、贯通重算 reach、对称切保留 mid-plane total width、shell 取行内 wall），其它操作仍 `feature.edit_unsupported`；行或目标体缺失为 `feature.edit_missing`（与 `app_extrude/body_display_bounds.rs` 实际匹配分支一致）。 |
| `crates/cad-app/src/feature_history.rs` | 模块头 scalar 描述补 cut depth；`FeatureHistoryRow::value` 字段注释由“Extrusion distance or computed wall; `None` for operations without one”更新为：拉伸距离/shell wall/`BooleanSubtract` 切除量；非对称 `Some(depth)`=盲切，`symmetric=true` 的 `Some(width)`=mid-plane 总宽，`None`=贯通（重建时重算）。与 `feature_rebuild.rs` 顶部规则及 `extrude_cut_selected.rs` 的 `recorded_value` 逻辑一致。 |
| `AGENTS.md` | 仅改 `DETAILVIEW` 与 `DRAWNOTE` 两句（见 §2）。 |
| `docs/validation-mechanical-ui-r170-polishdocs.md` | 本文件。 |

未改：`crates/cad-app/src/app_extrude/extrude_cut_selected.rs`（模块文档已含盲切/贯通语义，
r153 已同步，本次核对无需改动）；`SHEETLIST`/`MATLIST` 相关句核对未发现需改的陈旧描述。

## 2. `AGENTS.md` 两句旧 → 新

**DETAILVIEW（旧）**：

> `DETAILVIEW cx cy r` 用模型坐标圆裁剪顶部模型线副本，写 `DETAIL_<id>` 图层（边界 CIRCLE + `DETAIL A` 标签）并加 paper viewport（有第二个视图时收到右上/右下两带；父视图圆圈、非圆形边界、从侧视/剖视取局部、关联更新未实现）

**DETAILVIEW（新）**：

> `DETAILVIEW cx cy r` / `RECT x1 y1 x2 y2` / `POLY x1 y1 x2 y2 ...` / `ELLIPSE cx cy rx ry [angle-deg]`
> 用模型坐标边界（圆、轴对齐矩形、简单闭合多边形、可旋转椭圆）裁剪顶部模型几何副本
> （LINE/POLYLINE 线段；CIRCLE/ARC 采样为 64 弦线段近似并报 `drawing.detail_approx`；边界内 POINT；旋转矩形可用 POLY 表达），
> 写 `DETAIL_<id>` 图层（边界 CIRCLE/四 LINE/逐边 LINE/精确 ELLIPSE + `DETAIL A` 标签）并加 paper viewport，
> 父视图在 `DETAILMARK_<n>` 图层写静态边界与 `A` 标签
> （圆弧/样条/自由手绘与自交边界、从侧视/剖视取局部、关联更新未实现）

依据：`crates/cad-app/src/app_drawing_detail.rs` 模块文档（r157–r161：RECT/POLY/ELLIPSE、
精确 ELLIPSE 边界、`DETAILMARK_<n>` 父视图静态标记、CIRCLE/ARC 64 弦近似与 `drawing.detail_approx`、
边界内 POINT）；`app_drawing_detail_poly.rs` 接受任意简单闭合多边形（旋转矩形可由 POLY 顶点表达）；
`app_drawing_detail_ellipse.rs` 的旋转角写入精确 ELLIPSE 的 `major_axis`。

**DRAWNOTE（旧）**：

> `DRAWNOTE x y <text>` 写 3.5 mm 纸张 TEXT（layer 0、draw_order 800、一步撤销；引线/遮罩/符号未实现）

**DRAWNOTE（新）**：

> `DRAWNOTE x y [LEADER <tx> <ty>] <text>` 写 3.5 mm 纸张 TEXT（layer 0、draw_order 800、一步撤销；
> 可选 `LEADER <tx> <ty>` 在同事务写纸张 LINE 与两段 V 箭头，tip 落在目标点，draw_order 790/791/792；
> 遮罩/符号/关联仍未实现）

依据：`crates/cad-app/src/app_drawing_note.rs`（`DrawNoteInput.leader: Option<[f64;2]>`、
`NOTE_LEADER_ORDER=790`、`NOTE_ARROW_ORDER=791`、两段 V 箭头 tip 落目标点、同事务；
“no background mask, symbol or associative attachment”仍成立）与
`crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` 的 `LEADER` 解析。

## 3. 主控需运行的验证命令

```bash
(cd apps/desktop-ui && node --test test/drawing-sheet-apply-all.test.ts && npm test && npm run build)
cargo fmt --all -- --check
cargo check -p cad-app -p cad-ui-core --all-targets --locked   # 注释改动确认编译
python3 scripts/check-i18n.py                                  # 期望 11009 键
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

未运行（NOT RUN）：上述全部命令；未截图、未跑真实宿主/真实 GPU/其它平台；未运行全量
`cargo test --workspace`、clippy、wasm 构建。CSS 仅做源码扫描断言，实际视觉对齐未验证。

## 4. 风险点

- CSS 为纯视觉规则：`.drawing-sheet-format` 容器 `gap:2px` + `__label` `margin-right:auto` 布局下，
  新增 `__apply` 位于 label 与按钮之间；`gap:4px` 可能使该行在窄面板下稍宽，但 `white-space:nowrap`
  与既有 10px 字号保持与 `__label` 一致；未做小屏/禁用态专门规则（任务允许）。
- 注释同步以当前源码为准；若后续轮次再改 `FEATUREEDIT`/`DETAILVIEW`/`DRAWNOTE` 语义，需要再同步。
- 第 169 轮 `feature_edit.rs` 注释与实际行为（`body_display_bounds.rs` 支持 extrude/cut/shell）已对齐；
  缺少 profile 输入时的具体拒绝码未在本次改动范围确认（原句“profile inputs are gone”已改为仅
  “row or target body is gone”，避免过度承诺）。
