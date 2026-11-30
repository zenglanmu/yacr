# Linux 客户端：house.skp 概念域 Follow Me + Union（2026-11-30）

本轮按用户要求**不再用 Web 部署包做验收**，改在真实 Linux 客户端
（`app-linux`，native Wayland `native-below`）上打开本地 `house.skp`，通过客户端
自己的 `YACR_PROBE_CAD_SCRIPT_FILE` 注入一段脚本，在真实 WebView 里调用
`cad_status`/`cad_outliner`/`cad_command`，并用 **synthetic DOM pointer events**
在 `.native-input` 上完成取点。它不是 OS 鼠标事件；证据边界见文末。

## 1. 运行

```bash
# 构建（内嵌 apps/desktop-ui/dist）
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

# 真实 Wayland 会话（GNOME/Mutter + Quadro P620）
WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --out /tmp/opencode/linux-concept-20261130T113002 \
  --at 15 --readback 60 --timeout 120
```

- 二进制：`target/release/yacr`（141 MB，release + custom-protocol）。
- 文档：`scripts/lib/linux-concept/sequence.js`；wrapper：
  `scripts/linux-concept-evidence.sh`。
- 输入 SKP：`fixtures/skp/house.skp`（2,237,796 B，SHA-256
  `9cd2689df7c1bf0d1ce0d496e4e83c9367abab6d8ff3e21dc9bb8162e982dd30`）。
  该文件是操作者提供的本地样本，**未入库**（`.gitignore`）且不在 fixture manifest；
  原因见 `fixtures/skp/SOURCE.md`：内含第三方几何与嵌入纹理，再分发许可未确认。

## 2. 结果（PASS）

宿主日志确认真实适配器与真实 presentation：

```text
[probe] status backend=Some("vulkan") adapter=Some("Quadro P620") size=1012x689
present_mode=Some("Mailbox") ... error=None
```

脚本读回（host log 的 `window.__yacr_cad_script`）：

```json
base = {"label":".../fixtures/skp/house.skp","count":66,"domain":"concept","error":null}
steps = [
  {"step":"RECTANG","before":66,"after":67,"picks":2,"error":null},
  {"step":"LINE","before":67,"after":68,"picks":2,"error":null},
  {"step":"followme","profile":"AcDbPolyline #67","path":"AcDbLine #68","before":68,"after":69},
  {"step":"RECTANG","before":69,"after":70,"picks":2,"error":null},
  {"step":"LINE","before":70,"after":71,"picks":2,"error":null},
  {"step":"followme","profile":"AcDbPolyline #70","path":"AcDbLine #71","before":71,"after":72}
]
union = {"before":72,"after":71,"error":null,"meshRows":["AcDbSubDMesh #73"]}
```

wrapper 结论：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> Union)
```

含义：Linux 客户端真的打开了 SKP（66 个预览实体）；域切换写入 `concept`；两次
Follow Me 各生成一个 `AcDbSubDMesh`；选中两个新网格后 `UNION` 把两个操作数替换为
一个结果体（实体 `72→71`，网格行 `2→1`），无 error。取点前关闭了 object snap
（`OSNAP` 由 `cad_status.snapEnabled` 决定，不盲切），否则导入房屋的存储边会把第二个
轮廓角点吸附到不同深度、变成非平面轮廓。

## 3. 边界

- **不是 OS 鼠标**：脚本在 WebView 内 dispatch `pointermove/pointerdown/pointerup`
  到 `.native-input`，走真实 pointer lane 与 native host，但没有经过 evdev/XInput；
  不能据此宣称“真实鼠标手势”验收。
- 渲染是真实 GPU（Quadro P620/Vulkan/Mailbox）；本轮没有做像素、golden、性能或
  帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- `house.skp` 是 `skpwright` 预览导入（66 实体、`Partial`），不是 SketchUp/Trimble
  语义或产品验收；没有保存/重开、没有 `.ymodel` 往返。
- Follow Me 结果是非精确 `AcDbSubDMesh`；Union 只验证“两个网格 → 一个结果体”的
  命令路径，没有体积/拓扑逐项校验。
- Web 的 `scripts/web-ui-concept-case.cjs` 仍是独立的浏览器用例（`--case concept`）；
  它不再是本轮 Linux 验收的证据来源。
