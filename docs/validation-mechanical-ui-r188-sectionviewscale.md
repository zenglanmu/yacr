# 验证记录：机械设计域第 188 轮 — `SECTIONVIEW ... VIEWSCALE <factor>` 可选剖面视图比例（lane `sectionviewscale`）

分支：`solidworks/r188-sectionviewscale`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r188-sectionviewscale`，基于 main `d569cc115`，
含第 187 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.section_argument`/`drawing.section_payload`/`drawing.section_created`）、无插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（770 → 785 行） | `parse_sectionview_argument`：4 坐标后可跟 `ANGLE`/`SCALE`/`VIEWSCALE` 任意顺序、各至多一次（大小写不敏感）；新增 `view_scale: Option<f64>`；`VIEWSCALE` 必须有限、>0、≤`cad_app::SECTION_HATCH_SCALE_MAX`（1000）；错误文案更新为 `... optionally followed by ANGLE <degrees>, SCALE <factor> and/or VIEWSCALE <factor>; got ...` |
| `crates/cad-app/src/app_drawing_section.rs`（721 → 751 行） | `SectionViewInput` 新增 `view_scale: Option<f64>`；宿主再校验 `view_scale` 有限、>0、≤1000，否则 `drawing.section_argument` 零写入（在创建任何图层/实体/视口前）；`None` → 1.0；剖面视口 transform 改为先 `fit_transform` 再复用 `crate::app_drawing_detail_curves::scale_detail_transform(transform, view_scale, view_center)`；`view_center` = 剖面视口 clip `(right_min, min_y)-(max_x, max_y)` 的纸张中心；诊断行/剖面几何/label/CUTMARK/父视口不变 |
| `crates/cad-ui-core/src/session/tests/tests_commands/section_arguments.rs`（265 → 421 行） | 既有 `SectionViewInput` 期望值全部补 `view_scale: None`；新 `sectionview_viewscale_parses_in_any_order_with_angle_and_scale`（单独/仅 VIEWSCALE、大小写、小数、三项任意顺序同载荷、上界 1000）；拒绝数组新增 VIEWSCALE 缺值/非数字/NaN/±inf/0/负数/1000.1/多值/重复/未知关键字/组合缺值等；旧错误文案断言同步；分派测试新增 VIEWSCALE 与三项组合到达 sheet gate、`VIEWSCALE 0` 停在 `drawing.section_argument` |
| `crates/cad-app/src/tests/drawing/section_view_scale.rs`（新增，612 行）+ `drawing/mod.rs` 注册 | 见 §3：默认/`Some(1.0)` 与手工 `fit_transform` 逐位一致；`2`/`0.5` 只改剖面视口 transform；三项组合；非法因子零写入；一步 undo |
| `crates/cad-app/src/tests/drawing/{section.rs,section_hatch_angle.rs,section_hatch_scale.rs,multisheet.rs,view_source_filter.rs,sheet_view_region.rs,detail_source_filter.rs}` | 既有 `SectionViewInput` 构造点全部补 `view_scale: None`（默认行为不变） |
| `crates/cad-app/tests/drawing_section_view.rs`（313 → 379 行） | 既有 3 处构造补 `view_scale: None`；新增 `a_section_view_with_a_view_scale_survives_save_and_reinstall`（`Some(2.0)` → 快照 → 重开矩阵逐位相等、2 个 viewport、SECTION 层 15 行 = 4 轮廓 + 11 条 45° 剖面线） |
| `apps/desktop-ui/src/domains/drawing/section.ts`（34 → 49 行） | 导出 `SECTION_VIEW_SCALE_MAX = 1000`；新增内部 `scaledSuffix` 统一 SCALE/VIEWSCALE 校验；`sectionViewCommand(x1,y1,x2,y2, angle?, scale?, viewScale?)`：`viewScale` 为 `undefined`/空串/纯空白 → 省略；有限且 `0 < factor ≤ 1000` → 末尾追加 ` VIEWSCALE <数值>`；非法 → `null`；输出顺序恒为 ` ANGLE <a>`、` SCALE <s>`、` VIEWSCALE <v>` |
| `apps/desktop-ui/src/domains/drawing/SectionPanel.tsx`（97 → 119 行） | hatch scale 输入下方新增可选 view scale 输入（state 默认 `''`）；本地校验有限/>0/≤1000，失败报 `drawing.section.viewscale_invalid`；helper 第 7 参传 `viewScale`；单 `invoke('cad_command')` 漏斗与 `role="alert"` 保持 |
| `apps/desktop-ui/test/section-view-scale-panel.test.ts`（新增，161 行） | helper 接受/省略/非法/顺序/上界/旧 6 参兼容；面板源扫描（state/label/value/onChange/位于 scale 之后/helper 7 参/本地校验/单 invoke/role=alert/无 CJK/≤1000 行）；两目录键存在与精确文案 |
| `apps/desktop-ui/test/{section-hatch-angle-panel,section-hatch-scale-panel}.test.ts` | 面板 helper 调用源扫描同步为 7 参（末尾 `viewScale`）；其余断言不变 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 新增 `section view write line appends an optional view scale after the hatch scale` |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 2 键：`drawing.section.viewscale`（视图比例（VIEWSCALE） / View scale (VIEWSCALE)）、`drawing.section.viewscale_invalid`（视图比例必须是大于 0 且不超过 1000 的有限数值 / The view scale needs a finite number greater than 0 and no more than 1000.）；总数 11024 → **11026** |
| `apps/desktop-ui/test/{pending-copy,detail-ellipse-panel,detail-scale}.test.ts` | 目录键数断言 11024 → **11026**（`pending-copy.test.ts` `TOTAL_KEYS` 与测试名同步） |
| `AGENTS.md` | SECTIONVIEW 句补 `[ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`、三关键字默认值/范围与 VIEWSCALE 语义（只改 `viewports[1].model_to_paper`） |
| `docs/validation-mechanical-ui-r188-sectionviewscale.md`（新增） | 本记录 |

