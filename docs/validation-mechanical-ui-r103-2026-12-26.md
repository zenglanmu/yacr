# 机械设计域 UI / 能力复刻第 103 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **修订表 `DATE` / `APPROVED` 列**（`REVISION ADD <description> [DATE <date>] [APPROVED <name>]`；
   `.ymodel` minor **84**；Drawing Tables 面板日期/批准人输入）（`a9cdcb265`）。
2. **`HOLE POINT` 草图点孔心**（`HOLE POINT <diameter> <depth|THROUGH> [CBORE…|CSINK…]`，选中
   一个精确体 + 一条模型空间草图点；Hole 面板“使用选中的草图点”复选项）（`7e032896f`）。
3. **Customize 加命令到内置页签**（`additions`，页签末尾“自定义命令”panel；移除/去重/上限）
   （`c46322b9e`）。
4. **焊件托盘面板**（结构构件/端盖/角撑板/焊缝/端部修剪/型材库 6 分区，暴露既有真实焊件命令）
   （`fa8823d1f`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a9cdcb265` | **修订表 DATE/APPROVED**（lane `revisioncols`）：`app_drawing_revisions.rs`：`RevisionRow` 加 `date`/`approved`（默认空；ADD 校验单 token 非空、无空白/控制字符、≤32 UTF-8 字节，稳定码 `drawing.revision_date`/`drawing.revision_approved`；`to_json` 仅非空写可选键，`from_json` 校验并返回 `drawing.revision_row` 错误）；`RevisionInput` 加 `date`/`approved`。语法 `REVISION ADD <description> [DATE <date>] [APPROVED <name>]`（从末尾成对剥离，各一次、顺序任意、单 token；`MOVE DATE` 等保留为描述；空描述拒绝；控制字符 `drawing.revision_date`/`drawing.revision_approved`）。minor **84**：`has_revision_details()`（任一行 date/approved 非空）、`FORMAT_MINOR_REVISION_DETAILS = 84`、`document_minor` 最前判定、`<84` 读 gate、`FORMAT_MINOR` 83→84、链断言/归档固定值、新 `crates/cad-store-zip/tests/revision_details_minor.rs`（5）。纸面修订表：任一行带 date/approved → 4 列 `REV`/`DESCRIPTION`/`DATE`/`APPROVED`（宽 20/120/24/24，空单元格空 TEXT），否则保持 2 列；重跑/撤销不变。状态 `CadRevisionStatus` 加 `date`/`approved`（TS `CadRevisionStatus` 可选字段 + 校验）。前端 `revisions.ts` `revisionAddCommand(desc, date, approved)`/`isRevisionDetailValid`（UTF-8 ≤32、无空白/控制字符）/`revisionAddError`；`DrawingTablesPanel.tsx` 两个新输入（默认空、本地校验不派发、行内显示 date/approved、成功清空）；`argument-extras-grammar.ts` `isRevisionArgument` + `ARGUMENT_COMMANDS.REVISION.parse`；i18n 6 对键 + hint；测试 `drawing_revisions.rs` 9 项、`revision_arguments.rs`、`revision_details_minor.rs`、`drawing-revisions.test.ts`。 |
| `7e032896f` + `95230a005` | **HOLE POINT**（lane `holepoint`）：语法 `HOLE POINT <diameter> <depth|THROUGH> [CBORE d depth | CSINK d angle]`（3/6 token，POINT 大小写不敏感；旧形式消息逐字保留；点形式缺参/多参/非数字 → `hole.invalid_payload` 消息含 POINT；非正数值沿用 `hole.diameter`/`hole.depth`）；`HoleInput` 加 `center_from_point: bool`（点形式 x/y=0.0 占位）。宿主 `app_hole.rs`：点形式要求恰好两个 ref 且均为当前文档、无 instance 路径、无子元素、`SpaceId::Model`，一个 `SemanticGeometry::Point` 一个精确 `Body3d`（顺序无关），否则 `hole.point_selection`（零 kernel/零写入）；点坐标覆盖占位 x/y，点 z 忽略；之后复用原校验（含 `hole.outside_body`）/切割/事务/一步撤销。前端 `holeCommand(..., useSelectedPoint=false)`（点形式忽略 x/y，旧调用兼容）、`ARGUMENT_COMMANDS.HOLE.parse` 同步点形式；`HolePanel.tsx` 加“使用选中的草图点”复选框（勾选后 X/Y 禁用、显示 `hole.point_hint`）；i18n 2 对键 + hint/invalid 更新；测试 `hole.rs`（暴露 fake/工具，1000 行）、新 `crates/cad-app/src/tests/drawing/hole_point.rs`（等价切割、CBORE/CSINK 组合、点越界、12 种非法选择、Viewer 拒绝）、`hole_arguments.rs`、`mechanical-hole.test.ts`。`95230a005` 主控修复：测试 move 错误（`refusal_text(error.clone())` → 绑定 `text`）；“纸张空间点”案例改用带真实 layout 的本地 fixture（共享 fixture 无 layout 表导致数据库校验失败），单独断言 `hole.point_selection` 且无修订/撤销。 |
| `c46322b9e` + `f4376ace1` | **加命令到内置页签**（lane `builtintabs`，仅前端）：`custom-tabs.ts` `CustomTabsState.additions`（内置页签 id → 命令 token 列表）；`addCommandToBuiltInTab`（非 custom id/非空、重复→null、每页签 16 条上限、不可变）、`removeCommandFromBuiltInTab`、`builtInAdditionsFor/Total`、`withBuiltInAdditions(tabs, additions, catalog)`（生成 `<tabId>.custom_additions` 额外 panel，labelKey `ribbon.customize_builtin_panel`，large 按钮，未知 token 过滤、静态已存在命令跳过，tab id/其余字段不变）；`custom-tabs-store.ts` v1 payload 加 additive 字段 `additions`（缺失 → {}；错类型整包回默认；reset 清空 tabs+additions；单 key 不变）；`DomainRibbonBand.tsx` 在 `customTabStrip` 分支先 `withBuiltInAdditions` 再自定义页签；`CommandManagerCustomizeDialog.tsx`：目标下拉 optgroup 内置+自定义（默认第一个自定义，否则第一个内置）；添加/拖放按 target 分派；内置目标显示已追加命令列表 + 移除按钮；重复/已存在/超限禁用 Add 并提示；i18n 7 新键 + 4 条旧文案更新；测试 `builtin-tab-additions.test.ts` + 既有测试同步。`f4376ace1` 主控修复：把 band 的 `ribbon-tab-reset` 菜单项保持单行（4 个源断言测试按“六个字面 section”计数的正则依赖单行格式；新表达式 `... || builtInAdditionsTotal(customTabs) > 0` 保留）。 |
| `fa8823d1f` | **焊件托盘面板**（lane `weldmentpanel`，仅前端）：`weldment.ts` 扩 helper（`weldProfileAddCommand(name, kind, first, second)` RECT/TUBE 规范化、`weldmentPanelInvalidKey` 等；`endTrimCommand` 语法层仅有限正数，范围 1..=60 留宿主原文拒绝）；新 `WeldmentPanel.tsx` + `mechanical-weldment-panel.css`：6 分区（结构构件/端盖/角撑板/焊缝/端部修剪/型材库），数值默认空不伪造、唯一 `invoke('cad_command', { command })`、宿主拒绝原文 `role=alert`、无文档 `role=status` + disabled fieldset、无伪造结果/型材列表；接线 `SHELL_ACTIONS.weldmentPanel`/`PANEL_ACTIONS` `focusTrayPanel('assembly.weldment')`/tray 末尾 `assembly.weldment`/slots/tray-body/registry kind `weldmentPanel`/Features 的 Detail Features 面板新增 `mechanical.weldment` 行（icon hatch，无 hintKey）；i18n 50 对键；帮助中心计数 159→160、候选 125→126、隐藏 116→117（explicit 34/backed 9/visible 43 不变）；测试 `mechanical-weldment-panel.test.ts` + `mechanical-domain.test.ts`（ENDTRIM 断言/tray fixture）/`mechanical-insert-component.test.ts`（insert 倒数第二）同步。 |
| `c34b184ba` | 主控修复：`hole_grammar.rs` 抽出 `HoleValues` 类型别名（clippy `type_complexity`）；`revision_details_minor.rs` 去掉多余 `mut`/`let` 返回（clippy `unused_mut`/`let_and_return`）；`drawing_revisions.rs` 测试 `.cloned()` on `Option<&[_]>` 编译错误；修订测试数据统一为**单 token** 批准人（`A.Reviewer`/`B.Approver`；宿主校验已明确单 token 无空白——lint 测试里 `A. Reviewer` 与语法不符）；`mechanical-insert-component.test.ts` 的 registry kinds 顺序断言加入 `'weldmentPanel'`；`cargo fmt`（hole_point/其它）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r103-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r103-revisioncols.md`、
`docs/validation-mechanical-ui-r103-holepoint.md`、
`docs/validation-mechanical-ui-r103-builtintabs.md`、
`docs/validation-mechanical-ui-r103-weldmentpanel.md`。

