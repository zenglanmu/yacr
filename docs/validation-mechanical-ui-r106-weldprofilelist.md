# 第 106 轮机械设计域：焊件型材库列表（真实 `cad_status.weldProfiles` 读取 + 面板列出/选中预填）

分支：`solidworks/r106-weldprofilelist`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r106-weldprofilelist`，基于 main
`c5f83053d`，含第 105 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图/门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一运行。仅对编辑过的 Rust 文件执行过
`rustfmt --edition 2021`（不是一个门禁校验）；另用 Python 对两个 i18n JSON 做了
`json.load` 解析、键集对比与「面板键 ↔ 源码引用」集合核对（不是
`scripts/check-i18n.py`）。

## 范围与证据边界

- 只新增一条 **additive 状态读取**：`CadStatus.weld_profiles`
  （wire `weldProfiles`）把 session 既有的 `weld_profiles: Vec<cad_app::WeldProfile>`
  投影给前端。**不新增命令 / IPC / 存储键 / 持久化表 / schema / `.ymodel` minor**；
  `WELDPROFILE ADD|RENAME|DELETE` 仍是唯一写入通道。
- 面板的型材列表只是 `cad_status.weldProfiles[]` 的只读快照：不列文件系统型材库、
  不扫描标准件目录、不做几何重建/预览，也不在成功后本地改列表（等下一次 status 刷新）。
- 列表行选中仅把型材名预填到既有“当前名称/新名称/删除名称”输入框，**不派发命令**；
  重命名/删除仍由下方既有按钮经既有 builder 与唯一 `invoke('cad_command')` 漏斗发出，
  宿主拒绝原文在 `role="alert"` 显示。
- 无新增 ribbon 行 / 托盘行 / Help Center 条目 / 命令计数 / 前端准入表；help center
  与命令计数类测试预期不变。

## Rust：状态字段形状与空值语义

- `crates/cad-ui-core/src/session/status/weld_profile_status.rs`（新）：
  `CadWeldProfileStatus { name: String, kind: String, width: f64, height: f64,
  wall: Option<f64> }`（`#[serde(rename_all = "camelCase")]`，仅 `Serialize`）。
  - `kind` 由 `WeldProfile.wall` 决定：`wall.is_some()` → `"tube"`，否则 `"rect"`
    （`CadWeldProfileStatus::from_profile`，不猜）。
  - tube 行由 `WeldProfile::tube` 产生，因此 `width == height == size`
    （`ADD TUBE` 负载与 `.ymodel` 载入的 `WeldProfile::from_json` 均保证方管）。
  - `wall` 序列化为可选：`skip_serializing_if = "Option::is_none"`，实心矩形行
    **省略 `wall` 键**；tube 行写数值。
  - `kind` 的 wire 取值是闭集 `"rect" | "tube"`。
- `CadStatus`（`crates/cad-ui-core/src/session/status/cad_status.rs`）新增
  `#[serde(skip_serializing_if = "Vec::is_empty")] pub weld_profiles:
  Vec<CadWeldProfileStatus>`，序列化为 `weldProfiles`。
  - **空值语义**：空目录（无文档、或文档没有定义任何型材）**省略整个 `weldProfiles`
    键**（与 `ucsNamed`/`systemVariables` 等 additive Vec 一致，而不是
    `revisions`/`blocks` 的恒在空数组）。没有文档的 JSON 与旧宿主 wire 逐字节一致；
    旧宿主省略该键时前端按 `[]` 处理。
  - 为保持该文件 ≤1000 行，同步压缩了 `grip_suppression` 字段注释（未改语义），文件
    现为 999 行。
  - 该字段是 `CadStatus` 的一部分，随既有 `WireStatus` flatten 序列化；未改
    `WireStatus`/`hostProfile`。
- `CadSession::snapshot`（`crates/cad-ui-core/src/session/snapshot.rs`）在组装完
  status 后投影：`has_document` 为真时按 `controller.session.weld_profiles` 的插入
  顺序逐项 `CadWeldProfileStatus::from_profile` 收集；无文档时为空 `Vec`（即使
  session 里残留目录也不上报）。不改数据库、历史或偏好。
