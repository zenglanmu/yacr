# AI Agent MCP 验证记录（2026-12-16）

实现说明见 [`docs/ai-agent-plugin.md`](ai-agent-plugin.md) §6 与
[`docs/commands.md`](commands.md)（MCP bridge commands）。本轮实现的是把 AI Agent 现有 7 个工具
（`select_domain`、`get_camera`、`set_camera`、`standard_view`、`capture_view`、`sql_query`、
`run_js_script`）通过本地 **MCP Streamable HTTP** 端点暴露给第三方 agent（OpenCode、Codex 等）；
宿主 loopback 监听器把 JSON-RPC 请求经 `cad_mcp_poll`/`cad_mcp_respond` 长轮询交给 WebView
插件，插件复用同一 `AgentRegistry` / `AgentToolContext`，没有新增第二套 CAD 写路径。

## 1. 自动化测试与构建

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-desktop-shell mcp:: --lib --locked` | PASS（6 passed）：默认 unsupported 拒绝、`mcp.json` `0600` + token/url/pid、401/403(Origin)/405/202、长轮询 round-trip、无插件 `mcp.bridge_unavailable`、token 跨启动稳定与 `mcp.port_fallback`、shutdown 唤醒等待者 |
| `cargo check -p app-linux --all-targets --locked` | PASS（`cad_mcp_poll` async + `spawn_blocking`；Linux `native-below` 启动/退出接线） |
| `cd apps/desktop-ui && npm test` | PASS（2568 passed；含 `agent-mcp.test.ts` 7 项：initialize/协议协商、通知无响应/错误码、tools/list 7 工具、select_domain + sql_query + 未知工具、`cad_mcp_status` 解析与 Codex/OpenCode 配置片段、插件轮询 loop 响应 `tools/list`、unsupported 时不轮询；以及 `agent-plugin.test.ts` 激活期 `invoke`/`sql` 传递） |
| `bash scripts/build-ai-agent-plugin.sh` | PASS（插件单文件 bundle 含 `mcp-server.ts`/`mcp-loop.ts`） |
| `cd plugins/ai-agent && npm run check` | PASS（`tsc --noEmit` + `build.mjs`；`node_modules` 由 `scripts/link-plugin-deps.mjs` 链接 `apps/desktop-ui/node_modules`） |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `check-architecture.py` / `check-i18n.py` | PASS（i18n 4647 keys，新增 `agent.settings.guide.*` 中英文键集一致；React 静态键引用通过） |

契约边界（测试覆盖了什么）：

- `crates/cad-desktop-shell/src/mcp/tests.rs`：HTTP 解析/鉴权/Origin 拒绝、通知 202、GET 405、
  JSON-RPC 请求经 plugin poll/respond 返回、未知 id/非法响应拒绝、发现文件权限与内容、
  端口冲突回退诊断、shutdown。
- `apps/desktop-ui/test/agent-mcp.test.ts`：MCP JSON-RPC 处理（`initialize` 协商、
  `notifications/initialized`、`ping`、`tools/list`、`tools/call`、`resources/list`、
  `prompts/list`、未知方法/参数/工具错误）、与内置 registry 相同的 7 个工具名、
  `select_domain` 会话域状态、`sql_query` 走共享 SQL lane、插件轮询循环只在
  `supported:true` 时启动并回写 `cad_mcp_respond`。
- `apps/desktop-ui/test/agent-plugin.test.ts`：ui 插件 loader 在 `activate(host)` 传入宿主
  `invoke` 与共享 SQL lane。
- 插件设置页 `AgentSetupGuide.tsx` 渲染内置助手设置步骤与 MCP 端点/发现文件/令牌导出/Codex/
  OpenCode 配置片段（读取 `cad_mcp_status`，unsupported 时显式说明）；纯解析/片段生成由
  `agent-mcp.test.ts` 覆盖，真实 UI 渲染仍属 NOT RUN。

## 2. 未验证 / NOT RUN

- **真实第三方 agent 连接：NOT RUN**。未在本机启动 OpenCode 或 Codex 连接
  `http://127.0.0.1:47653/mcp`，也未做真实模型的 MCP 工具调用（`run_js_script`/截图回路）；
  已运行的是 Rust 传输层与 TS JSON-RPC/工具契约测试。文档中的 Codex/OpenCode 配置片段来自
  其公开文档，未在本地客户端实测。
- **真实 GUI 下的插件启动与 MCP 长轮询：NOT RUN**。`npm run build` 未重新启动真实 `app-linux`
  进程验证页面里的 WebView 插件确实启动 `cad_mcp_poll`（`cargo check` + 前端契约 + 插件构建已通过）；
  本轮也未采集 DOM/截图/真实模型证据。
- **其他载体**：Windows/macOS/Android 注册了 `cad_mcp_*` shell 命令但未启动监听（默认
  `supported:false` / `unsupported-runtime: mcp`）；Web 只读查看器不加载插件、`web-adapter`
  按名拒绝。均只做了静态/契约层面覆盖，运行时 **NOT VERIFIED**。
- 未实现（明确边界）：stdio 传输（客户端需支持 Streamable HTTP）、MCP 取消/进度通知、
  resources/prompts 实体、每客户端独立 domain 状态（同一应用进程共享一个 MCP domain 选择）、
  MCP 工具结果与截图的大型 payload 分片。


## 4. 插件设置页可见 + 浮动窗体（2026-12-16）

