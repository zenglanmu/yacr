# AI Agent 插件（pi-ai）

状态：**插件式实现（2026-12-16）**。AI Agent 是一个独立仓库 + 独立构建的 UI 插件：源码在
`plugins/ai-agent`（git submodule → `ai-agent-ts`，<https://github.com/zenglanmu/ai-agent-ts>，
与天正插件 `plugins/tch` ↔ `tangent-ts` 相同模式），构建为 `public/plugins/ai-agent.js` +
`ai-agent.css`。rolldown 产出单一 ES module，宿主以 `<script type="module">` 注入并通过稳定全局
注册；`apps/desktop-ui` 只保留通用 UI 插件宿主与侧栏槽位，不 import Agent 实现源码。模型配置不写进
插件源码或打包产物，只保存在插件自己的配置文件（运行时由宿主写入
`<config-dir>/plugins/ai-agent/config.json`）。克隆主仓库后需
`git submodule update --init --recursive`。

> 这不是产品验收。本轮验证与证据边界见
> [`docs/validation-ai-agent-2026-12-16.md`](validation-ai-agent-2026-12-16.md)；
> 平台边界汇总在 `docs/compatibility.md` 与 `AGENTS.md` 平台表，不复制进 UI 文案。

## 1. 插件形态与加载

- **源码/构建**：独立仓库 `ai-agent-ts`（子模块 `plugins/ai-agent`）的 `src/`
  （TypeScript/TSX + pi-ai）；仓库自有 `package.json`/`package-lock.json`/`README.md`，可独立
  `npm ci && npm run check`。`scripts/build-ai-agent-plugin.sh` 调
  `plugins/ai-agent/build.mjs`（rolldown，`codeSplitting:false`，依赖优先取插件自己的
  `node_modules`、缺失时回退 `apps/desktop-ui/node_modules`）产出
  `plugins/ai-agent/dist/index.js`，再复制到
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
- **浮动窗口**：桌面宿主把插件侧栏放进共享 `FloatingWindow`（`container="viewport"`、
  `frameClassName="agent-float"`、`axes="both"`、拖动手柄 `.agent-sidebar__head`），默认右侧打开，
  可拖动标题栏移动、拖动边缘/角（或角柄方向键）调整宽高，几何存于共享浮动窗口 store（关闭重开恢复；
  不做 localStorage 持久化），不再占用工作区 flex 列，因此不改变 `.native-input` 矩形；紧凑布局仍用
  右侧 overlay sheet。窗口尺寸限制与默认位置纯函数在 `layout/agent-window.ts`（最小 320×320，
  最大宽 900，默认 420 宽 / 72% 高上限 820）。
- **设置 > 插件可见（按插件元数据自动生成）**：每个插件目录（`plugins/tch`、`plugins/ai-agent`）
  声明自己的 `plugin.json`（`id`/`name`/`version`/`abi`/`kind`（`decoder`|`ui`）/`entry`/可选
  `style`）；`scripts/sync-bundled-plugins.py` 扫描这些文件生成
  `crates/cad-ui-core/src/session/plugins/bundled.json`（`npm run build:plugins` 会先运行同步，
  提交该生成文件；`test/bundled-plugins.test.ts` 固定它与 `plugins/*/plugin.json` 一致且 Rust
  插件管理不再硬编码 `tch`/`ai-agent` 名称与 id）。`cad_plugin_status` 在受支持载体上从该
  manifest 自动派生：`plugins` 是 `kind:"decoder"` 的插件行（受 `activeDecoder` 单选控制），
  `uiPlugins` 是 `kind:"ui"` 的只读内置行（`source:"builtin"`、`enabled:true`、
  `sessionActive:true`、`status:"ok"`），保留 id 与默认解码器也来自 manifest。设置 > 插件页在解码器
  分组之外显示“界面插件 / UI plugins”分组；`unsupported` 帧不带 `uiPlugins`。新增插件只要加目录与
  `plugin.json` 并同步 manifest，列表即自动出现，无需改列表代码。
- **激活期服务**：UI 插件 ABI v1 的 `activate(host)` 现在还可选接收 `invoke` 与 `sql`（共享 SQL
  lane），因此 MCP 桥可在侧栏未打开时运行；旧宿主只传 `registerSidebar` 时字段缺省，插件不启动
  MCP 轮询。
- **不是解码器插件**：`plugins/ai-agent` 不参与 `activeDecoder` 单选/厂商解码流程；宿主插件表只
  列内置解码器 `tch`。`ai-agent` 与 `tch` 同为**保留 id**，用户不能安装/覆盖同名解码器插件。