- 其它 `CadStatus` 字面量构造点同步补字段（均为空 `Vec`）：
  `status/assemble_status.rs`、`status_unsupported.rs`、`shell/tests.rs` 的
  `sample_status`。已 grep `CadStatus\s*{` 确认没有遗漏的字面量构造点。

### Rust 测试

`crates/cad-ui-core/src/session/tests/tests_weld_profiles.rs`（新，已在
`session/tests/mod.rs` 注册 `mod tests_weld_profiles;`）：

- `weld_profiles_project_the_added_rect_and_tube_rows_on_the_camel_case_wire`
  - 新会话快照 `weld_profiles` 为空，wire 无 `weldProfiles` 键；
  - `WELDPROFILE ADD R40x60 RECT 40 60` 与 `WELDPROFILE ADD T40x4 TUBE 40 4`
    之后快照按插入顺序返回两行（rect: 40×60, wall None；tube: 40×40, wall Some(4)），
    JSON 为 camelCase、`kind` 小写、rect 无 `wall` 键。
- `weld_profiles_follow_rename_and_delete`
  - `RENAME R40x60 C40x60` 改名保留尺寸；`DELETE C40x60` 移除该项；
    `DELETE T40x4` 后回到空目录且 wire 再次省略键。
- `weld_profiles_are_omitted_without_a_document`
  - `StartDocument::Empty` 会话即使直接往 `session.weld_profiles` 塞入一行，
    快照仍为空且 wire 无键（`has_document` 门）。

## 前端：类型、校验与读取

- `apps/desktop-ui/src/cad/cad-status-types.ts`：新增
  `CadWeldProfileStatus` 接口（`kind: 'rect' | 'tube'`、`wall?: number | null`）。
  `cad-status.ts` 既有 `export * from './cad-status-types.ts'` 自动导出该类型。
- `apps/desktop-ui/src/cad/cad-status-shape.ts`：
  - `CadStatus.weldProfiles?: readonly CadWeldProfileStatus[]`（缺席 = `[]` 语义）；
  - 宽松读取 helper `weldProfilesOf(status)`：`status?.weldProfiles ?? []`；
    接受 `Partial<CadStatus> | null | undefined`（`shell.status` 的 `ShellRecord`
    可传入）。
- `apps/desktop-ui/src/cad/cad-status-parse-weld-profile.ts`（新）：
  `isWeldProfile` / `isWeldProfiles`；`parseCadStatus` 在既有校验器链中于
  `blocks` 之后、`blockAttributes` 之前调用：键缺席
  （缺省/旧宿主）通过；出现时严格校验，坏条目抛 `CAD_STATUS_INVALID`。
  校验规则：`name` 非空字符串；`kind` ∈ `rect|tube`；`width`/`height` 有限正数；
  `wall` 出现时（非 `undefined`/`null`）有限正数；`tube` 必须有正 `wall` 且
  `width === height`；`rect` 允许 `wall` 省略/`null`。
- `apps/desktop-ui/src/domains/mechanical/weldment.ts`：新增只读
  `weldProfileSummary(profile, t)`（无新命令）：
  - `rect` → `weldment.panel.profile.summary.rect`（`{kind} {width}×{height}`）；
  - `tube` 带数值 `wall` → `summary.tube`（`{kind} {size}×{size}×{wall}`，用
    `width` 作为方管边长）；
  - `tube` 缺 `wall`（只可能来自手写 fixture，`parseCadStatus` 不接受）→ 退回
    `summary.rect` 的 `{kind} {size}×{size}`，**不伪造壁厚**。
  - `kind` 文案复用既有 `weldment.panel.profile.kind.rect` / `.kind.tube` 键。
