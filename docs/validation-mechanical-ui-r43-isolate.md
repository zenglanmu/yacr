# 机械设计域 UI 复刻第 43 轮：Heads-up Hide/Show 增加 Isolate/Unisolate（2026-12-25）

第 43 轮把已有的真实命令 `ISOLATEOBJECTS` / `UNISOLATEOBJECTS` 加入机械域
Heads-up 浮动工具栏的 Hide/Show 下拉，与既有 `HIDEOBJECTS` / `SHOWOBJECTS`
并列。只扩展现有共享 `ContextMenu` 模型与派发映射，不新增命令、IPC、
storage key 或 i18n key；每行启用继续读取真实 `shell.canCommand(command)`，
按钮在四行中任一行可获得时启用。

## 1. 实现

### 1.1 `apps/desktop-ui/src/domains/mechanical/headsup-hide-show.ts`

- 新增稳定菜单 id `headsup.isolateobjects` / `headsup.unisolateobjects` 及
  导出常量 `HEADSUP_ISOLATE_OBJECTS_ID` / `HEADSUP_UNISOLATE_OBJECTS_ID`。
- `HEADSUP_HIDE_SHOW_COMMANDS` 从 2 项增至 4 项，固定顺序为
  `HIDEOBJECTS`、`SHOWOBJECTS`、`ISOLATEOBJECTS`、`UNISOLATEOBJECTS`。
- ROWS 增两行：label key 复用已有 `draw.kind.isolateobjects` /
  `draw.kind.unisolateobjects`，icon 为 `layers`，command 对应两条真实命令。
- `headsupHideShowCommandForMenuId`、`headsupHideShowMenu` 的逐行 enabled
  与 `headsupHideShowEnabled` 的“任一 admitted”逻辑保持不变；无新命令、
  IPC、storage 或 i18n。

### 1.2 `HeadsUpToolbar.tsx` / `headsup.ts`

- 工具栏 eye 菜单与 `onRun` 继续走共享 `ContextMenu` 和
  `shell.runCommand(headsupHideShowCommandForMenuId(item.id))`；不新增分支、
  菜单、状态或顺序变化。
- 仅更新注释，把可见性命令描述为四条（`headsup.ts` 的工具栏说明同步）。

### 1.3 命令域准入与选择门控

- `command-domains.ts` 未把 `ISOLATEOBJECTS` / `UNISOLATEOBJECTS` 列入
  BIM / concept / mechanical 任一域属表：二者属于共享基座，四个域均可准入，
  因此不需要修改域表，也没有伪造任一域的可用性。
- 选择门控继续使用既有 `gating-selection.ts`：`ISOLATEOBJECTS` 至少需要一个
  选择，`UNISOLATEOBJECTS` 不需要选择；`gating-document-scoped.ts` 二者仍
  要求打开的文档。

## 2. 测试

- `apps/desktop-ui/test/mechanical-headsup-hide-show.test.ts` 更新为四行：
  固定顺序、稳定 id/key/command/icon、逐行 enabled 与 disabled、按钮在任一
  command admitted 时启用、四条 id→command 映射、共享 `ContextMenu` 唯一
  派发且禁用行不运行、无硬编码命令、无 DOM/IPC/storage、i18n 既有五键
  （含 isolate/unisolate 文案）、四行真实命令准入（共享基座断言、mechanical
  及其他三域 `admitted`、`ISOLATEOBJECTS` 无选择拒绝、`UNISOLATEOBJECTS`
  无需选择）、文件 ≤1000 行；保留既有 13 项 heads-up 行/旧独立按钮已移除/
  menu/无 IPC·存储·i18n 断言。
- 同步 `mechanical-headsup.test.ts`：hide/show 菜单期望更新为四行，真实命令
  准入测试补齐 isolate/un-isolate，i18n 文案断言补齐两个既有 key；未放宽
  既有断言。
- 同步 `mechanical-entrypoints.test.ts`：四行机械域入口均检查真实命令、
  label key、非 pending 与域准入。
- Help Center 的 `MECHANICAL_HELP_ENTRIES`（154 行）由真实 ribbon/menu
  派生；本次只改 Heads-up flyout 模型，ribbon/menu 源未变，故 Help Center
  计数无需更新（按源码核对，未运行测试）。

## 3. 主控最小验证命令（本 lane 未运行）

```text
(cd apps/desktop-ui && node --test test/mechanical-headsup-hide-show.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-headsup.test.ts test/mechanical-entrypoints.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 证据边界

- 本 lane 按分工**未运行任何测试、tsc 或构建命令**，以上命令均为 NOT RUN。
- 未使用系统截图工具；没有真实桌面/WebView 点击或菜单渲染验收。菜单模型、
  按钮启用、命令准入与源码契约由纯 Node 测试覆盖，真实宿主运行
  **NOT VERIFIED**。
- 无 Rust / Corner 改动；无新命令、IPC、storage key 或 i18n key；CSS 未改。
