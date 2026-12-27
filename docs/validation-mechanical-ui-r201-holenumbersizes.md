# 第 201 轮机械设计域：`HOLE ... THREAD` 追加 5 个号数统一英制螺纹（44→49）

分支：`solidworks/r201-holenumbersizes`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r201-holenumbersizes`，基于 main
`1237d04b3`，含第 200 轮全部工作）。既有 44 个标准（26 公制 + 18 英制）保持不变，
本轮新增 5 个号数（`#4`/`#6`/`#8`/`#10`）统一英制 UNC/UNF 规格，标准总数 44→**49**。

**本 lane 的编译、测试、check、clippy、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 范围

- `HOLE ... THREAD <standard>` 追加 5 个号数统一英制规格：`#4-40`、`#6-32`、`#8-32`、
  `#10-24`、`#10-32`。
- `METRIC_THREADS` 26 项逐字不变；`INCH_THREADS` 18→23 项，新增 5 项按公称直径递增
  放在英制表最前（顺序：`#4-40`、`#6-32`、`#8-32`、`#10-24`、`#10-32`、`1/4-20`…）。
- 目录客户端选项 / 语法接受列表 / 错误消息列表顺序统一为「26 公制后 23 英制」，
  英制部分以 5 个号数规格开头。
- 宿主校验顺序不变：标准名解析（未知 → `hole.thread`）→ 主孔 `diameter` 与
  `tap_drill` 差 `> 1e-6`（→ `hole.thread_standard`，在 nominal 校验之前）→ 既有
  nominal 有限/正/`<= 1_000_000`（→ `hole.thread`）与 `nominal <= 主孔直径`
  （→ `hole.thread_diameter`）。数值 `THREAD <nominal>` 行为完全不变
  （`thread_standard = None`，无底孔校验）。
- 无 schema / `.ymodel` minor 变化：`thread_standard` 只存在于进程内 `HoleInput`，不持久化；
  未新增命令名/命令 ID、未新增 i18n 键（仅 `hole.hint` 两语言名单值更新，键集不变）、
  未改依赖/patch/诊断码；`AGENTS.md` 无 HOLE/螺纹数量描述，无需同步；
  `docs/compatibility.md` 历史行未改。
- `pitch` 只文档化（英制 `25.4 / TPI`，不参与校验）；`tap_drill` 用标准钻头直径换算 mm；
  构造圆半径 `nominal / 2`、`hole.thread` 成功诊断、`hole.applied`、事务/撤销均沿用既有
  逻辑，仅扩表。

## 标准表（唯一权威：Rust `crates/cad-app/src/app_hole/thread.rs`）

新增英制 5 行（公称 = 英寸 × 25.4；底孔 = 标准钻头英寸 × 25.4；螺距 = 25.4 / TPI）：

| 名称 | 公称直径 (mm) | 螺距 (mm) | 底孔钻径 (mm) | 标准钻头 | 每英寸牙数 |
|---|---|---|---|---|---|
| #4-40 | 2.8448 | 0.635 | 2.2606 | #43 (0.089 in) | 40 |
| #6-32 | 3.5052 | 25.4 / 32.0 | 2.7051 | #36 (0.1065 in) | 32 |
| #8-32 | 4.1656 | 25.4 / 32.0 | 3.4544 | #29 (0.136 in) | 32 |
| #10-24 | 4.826 | 25.4 / 24.0 | 3.7973 | #25 (0.1495 in) | 24 |
| #10-32 | 4.826 | 25.4 / 32.0 | 4.0386 | #21 (0.159 in) | 32 |

- 新英制 `tap_drill` 按 `inch * 25.4` 的精确十进制写入（`0.089*25.4=2.2606` 等）。
- `#10-24` 与 `#10-32` 公称同为 4.826 mm，但底孔不同（3.7973 vs 4.0386 mm），互不匹配。
- 既有 44 行（公制 26 + 英制 18）表值、顺序、校验、诊断与构造圆行为逐字不变。

## 同步点

