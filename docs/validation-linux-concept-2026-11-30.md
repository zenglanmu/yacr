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

## 2. 结果（PASS，2026-11-30 21:30 复跑）

同一脚本现在覆盖：Follow Me 三体（其中一体用于共面边合并）、两面擦除、共面边擦除、
`LINE` 切面、闭合 `LINE` 环建面 + `PAINT`、以及只对两个 Follow Me 体做 `UNION`。
运行目录：`/tmp/opencode/linux-concept-retry-20261130T220529`。

```text
linux-concept: union={"pair":[72,75],"before":77,"after":76,"error":null,
  "operandsGone":true,"newRowIds":[79],"resultId":79,
  "meshRows":["AcDbSubDMesh #69","AcDbSubDMesh #79"]}
linux-concept: edge={"entity":69,"facesBefore":10,"facesAfter":9,
  "trianglesBefore":20,"trianglesAfter":20,"facesRestored":10,"cleared":true,"error":null}
linux-concept: split={"entity":75,"facesBefore":6,"facesAfter":7,
  "trianglesBefore":12,"trianglesAfter":16,"error":null}
linux-concept: loop={"entity":83,"faces":1,"triangles":1,"entityRows":4}
linux-concept: paint={"entity":83,"faceKey":null,"material":"Red"}

linux-concept-evidence: PASS (house.skp -> concept -> 2x Follow Me ->
  LINE split/loop face+paint -> ERASE face/edge + UNDO -> Union)
```

含义：

- `UNION` 只选中两个 Follow Me 体（`#72`/`#75`），两者都从 outliner 消失、恰好新增一个
  结果行 `#79`；第三步 sweep 的 `#69` 从未参与、原样保留（`operandsGone=true`、
  `newRowIds=[79]`）。这不是“网格行 2→1”的全局计数。
- 共面边擦除：`#69` 的面 10→9、三角形数不变、`UNDO` 后面数回到 10（一个事务/一步撤销）。
- `LINE` 切面：`#75` 面 6→7、三角形 12→16；闭合 `LINE` 环建一个 1 面/1 三角形的开放面，
  `PAINT Red` 成功。
- 宿主日志仍是 Vulkan + `Quadro P620` + `Mailbox`；本轮没有像素/性能断言。

**观测到的工具启动重试**：合成脚本在一个提交命令之后立即发下一个零起点工具时，第一次
`BeginDraw` 可能不生效（`cad_status.tool` 保持 `null`）；同一工具再发一次即正常。真实用户
点击通常间隔多个 pump，但脚本节奏更紧。证据 harness 因此对 `RECTANG`/`LINE`/`FOLLOWME`
的启动做一次幂等重发，并在 `steps` 里记录 `... start retried`——每次都如实记录，不把第一次
当作成功。本轮 `RECTANG` 在共面边擦除后重试 1 次，`FOLLOWME` 启动也重试过 1 次。

**边选择高亮**：选中 `mesh:edge:` 不再产生 `highlight.face-missing`（那会把面覆盖层的缺失
标成 `Missing`，抬成宿主错误横幅）。现在记 `highlight.edge-unsupported`（`Partial`）：边
本身已解析，本构建不画边覆盖层。契约测试
`cad-scene::highlight::tests::a_mesh_edge_selection_is_a_partial_gap_not_a_missing_face`。

## 3. 边界

- **不是 OS 鼠标**：脚本在 WebView 内 dispatch `pointermove/pointerdown/pointerup`
  到 `.native-input`，走真实 pointer lane 与 native host，但没有经过 evdev/XInput；
  不能据此宣称“真实鼠标手势”验收。
- 渲染是真实 GPU（Quadro P620/Vulkan/Mailbox）；本轮没有做像素、golden、性能或
  帧时间断言。
- 只覆盖 Linux Wayland `native-below`；Windows、macOS、Android、Web **NOT RUN**。
- `house.skp` 是 `skpwright` 预览导入（66 实体、`Partial`），不是 SketchUp/Trimble
  语义或产品验收；没有保存/重开、没有 `.ymodel` 往返。
- Follow Me 结果是非精确 `AcDbSubDMesh`；Union 只验证“两个指定操作数 → 一个结果行、第三个
  body 不动”的命令路径，没有体积/布尔正确性或拓扑逐项校验。
- 边选择没有可见覆盖层（`highlight.edge-unsupported`，`Partial`）；框选/边高亮的像素效果
  NOT VERIFIED。
- Web 的 `scripts/web-ui-concept-case.cjs` 仍是独立的浏览器用例（`--case concept`）；
  它不再是本轮 Linux 验收的证据来源。
