# 验证记录：机械设计域第 157 轮 — `current_sheet_format` 支持不完整边框（`sheetformatpartial`）

分支：`solidworks/r157-sheetformatpartial`（基于 main `3894c2909`，含第 156 轮全部工作）
范围：`cad-app` 图纸格式识别与 `SHEETFORMAT` 迁移（`app_drawing_sheet/sheet_format.rs`）+ 测试
（`src/tests/drawing/sheet_format_partial.rs` 新增、`src/tests/drawing/sheet_format.rs` 一处旧
拒绝夹具同步、`src/tests/drawing/mod.rs` 注册本文件）+ 本文档。**不改** `frame.rs`（r156 已改）、
依赖/patch/schema/minor/命令 ID/前端/i18n/插件/assembly/hole/loft/EXTRUDECUT。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。本 lane 只用
独立 `rustfmt --edition 2021` 格式化了改动文件（不是 `cargo fmt --all -- --check` 结果）。

## 1. 核对：模板边框几何与 20 条边框线唯一性

读 `app_drawing_sheet/sheet_format.rs`：

- `SheetFormat::ALL = [A4, A3, A2, A1, A0]`；尺寸（mm）：
  A4 297×210、A3 420×297、A2 594×420、A1 841×594、A0 1189×841（5 个宽度、5 个高度均互异）。
- `border_segments(format)` 顺序为 **底、右、顶、左**（与 `create_sheet` 写入的 `draw_order`
  0–3 一致）：
  - 底边 `(10,10) -> (W-10,10)`，`y=10`，长度 `W-20`；
  - 右边 `(W-10,10) -> (W-10,H-10)`，`x=W-10`，长度 `H-20`；
  - 顶边 `(W-10,H-10) -> (10,H-10)`，`y=H-10`，长度 `W-20`；
  - 左边 `(10,H-10) -> (10,10)`，`x=10`，长度 `H-20`。
- 20 条模板边框线两两不同：
  - 底边：端点 `x` 为 `10..W-10` / `10..W-10`，`y=10`，长度随 W 变化（5 个 W 互异）；
  - 顶边：`y=H-10`（200/287/410/584/841），与所有底边 `y=10` 不同，且随 H/W 变化；
  - 左边：`x=10`，`y` 从 `10` 到 `H-10`（5 个 H 互异）；
  - 右边：`x=W-10`（287/410/584/831/1179），与左边 `x=10` 不同，且随 W/H 变化；
  - 横向（底/顶）与纵向（左/右）方向不同；左右 `x` 与上下 `y` 集合也不相交。
  - `same_segment` 双向匹配（端点可反向存储），1e-9 容差；模板是整数 mm 坐标。
- 结论：**任一条模板边框线唯一标识其格式**（20 条跨 5 格式均唯一）。测试
  `every_single_template_border_edge_identifies_its_format_in_either_direction` 对每种格式的 4 条
  边反向存入手动 layout，断言 `current_sheet_format` 恰为该格式。
- 非边框模板线不计入：`border_segments(format)` 只含上述 4 条；视图区域框横线起点 `x=30`/
  竖线起点 `y=60`（或 `x=W-20`/`y=H-20`），标题栏线在 `x=W-130..W-10`、`y=10/29/48`，都不等于
  任一格式的边框模板线段；识别逻辑只把 `drawn` 线与**边框模板线段**做 `same_segment` 比较，因此
  视图框/标题栏/杂线不会贡献计数。

## 2. 识别算法（`current_sheet_format`）

保持既有语义优先，再增加缺边回退：

1. **完整框优先**：按 `SheetFormat::ALL` 顺序（A4→A0）找第一个 `has_standard_border`（该格式
   4 条边框线全部以 layer 0、`SpaceId::Paper(layout)` 的 LINE 形式存在，双向匹配）。找到即返回。
   多完整框并存仍报告 ALL 顺序第一个（既有行为不变）。
2. **缺边回退**：否则收集该 layout 的 layer 0 paper-space LINE 为 `drawn`；对每个格式统计
   `border_segments(format)` 中存在于 `drawn` 的条数（`same_segment` 双向）。
   - 最大匹配数 `most == 0` → `None`；
   - 达到 `most` 的格式恰好一个 → `Some(该格式)`；
   - 达到 `most` 的格式并列 → `None`。
