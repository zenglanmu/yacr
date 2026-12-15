# AI Agent 侧栏验证记录（2026-12-16）

实现说明见 [`docs/ai-agent-plugin.md`](ai-agent-plugin.md)。本轮是**有界本地验证**：Linux 主宿主
（X11/XWayland `native-below`，GNOME/Mutter + Quadro P620 + Vulkan，`scale=1`）上的真实窗口截图 +
合成 DOM 事件/IPC；不是产品验收，也不是其它载体或真实物理输入证据。

## 1. 自动化测试与构建

| 命令 | 结果 |
|---|---|
| `cd apps/desktop-ui && npx tsc --noEmit` | PASS |
| `cd apps/desktop-ui && npm test` | PASS（2542 passed；包含新 `agent-*.test.ts` 共 25 项） |
| `cd apps/desktop-ui && npm run build` | PASS；Vite 产出 lazy `openai-completions` chunk；仅有一条 `node:fs` 被浏览器 externalize 的警告（来自 pi-ai 的 Bun-only 分支，不可达） |
| `cargo test -p cad-desktop-shell --locked dsh_config` | PASS（7 passed：YAML 解析、默认路由、dotenv/环境变量优先级、缺 key 诊断、缺文件/未知模型、非法 YAML） |
| `cargo test -p app-linux --locked --lib the_dsh_config_command` | PASS（1 passed：命令为 host-owned、不在 `COMMAND_NAMES`/`WIRE_COMMAND_NAMES`） |
| 临时真实 home 冒烟（已删除测试文件） | PASS：`active=llmproxy/deepseek-v4.1-flash`、`providers=2`、`diagnostics=[]`；未输出密钥 |
| `cargo build -p app-linux --bin yacr --locked --features tauri/custom-protocol` | PASS |

新增前端契约测试：

- `agent-config.test.ts`：无硬编码路由、设置校验/存储、dsh 路由映射、CSP 包含 `https: http:`；
- `agent-registry.test.ts`：初始只激活 core + 元工具、prompt 不含工具 schema/域工具名、
  `load_tool_pack` 下一轮激活、`load_skill`、未知包/技能错误、按域过滤的自动 `commands` 包；
- `agent-cad-tools.test.ts`：假宿主上验证 RECTANG 两点后 CONFIRM、`create_box_mass`
  矩形→选择→EXTRUDE→extrudeDistance→CONFIRM、TEXT 的 `awaiting_text` 终止通道、LINE close、
  `capture_view`/相机往返、参数错误显式拒绝；
- `agent-pi-client.test.ts`：pi-ai faux provider 上完整工具调用回路、图片 toolResult 回填、
  无效参数变成 error toolResult。

## 2. 真实 GUI + 真实模型冒烟（合成 DOM/IPC）

运行方式：`apps/app-linux` 打开本地夹具或 `NEW`，通过既有 evidence driver
`YACR_PROBE_CAD_SCRIPT_FILE` 在真实 WebView 里用 **DOM `.click()` / React 原生 setter 事件**
驱动侧栏（`docs/react-linux-app.md` 已记录本环境 `xdotool` 点击整体不可用；这里的输入是
synthetic DOM/IPC，**不是真实鼠标**），并用 `YACR_PROBE_CAPTURE_FULL` 抓真实宿主合成窗口。
模型为 `~/.dsh` 当前激活的 `llmproxy/deepseek-v4.1-flash`，API key 由设置页发现流程载入，未打印。
截图均为本地临时产物（`/tmp/opencode/yacr-agent-test/`），未提交。

1. **cad2d：真实宿主绘制矩形 + 截图自检**
   - 打开 `fixtures/dxf/qcad-examples/example01.dxf`（原 221 实体），消息要求加载 `draw` 包、
     画 `origin [0,0], width 10, height 5` 的矩形、`capture_view`、`inspect_scene`。
   - 模型实际调用：`load_tool_pack(draw)` → `draw_rectangle`（工具结果 createdIds `[222]`）→
     `capture_view`（964×639）→ `inspect_scene` → `set_camera`（修正 orthographic scale 语义）→
     `capture_view` 两次；宿主最终 `entityCount=222`、`AcDbPolyline #222`、无错误，模型在最终
     回答中如实报告初始视图过小及相机语义。截图 `e2e.png`（1400×900）确认侧栏、工具卡片与画面。