## 2. 模型配置（插件配置，不随代码/包分发）

- 唯一来源是插件配置文件 `<config-dir>/plugins/ai-agent/config.json`（Linux：
  `$XDG_CONFIG_HOME/yacr` 或 `~/.config/yacr`）。当前格式为 **version 2**：
  `{ "version": 2, "providers": [{ "providerId", "displayName", "api", "baseUrl", "apiKey",
  "headers?", "models": [{ "id", "contextWindow", "maxTokens", "input" }] }],
  "activeProviderId", "activeModelId", "sessions": [{ "id", "title", "createdAt", "updatedAt",
  "domain", "items", "contextMessages" }], "activeSessionId" }`。旧的 version 1 单路由
  `{ "version": 1, "model": { ... } }` 在读取时迁移为单个 provider/model 的内存 v2 配置。
- **多 provider / 多模型**：设置页可新增、编辑、删除多个 provider，每个 provider 维护模型列表
  （模型 ID、上下文窗口、最大输出 token、是否支持图像输入）；聊天工具栏的模型下拉框可在已配置
  的 provider × model 间切换，选中项写入 `activeProviderId`/`activeModelId`。没有内置 provider
  预设或默认路由。
- **Endpoint 与 `/v1`**：pi-ai 的 OpenAI completions 客户端会在 `baseUrl` 后追加
  `/chat/completions`，因此 Base URL 必须带版本前缀。`normalizeAgentBaseUrl` 会去掉尾部 `/` 与
  粘贴进来的 `/chat/completions`，若路径没有版本段（如 `/v1`、`/v2`）则自动追加 `/v1`；已有版本段
  保持不变。
- **聊天历史**：会话（UI items + pi-ai `contextMessages` + 会话内选择的 domain）随插件配置持久化；
  历史面板可搜索、打开、删除会话或新建会话。用户消息可编辑并重发：从该条用户消息截断 UI 与
  pi-ai context 后重新发送。
- 读写通过宿主通用 shell 命令 `cad_plugin_config_read` / `cad_plugin_config_write`（见
  `docs/commands.md`）：缺文件返回 `content: null`；写入是原子临时文件 + rename，Unix 权限
  `0600`（可能含 API key），大小上限 16 MiB（容纳多 provider 与会话历史；超出仍按 `plugin.config_too_large` 拒绝）；`dom-canvas`/Web 载体按稳定原因拒绝。配置目录只含
  `config.json` 时插件扫描不会把它当成损坏的解码器行。
- 源码与构建/打包产物不含 provider、base URL、model id、API key 或默认路由；构建脚本拒绝旧的
  `localStorage` 设置键回到插件 bundle，源码扫描契约测试覆盖宿主源码与 `plugins/ai-agent/src`。
- 设置页字段：提供方 ID、显示名称、Base URL（带 `/v1` 规则提示）、API key（password）、API
  协议固定 `openai-completions`，以及每个模型的模型 ID、上下文窗口、最大输出 token、图像输入开关。
  全部手动填写；打开时读取插件配置，缺省/损坏/版本不符时打开设置页要求显式填写。保存调用
  `config.write` 写插件配置文件；写入失败时本次会话仍生效但给出明确提示。已移除“读取本机 dsh”
  按钮及对应的 `cad_ai_agent_dsh_config` 原生发现命令。
- 安全边界：原生载体 CSP `connect-src` 已含 `https: http:` 以访问用户配置的兼容端点；Web 只读
  查看器不加载本插件，也不加宽 CSP。API key 只存在于插件配置文件与内存，不以 UI 标签显示。

## 3. 引擎、模型可调用工具与 JS 脚本执行

模型可调用的工具只有四类（其余 CAD 能力不再是 per-operation 工具）：

1. **应用域选择**：`select_domain({ domain: "cad2d" | "concept", reason? })`。AI 不从当前应用 UI
   配置读取应用域，而是根据用户提问选择；提问不明确时先向用户说明两种模式并等待用户确定。
2. **镜头/视角截图**：`get_camera`、`set_camera`、`standard_view`、`capture_view`（保留
   `capture_view` 的 PNG image block 视觉反馈回路）。
3. **SQL 查询工具**：`sql_query`（`yacr-sql/1`，经宿主共享的 `DatabaseServices.database.sql`
   submit/poll 通道，`SELECT`/`SHOW TABLES`/`DESCRIBE` 与 `INSERT`/`UPDATE`/`DELETE`/`COMMIT`/
   `ROLLBACK`；`COMMIT` 是文档提交/一步撤销，不是文件保存）。支持 `params`（`?`）或
   `namedParams`（`:name`）绑定；单次返回行数上限 500，超出标记 `truncated`。
