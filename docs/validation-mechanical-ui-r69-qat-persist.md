# 机械设计域 UI 第 69 轮：Quick Access Tools 位置跨重启持久化

本轮把 Quick Access Tools 的两个真实位置（菜单栏 / 机械 CommandManager）从进程内 session
状态升级为跨重启持久化，模式与 TaskPane pin / CommandManager float / Context Toolbar 等机械
偏好一致：单一 versioned `localStorage` key，无新命令、无新 IPC、无新 i18n、无 Rust/Corner 改动。
`TitleBar` / `DomainRibbonBand` / `CommandManagerCustomizeDialog` 的既有行为不改（store 自己负责持久化）。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/ui/qat-location-store.ts` | 单一 versioned key `yacr.mechanical.qatLocation`（v1 `{version:1,location:'menuBar'|'commandManager'}`），默认 `menuBar`；模块加载时安全 hydrate（无 key/坏 JSON/错 version/非对象/未知 location/超长 payload 均回默认；未知额外字段忽略；hydrate 只读、不写不删，仅真实变化时通知）；`setQatLocation` 仅在真实变化时写完整 v1，重复值或非法 location 为 no-op（不写不通知）；`resetQatLocation` 恢复默认并 `removeItem` 清键（即使当前已默认也清陈旧 key；保留无关 key；仅真实变化通知）；storage property getter / `getItem` / `setItem` / `removeItem` 全部 try/catch；新增 `QAT_LOCATION_STORAGE_KEY`、`QAT_LOCATION_STORAGE_VERSION`、`QatLocationStorage`、`parseQatLocationStorage`、`hydrateQatLocation`、`setQatLocationStorageForTests`、`reloadQatLocationForTests`；保留 `QatLocationSnapshot`/`qatLocationSnapshot`/`subscribeQatLocation`/`QatPlacementContext`/`qatShownInCommandManager`/`qatShownInTitleBar`；快照冻结不可变；无 IPC/命令/React/DOM/window，无 storage 事件监听 |
| `apps/desktop-ui/test/qat-location.test.ts` | 更新旧“store 无 storage / session-only”断言为精确约束：仅 store 拥有唯一 key，`localStorage` 只引用一次（受保护 host getter），`getItem`/`setItem`/`removeItem` 各一个调用点，仍无 IPC/命令/React/DOM/window/新监听；保留位置判定、回退、TitleBar/band 按位置渲染、QAT 项顺序/分组/canCommand/自定义菜单、Toolbars radio、Reset、i18n、CSS、≤1000 行断言；测试隔离改走注入 storage 钩子 |
| `apps/desktop-ui/test/qat-location-persist.test.ts` | 新增持久化契约测试：合法 v1 读写与字段顺序、真实变化写/重复与无效值不写、仅单 key、无关 key 保留、未知字段忽略、坏/缺/错 version/非对象/未知 location/超长 payload 回默认、hydrate 不写不删且仅真实变化通知、模拟他窗写入/清除后重新 hydrate 不回写、storage 注入/重载/重启恢复、reset 即使默认也清键且保留无关 key、blocked getter/getItem/setItem/removeItem 与部分失败保持内存状态、所有 storage 访问仅单 key、源码无 IPC/命令/React/DOM/window/storage 事件、行数 ≤1000 |
| `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts` | 仅头注释：共享 context-toolbar 与 QAT-location store 各自持有持久化 key，对话框自身仍不直接读 storage |
| `docs/validation-mechanical-ui-r69-qat-persist.md` | 本文件 |

未改：Rust、Corner、i18n key/catalog、CSS、命令词表、`TitleBar.tsx`、`DomainRibbonBand.tsx`、
`CommandManagerCustomizeDialog.tsx`、`QuickAccessToolbar.tsx`、`QatCustomizeMenu.tsx` 行为；
`qat-customize` / `mechanical-topbar` / `chrome-interface` / `infocenter` 测试经核对无
session-only/无 storage 旧断言，QAT 相关断言全部保留。

## 2. 行为

- 默认：`menuBar`；无持久化 key 或缺字段/坏值/错 version/未知 location/超长 payload 时同样回到
  默认，且 hydrate 不写回、不删除。
- 任一真实变化：写入单一 key 的完整 v1 对象 `{version:1,location}`；重复设置相同位置或传入未知
  location 不写存储、不通知订阅者。写失败（配额/私密模式）仍更新内存快照并通知。
- 重启：模块 hydrate 读取该 key，恢复位置；相同状态不通知；未知字段不参与快照。
- Reset：store 的 `resetQatLocation` 恢复默认并移除该 key，即使当前已处于默认也会清掉陈旧 key；
  其他 key 不受影响；只有位置真的变化才通知。Customize 对话框 Reset 仍通过 `setQatLocation('menuBar')`
  把非默认位置恢复为默认（既有语义保持）。
- 位置判定与回退（其它 profile / CommandManager 禁用 / ribbon 隐藏 / viewer 回退标题行）保持不变；
  无新增命令、IPC、i18n、CSS 或 window 监听（不新增 storage 事件同步）。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/qat-location.test.ts test/qat-location-persist.test.ts test/qat-customize.test.ts test/mechanical-topbar.test.ts test/chrome-interface.test.ts test/infocenter.test.ts test/mechanical-commandmanager-customize.test.ts test/commandmanager-commands-tab.test.ts test/context-toolbar-preference.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-i18n.py`、`check-file-size.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中切换 QAT 位置后重启恢复、Reset 清键、存储被禁用时的表现均
  **NOT VERIFIED**。Node 测试直接导入 store 并使用注入/替换 storage 验证语义；React 接线由
  源码契约覆盖（Node 测试无 JSX loader）。
- 跨载体（Windows/macOS/Android/Web）仅由共享 TS 前端改动覆盖，运行时行为 **NOT VERIFIED**。