2. **concept：NEW + 概念域体块（RECTANG + EXTRUDE 真实内核）**
   - 宿主 `NEW` 建空文档，`cad_set_application_domain concept`；消息要求加载 `massing` 包、
     `create_box_mass(origin=[0,0], width=20, depth=12, height=9)`、`standard_view isometric`、
     `capture_view`。
   - 模型调用：`load_tool_pack(massing)` → `create_box_mass` → `standard_view` → `capture_view`
     → `set_camera`（放宽 FOV 到 1.0）→ `capture_view`；宿主 outliner：
     `AcDbPolyline #1` 轮廓 + `AcDb3dSolid #2` 实体，`entityCount=2`，`view.mode=3d`，无错误。
     截图 `concept-e2e.png` 确认侧栏、概念域菜单/托盘与等轴测体块。
3. **图片输入 → 2D 复刻（合成简单平面图）**
   - 用 Python/PIL 生成 480×320 的简单平面图（外矩形 + 带门洞的竖向隔墙 + 一条短横墙），经
     侧栏文件输入以 `File`/`DataTransfer` + `change` 事件真实走 `FileReader` 附件路径。
   - 模型（视觉）调用：`list_tool_packs` → `load_skill(cad2d-drawing)` → `load_tool_pack(draw)`
     → `standard_view top` → `inspect_scene` → `draw_rectangle` + `draw_polyline` + `draw_line`
     → 多次 `capture_view`/`set_camera` → `inspect_scene`。宿主最终 3 个实体：`AcDbPolyline #1`
     （外矩形）、`AcDbPolyline #2`（隔墙+短横墙）、`AcDbLine #3`（隔墙下段），`entityCount=3`，
     无错误；截图 `image-e2e.png` 确认几何与参考图布局一致。模型自我标注为按比例估算。
4. **模型设置 UI**
   - 合成 `.click()` 打开侧栏设置：8 个字段均从保存的 dsh 路由填充（`llmproxy` / `LLM Proxy` /
     `https://llmproxy.snakeheartgo.top:18443/v1` / `deepseek-v4.1-flash` / 1048576 / 131072 /
     vision 勾选；密码框显示为掩码符号，不记录值）；截图 `settings-e2e.png`。

## 3. 未验证 / 基线观察

- **NOT RUN / NOT VERIFIED**：网上建筑三视图的完整概念复刻（只做了真实体块的简单概念实验与
  合成平面图 2D 复刻）；`bim`/`mechanical` Agent 域；Windows/macOS/Android/iOS/Web 运行时；
  真实物理鼠标/键盘、独立 Xorg、其它 WM/合成器、DPR/多显示器、性能；真实图像模型大规模质量。
- 合成 DOM/IPC 驱动路径只证明 UI/工具/宿主接线，不等同于人工交互体验验收；截图是真实宿主
  全窗合成，但仍属有界环境证据。
- 观察到两项**非本轮改动引起**的基线门禁问题（未在本轮修复）：
  - `scripts/check-i18n.py` 在 `apps/app-linux/src/gtk_bridge/stacking_regression.rs` 因文件内
    多于一个尾部 `#[cfg(test)]` 直接失败；本轮用等价的 JS 字面量扫描确认 63 个 `t()` 键和 66 个
    `agent.*` 键在中英文目录中成对存在、占位符一致、无硬编码 CJK。
  - `cargo test -p cad-desktop-shell --locked` 的 `wire_goldens.rs::cad_status_wire_matches_the_pinned_fixtures`
    失败：HEAD 源码含 `dynMode`/`dynamicPrompt`，但夹具 `cad_status_probe_mode.json` 缺失这两个字段；
    与本次新增 shell 命令无关，未改夹具。新增 dsh 测试与 Linux dispatch 测试均通过。