4. **JS 脚本执行**：`run_js_script({ code })`。代码作为 async 函数体在一个 Blob Worker 中运行，
   只拿到 `cad`（异步 CAD 操作对象）和 `console`（捕获的 log/info/warn/error），用 `return`
   返回 JSON 可序列化结果；60 s 超时/中止会终止 Worker（同步死循环不会冻结 UI），结果超过 32 KiB
   时截断为 preview。源码嵌入 Worker Blob 执行，不使用 `eval`/`new Function`；五个原生
   `tauri.conf.json` 的 CSP 增加 `worker-src 'self' blob:`（Web 只读查看器不加载插件）。未选定
   domain 时 `run_js_script` 以 `agent.domain_required` 拒绝。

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
  → 直到模型不再请求工具（单轮上限 128 步，避免复杂建模被过早截断）；中止按钮用 `AbortController`，同时透过 `signal` 取消
  脚本 Worker 与工具轮询。
- **工具执行与宿主交互**：仍在 `cad-driver.ts`（轮询 `cad_status` 直到可观察状态，检查
  `commandLog` error，用 `cad_outliner` 前后差集取新建 id）；脚本 API 只是包装既有工具 handler，
  没有新增写入路径。`sql_query` 使用宿主注入的 `host.sql`，与 SQL 控制台共享同一 submit/poll
  lane，避免并发 poll 争抢结果。

## 4. 会话决定的应用域与聊天体验（代码模式）

- **不读宿主当前应用域**：侧栏与 `createAgentConversation` 不再消费 `host.domain`，也没有按宿主
  域分 tab 或“未启用域”提示。新会话的 domain 初始为 `null`；系统提示要求模型根据用户提问决定
  `cad2d`（二维绘图）或 `concept`（概念建模），不明确时先请用户选择，确认后通过 `select_domain`
  切换。已选 domain 随会话持久化；同一会话可再次 `select_domain` 切换。
- `cad` 脚本 API 与系统提示按已选 domain 生成：`cad2d` 暴露 2D 绘制/编辑/图层/读取/命令方法；
  `concept` 额外暴露 massing/presentation 方法；未选域时提示只描述两个域和选择规则，不暴露脚本
  API 签名。不支持的域方法不会出现在提示/对象中。
- **按域暴露工具清单**：选定 domain 后，系统提示只列出该域的 `cad` 脚本方法，`run_js_script`
  构造的 `cad` 对象也只包含这些方法；跨域方法不存在，`cad.command` 也按域归属镜像拒绝。
  只有 agent 明确需要完整目录时才在脚本里调用 `cad.listTools({ all: true })`，默认
  `cad.listTools()` 只返回当前域清单。`cad.command` 强制复用宿主命令域归属镜像
  （`domains/command-ownership.ts` 与 `apps/desktop-ui/src/commands/command-domains.ts` 逐域集合
  相等的契约测试），并按 `cad_commands` 词表（含 `cad_command_aliases` 别名解析）校验，跨域/
  未知命令显式拒绝。
- **聊天工具形态**：模型选择下拉框、domain 状态 chip、历史会话面板（搜索/打开/删除/新建）、
  用户消息编辑重发（截断该条之后的消息与 pi-ai context）、图片附件、停止生成、工具调用卡片与
  截图预览。会话标题在首个用户消息时自动生成。
- 视觉反馈回路不变：模型写完脚本/修改几何后调用 `capture_view`（及相机工具）查看截图再迭代；
  SQL 读写用 `sql_query`。

## 5. 代码地图