- 解析/校验测试与 summary 测试加入
  `apps/desktop-ui/test/mechanical-weldment-panel.test.ts`：
  - 旧宿主无键 → 原对象返回、`weldProfilesOf` 得 `[]`；`null`/`undefined` 得 `[]`；
  - 合法 rect/tube 行 → 通过且 helper 返回原行；
  - 坏条目（缺字段、空 name、未知 kind、非正/非有限/字符串尺寸、tube 缺 wall、
    tube 非方形、tube wall=0、rect 负 wall）与整体非数组 → `CAD_STATUS_INVALID`；
  - summary 在 en/zh-CN 两套目录下分别为
    `Rectangle (RECT) 40×60` / `Square tube (TUBE) 40×40×3` /
    `矩形（RECT） 40×60` / `方管（TUBE） 40×40×3`。

## 前端：面板行为（`WeldmentPanel.tsx`）

- 组件内 `const profiles = weldProfilesOf(shell.status);`：直接读取响应式
  `useShell().status`，每次 shell status 刷新带来的重渲染即更新列表，**没有本地列表
  state**、没有 `setProfiles`，也不在命令成功后改动列表。
- 型材库分区在 `weldment.panel.profile.hint` 之后：
  - `hasDocument` 为假（无文档）：不渲染列表（也不渲染空态文案）；六个 `fieldset`
    仍按 `locked = !hasDocument || busy` 禁用，顶部仍显示 `no_document` 状态句。
  - 有文档且列表为空：显示 `weldment.panel.profile.empty`
    （en: `No profiles are defined yet.` / zh-CN: `还没有定义型材。`），下方添加型材
    表单仍可用。
  - 有型材：`<div class="weldment-panel__group">` 内
    `<p>` 列表标题（`weldment.panel.profile.list_label`）+
    `<ul class="weldment-panel__profile-list">`，每行
    `<li class="weldment-panel__profile-row" key={profile.name}>`：
    - 名称 `<span title={profile.name}>`（完整名在 title）；
    - 摘要 `<span title={summary}>`（`weldProfileSummary(profile, t)`，完整摘要
      在 title）；
    - 行内按钮（`weldment.panel.profile.select`）`onClick={() =>
      selectProfile(profile.name)}`。
    - 列表下方 `weldment.panel.profile.select_hint` 说明选中只预填名称。
  - `selectProfile(name)` 只执行 `setRenameFrom(name); setDeleteName(name);
    setError('')`，不发命令、不调 `invoke`。
- 添加/重命名/删除命令路径逐字未变：既有 `weldProfileAddCommand` /
  `weldProfileRenameCommand` / `weldProfileDeleteCommand` 经本地校验与
  `run(...)` 单一 `invoke('cad_command', { command })`；非 `accepted === true`
  时用宿主原文 `throw new Error(refusalText(answer, command))`，错误在
  `role="alert"`；`busy` 期间全部 `fieldset` 禁用。
- 面板 header 注释与 i18n hint 更新为“列出本文档已定义的型材；选择型材可重命名/
  删除（预填），或用下方表单添加新型材”。
- CSS（`mechanical-weldment-panel.css`）新增
  `.weldment-panel__profile-list` / `__profile-row` / `__profile-name` /
  `__profile-summary` 四条规则，全部以
  `:root[data-domain="mechanical"]` 作用域开头（测试逐选择器断言）。
- 面板源码测试同步：`weldProfilesOf(shell.status)` 只出现一次、`<ul>`/`profiles.map`
  存在、空态与列表标题/按钮/提示键被 `t(...)` 引用、行按钮调用
  `selectProfile(profile.name)`、`selectProfile` 到 `run` 之间无 `invoke(`、
  列表在添加表单之前、`setProfiles`/`setResult` 不存在、无 storage/`@tauri-apps`、
  无 `<style`、仍只有 1 处 `invoke(`、6 处 `disabled={locked}`、`role="alert"` 保留。

## i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，成对新增/更新）

