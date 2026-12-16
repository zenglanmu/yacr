# AI Agent 插件（pi-ai）

状态：**插件式实现（2026-12-16）**。AI Agent 是一个独立构建的 UI 插件（`plugins/ai-agent` →
`public/plugins/ai-agent.js` + `ai-agent.css`），与天正厂商插件相同的打包/加载方式：源码在
`plugins/`，rolldown 产出单一 ES module，宿主以 `<script type="module">` 注入并通过稳定全局注册；
`apps/desktop-ui` 只保留通用 UI 插件宿主与侧栏槽位，不 import Agent 实现源码。模型配置不写进源码
或打包产物，只保存在插件自己的配置文件（运行时由宿主写入
`<config-dir>/plugins/ai-agent/config.json`）。

> 这不是产品验收。本轮验证与证据边界见
> [`docs/validation-ai-agent-2026-12-16.md`](validation-ai-agent-2026-12-16.md)；
> 平台边界汇总在 `docs/compatibility.md` 与 `AGENTS.md` 平台表，不复制进 UI 文案。

## 1. 插件形态与加载

- **源码/构建**：`plugins/ai-agent/src/`（TypeScript/TSX + pi-ai）。
  `scripts/build-ai-agent-plugin.sh` 调 `plugins/ai-agent/build.mjs`（rolldown，`codeSplitting:false`）
  产出 `plugins/ai-agent/dist/index.js`，再复制到
  `apps/desktop-ui/public/plugins/ai-agent.js`，CSS 复制到同目录 `ai-agent.css`；生成物均被
  `.gitignore` 忽略。`npm run build:plugins` 同时构建 `tch` 与 `ai-agent`，因此桌面/Web/Android/iOS
  的 Vite 产物都内含插件文件。
- **注册协议（UI 插件 ABI v1）**：模块设置
  `globalThis.__YACR_UI_PLUGIN_AI_AGENT__ = { abiVersion: 1, id: 'ai-agent', name, version, activate }`。
  宿主 `apps/desktop-ui/src/plugins/ui-plugins.ts` 用可注入依赖的 loader 注入样式与模块、校验 ABI/id、
  调一次 `activate(host)`；`host.registerSidebar({ id, labelKey, icon, component })` 返回声明式侧栏
  贡献。加载失败不静默变成空按钮：记录诊断并弹出本地化 `plugin.ai_agent.load_failed` 通知。
- **React 单实例**：插件构建把 `react` / `react/jsx-runtime` 别名到 `src/shims/*`；宿主在注入脚本
  前通过 `shared-react.ts` 暴露自身 React 实例到 `globalThis.__YACR_REACT__` 与
  `__YACR_JSX_RUNTIME__`，插件组件与宿主共用同一 React dispatcher（不存在第二份 React）。
- **宿主槽位**：`TitleBar`/`NavRail` 渲染注册的侧栏开关；`Workspace` 用通用
  `components/PluginSidebar.tsx` 挂载当前打开的贡献，并向插件组件传一个 `host` prop：
  `invoke`（宿主路由 transport）、`t`、当前应用域/标签、共享 `Icon`、`closeSidebar` 与通用插件配置
  `config.read/write`。只读 Web 查看器不触发插件加载，也不渲染入口。
- **不是解码器插件**：`plugins/ai-agent` 不参与 `activeDecoder` 单选/厂商解码流程；宿主插件表只
  列内置解码器 `tch`。`ai-agent` 与 `tch` 同为**保留 id**，用户不能安装/覆盖同名解码器插件。

## 2. 模型配置（插件配置，不随代码/包分发）

- 唯一来源是插件配置文件 `<config-dir>/plugins/ai-agent/config.json`（Linux：
  `$XDG_CONFIG_HOME/yacr` 或 `~/.config/yacr`），内容形如
  `{ "version": 1, "model": { "providerId", "displayName", "api", "baseUrl", "model",
  "apiKey", "contextWindow", "maxTokens", "input", "headers?" } }`。
- 读写通过宿主通用 shell 命令 `cad_plugin_config_read` / `cad_plugin_config_write`（见
  `docs/commands.md`）：缺文件返回 `content: null`；写入是原子临时文件 + rename，Unix 权限
  `0600`（可能含 API key），大小上限 256 KiB；`dom-canvas`/Web 载体按稳定原因拒绝。配置目录只含
  `config.json` 时插件扫描不会把它当成损坏的解码器行。
- 源码与构建/打包产物不含 provider、base URL、model id、API key 或默认路由；构建脚本拒绝旧的
  `localStorage` 设置键回到插件 bundle，源码扫描契约测试覆盖宿主源码与 `plugins/ai-agent/src`。
- 设置页字段：提供方 ID、显示名称、Base URL、模型 ID、API key（password）、上下文窗口、最大输出
  token、是否支持图像输入、从本机 dsh 读取。打开时读取插件配置；缺省/损坏/版本不符时打开设置页
  要求显式填写。保存调用 `config.write` 写插件配置文件；写入失败时本次会话仍生效但给出明确提示。
