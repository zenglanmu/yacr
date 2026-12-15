# AI Agent 侧栏插件（pi-ai）

状态：**已接线（2026-12-16）**。共享 React UI（`apps/desktop-ui`）里新增一个内置的 AI Agent
侧栏：点标题栏 / 导航栏的星形按钮打开，右侧停靠，形态是聊天工具（消息流、工具卡片/截图、
图片附件、模型设置）。模型引擎是 `@earendil-works/pi-ai`（1.10.0），本机默认模型路由从 dsh
的当前激活配置动态读取；首批只开放 `cad2d` 与 `concept` 两个应用域的生成接口。

> 这不是产品验收。真实模型调用、真实宿主工具链和截图见
> [`docs/validation-ai-agent-2026-12-16.md`](validation-ai-agent-2026-12-16.md)；
> 证据边界写在该文档与 `docs/compatibility.md`，不复制进 UI 文案。

## 1. 模型配置（不写死）

- 设置保存在 WebView `localStorage["yacr.agent.settings"]`；没有编译进代码的 provider / base URL /
  model / API key（有源码扫描契约测试）。
- 首次打开且没有保存配置时，调用原生 shell 命令 `cad_ai_agent_dsh_config` 读取本机 dsh：
  - 路径：`$DSH_HOME`（缺省 `~/.dsh`）下的 `patches/models.yml` 与 `.env`；
  - 解析 `llm-pi-ai` 的 providers/models/headers 和 `agent-default-model`，只接受受支持的
    受限 YAML 子集；不支持的结构给 `dsh.parse_error`，缺文件给 `dsh.models_missing`，未知激活
    模型给 `dsh.active_model_unknown`；
  - API key 先查同名进程环境变量，再查 `$DSH_HOME/.env`；缺失时只记录环境变量名诊断，不阻断
    路由展示，设置页可手动输入；
  - 返回 `defaultModel` 与全部 `providers`，前端把激活路由排在第一个，设置页可选任一路由或手填。
- 设置页字段：提供方 ID、显示名称、Base URL、模型 ID、API key（password）、上下文窗口、最大输出
  token、是否支持图像输入、从本机 dsh 读取。保存前严格校验；失败有稳定错误键。
- 安全/载体边界：原生载体（Linux/Windows/macOS/Android/iOS）的 Tauri CSP `connect-src` 增加了
  `https: http:`，允许访问用户配置的 OpenAI 兼容端点；Web 只读查看器不挂载侧栏，也不加宽其
  CSP。API key 存在 WebView 本地存储并只由设置表单/请求使用，不写日志、不作为 UI 标签。

## 2. 引擎与通用工具

- `src/agent/pi-client.ts` 是唯一 import pi-ai 运行时的模块：使用
  `@earendil-works/pi-ai/models` + 懒加载的 `api/openai-completions.lazy`，避免把官方 provider
  目录与其它 SDK 拉进入口 chunk。
- 一轮用户输入会循环执行 pi-ai 流式响应 → 校验工具参数 → 执行工具 → 回填 `toolResult`（可带
  PNG image block）→ 直到模型不再请求工具（上限 24 步）。工具调用/思考/文本增量实时投影到
  React；中止按钮用 `AbortController`。
- 通用（域无关、固定命名）core 包：`get_camera`、`set_camera`、`standard_view`、`capture_view`、
  `inspect_scene`。`capture_view` 走 `cad_capture` 返回无损 PNG + 尺寸 + 当前相机，作为“边看边改”
  的主反馈回路；`get_camera`/`set_camera` 走 `EditorInput.editor.camera` 与 `cad_set_view`。
- 工具执行与宿主交互全部在 `src/agent/cad-driver.ts`：桌面写入只返回“已入队”，驱动在每一步之后
  轮询 `cad_status` 直到可观察状态出现才发下一步（避免 owner tick 的队列顺序把 CONFIRM 放在
  点位/参数/文字/选择之前），并检查新的 `commandLog` error。新建实体 id 通过 `cad_outliner`
  前后差集获得；变换工具先选择再启动捕获工具；完成空指针/错误都作为工具错误回给模型。

## 3. 按应用域暴露接口 + 渐进式披露

