<p align="right">
  <a href="./README.md"><img src="./assets/flags/us.svg" width="16" align="absmiddle" alt="EN" /> EN</a>
  &nbsp;·&nbsp;
  <a href="./README.pt-BR.md"><img src="./assets/flags/br.svg" width="16" align="absmiddle" alt="PT-BR" /> PT-BR</a>
  &nbsp;·&nbsp;
  <a href="./README.ja.md"><img src="./assets/flags/jp.svg" width="16" align="absmiddle" alt="日本語" /> 日本語</a>
  &nbsp;·&nbsp;
  <img src="./assets/flags/cn.svg" width="16" align="absmiddle" alt="中文" /> <strong>中文</strong>
</p>

# wgpu-voxel-arpg-core

**纯 Rust + `wgpu` 24 编写的模块化 Cube World 风格体素 ARPG 核心引擎，专为 8 GB 内存与核显（Intel HD 630）稳定 60 FPS 优化。**

![wgpu-voxel-arpg-core preview](assets/preview.png)

- `crates/world_sim` — 确定性区块生成、生物群系、物理与战斗系统
- `crates/voxel_mesh` — Greedy Meshing 贪婪网格合并与顶点环境光遮蔽
- `crates/net_proto` — 基于 `lz4_flex` 压缩的联机二进制协议
- `crates/client_render` — `wgpu` 24 渲染管线、`winit` 窗口、`cpal` 音频与 UI

```bash
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo run --release
```

## 开源协议

[MIT](LICENSE)