3. `None` 时 `SHEETFORMAT` 以既有 `drawing.sheet_frame_missing`（消息
   `the active sheet has no standard frame`）拒绝，零写入；`cad_status.sheetFormat` 也沿用同一
   `current_sheet_format`，缺边唯一识别时状态投影得到该格式，无边/并列仍省略。

边界：缺 1–3 条边仍可唯一识别；单边（仅底/右/顶/左任一）也可识别；某格式 2 条边 + 另一格式
1 条边 → 前者唯一最大、识别前者；A3 顶边 + A4 底边各 1 条 → 并列 → `None`；无边 → `None`。

## 3. `SHEETFORMAT` 迁移在缺边时的行为（现行 `sheet_format()` 核对）

- 入口仍要求活动空间是 `SpaceId::Paper(layout)`（否则 `drawing.no_sheet`），仅作用于活动图纸。
- `current = current_sheet_format(&drawing, layout)`；`None` → `drawing.sheet_frame_missing`，写前
  拒绝。`current == target` → 既有 `drawing.sheet_format_unchanged` 分支：`changes: None`、无新
  revision、无 undo、实体数不变；**不修复缺边**（本轮保持该语义并测试）。
- 目标不同时：
  - `old_width = current.width()`、`new_width = target.width()`（旧标题锚点按**识别出的旧格式宽度**
    匹配；`anchor_matches(position, field, old_width)`，`DrawingTitleField::ALL` = Title/Sheet/Scale）。
    这与 r156 `sheet_size` 在“缺 1–2 条边仍可得出双向尺寸”的 A3 情况一致（均为 420）；若只剩
    底边或左边单条（r156 `sheet_size` 有意整体回退 A4），`current_sheet_format` 仍识别为 A3，
    迁移仍用 `current.width()=420` 找回原有的 A3 锚点标题并移动到目标锚点。
  - 旧模板线段集合 = `border_segments(current)`（4）+ `view_frame_segments(current)`（4）+
    `title_block_segments(current)`（6）。删除所有 layer 0 paper-space 中与旧模板线段匹配的现有
    LINE（`same_segment` 双向）；**旧线缺失时匹配不到即跳过**，不报错。
  - 非模板线保留：自定义 layer 0 paper 线（不匹配旧模板）、layer ≠ 0 的 paper 线、Model 空间
    视图副本、标题文本之外的实体、layout/viewport 记录（clip/变换）都不在删除/替换集合内。
  - 标题文本：仅当 TEXT 仍在旧格式锚点（`anchor_matches`，1e-6 容差）时移动到
    `field.anchor_on(new_width)`，文本内容/字高/样式保持；用户拖离锚点的文本跳过，不伪造新文本。
  - 目标始终写入 `template_lines(target)` **14 条**模板线：4 边框（order 0–3）+ 4 视图区框
    （4–7）+ 6 标题栏（8–13），layer 0 / paper / `AcDbLine`，新 id 在 staged 事务前分配并标脏
    header；`inserted.len()` 恒为 14。
  - 一条 `sheetformat` 事务、一个 revision、一步 undo；undo 记录包含删除、标题位置更新与 14 条
    插入，撤销后恢复**迁移前的不完整旧框**（仍缺原来缺失的边）、旧标题位置、自定义线与视图/
    视口坐标。诊断 `drawing.sheet_format` 消息含 `current -> target` 与实际替换/移动数量。
- 无新命令/命令语法/命令 ID、无 schema/`.ymodel` minor 变化、无前端/i18n/插件改动。

## 4. 测试

### 4.1 新增 `crates/cad-app/src/tests/drawing/sheet_format_partial.rs`（864 行，9 项）

在 `crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod sheet_format_partial;`。夹具复制
`sheet_format.rs`/`sheet_size_borders.rs` 的最小 fixture：`rectangle` 模型+layer 0 builder、
`MAKEDRAWING <format>`、直接绘图事务删除/添加 layer 0 paper LINE、手动 layout builder。

1. `complete_frames_are_recognized_and_migrate_as_before`：A4..A0 完整框
   `current_sheet_format == Some(format)`、`sheet_size == (W,H)`、恰有 14 条 layer-0 paper 模板线；
   A3 完整框 → `SHEETFORMAT A4` 成功、17 个对象（14 线 + 3 标题文本）、目标 14 线、旧 A3 模板线
   全部消失。
