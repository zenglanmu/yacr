# 验证记录：机械设计域第 214 轮 — shared 基座带参命令前端 `ARGUMENT_COMMANDS` 补齐（lane `sharedgrammars`）

分支：`solidworks/r214-sharedgrammars`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r214-sharedgrammars`，基于 main `82f083000`，
含第 213 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID、i18n、
`command-domains.ts`、`command-text.ts`；无新增命令名/i18n 键（i18n 键总数保持 11079）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/argument-shared-grammar.ts`（新增 757 行） | 44 个 shared 基座带参选择子（含 `-HATCH`）的本地语法谓词与 `SHARED_ARGUMENT_COMMANDS` 表；只依赖 `argument-clip-grammar.ts` 的 `tokens`/`isSignedDecimal`/`isPositiveDecimal` 与 `argument-spec.ts` 类型，无循环依赖 |
| `apps/desktop-ui/src/commands/argument-commands-core.ts`（441 → 446 行） | 1 行 import + 3 行注释 + 1 行 `...SHARED_ARGUMENT_COMMANDS`，追加在 core spread 的 `VPOINT` 之后，避免改动已满 999 行的 `argument-commands.ts` |
| `apps/desktop-ui/src/commands/argument-commands.ts`（保持 999 行） | 未改动 |
| `apps/desktop-ui/test/argument-shared.test.ts`（新增 316 行） | 44 个选择子的接受/拒绝矩阵（每命令至少 2 接受 + 2 拒绝）、共享谓词引用断言、`admitCommandText` 的 mechanical/cad2d 端到端 admitted 断言（5 个 concept 归属选择子在 concept 域断言）、畸形参数 unsupported 断言 |
| `apps/desktop-ui/test/zoom-argument.test.ts`（234 行） | 精确键列表 280 → 324（44 个新键插入在 `VPOINT` 与 `PAN` 之间） |
| `apps/desktop-ui/test/point-display-sysvar.test.ts`（229 行） | 同一精确键列表 280 → 324 |
| `apps/desktop-ui/test/zoom-window-previous.test.ts`（283 行） | 同一精确键列表 280 → 324 |
| `apps/desktop-ui/test/design-table-import-command.test.ts`（90 行） | `Object.keys(ARGUMENT_COMMANDS).length` 280 → 324；`.at(-1)` 仍为 `WELDSYMBOL`（新键不在末尾） |
| `apps/desktop-ui/test/helpers-host-names-b.ts`（462 → 467 行） | 补 HOST_NAMES 镜像缺的 6 个名字：`CVPORT`、`FLIP`、`FSMODE`、`REFCLOSE`、`REFSET`、`SHAPE`（另 38 个本来就在） |
| `docs/validation-mechanical-ui-r214-sharedgrammars.md`（新增） | 本记录 |

所有改动/新增代码文件均 ≤1000 行（`argument-commands.ts` 999、`argument-shared-grammar.ts` 757、
`argument-shared.test.ts` 316）。新增 TS 只用可剥离语法、相对导入带 `.ts`、无硬编码中文、无
`enum`/`namespace`/参数属性。

## 2. 审计对比方法

只读分析（未运行构建/测试）：

1. 以 r210 审计为准：Rust `ARGUMENT_SELECTORS`（311）与前端 `ARGUMENT_COMMANDS`（280）的差集是
   45 个；其中 `ROLLFORWARD` 只有“拒绝多余参数”的拒绝解析器，不新增恒 false 谓词，其余 **44 个**
   shared 选择子本轮全部补齐。r210 清单原文含 `-HATCH`，子任务摘要里漏列，本轮一并镜像。
2. 逐项阅读 Rust 会话解析函数及其测试矩阵，谓词只接受 Rust 解析器返回 `Ok`/`Some` 的集合；
   解析器内部做掉的数值/范围检查（如 `ARRAY` 的计数/间距/角度/上限、`HATCH` 的内置 pattern 表、
   `JULIAN` 的真实日历日期、`VPLAYER` 的 `[n]` 索引）也镜像到前端，使本地 `command.unsupported`
   只落在 Rust 同样判为 malformed 的行上。
3. 前端 `splitCommandText` 先把整行 trim + upper-case；谓词接收规范化后的参数（大小写不敏感的
   Rust 解析器用 `toUpperCase()` 镜像，区分字面量的分支保持原样）。

### 2.1 缺失 → 已补（44）

