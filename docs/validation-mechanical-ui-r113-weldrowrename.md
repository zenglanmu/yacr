# 第 113 轮机械设计域：焊件型材行内“重命名”快捷入口

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。视觉布局 **NOT VERIFIED**。

## 行为

- 在焊件托盘面板 `WeldmentPanel.tsx` 的型材行（`.weldment-panel__profile-row`）操作组中新增
  “重命名”按钮，位置固定为 **选择 → 重命名 → 删除**（删除确认态下“确认删除/取消”仍在删除
  位置渲染）。
  - 类名：复用行按钮样式 `.assembly-mates__apply-button`，并加标识类
    `.weldment-panel__profile-rename`（本轮未新增 CSS 规则，行内已有
    `.weldment-panel__profile-row > button { flex: 0 0 auto; }`，窄行多按钮的视觉表现
    未截图验证，**NOT VERIFIED**）。
  - 文案：`t('weldment.panel.profile.rename_row')`（zh-CN“重命名”/en "Rename"）。
  - `aria-label`：`` `${t('weldment.panel.profile.rename_row')} ${profile.name}` ``，
    含该行型材名。
  - `disabled`：按钮不另设属性，继承所在 `fieldset disabled={locked}`（`locked = !hasDocument || busy`）。
- 点击调用 `beginRenameRow(profile.name)`：
  - `setRenameFrom(name)`：把该行名称预填到“当前名称”输入框（`renameFrom`）；
  - `setRenameTo('')`：清空“新名称”输入框（`renameTo`）；
  - `setError('')`：清空提示错误（`role="alert"` 不再渲染）；
  - `setPendingDelete(null)`：若某行处于行内删除确认态，清回未确认态；
  - `renameToRef.current?.focus()`：把焦点移到“新名称”输入框。输入已在页面挂载，
    React 状态更新在事件回调结束后批量刷新，因此点击回调中同步调用 `focus()` 与状态更新顺序
    无关，焦点必然落在已挂载的“新名称”输入框上。
- “新名称”输入框绑定 `ref={renameToRef}`（`useRef<HTMLInputElement | null>(null)`），
  位于既有“新名称”表单（“当前名称”“新名称”+“重命名型材”按钮）内。
- **不派发任何命令**：`beginRenameRow` 不调用 `invoke`、不经 `run` 漏斗、不构建
  `WELDPROFILE RENAME` 行；不调用 `selectProfile`，因此不预填 `deleteName`；不修改
  `profileName`/`profileKind`/`profileFirst`/`profileSecond`/`exportPath` 等其它状态。
- 用户随后在“新名称”输入框键入并点击既有“重命名型材”按钮，仍走原来的
  `weldProfileRenameCommand(renameFrom, renameTo)` → `run` → `cad_command` 漏斗；
  新名称合法性仍由既有纯构造器与宿主校验/拒绝（拒绝文本经 `role="alert"` 原样显示），
  此表单行为未改。
- “选择”按钮行为不变：`selectProfile(name)` 仍预填 `renameFrom` 与 `deleteName`、
  清空 `pendingDelete` 与 error，不派发命令。

## i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对）

- 新增 1 键 `weldment.panel.profile.rename_row`：zh-CN“重命名”/en "Rename"。
- `weldment.panel.profile.hint` 更新为说明行内“选择/重命名/删除”（重命名只预填当前名称并
  聚焦“新名称”输入框）；`weldment.panel.profile.select_hint` 同步说明行内“重命名”与
  “选择”的区别。保留既有“列出本文档已定义的型材”/“fills its name”“填入下方”等语义。
- 无其它键增删，两目录键集一致；TSX 未新增硬编码中文。

## 测试（`apps/desktop-ui/test/mechanical-weldment-panel.test.ts`，源码断言）

- 新增用例 `each profile row offers an inline rename entry ...`：
  - `import React, { useRef, useState } from 'react';` 与
    `const renameToRef = useRef<HTMLInputElement | null>(null);` 存在；
  - `beginRenameRow` 位于 `run` 漏斗之前，函数体内含
    `setRenameFrom(name)`、`setRenameTo('')`、`setError('')`、
    `setPendingDelete(null)`、`renameToRef.current?.focus()`；
  - `beginRenameRow` 不含 `selectProfile(`、`setDeleteName(`、`invoke(`、`run(`、
    `weldProfileRenameCommand(`；
  - 行内按钮顺序为 `selectProfile(profile.name)` → `beginRenameRow(profile.name)` →
    `delete_row` 的 `aria-label`；
  - 行按钮类名含 `weldment-panel__profile-rename`、`aria-label` 与文案使用
    `weldment.panel.profile.rename_row`；
  - `ref={renameToRef}` 恰出现一次，且位于 `value={renameTo}` 所在 `<input>` 内；
  - `disabled={locked}` 仍为 7 处（未给按钮另加 disabled），`invoke(` 仍为 1 处。
- 既有删除确认用例同步：`setPendingDelete(null)` 计数 3 → 4（选择、行内重命名、
  确认删除、取消各清一次）。
- 既有 i18n 用例同步：精确断言 `hint` 含行内“选择/重命名/删除”表述、
  `select_hint` 含行内“重命名”表述、`rename_row` 双目录值。
- 既有行选择/列表/命令漏斗/行数上限（≤1000 行）断言按新事实保持并通过（未放宽）。
- 本轮 `WeldmentPanel.tsx` 464 行、测试文件 767 行、CSS 95 行（未改）。

## 边界

- 不新增命令名/命令表/Rust/ribbon/帮助中心条目；不改 `weldment.ts`。
- 行内“重命名”只做本地预填 + 焦点，不写文档、不改型材目录；最终改名仍由既有表单
  `WELDPROFILE RENAME` 经宿主接受或拒绝。
- 删除确认态：点击“重命名”清回 `null`，不保留旧行的确认按钮；删除两击流程不变。
- 未改 CSS，窄宽度下“选择/重命名/删除”（确认态四个按钮）的排布未做视觉验证（**NOT VERIFIED**）。
- 未运行任何编译/测试/格式化/截图命令（按约束）。

## 主控验证命令（本 lane 全部 NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/mechanical-weldment-panel.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
```

## 风险点 / 备注

- 焦点依赖 `renameToRef` 绑定在“新名称”输入框；若未来该输入移入条件渲染，需改为回调 ref
  或 effect。当前输入始终挂载在文档型材 fieldset 内。
- “重命名”按钮不另设 `disabled`，与同区按钮一致，依赖 fieldset 的 `disabled={locked}`。
- `selectProfile` 与 `beginRenameRow` 对 `deleteName` 的预填不同（前者预填、后者不动），
  测试已固定该区别，避免将来误合并。