- Rust 宿主 `crates/cad-app/src/app_hole/thread.rs`：`INCH_THREADS: [InchThread; 23]`
  前置 5 项（`name`/`nominal`/`pitch`/`tap_drill`）；`validate_thread` 未知错误消息加 5 名；
  模块/表文档更新 49、23、`#4-40`..`1-1/4-12` 与 5 个钻头说明；`thread_standard` 查找
  先公制后英制不变（`#` 只随 `eq_ignore_ascii_case(name.trim())` 比较）。
- 会话语法 `crates/cad-ui-core/src/session/commands/hole_grammar.rs`：
  `INCH_THREAD_NAMES: [(&str, f64); 23]` 前置 5 项（名称 + 公称 mm：2.8448/3.5052/
  4.1656/4.826/4.826）；`parse_thread` 错误消息加 5 名；模块/函数文档同步。token 仍按
  空白切分，`#` 是普通 token 字符，语法表查找接受 `#4-40` 等。
- 前端 `apps/desktop-ui/src/domains/mechanical/hole.ts`：`INCH_THREADS` 前置 5 项
  （`name`/`nominal`/`tapDrill`，与 Rust 值一致）；`THREAD_STANDARDS` 自动 49 项；
  `threadStandard` 仍 `trim().toUpperCase()` 后查表，`#` 无需特殊处理；注释更新。
- 前端语法 `apps/desktop-ui/src/commands/argument-hole-grammar.ts`：
  `INCH_THREAD_NAMES` 前置 5 个名字；`isThreadValue` 仍表查找 + 正十进制，`#4-40` 等
  通过列表接受，`#12-24`/`#4-40x` 等仍拒绝。
- `HolePanel.tsx`：`<select>` 仍由 `THREAD_STANDARDS.map` 生成，自动含 5 个新选项
  （value/label 即名字字面量，无新 i18n 键）；仅头注释同步 23/`#4-40`..`1-1/4-12`。
- 文档同步：`crates/cad-app/src/app_hole.rs` 模块 doc（49/23/`#4-40`..）；
  `crates/cad-app/src/command_payload/payload_extra/hole.rs`（23 名单、`#4-40`..）；
  `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs`（23 名单）。
- i18n `hole.hint`（zh-CN/en 两文件）：名单中追加 `#4-40, #6-32, #8-32, #10-24,
  #10-32,` / 中文顿号版本；键集与键数不变。

## 测试

- 新 Rust `crates/cad-app/src/tests/drawing/hole_thread_sharp.rs`（注册于
  `drawing/mod.rs`，5 个 `#[test]`）：
  1. `hole_sharp_thread_accepts_all_five_standards_at_their_tap_drill`：5 个新名各自
     底孔成功、revision+1、`stored_shell_id==7`、kernel 调用、构造圆半径 `nominal/2`
     （中心 `[0.5,0.5,1.0]`、层 0、模型空间、`+Z`、construction）、`outcome.objects`、
     `hole.thread` 精确消息与 `hole.applied`。
  2. `hole_sharp_thread_refuses_the_wrong_tap_drill_with_zero_writes`：公称直径/跨规格
     底孔/±1e-6 外全部 `hole.thread_standard` 零写入（无 revision/实体/undo/kernel/圆）；
     精确消息 `#4-40 needs the 2.26 tap-drill hole diameter, got 2.84`；含
     `#10-24`↔`#10-32` 底孔互不匹配。
  3. `hole_sharp_thread_tolerance_case_and_unknown_names`：5e-7 容差通过、+2e-6 拒绝；
     trim（` #10-32 `）；未知 `#12-24`/`#4-40x`/`#5-40`/`#10-24UNC`/`4-40`/`#6-32-`
     为 `hole.thread` 零写入；匹配底孔 + nominal=底孔 → `hole.thread_diameter`；NaN →
     `hole.thread`。
  4. `hole_sharp_thread_leaves_the_numeric_and_metric_paths_unchanged`：数值 THREAD
     6 无底孔校验、`M6` 路径不变。
  5. `hole_sharp_thread_works_for_the_point_form_and_cbore`：POINT 形态 `#8-32` 圆心取
     点 XY + 顶面；CBORE `#10-32` 嘴径不替代底孔校验，构造圆仍用公称 4.826。
