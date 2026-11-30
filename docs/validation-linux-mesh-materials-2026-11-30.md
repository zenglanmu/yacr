# Linux 客户端：文档纹理库读取（house.skp，2026-11-30）

范围：[ADR-0111](adr/0111-texture-library-read.md)（`cad_textures`）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`；
`YACR_PROBE_CAD_SCRIPT_FILE` 执行 `scripts/lib/linux-concept/materials.js`。本读取不需要点击；
点击/输入仍是 synthetic DOM 的证据边界（本轮未使用）。

## 1. 运行

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh --sequence materials \
  --out /tmp/opencode/linux-materials-20261130T194912 \
  --at 15 --readback 50 --timeout 200
```

宿主日志确认 `adapter=Quadro P620`、`backend=vulkan`、`present_mode=Mailbox`（同前几轮）。

## 2. 结果（PASS）

```json
base = {"label":".../fixtures/skp/house.skp","count":66,"domain":"concept"}
textures = {
  "textures": [
    {"key":"11344278721752b123ad00365222cbd6.jpg","bytes":17984},
    {"key":"37add82e84d86941cc56e94dd456772b.jpg","bytes":16975},
    {"key":"52c1a2319ceb6e9e1252c3ed80352939.jpg","bytes":50990},
    {"key":"57e94ab7f6dc45651402088c10230e7f.jpg","bytes":1820445}
  ],
  "total": 4,
  "truncated": false
}
materials = {"materials":[],"total":0,"truncated":false}

linux-concept-evidence: PASS (house.skp -> cad_textures library read)
```

含义：SKP 连接器确实把 4 张嵌入 JPEG 存进了文档纹理库；`cad_textures` 读回真实的 key 与
字节数，没有解码/伪造；`cad_materials` 此时为空（还没有人创建材质行）。

## 3. 边界

- 只验证**读取**。没有材质行引用纹理、没有 `PAINT` 把纹理赋给实体/面、没有 UV 生成、
  没有逐面纹理 fragment。
- 没有独立**纹理文件导入**命令；这 4 张纹理来自 `house.skp` 的模型导入。浏览器/其它载体
  的 seam 行为按 `unsupported-runtime: textures` 契约，未在本轮真机运行。
- 没有像素/golden/性能断言；真实 GPU 只用于宿主运行。
- `house.skp` 仍为本地样本（`.gitignore`，再分发许可未确认）。
