# AI Agent 插件验证记录（2026-12-16）

实现说明见 [`docs/ai-agent-plugin.md`](ai-agent-plugin.md)。本条记录的是**插件式重构后**的
有界本地验证：AI Agent 源在 `plugins/ai-agent`，构建为独立的 `plugins/ai-agent.js` +
`ai-agent.css`，模型配置保存在运行时 `<config-dir>/plugins/ai-agent/config.json`，源码与打包
产物不含模型配置。旧的内置 `src/agent/` 侧栏验证与截图属于重构前结构，不作为本轮证据。

## 1. 自动化测试与构建

| 命令 | 结果 |
|---|---|
| `cd apps/desktop-ui && npm test` | PASS（2550 passed；含 tsc 宿主 + `plugins/tch` + `plugins/ai-agent` 类型检查，以及 `agent-*.test.ts` 与新增 `agent-plugin.test.ts`） |
| `cargo test -p cad-platform plugins:: --locked` | PASS（8 passed；含 config 原子读写、`config.json` 仅配置目录不进入安装插件扫描） |
| `cargo test -p cad-desktop-shell plugins::tests --locked` | PASS（9 passed；含 `cad_plugin_config_read/write` 往返、`0600` 权限、超限/非法 id、`dom-canvas` 与无 store 拒绝） |
| `cargo test -p app-linux --locked --lib every_plugin_command_is_host_owned_and_routed_on_both_carriers` | PASS（7 个插件命令在 Linux 双载体路由、不进入 `COMMAND_NAMES`/`WIRE_COMMAND_NAMES`） |
| `cd apps/desktop-ui && npm run build` | PASS；`build:plugins` 产出 `public/plugins/{tch,ai-agent}.js`，Vite 产出 `dist/plugins/{ai-agent.js,ai-agent.css,tch.js}` |
| `bash scripts/build-ai-agent-plugin.sh` | PASS；单一 ESM bundle；脚本内的旧 localStorage 配置键守卫通过 |
| `cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol` | PASS（有界本地，release 构建完成） |
| `python3 scripts/check-file-size.py` / `check-file-naming.py` / `check-architecture.py` | PASS |
| `python3 scripts/test-package-linux-release.py` | PASS（23 tests） |

新增/更新的前端契约测试：

- `agent-plugin.test.ts`：UI 插件 ABI v1 校验、侧栏贡献 store 注册/重复拒绝/开合互斥、loader 注入
  style+module 一次并激活、非法全局/失败激活拒绝、插件配置 wire 解析、插件命令归属镜像与宿主
  `DOMAIN_COMMANDS` 逐域集合相等、宿主源码不再内嵌 Agent 侧栏实现；
- `agent-config.test.ts`：插件配置文件序列化/解析（缺省/损坏/版本不符为 `null`）、宿主+插件源码
  无硬编码模型路由与旧 localStorage 键、插件配置命令在 shell-only 路由表中；dsh 路由映射；
  Tauri CSP 包含 `https: http:`；
- `agent-registry.test.ts` / `agent-cad-tools.test.ts` / `agent-pi-client.test.ts`：渐进式披露、
  按域生成的命令包、工具捕获链与 pi-ai 工具回路（离线 faux provider）。

## 2. 真实 GUI + 真实模型冒烟（合成 DOM/IPC）

环境：Linux `app-linux`（X11/XWayland `native-below`，GNOME/Mutter + Quadro P620 + Vulkan，
`scale=1`，窗口默认最大化 1920×1011）。通过 `YACR_PROBE_CAD_SCRIPT_FILE` 在真实 WebView 里用
合成 DOM `.click()` / 原生 setter 事件驱动（本环境 `xdotool` 点击不可用；**不是真实鼠标**）
并对真实宿主执行 IPC。配置根使用隔离的 `XDG_CONFIG_HOME=/tmp/opencode/yacr-agent-plugin-test/xdg`，
不触碰用户真实配置；API key 未打印/未记录。

1. **插件加载**：页面脚本列表包含 `plugins/tch.js` 与 `plugins/ai-agent.js`，样式表包含
   `plugins/ai-agent.css`；`globalThis.__YACR_UI_PLUGIN_AI_AGENT__` 为 object，
   `__YACR_REACT__`/`__YACR_JSX_RUNTIME__` 已由宿主暴露；标题栏/导航栏出现“AI 助手”开关。
2. **设置与插件配置写入**：打开侧栏时因无配置文件自动进入设置页；点击“读取本机 dsh”后表单填入
   本机 active route；点击“保存”关闭设置页并通过 `cad_plugin_config_read` 读回：
   `version: 1`，`model.providerId=llmproxy`、`baseUrl=https://llmproxy.snakeheartgo.top:18443/v1`、
   `model=deepseek-v4.1-flash`、`contextWindow=1048576`、`maxTokens=131072`、`input=["text","image"]`
   （key 以 `***` 脱敏打印）。文件实际位于
   `<XDG_CONFIG_HOME>/yacr/plugins/ai-agent/config.json`，大小 401 B、权限 `0600`。
3. **真实模型请求**：复用插件配置（不再使用 localStorage），发送“请只回复：插件已就绪”，
   收到助手回复“插件已就绪”，侧栏模型标签为 `llmproxy/deepseek-v4.1-flash`。
4. **打包产物边界**：构建后的 `apps/desktop-ui/public/plugins/ai-agent.js`（以及 `dist` 内同文件）
   不含旧 `yacr.agent.settings` 标记；源码契约测试禁止宿主与插件源码出现模型路由/密钥字面量；
   模型配置只存在于运行时的插件配置文件。

脚本与日志在本地临时目录 `/tmp/opencode/yacr-agent-plugin-test/`（已忽略，未提交）。

## 3. 未验证 / 基线观察

- **NOT RUN / NOT VERIFIED**：插件式重构后的完整 GUI 工具回路（画矩形/概念体块/截图自检）与视觉
  截图——本轮真实模型冒烟只覆盖插件加载、配置读取/写入与一次文字回复；工具链路由离线契约测试覆盖，
  重构前的完整工具回路证据不冒充本轮产品验收。`bim`/`mechanical` Agent 域；Windows/macOS/Android/
  iOS/Web 运行时；真实物理鼠标/键盘、独立 Xorg、其它 WM/合成器、DPR/多显示器；Flatpak 安装运行；
  全量 workspace 测试/门禁（本轮只运行上述范围）。
- 观察到两项**非本轮改动引起**的既有基线门禁问题（未在本轮修复）：
  - `scripts/check-i18n.py` 在 `apps/app-linux/src/gtk_bridge/stacking_regression.rs` 因文件内多于
    一个尾部 `#[cfg(test)]` 直接失败；本轮确认中英文目录键集/占位符一致且新增插件文案无硬编码 CJK。
  - `cargo test -p cad-desktop-shell --locked` 的 `wire_goldens.rs` 夹具缺失
    `dynMode`/`dynamicPrompt`（继承自此前记录），本轮未改夹具。