`-ARRAY`、`-HATCH`、`ACADINFO`、`ALIGNSPACE`、`ARRAY`、`ARRAYCLASSIC`、`AUDIT`、`BASE`、`CAMERA`、
`CENTERLINE`、`CENTERMARK`、`CHAMFER`、`CVPORT`、`DIMSPACE`、`DIST`、`ELEV`、`EXPLODE`、`FILLET`、
`FLIP`、`FSMODE`、`HATCH`、`JOIN`、`JULIAN`、`LAYFRZ`、`LIMITS`、`LOOKAROUND`、`MINSERT`、`MIRROR`、
`MLEADER`、`MSTRETCH`、`OFFSET`、`OVERKILL`、`PROTRACTOR`、`QDIM`、`REFCLOSE`、`REFSET`、`SHAPE`、
`TEXT3D`、`TEXTMASK`、`TXT2MTXT`、`VPLAYER`、`VPSYNC`、`WALK`、`WIPEOUT`。

### 2.2 未做命令及原因

无。44 个全部完成；`ROLLFORWARD` 按 r210 结论不在本轮范围（无合法带参形式，不添加恒 false 谓词）。

## 3. 前端语法规则（逐命令镜像 Rust 会话解析器；host 仍权威）

| 选择子 | 前端接受的语法（摘要） | Rust 真源 |
|---|---|---|
| `ARRAY` / `-ARRAY` / `ARRAYCLASSIC` | `RECT <rows> <cols> <row_spacing> <col_spacing>` / `POLAR <items> <fill-angle> <cx> <cy>`；计数 ASCII 数字 `>=1`，间距非零有限十进制，角度 `0<|a|<=360`，单源复制数 ≤100000 | `session/commands/draw2.rs::parse_array_argument`；测试 `tests_array_arguments.rs` |
| `HATCH` / `-HATCH` | `PATTERN ANSI31|ANSI32|ANSI37` 或 `PATTERNFILE <path.pat> [<name>]`（第二 token 不含路径分隔符）；`SOLID`/`GRADIENT` 不入前端 | `session/hatch_arguments.rs::parse_hatch_argument` + `hatchedit.rs::parse_pattern_file_tokens`；测试 `tests_hatch_arguments.rs` |
| `ACADINFO` | 非空、无 NUL、basename 扩展名大小写不敏感为 `.json` 的路径 | `session/commands/acadinfo_file.rs::parse_acadinfo_argument` |
| `ALIGNSPACE` | 恰好 8 个有限 `f64`（Rust `parse::<f64>`，允许指数/`.5`/`5.`） | `session/commands/layout/layout_selector.rs::parse_alignspace_argument` |
| `AUDIT` | 单个 `YES|Y|NO|N|LOG` | `session/commands/filters.rs::parse_audit_argument` |
| `BASE` / `LIMITS` | `BASE` 2 或 3 个、`LIMITS` 恰 4 个有限普通十进制，空白或逗号分隔，空分量拒绝 | `session/commands/header.rs::parse_base_argument`/`parse_limits_argument`；测试 `header_arguments.rs` |
| `CAMERA` | 单个 `TWO-POINT|TWO-POINT-PERSPECTIVE|2POINT|WALK` | `session/commands/camera_grammar.rs::parse_camera_argument` |
| `CENTERMARK` | 可选 `ARM` 前缀 + 一个正十进制或 `<factor>x` | `session/annot_arguments.rs::parse_centermark_argument`；测试 `annot_arguments.rs` |
| `CENTERLINE` | 成对的 `EXTENSION|GAP <non-negative>`，顺序任意，每个至多一次 | `session/annot_arguments.rs::parse_centerline_argument`；测试 `annot_arguments.rs` |
| `CHAMFER` | `D|DISTANCE <d> [d2]`、`A|ANGLE <d> <deg>`、`T|TRIM`、`N|NOTRIM`、`M|METHOD DISTANCE|D|ANGLE|A`、`P|POLYLINE` | `session/commands/modify/join_selector.rs::parse_chamfer_argument`；测试 `modify_arguments*` |
| `FILLET` | `R|RADIUS <signed decimal>`、`TRIM`、`NOTRIM`、`POLYLINE` | `session/commands/modify/join_selector.rs::parse_fillet_argument` |
| `JOIN` | `MULTIPLE|M` 与 `CLOSE|C` 子集，任一顺序、不得重复 | `session/commands/modify/join_selector.rs::parse_join_argument` |
| `OFFSET` | 正十进制 / `DISTANCE <d>` / `THROUGH|T` / `ERASE|E` / `MULTIPLE|M` / `UNDO|U` / `LAYER|L CURRENT|C|SOURCE|S` | `session/commands/modify/join_selector.rs::parse_offset_argument` |
| `MIRROR` | `TEXT|MIRRTEXT|MIRRORTEXT 0|1` 或 `ERASE YES|Y|1|ON|NO|N|0|OFF` | `session/commands/modify/join_selector.rs::parse_mirror_argument` |
| `EXPLODE` | `MODE|EXPLMODE|EXPMODE 0|OFF|1|ON` | `session/commands/modify/join_selector.rs::parse_explode_argument` |
| `CVPORT` | 单个正整数（Rust `u32` 解析，接受前导 `+`，`0` 拒绝） | `session/commands/extras/pan_selector.rs::parse_cvport_argument`；测试 `extras_arguments.rs` |
| `ELEV` | 单个有限普通十进制（可负） | `session/commands/extras/pan_selector.rs::parse_elev_argument`；测试 `payload_reachability.rs` |
| `FSMODE` | 单个 `ON|1|OFF|0` | `session/commands/extras/parse_fsmode_argument.rs::parse_fsmode_argument`；测试 `payload_reachability.rs` |
| `MSTRETCH` | 4 个 base/delta + 至少 1 个四元窗口，总 token 数为 4 的正倍数，全部普通十进制 | `session/commands/extras/parse_fsmode_argument.rs::parse_mstretch_argument`；测试 `payload_reachability.rs` |
| `VPSYNC` | 单个非负数字 token 且 ≤ `u32::MAX`（不接受 `+`） | `session/commands/layout/parse_vpsync_argument.rs::parse_vpsync_argument` |
| `LAYFRZ` | `VP|VIEWPORTS [<index>,...]`，索引为逗号分隔的纯数字，可为 `[n,...]` 括号形式，空列表返回全部 | `session/commands/layfrz.rs::parse_layfrz_argument` |
| `VPLAYER` | `?`、`FREEZE|F|THAW|T|RESET <layers> [[n]]`、`REMOVEOVERRIDES [ALL|[n]|n]` | `session/commands/paper_arguments.rs::parse_vplayer_argument`；测试 `paper_arguments.rs` |
| `DIMSPACE` | 单个非负普通十进制（拒 `+`/`-`/指数/`.5`/`5.`） | `session/dim_arguments.rs::parse_dimspace_argument`；测试 `dimension_arguments*` |
| `QDIM` | 模式 `CONTINUOUS|C|STAGGERED|S|BASELINE|B|ORDINATE|O|RADIUS|R|DIAMETER|D`，后接 `DATUM x y` / `SETTINGS ENDPOINTS|INTERSECTIONS` / `INCREMENT <positive>` / `EDIT <usize>...` | `session/dim_arguments.rs::parse_qdim_argument` |
| `DIST` | 仅 `GUIDE` | `session/commands/dist_grammar.rs::parse_dist_guide_argument` |
| `PROTRACTOR` | 仅 `GUIDE` | `session/commands/protractor_grammar.rs::parse_protractor_argument` |
| `FLIP` | 单个 `X|RED|Y|GREEN|Z|BLUE` | `session/commands/flip_grammar.rs::parse_flip_argument` |
| `JULIAN` | `YYYY-MM-DD`/`YYYY/MM/DD`/8 位紧凑日期，可选 `T` 或空格加 `HH:MM[:SS]`；校验闰年与范围 | `cad-app/src/app_reports_ext/status_extended.rs::parse_julian_date`（会话 `JULIAN_SELECTOR`） |
| `MINSERT` | `<block> <rows> <cols> <row_spacing> <col_spacing> <x> <y>`，行列正 `u32`（纯数字），间距/点为普通十进制 | `session/commands/shape_block.rs::parse_minsert_argument`；测试 `shape_block_arguments.rs` |
| `SHAPE` | `<name-or-code> <x> <y> [size] [rotation]`；纯数字首 token 为正 `u32` 代码，`size` 为正、`rotation` 可为负 | `session/commands/shape_block.rs::parse_shape_argument` |
| `MLEADER` | 可选选项前缀 `STYLE <name>`、`DOGLEG <positive>`、`DOGLEGANGLE <signed>`、`ATTACH <code> <code>`、`TEXTANGLE|ANGLE PARALLEL|HORIZONTAL|OPTIMIZED`、`CONTENT MTEXT|TOLERANCE|BLOCK <name>`（各一次、任意顺序），再四个十进制坐标与可选文本尾 | `session/commands/mleader.rs::parse_mleader_argument`；测试 `mleader_arguments*` |
| `OVERKILL` | `TOLERANCE <non-negative>`、`IGNORE <COLOR|LAYER|LINETYPE|LTSCALE|LINEWEIGHT|TRANSPARENCY>...`、`OPTIMIZE|NOOPTIMIZE|BREAK|NOBREAK|COLLINEAR|NOCOLLINEAR|ENDTOEND|NOENDTOEND` 组合；`THICKNESS`/`PLOTSTYLE`/`MATERIAL` 拒绝 | `session/commands/payload_options.rs::parse_overkill_argument`；测试 `payload_options.rs` |
| `WIPEOUT` | `FRAMES|FRAME ON|OFF|DISPLAY` 或 `POLYLINE [ERASE YES|NO]` | `session/commands/payload_options.rs::parse_wipeout_argument` |
| `TEXTMASK` | `OFFSET <non-negative>` 或 `MASK WIPEOUT|3DFACE|SOLID` | `session/commands/payload_options.rs::parse_textmask_argument` |
| `TXT2MTXT` | `COMBINE|SEPARATE|WRAP`、`ORDER TOPDOWN|SELECT`、`UNIFORM <decimal>` | `session/commands/payload_options.rs::parse_txt2mtext_argument` |
| `WALK` | 单个有限 `f64`（含指数/前导 `.`） | `session/commands/walk_grammar.rs::parse_walk_argument` |
| `LOOKAROUND` | 两个有限 `f64` | `session/commands/walk_grammar.rs::parse_lookaround_argument` |
| `TEXT3D` | 五个有限 `f64` + 一个 font token（`-` 表示默认）+ 非空文本尾（保留内部空白） | `session/commands/text3d_grammar.rs::parse_text3d_argument` |
| `REFSET` / `REFCLOSE` | `ADD|REMOVE` / `SAVE|DISCARD`（大小写不敏感，整段 trim 后比较） | `session/refedit_arguments.rs::parse_refset_option`/`parse_refclose_option`；测试 `refedit_arguments.rs` |