- `crates/cad-app/src/tests/drawing/hole_thread_standard_more.rs`：`INCH` 18→23（前置
  5 项）、计数断言 `18/44` → `23/49`、两个测试名 `all_forty_four_...` →
  `all_forty_nine_...`、模块/表文档同步（聚合全表测试继续遍历全部 49 名）。
- `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`：未知名用例 `#10-24`（现为合法）
  → `#12-24`。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_fine_arguments.rs`：
  模块文档；两条错误消息整段名单断言加 5 名；未知名 `#10-24` → `#12-24` 并新增
  `#4-40x`；全表测试名 `forty_four` → `forty_nine`、英制数组 18→23（前置 5 项）、
  计数断言 44→49；新增 `hole_thread_sharp_parses_all_five_numbered_sizes_on_all_three_forms`
  （5 名 × explicit/POINT/FACE + CBORE 组合，校验规范名/公称）。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`：
  `hole.thread` 错误消息名单断言加 5 名。
- 前端 `apps/desktop-ui/test/mechanical-hole.test.ts`（**987→996 行，≤1000**）：
  `INCH_THREADS` 深比较前置 5 行；`THREAD_STANDARDS.length` 44→49（说明 26+23）；
  `threadStandard('#10-24')===null` → `threadStandard('#12-24')===null`；
  `ARGUMENT_COMMANDS.HOLE.parse` 接受列表新增 2 条号数用例、拒绝列表 `#10-24` →
  `#12-24`；面板源断言的 “44-name” 注释改 49；中英文 `hole.hint` 精确整段断言与
  “all 44 standards” → “all 49 standards”。
- 新前端 `apps/desktop-ui/test/mechanical-hole-sharp.test.ts`（4 个 test）：
  `INCH_THREADS` 前 5 行表值；`THREAD_STANDARDS.length===49`；`threadStandard('#4-40')`/
  `' #10-32 '`/`#10-24` 值与 `#4-32`/`#12-24`/`#4-40x`/`4-40` 拒绝；`holeCommand`
  输出 `THREAD #4-40`..`#10-32`（explicit/POINT/FACE/CBORE、trim、跨规格底孔拒绝、
  未知名拒绝）；`isHoleArgument` 接受 5 条 / 拒绝 4 条（`#` token）；面板
  `THREAD_STANDARDS.map` 与 `<option>` 源断言。
- 未改：各历史 `docs/validation-mechanical-ui-r*.md`、`docs/compatibility.md` 历史行、
  `AGENTS.md`（无螺纹数量描述）。

## 主控验证命令

```bash
cargo test -p cad-app --lib hole_thread_sharp
cargo test -p cad-app --lib hole_thread
cargo test -p cad-app --lib hole
cargo test -p cad-ui-core --lib hole
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## 边界与风险点

- `#` 在 `HOLE` 参数中只是普通 token（`split_whitespace`），`hole_grammar` 表查找与前端
  `isHoleArgument` 均按完整 token 匹配；无注释语法参与（`tool-input.ts` 的 `#` 属坐标
  极坐标前缀，仅活动绘图工具输入路径，不经过 `HOLE` 参数语法）。
- 既有测试中把 `#10-24` 当作未知名的 3 处（Rust `hole_thread_fine.rs`、ui-core
  `hole_thread_fine_arguments.rs`、前端 `mechanical-hole.test.ts`）已同步替换为
  `#12-24`；若有遗漏的 `#10-24` 未知断言，主控跑测试会暴露。
- 未运行任何编译/测试/门禁；`mechanical-hole.test.ts` 996 行（距 1000 上限 4 行），
  后续若再增断言需迁入新文件。
- `.ymodel` 不持久化 `thread_standard`，无需 schema/minor 变更。
