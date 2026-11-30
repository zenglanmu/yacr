# Linux 客户端：网格面擦除（house.skp，2026-11-30）

范围：[ADR-0106](adr/0106-mesh-face-erase.md)（`ERASE` 的 Eraser 面语义）。
本轮在真实 Linux 客户端（`app-linux`，native Wayland `native-below`）里打开本地
`house.skp`，通过 `YACR_PROBE_CAD_SCRIPT_FILE` 在真实 WebView 中执行
`scripts/lib/linux-concept/sequence.js`，用 **synthetic DOM pointer events** 点击
Follow Me 网格的一个面并执行 `ERASE`；不是 OS 鼠标，也不是像素/性能验收。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --out /tmp/opencode/linux-erase-final-20261130T144544 \
  --at 15 --readback 60 --timeout 200
```

宿主日志确认真实适配器与 presentation：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 结果（PASS）

脚本读回（`window.__yacr_cad_script`）：

```json
steps = [
  {"step":"RECTANG","before":66,"after":67,"picks":2},
  {"step":"LINE","before":67,"after":68,"picks":2},
  {"step":"followme","profile":"AcDbPolyline #67","path":"AcDbLine #68","before":68,"after":69},
  {"step":"RECTANG","before":69,"after":70,"picks":2},
  {"step":"LINE","before":70,"after":71,"picks":2},
  {"step":"followme","profile":"AcDbPolyline #70","path":"AcDbLine #71","before":71,"after":72}
]
erase = {
  "entity": 72,
  "key": "followme.wall.0.3",
  "trianglesBefore": 12,
  "trianglesAfter": 10,
  "facesBefore": 6,
  "facesAfter": 5,
  "trianglesRestored": 12,
  "cleared": true,
  "error": null
}
union = {"before":72,"after":71,"error":null,"meshRows":["AcDbSubDMesh #73"]}
```

wrapper 结论：

```text
linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me -> ERASE face + UNDO -> Union)
```

含义：

1. 点击命中的是 `followme.wall.0.3`（一个真实的面 key，不是 `mesh:edge:`）；
2. `ERASE` 后网格行仍是 entity 72，三角形 `12→10`、面 `6→5`，其余面与顶点保留；
3. 提交后会话选择为空（被擦的面 key 不残留）；
4. `UNDO` 把三角形恢复到 `12`；
5. 随后两个 Follow Me 网格仍能 `UNION` 成一个结果体（`72→71`）。

## 3. 证据边界

- **synthetic DOM pointer events**，不是 OS 鼠标；没有 evdev/XInput 路径。
- 真实 GPU（Quadro P620/Vulkan/Mailbox），但没有像素、golden、性能或帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- `house.skp` 仍是本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
- 只验证**面**擦除；边擦除/共面合并按 `mesh.erase_edges_not_implemented` 明确拒绝，
  没有“擦边自动补面”、sticky geometry 或面/边推断。
- 脚本里的零点击工具（`FOLLOWME`)在一个 tick 内重复提交时可能被推迟；证据脚本会重发同一
  选择器（幂等）后再等工具出现。这是证据 harness 的确定性处理，宿主调度本身未在本轮修改。
- 第一次点击落在三角形边附近会命中 `mesh:edge:`，脚本会换一个面内部点重试；这不是
  产品行为，而是证据脚本避免把边当成面。