## 4. `ARGUMENT_COMMANDS` 与 HOST_NAMES 同步

- `ARGUMENT_COMMANDS` 键数：**280 → 324**（+44）。
- 精确键列表测试同步：`zoom-argument.test.ts`、`point-display-sysvar.test.ts`、
  `zoom-window-previous.test.ts` 的 `Object.keys(ARGUMENT_COMMANDS)` 数组均在 `VPOINT` 后插入上述
  44 个键（按新表顺序）；`design-table-import-command.test.ts` 计数 280 → 324；末键仍为
  `WELDSYMBOL`。
- `HOST_NAMES`：原缺 `CVPORT`、`FLIP`、`FSMODE`、`REFCLOSE`、`REFSET`、`SHAPE` 六个，已在
  `helpers-host-names-b.ts` 补齐；其余 38 个已在镜像中。`commands.test.ts` 的
  `ROUTER_REFUSED_AFFORDANCES` 保持空，无需改动。
- 域归属：44 个中 `FLIP`、`LOOKAROUND`、`PROTRACTOR`、`TEXT3D`、`WALK` 是 concept 域基名归属
  （`WALK` 同时属 BIM），其余为 shared 基座；新测试按该归属在 mechanical/cad2d 或 concept 域断言。

## 5. 主控验证命令

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                    # 期望 11079
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 6. 风险点 / 未验证边界