- 可选的本机 dsh 导入：设置页按钮调用只读原生命令 `cad_ai_agent_dsh_config` 读取
  `$DSH_HOME`（缺省 `~/.dsh`）的 `patches/models.yml` + `.env`，把发现的候选路由填入表单；**不会
  自动保存**，只有用户点击保存后才写入插件配置。解析失败/缺文件/未知激活模型有稳定
  `dsh.*` 拒绝；key 只通过 `apiKey` 字段回给本地渲染进程，不写日志/诊断。
- 安全边界：原生载体 CSP `connect-src` 已含 `https: http:` 以访问用户配置的兼容端点；Web 只读
  查看器不加载本插件，也不加宽 CSP。API key 只存在于插件配置文件与内存，不以 UI 标签显示。

## 3. 引擎、模型可调用工具与 JS 脚本执行

模型可调用的工具只有三类（其余 CAD 能力不再是 per-operation 工具）：

1. **镜头/视角截图**：`get_camera`、`set_camera`、`standard_view`、`capture_view`（保留
   `capture_view` 的 PNG image block 视觉反馈回路）。
2. **SQL 查询工具**：`sql_query`（`yacr-sql/1`，经宿主共享的 `DatabaseServices.database.sql`
   submit/poll 通道，`SELECT`/`SHOW TABLES`/`DESCRIBE` 与 `INSERT`/`UPDATE`/`DELETE`/`COMMIT`/
   `ROLLBACK`；`COMMIT` 是文档提交/一步撤销，不是文件保存）。支持 `params`（`?`）或
   `namedParams`（`:name`）绑定；单次返回行数上限 500，超出标记 `truncated`。
3. **JS 脚本执行**：`run_js_script({ code })`。代码作为 async 函数体在一个 Blob Worker 中运行，
   只拿到 `cad`（异步 CAD 操作对象）和 `console`（捕获的 log/info/warn/error），用 `return`
   返回 JSON 可序列化结果；60 s 超时/中止会终止 Worker（同步死循环不会冻结 UI），结果超过 32 KiB
   时截断为 preview。源码嵌入 Worker Blob 执行，不使用 `eval`/`new Function`；五个原生
   `tauri.conf.json` 的 CSP 增加 `worker-src 'self' blob:`（Web 只读查看器不加载插件）。

`cad` 对象由当前应用域的既有实现（`domains/primitives.ts`、`edit-tools.ts`、
`concept-tools.ts`、`universal-tools.ts::inspect_scene`）自动包装为 camelCase 方法：
`drawLine`/`drawRectangle`/`drawCircle`/`drawArc`/`drawText`/`drawLinearDimension`、
`listEntities`/`selectEntities`/`eraseEntities`/`moveEntities`/`copyEntities`/`rotateEntities`/
`scaleEntities`/`undo`/`redo`、`listLayers`/`createLayer`/`setActiveLayer`/`setLayerVisible`，
`concept` 域额外有 `createBoxMass`/`extrudeProfile`/`booleanBodies`/`createPyramid`/`make2d`/
`listMaterials`/`paintEntities`/`scene`；两域共同有读取辅助 `status`/`outliner`/`layers`/
`selection`/`entityIds`/`inspectScene` 和 `command({ command })`。每个方法接受一个对象参数、
返回 Promise；错误按 `agent.*` 稳定原因抛出，脚本可 try/catch。系统提示在运行时自动生成当前域
的方法签名与说明（`describeAgentScriptApi`），不再向模型注册逐操作 JSON Schema，也不再暴露
`load_tool_pack`/`load_skill` 之类元工具。

- **引擎**：`plugins/ai-agent/src/pi-client.ts` 是唯一 import pi-ai 运行时的模块：使用
  `@earendil-works/pi-ai/models` + 懒加载的 `api/openai-completions.lazy`（插件单文件构建内联），
  一轮用户输入循环流式响应 → 校验工具参数 → 执行工具 → 回填 `toolResult`（可带 PNG image block）
  → 直到模型不再请求工具（上限 24 步）；中止按钮用 `AbortController`，同时透过 `signal` 取消
  脚本 Worker 与工具轮询。
- **工具执行与宿主交互**：仍在 `cad-driver.ts`（轮询 `cad_status` 直到可观察状态，检查
  `commandLog` error，用 `cad_outliner` 前后差集取新建 id）；脚本 API 只是包装既有工具 handler，
  没有新增写入路径。`sql_query` 使用宿主注入的 `host.sql`，与 SQL 控制台共享同一 submit/poll
  lane，避免并发 poll 争抢结果。

## 4. 按应用域暴露接口（代码模式）

- 应用域来自宿主传给插件的 `domain`（`useRenderedDomain`），每个受支持域有独立会话；`bim` /
  `mechanical` 当前是显式未启用提示，不伪造接口。
