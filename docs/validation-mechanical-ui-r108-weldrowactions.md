# 第 108 轮机械设计域：焊件型材行内删除（两步确认）

分支：`solidworks/r108-weldrowactions`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r108-weldrowactions`，基于 main
`fda87786c`，含第 107 轮全部工作）。本文件只记录事实与边界。

**本 lane 的编译、测试、构建、tsc、截图与门禁脚本全部 NOT RUN**：只编辑了源码、测试与
文档，所有验证由主控统一执行。只对两个 i18n JSON 做了 Python `json.load` 语法解析与键集
对比（不是 `scripts/check-i18n.py`），并用文本计数核对了源码中的关键片段出现次数（不是
Node 测试）。

## 1. 本轮改动

### 1.1 `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx`

- 新增本地状态 `const [pendingDelete, setPendingDelete] = useState<string | null>(null);`
  （默认 null，没有行预先处于确认态）。
- `selectProfile(name)` 末尾追加 `setPendingDelete(null);`：点击任一行的“选择”会同时清掉
  正在待确认的行。
- “选择”按钮之后新增行内删除控件，按当前行判定 `pendingDelete === profile.name ? (...)`：

  | 状态 | 按钮 | 点击行为 |
  |---|---|---|
  | 未确认（`pendingDelete !== profile.name`） | `delete_row`（zh“删除”/en "Delete"） | `onClick={() => setPendingDelete(profile.name)}`，**不派发命令、不 `invoke`** |
  | 已确认（`pendingDelete === profile.name`） | `delete_confirm`（zh“确认删除”/en "Confirm delete"） | 先 `setPendingDelete(null);` 再 `void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));`，经既有唯一 `run` 漏斗（单一 `invoke('cad_command', { command })`） |
  | 已确认 | `delete_cancel`（zh“取消”/en "Cancel"） | `onClick={() => setPendingDelete(null)}`，不派发 |

- 三个行内按钮的 `aria-label` 均为“本地化标签 + 空格 + `profile.name`”：
  `aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}`（confirm/cancel 同型），
  测试已钉住该选择；按钮可见文本仍是 `t(...)`（不含型材名）。
- 按钮复用既有 `assembly-mates__apply-button` class；不新增 `invoke`、storage、定时器或
  `window.confirm`。该行按钮位于既有 `disabled={locked}` 的型材 `fieldset` 内，无文档或 busy
  时与其它控件一同禁用。
- 面板头部注释同步说明两步行内删除。
- 确认后列表刷新仍依赖既有 `profiles = weldProfilesOf(shell.status)` 对 `shell.status` 的响应式
  读取（状态变化由宿主返回后刷新 `cad_status`）；本轮不引入本地型材副本、不修改
  `weldment.ts` 的命令构建逻辑（`weldProfileDeleteCommand` 保持原样，对合法名字返回
  `WELDPROFILE DELETE <name>`）。
- 失败（宿主拒绝或 `command === null` 的本地校验）走既有 `run`：`error` 进入 `role="alert"`
  的 `<p>`，拒绝原文显示（`refusalText` 逻辑未改）。

### 1.2 状态机

```
                 click Delete(row X)                  click Confirm
  (no pending) ──────────────────────▶ pending=X ─────────────────▶ (no pending) + run(WELDPROFILE DELETE X)
        ▲                                    │
        │ click Cancel                       │ click Delete(row Y)   → pending=Y
        ├────────────────────────────────────┤ click Select(any)     → pending=null（并预填 rename/delete 输入）
        └────────────────────────────────────┘ 列表刷新后 X 不存在      → 无行显示确认态（pending 值残留但不报错）