- 新增键（两目录同键集，placeholder 集相同）：
  - `weldment.panel.profile.list_label`（en `Defined profiles` / zh `已定义的型材`）
  - `weldment.panel.profile.empty`（en `No profiles are defined yet.` / zh `还没有定义型材。`）
  - `weldment.panel.profile.select`（en `Select` / zh `选择`）
  - `weldment.panel.profile.select_hint`
  - `weldment.panel.profile.summary.rect`（`{kind} {width}×{height}`，两文一致）
  - `weldment.panel.profile.summary.tube`（`{kind} {size}×{size}×{wall}`，两文一致）
- 更新 `weldment.panel.profile.hint`：删除“没有读取通道 / does not list existing
  profiles / no read channel”旧文案，改为从文档状态列出已定义型材并说明选择预填。
- 复用既有 `weldment.panel.profile.kind.rect` / `.kind.tube`；未新增其它面板键。
- 离线核对：两 JSON 可解析、键集一致（各 10918 键）、面板键（55 个）与
  `WeldmentPanel.tsx`/`weldment.ts`/`tray.ts`/`ribbon.ts` 中的字面引用集合完全相等。

## 边界（明确未做 / 未验证）

- 列表只含 `cad_status.weldProfiles[]`（来自 `SessionState.weld_profiles`，即文档
  型材目录）；**不列文件系统或资源目录里的标准型材库**，不做型材库浏览/导入。
- 行内操作只有“选择”（预填名称）；没有行内直接重命名/删除按钮、没有二次确认框。
- 无预览、无模型几何生成、无成功提示条（成功后等 status 刷新，列表随快照变化）；
  `selectProfile` 不清空添加表单。
- 未验证真实 WebView/DOM 交互、焦点、键盘可达性与截图；面板断言为源码文本断言，
  summary 为纯函数断言，parser 为 Node 纯函数断言。
- 状态刷新时机依赖既有 `cad_status` 轮询/事件节奏：若宿主在 `WELDPROFILE` 命令后
  不立即推送新快照，列表会在下一次状态刷新后更新（本 lane 不新增刷新通道）。
- 真实跨宿主（Windows/macOS/Android/Web wasm）的 `CadStatus` 序列化/反序列化只按
  共享类型推理，**运行时 NOT VERIFIED**。

## 改动文件

Rust：

- `crates/cad-ui-core/src/session/status/weld_profile_status.rs`（新）—
  `CadWeldProfileStatus` 与 `from_profile`。
- `crates/cad-ui-core/src/session/status.rs` — 注册模块并导出类型。
- `crates/cad-ui-core/src/session/status/cad_status.rs` — `CadStatus.weld_profiles`
  （跳过空 Vec）；压缩 `grip_suppression` 注释以保持 ≤1000 行（999 行）。
- `crates/cad-ui-core/src/session/status/assemble_status.rs` — 字面量补空字段。
- `crates/cad-ui-core/src/session/status_unsupported.rs` — 字面量补空字段。
- `crates/cad-ui-core/src/shell/tests.rs` — `sample_status` 字面量补空字段。
- `crates/cad-ui-core/src/session/mod.rs` — 重导出 `CadWeldProfileStatus`。
- `crates/cad-ui-core/src/session/snapshot.rs` — 从
  `controller.session.weld_profiles` 投影（仅 `has_document`）。
- `crates/cad-ui-core/src/session/tests/tests_weld_profiles.rs`（新）— 上述 3 个测试。
- `crates/cad-ui-core/src/session/tests/mod.rs` — 注册 `mod tests_weld_profiles;`。

前端：

- `apps/desktop-ui/src/cad/cad-status-types.ts` — `CadWeldProfileStatus` 接口。
- `apps/desktop-ui/src/cad/cad-status-shape.ts` — `CadStatus.weldProfiles?` 与
  `weldProfilesOf`。
- `apps/desktop-ui/src/cad/cad-status-parse-weld-profile.ts`（新）—
  `isWeldProfile` / `isWeldProfiles`。