| 路径 | 职责 |
|---|---|
| `plugins/ai-agent/src/index.ts`、`plugin-types.ts` | UI 插件入口与 ABI v1 全局注册（含激活期 `invoke`/`sql` 与 `deactivate`） |
| `plugins/ai-agent/src/mcp-server.ts` | MCP JSON-RPC 处理（initialize/tools/list/tools/call/ping），复用 `AgentRegistry` 与全部工具 |
| `plugins/ai-agent/src/mcp-loop.ts` | 插件侧 `cad_mcp_status`/`cad_mcp_poll`/`cad_mcp_respond` 长轮询桥；不支持时静默退出 |
| `plugins/ai-agent/src/AgentSetupGuide.tsx`、`mcp-setup.ts` | 设置页内置助手与 MCP 设置说明、`cad_mcp_status` 严格解析、Codex/OpenCode 配置片段生成 |
| `plugins/ai-agent/src/host.tsx` | 插件侧 `host` prop 类型与 React context（`useAgentHost`） |
| `plugins/ai-agent/src/config.ts` | 插件配置 v2 序列化/解析校验、v1 迁移、base URL `/v1` 规范化、多 provider/会话 helper、无硬编码路由 |
| `plugins/ai-agent/src/pi-client.ts` | pi-ai 模型构建、流式事件与工具循环 |
| `plugins/ai-agent/src/session.ts` | 会话生命周期、会话内 domain 选择、pi context、持久化/恢复、编辑重发、UI 快照/中止 |
| `plugins/ai-agent/src/registry.ts` | 固定工具集（`select_domain` + 相机/截图 + `sql_query` + `run_js_script`）、按会话域系统提示与脚本 API 文档 |
| `plugins/ai-agent/src/universal-tools.ts` | 相机/截图工具与 `inspect_scene`（`inspect_scene` 仅作为脚本 API 的 `inspectScene` 实现） |
| `plugins/ai-agent/src/cad-driver.ts` | 异步 wire 驱动、状态轮询、错误处理 |
| `plugins/ai-agent/src/domains/*` | 底层操作实现（2D/概念/编辑/图层）、域定义、命令归属镜像；不是模型逐项工具 |
| `plugins/ai-agent/src/script-api.ts` | 把域操作包装成 `cad.*` 异步脚本 API，生成签名文档并校验 `cad.command` |
| `plugins/ai-agent/src/script-runner.ts` | Blob Worker 执行、RPC 桥、console 捕获、超时/中止、结果边界 |
| `plugins/ai-agent/src/script-tool.ts` | `run_js_script` 工具定义与结果格式化 |
| `plugins/ai-agent/src/sql-tool.ts` | `sql_query` 工具定义、绑定校验与 500 行/64 KiB 边界 |
| `plugins/ai-agent/src/AgentSidebar.tsx` / `AgentChat.tsx` / `AgentHistory.tsx` / `AgentSettings.tsx` / `agent.css` | 插件 React 侧栏、聊天/编辑、历史会话、多 provider 设置与样式 |
| `plugins/ai-agent/build.mjs`、`tsconfig.json`、`package.json` | rolldown 单文件构建配置、插件类型检查与独立仓库依赖声明（子模块 `ai-agent-ts`） |
| `scripts/build-ai-agent-plugin.sh` | 构建 + 复制到 `public/plugins/` + 禁止旧 localStorage 配置键标记 |
| `apps/desktop-ui/src/plugins/ui-plugins.ts`、`shared-react.ts` | 通用 UI 插件 loader、侧栏贡献 store、React 单实例桥、配置 wire 解析 |
| `apps/desktop-ui/src/components/PluginSidebar.tsx` | 通用侧栏槽位，组装 `host` prop（含 `sql` = 共享 SQL 控制台 lane）并调用 `cad_plugin_config_*`；桌面用共享 `FloatingWindow` 承载（拖动/双轴调整大小） |
| `apps/desktop-ui/src/layout/agent-window.ts` | AI Agent 浮动窗口默认位置/尺寸与限值（右侧 420 宽、72% 高、最小 320×320） |
| `apps/desktop-ui/src/components/OptionsPlugins.tsx`、`OptionsPluginRow.tsx` | 设置 > 插件页：解码器分组 + 独立“界面插件”分组（`uiPlugins` 只读行，不参与单选解码器） |
| `crates/cad-desktop-shell/src/plugins.rs` | 原生插件管理 + `cad_plugin_config_read/write`；配置存储实现位于 `crates/cad-platform/src/plugins/` |
| `crates/cad-desktop-shell/src/mcp.rs`、`mcp/bridge.rs`、`mcp/http.rs` | 本地 MCP Streamable HTTP 监听（127.0.0.1、Bearer、Origin 拒绝、`/mcp`）、发现文件 `mcp.json`、`cad_mcp_poll`/`cad_mcp_respond` 桥与三个 shell 命令 |
| `apps/app-linux/src/host/mcp.rs` | Linux `native-below` 启动/退出时启动和停止 MCP 监听并选择 `<config-dir>/mcp.json` |
| 5 个 `tauri.conf.json` | `connect-src` 含 `https: http:` 以访问可配置模型端点；`worker-src 'self' blob:` 供脚本 Worker |

## 6. MCP（第三方 agent 接入）

除自带聊天侧栏外，AI Agent 的工具面也通过 **MCP Streamable HTTP** 暴露给外部 agent（如
OpenCode、Codex）。工具实现只有一份：宿主本地 loopback 监听器把 JSON-RPC 请求经
`cad_mcp_poll` / `cad_mcp_respond` 长轮询转给 WebView 插件，插件用同一个
`createAgentRegistry` / `AgentToolContext` 执行 `select_domain`、相机/截图、`sql_query` 和
`run_js_script`；没有第二套 CAD 写路径。