2. `a_partial_border_still_identifies_the_a3_format`：A3 模板分别删任一边框（4 种）→ 仍 A3 且
   `sheet_size=(420,297)`；删任一对边（6 种组合）→ 仍 A3 且尺寸 (420,297)；只留任一边（删 3 条，
   4 种）→ 仍 A3 且留下的边存在；另验 2 条 A3 边 + 1 条 A4 边 → A3（唯一最大）。
3. `every_single_template_border_edge_identifies_its_format_in_either_direction`：5 格式 × 4 边
   反向存入单线 layout → `current_sheet_format == Some(该格式)`（核对 20 条唯一性 + 双向匹配）。
4. `sheetformat_migrates_a_sheet_whose_border_is_incomplete`：A3 模板（先去 `DRAWTITLE` title/
   scale、`DRAWVIEW FRONT` 生成第二视口与 VIEW_FRONT 线、layer 0 paper 自定义斜线），删底/顶边 →
   `SHEETFORMAT A2` 成功：1 revision、undo +1、17 对象、诊断含 `A3 -> A2` 与 14 行替换；旧 A3
   14 条模板线全不在，目标 A2 14 条全在且 order 0–13、layer 0/paper/AcDbLine；layer-0 paper 线
   总数 15（14 模板 + 自定义线），自定义线保留；VIEW_FRONT 线坐标不变、两个视口 clip 不变；
   标题文本移到 A2 锚点 (467,33)/(530,33)/(467,15)、内容 `PARTIAL`/`SHEET 1/1`/`SCALE 2:1` 保持，
   `drawing_title_fields` 读值正常，旧 A3 锚点空；`sheet_size=(594,420)`、识别 A2。一步 undo 后
   revision +2、旧 A3（除仍缺的底/顶边）12 条模板线恢复、A2 模板线消失、layer-0 paper 线 13
   （12 + 自定义）、标题回 A3 锚点、自定义线与视图/视口坐标仍保持、`sheet_size=(420,297)`、识别 A3。
5. `sheetformat_unchanged_does_not_repair_a_partial_frame`：A3 缺底边 → `SHEETFORMAT A3` 返回
   `drawing.sheet_format_unchanged`（消息含 `already A3`）、`changes: None`、无新对象、revision/
   undo/实体数不变、缺边仍缺、layer-0 paper 模板线仍 13 条。
6. `sheetformat_refuses_a_sheet_with_only_non_border_lines`：A3 模板加自定义线、删全部 4 条边框
   线（仅剩 4 视图框 + 6 标题栏 + 自定义线）→ `current_sheet_format == None`；`SHEETFORMAT A2` 以
   `drawing.sheet_frame_missing` 拒绝，零写入（revision/undo/实体数不变），10 条非边框模板线 +
   自定义线仍在。
7. `ambiguous_residual_borders_are_not_recognized_and_sheetformat_refuses`：A3 顶边 + A4 底边各
   1 条 → 并列 → `None`；`SHEETFORMAT A2` 以 `drawing.sheet_frame_missing` 拒绝，零写入（revision/
   undo=0/实体数/2 条线不变）。另验 A3 2 条边 + A4 2 条边并列，且 A4 视图框/标题栏 10 条非边框线
   存在也不打破并列 → `None`。
8. `multiple_complete_frames_report_the_first_format_in_all_order`：A3 完整框先画、A4 完整框
   后画 → 仍报告 A4（ALL 顺序第一个）；A2 + A3 完整框（无 A4）→ 报告 A3；多完整框下
   `SHEETFORMAT A4`（= 报告的 A4）→ `drawing.sheet_format_unchanged`、零写入。
9. `partial_border_recognition_agrees_with_the_derived_sheet_width`：A3 模板删底边 →
   `current_sheet_format == Some(A3)`、`sheet_size == (420,297)`、`drawing_title::sheet_width ==
   420.0`（r156 协同）、`drawing_title_fields` 三项齐全。

### 4.2 既有断言同步

- `crates/cad-app/src/tests/drawing/sheet_format.rs`：
  `sheetformat_refuses_a_sheet_without_a_complete_standard_frame` 原夹具是 A4 缺左边（底/右/顶
  三条边框）并断言 `drawing.sheet_frame_missing`；新规则下该夹具现已可识别为 A4，旧断言不再
  成立。按新事实改为
  `sheetformat_refuses_a_sheet_without_a_standard_border_line`：夹具改为仅 A4 视图框底边
  `(30,60)-(277,60)` 与标题栏外底边 `(167,10)-(287,10)` 两条非边框模板线；新增
  `current_sheet_format(..., LayoutId(1)) == None` 断言；仍断言 `drawing.sheet_frame_missing`、
  消息含 `no standard frame`、revision/undo 不变、实体线仍为 2 条（零写入）。未放宽任何断言。