- 本 lane 未运行任何构建/测试，所有 TS 编译、谓词矩阵、端到端准入与门禁结果 **NOT VERIFIED**，
  由主控执行 §5 命令确认。
- Rust 解析器把若干“具名拒绝”放在语法解析器内部（`ARRAY` 的 count/spacing/angle/cap、
  `HATCH` 未知 pattern、`JULIAN` 非法日期、`CVPORT 0`、`QDIM` 非法选项等）。本轮按“镜像解析器”
  要求在前端同样拒绝这些行，因此命令行不再到达 host 的具名错误，而以共享
  `command.unsupported` 结束；这是按子任务“不要放宽为 host 必拒”的选择，若产品要求保留具名句子，
  需要把对应子集放宽回 shape-only。
- 文件范围未包含 `command-text.ts`，因此 `ACADINFO <path.json>`、`HATCH PATTERNFILE`、
  `MLEADER`/`TEXT3D` 文本尾、`SHAPE` 名称、`MINSERT` block 名称等尚未加入
  `CASE_PRESERVING_ARGUMENTS`：键入仍按全行 upper-case 正常形式送往 host（路径/名称大小写可能改变）。
  若需保持用户拼写，需后续单独接入大小写保留表。
- 新谓词只覆盖本地语法准入；host 仍负责全部语义拒绝、选择集、文档状态与事务写入。`HOST_NAMES`
  是测试镜像而非 host 广告证明。
- 未运行截图/视觉验证；本 lane 无 UI 布局或渲染改动。