未改 `ARGUMENT_COMMANDS`（前端命令行不使用额外的 SECTIONVIEW 语法表）、未改 schema/minor/命令 ID/插件/依赖。

## 2. 变换公式与默认等价

复用 r180 的 `app_drawing_detail_curves::scale_detail_transform(transform, factor, center)`
（与详情视口 `detail_fit_transform` 同一实现）：

- 存储约定：`PaperViewport::model_to_paper` 实际是 **paper→model**（`fit_transform` 对角存
  `model_per_paper`）。
- 剖面视口基础变换 = `fit_transform((0,0), (100,40) 的剖面模型矩形, (right_min, min_y), (max_x, max_y))`；
  中心 `c = ((right_min + max_x)/2, (min_y + max_y)/2)`（即剖面 clip 的纸张中心，与 `detail_fit_transform`
  取 `clip_bounds` 中心一致）。
- 缩放：`anchor = T(c)`；线性块 `M' = M / factor`；平移 `T' = anchor - M'·c`
  （等价于纸面放大 factor 倍、围绕纸张中心；`factor == 1.0` 直接返回输入变换，逐位相同）。
- `view_scale = None` 宿主取 1.0 → `scale_detail_transform(..., 1.0, ...)` 直接返回 `fit_transform`，
  与历史（无 VIEWSCALE）矩阵逐位一致；`Some(1.0)` 同样。
- 只改剖面视口（`viewports[1]`）的 `model_to_paper`：剖面矩形/剖面线坐标与 draw_order、
  `SECTION A-A` 标签、`CUTMARK_*` 行、`SECTION_*`/`CUTMARK_*` 图层、层 override、父视口
  `viewports[0]`、诊断 `drawing.section_created` 文案均不变（诊断消息不含 viewscale）。
- 范围：`VIEWSCALE` 与 `SCALE` 同界 `0 < factor <= 1000`（`SECTION_HATCH_SCALE_MAX`，宿主/语法/前端同界）。

## 3. 测试要点