- `cad` 脚本 API 与系统提示按域生成：`cad2d` 暴露 2D 绘制/编辑/图层/读取/命令方法；`concept`
  额外暴露 massing/presentation 方法；不支持的域方法不会出现在提示/对象中。
- `cad.command` 强制复用宿主命令域归属镜像（`domains/command-ownership.ts` 与
  `apps/desktop-ui/src/commands/command-domains.ts` 逐域集合相等的契约测试），并按宿主
  `cad_commands` 词表（含 `cad_command_aliases` 别名解析）校验，跨域/未知命令显式拒绝。
- 视觉反馈回路不变：模型写完脚本/修改几何后调用 `capture_view`（及相机工具）查看截图再迭代；
  SQL 读写用 `sql_query`。

## 5. 代码地图

| 路径 | 职责 |
|---|---|
| `plugins/ai-agent/src/index.ts`、`plugin-types.ts` | UI 插件入口与 ABI v1 全局注册 |
| `plugins/ai-agent/src/host.tsx` | 插件侧 `host` prop 类型与 React context（`useAgentHost`） |
| `plugins/ai-agent/src/config.ts` | 插件配置序列化/解析校验、dsh 发现结果映射、无硬编码路由 |
| `plugins/ai-agent/src/pi-client.ts` | pi-ai 模型构建、流式事件与工具循环 |
| `plugins/ai-agent/src/session.ts` | 单域会话、pi context、UI 快照/中止/重置 |
| `plugins/ai-agent/src/registry.ts` | 固定工具集（相机/截图 + `sql_query` + `run_js_script`）、按域系统提示与脚本 API 文档 |
| `plugins/ai-agent/src/universal-tools.ts` | 相机/截图工具与 `inspect_scene`（`inspect_scene` 仅作为脚本 API 的 `inspectScene` 实现） |
| `plugins/ai-agent/src/cad-driver.ts` | 异步 wire 驱动、状态轮询、错误处理 |
| `plugins/ai-agent/src/domains/*` | 底层操作实现（2D/概念/编辑/图层）、域定义、命令归属镜像；不是模型逐项工具 |
| `plugins/ai-agent/src/script-api.ts` | 把域操作包装成 `cad.*` 异步脚本 API，生成签名文档并校验 `cad.command` |
| `plugins/ai-agent/src/script-runner.ts` | Blob Worker 执行、RPC 桥、console 捕获、超时/中止、结果边界 |
| `plugins/ai-agent/src/script-tool.ts` | `run_js_script` 工具定义与结果格式化 |
| `plugins/ai-agent/src/sql-tool.ts` | `sql_query` 工具定义、绑定校验与 500 行/64 KiB 边界 |
| `plugins/ai-agent/src/AgentSidebar.tsx` / `AgentChat.tsx` / `AgentSettings.tsx` / `agent.css` | 插件 React 侧栏、聊天、设置与样式 |
| `plugins/ai-agent/build.mjs`、`tsconfig.json` | rolldown 单文件构建配置与插件类型检查 |
| `scripts/build-ai-agent-plugin.sh` | 构建 + 复制到 `public/plugins/` + 禁止旧 localStorage 配置键标记 |
| `apps/desktop-ui/src/plugins/ui-plugins.ts`、`shared-react.ts` | 通用 UI 插件 loader、侧栏贡献 store、React 单实例桥、配置 wire 解析 |
| `apps/desktop-ui/src/components/PluginSidebar.tsx` | 通用侧栏槽位，组装 `host` prop（含 `sql` = 共享 SQL 控制台 lane）并调用 `cad_plugin_config_*` |
| `crates/cad-desktop-shell/src/plugins.rs` | 原生插件管理 + `cad_plugin_config_read/write`；配置存储实现位于 `crates/cad-platform/src/plugins/` |
| `crates/cad-desktop-shell/src/dsh_config.rs` | 原生 `cad_ai_agent_dsh_config`（可选 dsh 导入，不自动保存） |
| 5 个 `tauri.conf.json` | `connect-src` 含 `https: http:` 以访问可配置模型端点；`worker-src 'self' blob:` 供脚本 Worker |

## 6. 明确未实现 / 后续

- 没有 MCP、外部技能文件/技能渐进披露（当前改为按域系统提示 + `cad` 脚本 API 文档）、会话持久化、成本/用量 UI；域定义中的旧 skill 文本不再作为工具暴露。
- 浏览器 `app-web` 只读查看器不提供 Agent；Android/Windows/macOS/iOS 只有编译/契约，运行时
  **NOT VERIFIED**。
- 插件仍是应用打包内置（与 `tch` 一样不能从外部安装 UI 插件），没有 UI 插件安装/卸载界面/热重载。
- 概念域是简化体块/形式生成（无门窗、幕墙、室内或精确曲面），不是 BIM。