- 应用域来自当前宿主/预览域（`useRenderedDomain`），每个受支持域有独立会话（消息、pi context、
  已加载包/技能）；`bim` / `mechanical` 当前是**显式未启用提示**，不伪造工具。Web 只读查看器
  不显示入口。
- 三个披露元工具始终可用：`list_tool_packs`、`load_tool_pack`、`load_skill`。初始只激活 core 包
  （相机/截图/场景读取）+ 三个元工具；域工具 schema 在该包被 `load_tool_pack` 后进入**下一次**
  模型请求，技能正文只在 `load_skill` 时返回。
- 系统提示由注册表在运行时生成：只包含域说明、域规则、包/技能的一句话索引和已加载包指导，
  **不列工具 JSON schema，也不写死具体域接口名**。新增包/工具/技能只改注册表数据。
- `commands` 包是从宿主 `cad_commands` 按共享域归属表（`commands/command-domains.ts`）过滤后
  自动生成的 `run_command` 工具，schema enum 随宿主词表变化而变化；没有词表时不生成该包。
- 首版域接口：
  - `cad2d`：`draw`（直线/多段线/矩形/圆/弧/文字/线性标注）、`edit`（列表/选择/删除/移动/
    复制/旋转/缩放/撤销/重做）、`layers`（列表/创建/设当前/显隐）；技能
    `cad2d-drawing`、`cad2d-editing`。
  - `concept`：`sketch`（闭合轮廓与辅助几何）、`massing`（`create_box_mass`、`extrude_profile`、
    `boolean_bodies`、`create_pyramid`）、`presentation`（`make_2d`、材料/涂刷、场景）、`edit`、
    `layers`；技能 `concept-massing-from-views`、`concept-materials-and-views`。
- 概念建模路径基于当前既有宿主接口：`RECTANG` 捕获 → 选择轮廓 id → `EXTRUDE` 零拾取工具 +
  `extrudeDistance` + `CONFIRM`；布尔走 `UNION/SUBTRACT/INTERSECT` 后台作业并等待实体数收敛。
  `BOX/CYLINDER/SPHERE/TORUS/CONE/WEDGE` 当前没有 typed 命令行/工具通道，未暴露；
  `PLINE` 交互工具结果恒为开放折线，不能作为拉伸轮廓（用 `draw_line closed=true` 或矩形/圆）。

## 4. 代码地图

| 路径 | 职责 |
|---|---|
| `apps/desktop-ui/src/agent/config.ts` | 设置校验/存储、dsh 发现结果映射、无硬编码路由 |
| `apps/desktop-ui/src/agent/pi-client.ts` | pi-ai 模型构建、流式事件与工具循环 |
| `apps/desktop-ui/src/agent/session.ts` | 单域会话、pi context、UI 快照/中止/重置 |
| `apps/desktop-ui/src/agent/registry.ts` | 包/技能装配、渐进式披露元工具、系统提示生成 |
| `apps/desktop-ui/src/agent/universal-tools.ts` | 固定 core 包（相机/截图/场景读取） |
| `apps/desktop-ui/src/agent/cad-driver.ts` | 异步 wire 驱动、状态轮询、错误处理 |
| `apps/desktop-ui/src/agent/domains/*` | schema helpers、2D/概念工具、编辑/图层、自动命令包、域定义与技能 |
| `apps/desktop-ui/src/agent/AgentSidebar.tsx` / `AgentChat.tsx` / `AgentSettings.tsx` / `agent.css` | React DOM 侧栏、聊天、设置与样式 |
| `crates/cad-desktop-shell/src/dsh_config.rs` | 原生 `cad_ai_agent_dsh_config`（受限 YAML/dotenv 解析 + 密钥解析） |
| 5 个 `tauri.conf.json` | `connect-src` 增加 `https: http:` 以访问可配置模型端点 |

## 5. 明确未实现 / 后续

- 没有 MCP、外部技能文件热加载、会话持久化、成本/用量 UI；技能正文内嵌在域定义中。
- 浏览器 `app-web` 只读查看器不提供 Agent；Android/Windows/macOS/iOS 只有编译/契约，运行时
  **NOT VERIFIED**。
- 概念域是简化体块/形式生成（无门窗、幕墙、室内或精确曲面），不是 BIM。
- 图片输入依赖模型配置的“支持图像输入”与模型本身能力；截图只在 `capture_view` 工具结果里作为
  PNG image block 发送。