- 新 Rust `section_view_scale.rs`（6 个 `#[test]`）：
  - `omitted_view_scale_and_unit_view_scale_keep_the_historical_transform_bit_for_bit`：
    手工 `fit_transform` 与默认/`Some(1.0)` 矩阵 `to_bits` 逐位相等；二者 viewport 向量/实体/图层/
    revision/诊断消息相同。
  - `view_scale_two_enlarges_the_section_viewport_about_its_paper_centre`：默认 vs `Some(2.0)`：
    父视口/clip/override/实体/图层/诊断相同；存储 2×2 线性块 ÷2，纸张中心锚点映射不变，模型→纸张
    偏移 ×2（probe 点 (80,32) 验证）。
  - `view_scale_half_shrinks_the_section_viewport_about_its_paper_centre`：`0.5` 同理（默认角与
    `ANGLE 30 SCALE 2` 下各一遍）。
  - `angle_scale_and_viewscale_apply_together`：`ANGLE 30 SCALE 2 VIEWSCALE 0.5`：剖面线行与
    `ANGLE 30 SCALE 2` 相同且不同于无 SCALE / 默认，诊断含 `hatch 30 deg, scale 2`，变换按 0.5 缩放。
  - `invalid_view_scale_factors_are_refused_without_writing`：0/−0/−1/NaN/±inf/1000.1 直接 payload
    → `drawing.section_argument`，revision/实体/图层/视口/层集合不变；1000 上界接受。
  - `a_view_scaled_section_undoes_in_one_step`：section+undo 各 +1 revision，撤销移除 SECTION_/CUTMARK_
    层与第二视口。
- 语法测试同步点：旧 `section_arguments.rs` 全部 `SectionViewInput` 期望补 `view_scale: None`；
  旧错误消息子串断言更新为含 `SCALE <factor> and/or VIEWSCALE <factor>`。
- 集成 `drawing_section_view.rs`：VIEWSCALE 保存/重开矩阵逐位保留；SECTION 层 15 行（默认 45° 剖面线
  11 条 + 4 轮廓）。
- 前端：新 `section-view-scale-panel.test.ts`；`section-hatch-angle-panel.test.ts`、
  `section-hatch-scale-panel.test.ts` 的 helper 调用源扫描更新；`drawing-domain.test.ts` 新增 VIEWSCALE 用例；
  `pending-copy.test.ts`/`detail-ellipse-panel.test.ts`/`detail-scale.test.ts` 键数 11026。

## 4. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-app --lib section --locked
cargo test -p cad-app --lib section_view_scale --locked
cargo test -p cad-app --test drawing_section_view --locked
cargo test -p cad-ui-core --lib section --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                 # 期望 11026 keys, 2 catalogs
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 5. 风险点

1. **全部验证 NOT RUN**：Rust/TS 编译与测试、clippy、fmt、npm、门禁脚本均未运行；若主控运行失败，
   优先检查新测试的 import/类型与旧测试构造点，不要放宽精确断言（尤其默认/`Some(1.0)` 的 `to_bits`
   逐位相等与几何不变断言）。
2. **`SECTION_HATCH_SCALE_MAX` 复用**：`VIEWSCALE` 与 `SCALE` 共用 1000 上限（语法、宿主、前端
   `SECTION_VIEW_SCALE_MAX = 1000`、面板同界）；若产品改为独立上限需四处同步并更新测试。
3. **中心取法**：剖面视口中心为 clip 区域 `(right_min, min_y)-(max_x, max_y)` 的纸张中心；若后续
   改变剖面布局区域（如第二带分割），中心必须同步。
4. **前端未经构建**：`SectionPanel.tsx` 的 JSX 未编译/未截图；两个既有面板测试改了 helper 调用参数字符串，
   若主控改动面板调用格式需同步。
5. `AGENTS.md` 同步了 SECTIONVIEW 句（补 ANGLE/SCALE/VIEWSCALE 与实际 CUTMARK 行为）；
   未改 `app_drawing_detail.rs`（999 行）与 `app_drawing_detail_curves.rs`（仅复用）。
6. 行数：`app_drawing_section.rs` 751、`drawtitle_argument.rs` 785、新 Rust 测试 612、
   `SectionPanel.tsx` 119、`section.ts` 49、新前端测试 161，全部 ≤1000。