- **端点与发现**：Linux `native-below` 启动时绑定 `127.0.0.1:47653`（`YACR_MCP_PORT` 可覆盖；
  端口占用时回退临时端口并在诊断写 `mcp.port_fallback`），端点 `POST /mcp`，要求
  `Authorization: Bearer <token>`；token 持久化在 `<config-dir>/mcp.json`（`0600`，跨重启复用；
  `url`/`pid` 每次启动重写），文件示例：
  `{"version":1,"url":"http://127.0.0.1:47653/mcp","token":"<64 hex>","pid":1234}`。
  协议支持标准 `initialize`/`notifications/initialized`/`tools/list`/`tools/call`/`ping`；
  `resources/list` 与 `prompts/list` 返回空表；通知 `202`，`GET /mcp` `405`，`DELETE /mcp`
  `204`。拒绝带 `Origin` 头的浏览器来源（DNS rebinding 防护），未授权/未知路径/坏 JSON 都返回
  稳定 JSON-RPC 错误，不伪造成功。
- **插件页面设置说明**：AI 助手侧栏的模型设置页顶部提供可折叠的 **Setup instructions / 设置说明**
  （`AgentSetupGuide.tsx` + `mcp-setup.ts`）：内置助手的分步模型提供方配置说明，以及外部 agent
  的 MCP 端点/发现文件/令牌导出命令/Codex 与 OpenCode 配置片段（读取 `cad_mcp_status`；
  unsupported 时显示明确不可用说明，不伪造端点）。未配置提供方时默认展开。
- **外部 agent 配置**：
  - Codex（`~/.codex/config.toml`）：
    ```toml
    [mcp_servers.yacr]
    url = "http://127.0.0.1:47653/mcp"
    bearer_token_env_var = "YACR_MCP_TOKEN"
    ```
    `export YACR_MCP_TOKEN="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' "${XDG_CONFIG_HOME:-$HOME/.config}/yacr/mcp.json")"`。
  - OpenCode 2 (`opencode.json` 的 `mcp.servers`；OpenCode 1 直接放 `mcp.<name>`)：
    ```json
    {"type":"remote","url":"http://127.0.0.1:47653/mcp","oauth":false,
     "headers":{"Authorization":"Bearer {env:YACR_MCP_TOKEN}"}}
    ```
- **状态与限制**：`cad_mcp_status` 返回 `{supported,url,token,discoveryPath,diagnostics}`（token
  仅给宿主 UI/插件读取，不写日志）；`cad_mcp_poll` 为 async + `spawn_blocking`（不阻塞 GTK 主线程），
  超时/`cad_mcp_respond` 未知 id 均显式报错。`cad_mcp_*` 在 `SHELL_ONLY_COMMANDS` 与
  `web-adapter` 里按名拒绝（Web 只读查看器不加载插件）。本轮只接线 Linux `native-below`；
  Windows/macOS/Android 的 shell 命令存在但未启动监听（`supported:false`，
  `unsupported-runtime: mcp`），运行时 **NOT VERIFIED**。未实现：stdio 传输（第三方 agent 需支持
  Streamable HTTP）、MCP 请求取消/进度通知、resources/prompts 实体、多客户端独立 domain 状态
  （同一进程共享一个 MCP domain 选择）。
- **能力边界与证据**：工具集仍是 7 个：`select_domain`、`get_camera`、`set_camera`、
  `standard_view`、`capture_view`、`sql_query`、`run_js_script`；没有每 CAD 操作单独 MCP tool。
  自动测试与验证范围见 `docs/validation-ai-agent-mcp-2026-12-16.md`；真实 OpenCode/Codex 连接、
  真实 GUI 激活与截图回路 **NOT RUN**。

## 7. 明确未实现 / 后续

- 没有外部技能文件/技能渐进披露（当前改为按域系统提示 + `cad` 脚本 API 文档）、会话重命名/导入导出、成本/用量 UI；域定义中的旧 skill 文本不再作为工具暴露。会话持久化、历史查看与编辑重发已实现。
- 浏览器 `app-web` 只读查看器不提供 Agent；Android/Windows/macOS/iOS 只有编译/契约，运行时
  **NOT VERIFIED**。
- 插件仍是应用打包内置（与 `tch` 一样不能从外部安装 UI 插件），没有 UI 插件安装/卸载界面/热重载。
- 概念域是简化体块/形式生成（无门窗、幕墙、室内或精确曲面），不是 BIM。