```

- 只有一行处于确认态（`pendingDelete` 是单个名称）。
- 确认点击后立即 `setPendingDelete(null)`，该行按钮回到“删除”未确认态；即使宿主拒绝，也
  不会停在确认态（错误显示在 `role="alert"`）。
- 点击另一行的“删除”把 pending 改成那一行；点击另一行的“选择”通过 `selectProfile` 清 pending。
- 删除成功后 `profiles` 由 `shell.status` 刷新，被删行消失；若 pending 指向不存在的名称，
  渲染时按当前行判定，不出错、不显示确认态，无需 effect 清理。

### 1.3 i18n（两目录成对新增 3 键；键集一致）

`crates/cad-ui-core/i18n/{zh-CN,en}.json`，紧接 `weldment.panel.profile.delete` 之后：

| 键 | en | zh-CN |
|---|---|---|
| `weldment.panel.profile.delete_row` | Delete | 删除 |
| `weldment.panel.profile.delete_confirm` | Confirm delete | 确认删除 |
| `weldment.panel.profile.delete_cancel` | Cancel | 取消 |

TS/TSX 未新增中文字符串；三个键都在 `WeldmentPanel.tsx` 中以字面量引用，纳入
`mechanical-weldment-panel.test.ts` 的“catalog `weldment.panel.*` 键 ↔ 源码引用”集合核对。
未改 Help Center 键/条目、命令表、Rust 或其它面板。

### 1.4 CSS：`mechanical-weldment-panel.css`

最小规则（机械域作用域）：

```css
:root[data-domain="mechanical"] .weldment-panel__profile-row > button {
  flex: 0 0 auto;
}
```

防止行内按钮（选择/删除/确认+取消）在窄行里被压缩；纯源码断言（作用域前缀检查）可由既有
测试覆盖，视觉布局 **NOT VERIFIED**。

### 1.5 测试更新（`apps/desktop-ui/test/mechanical-weldment-panel.test.ts`，708 行）

- 头部注释补充第 108 轮两步行内删除。
- 既有“one cad_command funnel”用例同步新事实：
  - builder 列表加入 `weldProfileDeleteCommand(profile.name)`；
  - `weldmentPanelInvalidKey(` 计数 8 → 9；
  - `weldmentPanelInvalidKey('profileName')` 计数 2 → 3（rename、表单删除、行内确认）。
- 新增用例“each profile row arms a pending delete first and dispatches only on confirm”：
  - `pendingDelete` 状态声明与 `pendingDelete === profile.name ? (` 判定；
  - 首击 `onClick={() => setPendingDelete(profile.name)}` 恰一处，所在 `<button>` 块不含
    `run(`/`invoke(`；
  - 确认按钮块含 `setPendingDelete(null);` 与
    `void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));`；
  - 取消按钮块含 `onClick={() => setPendingDelete(null)}`，不含 `run(`/`invoke(`；
  - 三个标签 `{t('...delete_row/confirm/cancel')}` 与三个 `aria-label` 模板字面量；
  - `setPendingDelete(null)` 恰 3 处；`selectProfile` 体内含 `setPendingDelete(null);`；
  - 无 `window.confirm`/`confirm(`/`setTimeout`/`setInterval`；`invoke(` 仍恰 1 处；
    `role="alert"` 保持；无 storage/`@tauri-apps`。
- 双语用例追加 3 个新键的 en/zh 精确断言。
- 行数上限用例自动覆盖新行数（WeldmentPanel.tsx 439 行、测试 708 行、CSS 95 行，均 ≤1000）。
- 其它引用 `weldment.panel.profile.*` 的测试已 grep：只有本测试文件与 `weldment.ts`（面板源码）
  引用这些键；`mechanical-insert-component.test.ts` 只断言注册表字符串，不受影响。

## 2. 本轮不改动 / 不新增

- 不改 `weldment.ts`、`tray.ts`、`ribbon.ts`、`domains/ui/*`、`chrome/panel-actions.ts`。
- 不改任何后端 Rust 文件、命令表、命令路由、Rust 测试、`docs/mechanical-command-target.md`、
  `docs/compatibility.md`、帮助中心。
- 无 schema / `.ymodel` minor / 新持久化表 / 新 IPC / storage；不新增依赖。

## 3. 证据边界（全部 NOT RUN）

- 本 lane **未运行** `cargo test`/`cargo check`/`cargo build`/`npm test`/`npm run build`/
  `npx tsc`/截图/门禁脚本，所有结论均为代码与测试源码层面的设计事实，**未验证通过**。
- i18n 两个 JSON 仅做了 Python `json.load` 语法解析与键集对比；`scripts/check-i18n.py`、
  前端 `tsc` 与 Node 测试 **NOT RUN**。
- 行内删除依赖 `shell.status` 刷新（既有 `weldProfilesOf(shell.status)` 响应式读取）；真实
  宿主拒绝对话、刷新时序与 `role="alert"` 文案显示 **NOT RUN**，仅由源码断言描述。
- 未运行真实 UI 渲染；窄行 3 按钮（确认态“选择/确认删除/取消”）的布局与像素 **NOT VERIFIED**。
- 删除命令 `WELDPROFILE DELETE <name>` 的宿主行为（校验/拒绝/持久化）为既有实现，本轮未改
  也未重新验证。

## 4. 风险 / 不确定点

- **二次派发**：确认点击同步 `setPendingDelete(null)` 后立即调用 `void run(...)`；若在同一
  帧内对旧 DOM 连点两次确认，理论上仍可能派发两次。React 事件批处理与 `setBusy(true)` 会把
  `fieldset` 置为 `disabled` 来阻止后续点击，但本 lane 未运行真实浏览器验证该竞态。
- **pending 残留**：删除成功后 `shell.status` 刷新前，若 pending 指向被删行，该行已不在
  `profiles` 中，无确认按钮显示，不报错；点击任意“选择”或“删除”会覆盖/清空 pending。
- **aria-label 组合**：`aria-label` 为“本地化标签 + 空格 + 型材名”，型材名来自宿主状态
  （合法字符集 `[A-Za-z0-9_.-]`），不含可注入内容。
- 未改共享台账，避免与并行 lane 冲突；主控可按需补记。

## 5. 供主控运行的验证命令

```bash
# 前端（本 lane 改动集中在机械焊件面板）
cd apps/desktop-ui
node --test test/mechanical-weldment-panel.test.ts \
  test/mechanical-insert-component.test.ts
npm test
npm run build
cd ../..

# 门禁
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
cargo fmt --all -- --check
```

## 6. 本轮改动文件

- `apps/desktop-ui/src/domains/mechanical/WeldmentPanel.tsx`
- `apps/desktop-ui/src/domains/mechanical/mechanical-weldment-panel.css`
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts`
- `crates/cad-ui-core/i18n/en.json`
- `crates/cad-ui-core/i18n/zh-CN.json`
- `docs/validation-mechanical-ui-r108-weldrowactions.md`（本文件）
