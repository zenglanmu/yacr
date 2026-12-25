# 机械设计域 UI 第 66 轮：Context Toolbar 偏好跨重启持久化

本轮把 Context Toolbar 的两项真实偏好（`showOnSelection`、`showQuickConfigurations`）
从进程内 session 状态升级为跨重启持久化，模式与 TaskPane pin / DisplayManager page 等
机械偏好一致：单一 versioned `localStorage` key，无新命令、无新 IPC、无 Rust/Corner 改动。
组件与 Customize 对话框行为保持不变（store 自己负责持久化）。

## 1. 改动的文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/context-toolbar-store.ts` | 单一 versioned key `yacr.mechanical.contextToolbar`（v1 `{version:1,showOnSelection:boolean,showQuickConfigurations:boolean}`），默认 `true`/`true`；模块加载时安全 hydrate（无 key/坏 JSON/错 version/非对象/缺字段/字段类型错均回默认；未知额外字段忽略；hydrate 只读、不写不删，仅真实变化时通知）；`setShowOnSelection` / `setShowQuickConfigurations` 真实变化时写单一 key 并保留另一字段，重复值或非 boolean 无效值 no-op 不写不通知；`resetContextToolbar` 恢复两项默认并 `removeItem` 清键（即使当前已默认也清理陈旧 key；仅真实变化通知）；storage property getter / `getItem` / `setItem` / `removeItem` 全部 try/catch；提供 `CONTEXT_TOOLBAR_STORAGE_KEY`、`CONTEXT_TOOLBAR_STORAGE_VERSION`、`parseContextToolbarStorage`、`hydrateContextToolbar`、`setContextToolbarStorageForTests`、`reloadContextToolbarForTests`；保留旧导出 API、冻结不可变快照与订阅；无 IPC/命令/React/DOM/window |
| `apps/desktop-ui/src/domains/mechanical/SelectionContextToolbar.tsx` | 仅注释：偏好描述由 session 改为 persisted；行为/导入/渲染不变 |
| `apps/desktop-ui/src/domains/mechanical/SelectionQuickConfigurations.tsx` | 仅注释：偏好描述由 session 改为 persisted；行为不变 |
| `apps/desktop-ui/src/domains/mechanical/FeatureContextToolbar.tsx` | 仅注释：偏好描述由 session 改为 persisted；行为不变 |
| `apps/desktop-ui/test/context-toolbar-preference.test.ts` | 更新旧“store 无 storage / 纯 session”断言为精确约束：store 只引用一次 host `localStorage` getter、只命名一个 key、`getItem`/`setItem`/`removeItem` 各一个调用点、无 sessionStorage/indexedDB/IPC/命令/React/DOM/window；其它 touched 模块仍不得直接读 storage；保留全部 show/quick/Reset/QAT/无新命令 IPC 断言 |
| `apps/desktop-ui/test/context-toolbar-persist.test.ts` | 新增持久化契约测试：合法 v1 读写与字段顺序、真实变化写/重复与无效值不写、保留另一字段、未知字段忽略、坏/缺/错 version/非对象/字段类型错/超长 payload 回默认、hydrate 不写不删且仅真实变化通知、reset 即使默认也清键且保留无关 key、重启/重载 hydrate、storage 注入、blocked getter/getItem/setItem/removeItem 与部分失败保持内存状态、所有 storage 访问仅单 key、源码无 IPC/命令/React/DOM/window、行数 ≤1000 |
| `apps/desktop-ui/test/mechanical-selection-quick-configurations.test.ts` | 仅头注释：控件自身不新增 storage，偏好来自共享持久化 store |
| `apps/desktop-ui/test/mechanical-commandmanager-customize.test.ts` | 仅头注释：对话框自身不新增 storage，共享 context-toolbar store 持有自己的持久化 key |
| `apps/desktop-ui/test/commandmanager-commands-tab.test.ts` | 仅头注释：共享 context-toolbar store 持有自己的持久化 key |
| `docs/validation-mechanical-ui-r66-context-persist.md` | 本文件 |

未改：Rust、Corner、i18n key、CSS、命令词表、`CommandManagerCustomizeDialog.tsx` 行为、
`SelectionContextToolbar`/`SelectionQuickConfigurations`/`FeatureContextToolbar` 行为。

## 2. 行为

- 默认：`showOnSelection=true`、`showQuickConfigurations=true`；无持久化 key 或缺字段/坏值
  时同样回到默认，且 hydrate 不写回。
- 任一真实变化：在当前存储下写入单一 key 的完整 v1 对象，保留另一项当前值；重复设置相同值
  或传入非 boolean 不写存储、不通知订阅者。写失败（配额/私密模式）仍更新内存快照并通知。
- 重启：模块 hydrate 读取该 key，恢复两项偏好；相同状态不通知；未知字段不参与快照。
- Reset：恢复两项默认并移除该 key，即使当前已处于默认也会清掉陈旧 key；其他 key 不受影响；
  只有偏好真的变化才通知。
- `Show on selection` / `Show quick configurations` / Reset / QAT 的 UI 行为与上一轮一致；
  无新增命令、IPC 或依赖。

## 3. 主控最小验证命令（本轮未运行，NOT RUN）

```bash
(cd apps/desktop-ui && node --test test/context-toolbar-preference.test.ts test/context-toolbar-persist.test.ts test/mechanical-selection-quick-configurations.test.ts test/mechanical-commandmanager-customize.test.ts test/commandmanager-commands-tab.test.ts test/selection-context-toolbar.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 4. 未验证点

- **NOT RUN**：上述 node 测试、`npm test`（tsc + 全部前端测试）、`npm run build`、
  `check-i18n.py`、`check-file-size.py` 本轮均未执行（本轮约束禁止运行测试/构建命令）。
- 未运行浏览器/宿主；真实 WebView 中修改两项偏好后重启恢复、Reset 清键、存储被禁用时的
  表现均 **NOT VERIFIED**。Node 测试直接导入 store 并使用注入/替换 storage 验证语义；
  React 接线由源码契约覆盖（Node 测试无 JSX loader）。
- 跨载体（Windows/macOS/Android/Web）仅由共享 TS 前端改动覆盖，运行时行为
  **NOT VERIFIED**。
