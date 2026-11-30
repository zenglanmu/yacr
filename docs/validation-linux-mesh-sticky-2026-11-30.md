# Linux 客户端：粘性边拓扑（house.skp，2026-11-30）

范围：[ADR-0110](adr/0110-sticky-edge-topology.md)（新线切分被穿过的共面边）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`；
`YACR_PROBE_CAD_SCRIPT_FILE` 执行 `scripts/lib/linux-concept/sticky.js`。点击是
**synthetic DOM pointer events**，不是 OS 鼠标。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh --sequence sticky \
  --out /tmp/opencode/linux-sticky2-20261130T191538 \
  --at 15 --readback 60 --timeout 260
```

宿主日志：

```text
[probe] bridge wayland presenter ready generation=1 backend=vulkan
adapter=Quadro P620 device_type=discrete_gpu present_mode=Mailbox
```

## 2. 场景

概念域、top view、`OSNAP` 关闭：

1. 画一条横线 `(0.30,0.55) → (0.60,0.55)`；
2. 画一条竖线 `(0.45,0.45) → (0.45,0.65)`，穿过横线内部；
3. 读回所有 `AcDbLine` 行的 `start`/`end`，找出现两次的共同端点。

## 3. 结果（PASS）

```json
steps = [
  {"step":"LINE","before":66,"after":67},
  {"step":"LINE","before":67,"after":69}
]
sticky = {
  "lines": 3,
  "endpoints": [
    [[1.486814,4.10899,0], [3.800704,4.10899,0]],
    [[3.800704,4.10899,0], [6.114593,4.10899,0]],
    [[3.800704,5.07311,0], [3.800704,3.144869,0]]
  ],
  "shared": ["3.800704,4.108990,0.000000"]
}
```

wrapper：

```text
linux-concept-evidence: PASS (house.skp -> concept -> crossing LINE splits the crossed LINE)
```

含义：第二条线提交后实体数从 67 到 69（新线 + 被切线的净 +1）；被穿过的横线变成
`[1.486814,4.10899]→[3.800704,4.10899]` 与 `[3.800704,4.10899]→[6.114593,4.10899]` 两段，
两段共享交点 `(3.800704, 4.108990)`；新竖线保持一条、端点仍是 `y=5.07311/3.144869`。
交点没有落在任何端点，所以是真正的粘性切分。

## 4. 边界

- **synthetic DOM pointer events**，不是 OS 鼠标；真实 GPU（Quadro P620/Vulkan/Mailbox），
  没有像素/golden/性能/帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- 本轮 Linux 证据只构造了 **LINE-LINE** 切分。**网格特征边**切分由 Rust 契约
  （`cad-mesh-edit` 的 `split_edge_at`：闭合边 +2 三角形仍闭合、边界边 +1、端点/偏离/
  非流形拒绝）与 `cad-app` 契约（立方体顶边：顶点 8→9、三角形 12→14、仍闭合、体积 8）
  覆盖；没有在同一次 Linux 运行里构造网格交点。
- 交点必须落在两条线段内部（端点交汇不算切分，避免零长度半段）；非共面/不相交/非流形边
  不切；新线自身不自动打断；线实体不并入网格，已有线的显示属性不复制。
- `house.skp` 仍为本地样本（`.gitignore`，再分发许可未确认），导入是 `Partial` 预览。