- 其余既有测试核对（grep `sheet_frame_missing`/`current_sheet_format`/`sheetFormat` 于
  `crates/` 与 `apps/`）：
  - `sheet_format.rs` 的 A4→A3、A3→A4、同格式 no-op、错误 payload、无活动图纸、锁定 layer 0、
    undo、DRAWTITLE 新锚点、多图纸仅活动页、移动标题跳过、缺视图框线仍迁移：夹具均为完整 4 边
    框或完整边框+缺非边框线，完整优先路径行为不变，断言无需改。
  - `sheet_size_borders.rs` 全部测试不调用 `current_sheet_format`，`sheet_size` 本轮未改，断言
    无需改。
  - `sheet_numbers.rs`/`drawing_sheet.rs`/`multisheet.rs`/`sheet_view_region.rs` 的尺寸/锚点
    断言基于 `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` 完整 14 线模板或手工无框 layout，不受影响。
  - `cad-ui-core/src/session/tests/tests_commands/status_projection/sheet_format_projection.rs`：
    无文档/空 layout（`session_with_layouts` 不写实体线，无边框）仍 `sheetFormat` 省略；完整
    A4/A3 仍投影 A4/A3；无测试假定“缺边必须拒绝”。

## 5. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib drawing::sheet_format_partial --locked            NOT RUN
cargo test -p cad-app --lib drawing --locked                                 NOT RUN
cargo test -p cad-app --lib sheet --locked                                   NOT RUN
cargo test -p cad-ui-core --lib sheet_format_projection --locked             NOT RUN
cargo check -p cad-app --all-targets --locked                                NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  NOT RUN
cargo fmt --all -- --check                                                   NOT RUN
python3 scripts/check-file-size.py                                           NOT RUN
python3 scripts/check-file-naming.py                                         NOT RUN
python3 scripts/check-command-docs.py                                        NOT RUN
python3 scripts/check-i18n.py                                                NOT RUN
```

## 6. 边界 / 风险点

1. **几何启发式**：格式识别只看 layer 0 paper-space LINE 是否与 20 条模板边框线段精确匹配
   （双向、1e-9 容差）；手绘线若恰好等于某条标准边框模板线段会被计入/被识别，这是既有模板匹配
   模型的固有边界；非模板坐标的杂线不计数。
2. **并列保守拒绝**：残留边分属两格式且最大匹配数相同（如 A3 顶边 + A4 底边各 1）→ `None` →
   `drawing.sheet_frame_missing`；无边同样拒绝。
3. **同格式缺边不修复**：缺边但已识别为目标格式时 `SHEETFORMAT` 走 `drawing.sheet_format_unchanged`
   分支，不补写边框；只有迁移到**不同**目标格式才写入完整 14 条目标模板线。
4. **多完整框**：报告 ALL 顺序第一个完整框并据此迁移；其他完整框的模板线不属于当前格式，迁移
   时不删除（既有语义的边界，本轮未改变）。
5. **单边与 `sheet_size` 的 r156 边界**：只剩底边或左边单条时，r156 `sheet_size` 因无法同时确定
   宽高而整体回退 A4；但 `current_sheet_format` 可由该单边识别格式，`SHEETFORMAT` 迁移的旧标题
   锚点使用 `current.width()`（识别格式宽度）而非 `sheet_size`，因此仍能找到并移动旧格式锚点
   的标题文本，随后写入完整目标模板线。迁移前在这类单边图纸上运行 `DRAWTITLE` 仍按 r156
   `sheet_size` 的 A4 回退语义处理（范围外，未改 `frame.rs`）。
6. **字体/文本容忍**：标题锚点匹配沿既有 `1e-6` 容差；`same_segment` 沿既有 `1e-9` 容差。
7. **文件规模**：`sheet_format.rs` 352 行（原 304），新测试 864 行，均 ≤1000 行；无 `part<数字>`
   命名、无新 Rust 诊断、无枚举/命名空间/参数属性。