- `apps/desktop-ui/src/cad/cad-status-parse.ts` — 导入并校验 `weldProfiles` 块。
- `apps/desktop-ui/src/domains/mechanical/weldment.ts` — `weldProfileSummary`。
- `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx` — 列表、空态、选中预填、
  header 注释。
- `apps/desktop-ui/src/domains/mechanical/mechanical-weldment-panel.css` — 列表样式。
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts` — parser/summary/
  列表/选中/i18n 断言更新。

i18n：

- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json` — 上述 6 个
  新键 + 更新 `weldment.panel.profile.hint`。

文档：

- `docs/validation-mechanical-ui-r106-weldprofilelist.md`（本文件）。

未修改依赖、Cargo patch、命令 ID/目录、ribbon/tray/help center 条目、fixtures、schema。
`cad-status-shape.ts` 现 998 行（余量 2 行）、`cad_status.rs` 999 行、
`mechanical-weldment-panel.test.ts` 约 546 行，均在 1000 行上限内。

## 主控验证命令（全部 NOT RUN）

```bash
set -o pipefail
cd /home/zenglanmu/sources/rust/yacr-worktrees/r106-weldprofilelist
cargo test -p cad-ui-core weld_profiles --locked
cargo test -p cad-ui-core shell::tests --locked
cargo check -p cad-ui-core -p cad-desktop-shell --all-targets --locked
cargo check -p app-linux --all-targets --locked
cargo check -p app-web --all-targets --locked
cargo clippy -p cad-ui-core -p cad-desktop-shell --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
(cd apps/desktop-ui && node --test \
  test/mechanical-weldment-panel.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npm test && npm run build)
```

## 风险点

1. **未编译/未测试**：Rust 与 TS 改动均未在本 lane 编译或运行。重点风险：
   `session.command("WELDPROFILE ...")` 在 `cad-ui-core` 空白会话测试中是否被宿主
   接收（语法层/工作模式门；若因工作模式或领域门拒绝，则测试预期需按真实门调整）、
   `controller.session.weld_profiles` 字段可见性、`CadWeldProfileStatus` 的
   `session/mod.rs` 重导出路径；前端 `cad-status-shape.ts` 的 `ShellRecord` →
   `Partial<CadStatus>` 传参（与既有 `blocksOf(shell.status)` 同型）与 TS 对
   `unknown` 的 `!==` 比较（`row.width !== row.height`）在项目 tsc 配置下是否通过。
2. **空目录省略 wire 键**：选择了 `skip_serializing_if = "Vec::is_empty"`；若主控
   期望空数组恒在（`revisions`/`blocks` 风格），需要把字段改为恒在并更新 Rust 测试
   对 `wire.get("weldProfiles").is_none()` 的断言；前端 `weldProfilesOf` 对两者都兼容。
3. **行数余量小**：`cad-status-shape.ts` 998 行（仅剩 2 行）、`cad_status.rs` 999 行
   （仅剩 1 行）；后续任何加行前都需先搬移注释/helper。
4. **刷新时机**：列表不做乐观更新；依赖宿主在 `WELDPROFILE` 命令后通过既有
   status 轮询/事件推出新快照。若某载体不推送快照，面板需等下一次可观察刷新。
5. **默认值/坏数据**：parser 严格要求 tube 方形且带 wall；`.ymodel` 载入的
   `WeldProfile::from_json` 已强制该不变式，但若外部手工构造 `WeldProfile::tube`
   以外的非方形 tube 绕过校验进入 session，`parseCadStatus` 会拒绝整个状态载荷
   （与 `CAD_STATUS_INVALID` 其它字段一致）。
6. **无 UI 运行证据**：列表/空态/选中预填仅有源码与纯函数测试；真实 WebView 点击、
   disabled fieldset 行为、i18n 文案渲染均 NOT VERIFIED。
7. **帮助中心/命令计数**：未新增 ribbon/tray/help 条目与命令；如主控 gate 发现任何
   因文案/hint 变化产生的精确计数断言（本 lane grep 未发现其它测试引用
   `weldment.panel.*` 或型材库列表源码），需要按新事实同步。