## 2. 本轮用户可见变化

- 修订区新增“修订日期（可选）”“批准人（可选）”输入（单 token、≤32 字节）；修订行显示日期/
  批准人；`REVISION ADD ... DATE <date> APPROVED <name>`；任一行带日期/批准人时修订表写出
  4 列（REV/DESCRIPTION/DATE/APPROVED）；`.ymodel` minor 84。
- Hole 面板新增“使用选中的草图点”复选框（勾选后 X/Y 禁用）：选中一个体 + 一条模型草图点后
  可用 `HOLE POINT ...` 把孔心取为该点。
- Customize → 命令：目标页签下拉现在包含内置页签（特征/草图/…）；可“添加到页签”或拖放；
  追加命令以“自定义命令”panel 出现在该页签末尾；对话框可移除已追加命令；重置清空。
- 焊件面板（Features 的 Detail Features 面板“焊件”行）：结构构件/端盖/角撑板/焊缝/端部修剪/
  型材库（添加/重命名/删除）输入与按钮，发送既有真实焊件命令。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4685 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1456 passed / 0 failed / 1 ignored
cargo test -p cad-app --test drawing_revisions --locked           PASS 9 passed
cargo test -p cad-ui-core revision --locked                       PASS 18 passed（含 revision_arguments）
cargo test -p cad-store-zip --test revision_details_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test drawing_revisions_minor --locked PASS 4 passed
cargo test -p cad-store-zip --test mate_symmetric_minor --locked  PASS 4 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-app --lib hole --locked                         PASS 72 passed
cargo test -p cad-ui-core hole_arguments --locked                 PASS 7 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6378 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10891 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7107 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r103-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r103-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r103-revision-details.png/.log`（probe `probe-r103-revs.js`，`drawing-mechanical.ymodel`） | 点 Sheet1 → 打开图纸表格面板 → 添加 `Initial release`/`2026-12-26`/`QA` 与 `Tightened tolerance`/空/`Lead` → 写入修订表 | `inputs={desc:true,date:true,approved:true}`；行 `A|Initial release|2026-12-26|QA`、`B|Tightened tolerance|Lead`；`cad_status.revisions=["A:Initial release:2026-12-26:QA","B:Tightened tolerance::Lead"]`；写表实体 26→46、`error=null`。 |
| `r103-hole-point.png/.log`（probe `probe-r103-holepoint.js`，`/tmp/sw26-r94-a.ymodel`） | 点“孔” → 读“使用选中的草图点”复选框 → 勾选 → 读 X/Y 禁用与提示 | `holeButton=true`、`usePointLabel=true`、`checkbox=true`、勾选后 `xyDisabled=[true,true]`；`pointHint` 含“点形式需要恰好选中一个精确实体与一条模型空间草图点…”。 |
| `r103-builtin-tab.png/.log`（probe `probe-r103-builtintabs.js`，`/tmp/sw26-r94-a.ymodel`） | 页签右键 → 自定义 → 命令页 → 目标选“草图” → 添加“圆角边”（草图中没有的命令）→ 关闭 → 点“草图” | `options=["特征","草图","评估","视图","选项"]`、`sketchOption=true`、`chosen="圆角边"`、`addDisabled=false`、`addedRows=["圆角边移除"]`；切回草图页 `panelTitles=["绘制","修改","关系","自定义命令"]`（人工看图：草图页签末尾多出“自定义命令”panel，含“圆角边”大按钮）。 |
| `r103-weldment-panel.png/.log`（probe `probe-r103-weldment.js`，`/tmp/sw26-r94-a.ymodel`） | 点“焊件”行 → 读面板 | `ribbonButton=true`、`panel=true`、`sections=["结构构件","端盖","角撑板","焊缝","端部修剪","型材库"]`、`buttons=["结构构件","端盖","角撑板","焊缝","端部修剪","添加型材","重命名型材","删除型材"]`、`inputs=13`、`selects=1`、`firstDisabled=false`。 |

未能验证：
- 修订表 4 列在纸张上的具体排版/列宽（探针验证命令/实体数/行数据；Rust 测试断言表头与单元格
  文本/空单元格）。
- `HOLE POINT` 的真实 GUI 选择（体+草图点）与切割（Rust 测试用 fake modeler 覆盖等价调用序列、
  CBORE/CSINK 组合、12 种非法选择；探针只验证面板复选框/禁用/提示）。
- 焊件面板按钮的真实派发（未选构件时按钮可用与否/宿主拒绝原文；Rust/前端测试覆盖 helper 与
  源码断言）。
- 内置页签追加命令的持久化刷新回读（store 测试覆盖；探针未重启）；HTML5 拖放真实手势（探针走
  “添加到页签”按钮路径；拖放仅源码断言）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals 真实数据；Lights 仅两真实光源。
2. 配合：`CONCENTRIC` 仅圆柱面、`TANGENT` 仅圆柱–平面与圆柱–圆柱外切、`SYMMETRIC` 仅平面面。
3. 构造线不能作 LOFT/REVOLVE 轴；无草图右键“改为构造线”；SWEEP 构造线+显式轮廓+开放链同选仍
   `sweep.ambiguous`。
4. 孔：无孔面法向/螺纹/标准规格；`HOLE POINT` 只取点 XY，忽略点 z；修订表 4 列宽固定
   （长日期/批准人可能溢出单元格）；`DATE`/`APPROVED` 语法歧义（描述末尾恰为关键字+值会被剥离）。
5. 焊件面板不列出已有型材/构件、无特征历史/迭代预览；内置页签只能追加 catalog 命令（不能移动
   或删除静态行，action 行不可加）；Design Table、Markup/Layout 页签未实现；真实 GPU/OS 输入/
   像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`REVISION`/`HOLE` 沿用；
焊件面板/内置页签为前端），插件 `ai-agent` 所有权镜像无需再改（第 99/100 轮的本地子模块提交
`7972997`/`b8de27e` 仍**只在本地**，推送前需先在 `yacr-ai-agent` 远端发布）。