- **设置 > 插件可见**：`PluginStatusFrame` 新增 `uiPlugins`（仅受支持载体填充内置 `ai-agent` 行，
  与解码器 `plugins` 分开，不参与 `activeDecoder` 单选）；`OptionsPlugins.tsx` 增加独立“界面插件”
  只读分组（`UiPluginRowItem`，无 radio/启用/卸载动作）；`plugin-manager.ts` 严格解析可选
  `uiPlugins`（非法行拒绝 `plugin.status_invalid`）。
- **浮动窗体**：`PluginSidebar.tsx` 桌面分支改用共享 `FloatingWindow`
  （`container="viewport"`、`axes="both"`、`dragHandle=".agent-sidebar__head"`），插件
  `agent.css` 提供 `.agent-float` 与 east/south/southeast 拖拽手势；`layout/agent-window.ts`
  给出默认右侧位置与 320×320..900 宽限值；`Workspace` 桌面不再保留侧栏 flex 列
  （`.native-input` 矩形不变），紧凑布局仍保留右侧 overlay sheet。

本轮重新运行：

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-ui-core plugins:: --locked` | PASS（12 passed；含 `supported_frame_lists_the_bundled_ui_plugin_outside_the_decoder_list`） |
| `cargo test -p cad-desktop-shell plugins:: --locked` | PASS |
| `cd apps/desktop-ui && npm test` | PASS（2572 passed；含 `agent-window.test.ts` 2 项与 `plugin-manager.test.ts` / `options-plugins.test.ts` 的 `uiPlugins` 契约） |
| `bash scripts/build-ai-agent-plugin.sh` + `cd plugins/ai-agent && npm run check` | PASS |
| `python3 scripts/check-i18n.py` / `check-file-size.py` / `check-file-naming.py` / `check-architecture.py` | PASS（4652 keys；新增 `plugins.uiPlugins*` 与 `agent.drag_hint`/`agent.resize` 中英文一致） |

**NOT RUN**：真实 GUI 的窗口拖动/双轴缩放交互、关闭重开位置恢复、设置 > 插件页真实渲染与截图
（本轮只有几何纯函数、源码接线断言与 i18n/构建验证）；Windows/macOS/Android/Web 运行时 **NOT VERIFIED**。


## 5. 内置插件列表改为 manifest 自动派生（2026-12-16）

- 每个插件目录声明 `plugin.json`（`plugins/tch/plugin.json`、`plugins/ai-agent/plugin.json`，
  两个插件子模块各自提交并推送到远端）；`scripts/sync-bundled-plugins.py` 扫描
  `plugins/*/plugin.json` 生成 `crates/cad-ui-core/src/session/plugins/bundled.json`，由
  `cad-ui-core` `include_str!` 嵌入。
- Rust 插件管理中移除 `BUILTIN_PLUGIN`/`AI_AGENT_PLUGIN` 名称/id 常量：默认解码器、保留 id、
  内置解码器行、`uiPlugins` 行都由 manifest 生成；`cad-desktop-shell` 的 status/enable/uninstall/
  read_entry 改用 `is_bundled_decoder` / `is_bundled_plugin`。
- `apps/desktop-ui/package.json` 的 `build:plugins` 先运行同步脚本；新增
  `test/bundled-plugins.test.ts` 校验生成文件与 `plugins/*/plugin.json` 一致，并断言 Rust 插件管理
  不再硬编码 `tch`/`ai-agent` 元数据。

本轮重新运行：

| 命令 | 结果 |
|---|---|
| `python3 scripts/sync-bundled-plugins.py` / `--check` | PASS（2 plugins：ai-agent ui、tch decoder） |
| `cargo test -p cad-ui-core plugins:: --locked` | PASS（12 passed） |
| `cargo test -p cad-desktop-shell plugins:: --locked` | PASS（9 passed） |
| `cd apps/desktop-ui && npm test` | PASS（含 `bundled-plugins.test.ts` 2 项） |
| `python3 scripts/check-i18n.py` / `check-file-size.py` / `check-file-naming.py` / `check-architecture.py` | PASS |

**NOT RUN**：真实 GUI 设置页渲染；新增第三个插件目录的完整加载/构建链路（list manifest 会自动包含，但
UI 插件加载器目前仍按打包路径加载已存在的 UI 插件）；其它载体运行时 **NOT VERIFIED**。


## 6. 移除 token 与发现文件（2026-12-16）

- 本地 MCP 端点改为**无 token、无发现文件**：仅绑定 `127.0.0.1`，默认
  `http://127.0.0.1:47653/mcp`（`YACR_MCP_PORT` 覆盖，占用时回退临时端口并在
  `cad_mcp_status.diagnostics` 记 `mcp.port_fallback`，设置页显示实际 URL）；仍拒绝浏览器
  `Origin` 头（DNS rebinding 防护）。`McpStatusFrame` 改为 `{supported,url,diagnostics}`；
  `cad-desktop-shell` 移除 uuid 依赖。
- 插件设置页的 MCP 说明改为显示端点 URL 与无 token 的 Codex/OpenCode 配置片段，复制给其它
  agent 即可；移除令牌导出/发现文件行。
- 本轮重新运行：`cargo test -p cad-desktop-shell mcp:: --lib --locked`（6 passed，含无鉴权
  通知 202、Origin 403、GET 405、DELETE 204、round-trip、无插件 unavailable、端口回退、shutdown）、
  `cargo check -p app-linux --all-targets --locked`、`cd apps/desktop-ui && npm test`、
  `cd plugins/ai-agent && npm run check`、插件构建与 `check-i18n.py`/`check-file-size.py`/
  `check-file-naming.py`/`check-architecture.py`。
- **NOT RUN**：真实 OpenCode/Codex 连接、真实 GUI 设置页渲染与屏幕截图；其它载体运行时
  **NOT VERIFIED**。
