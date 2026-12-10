<p align="right">
  <a href="./README.md"><img src="./assets/flags/us.svg" width="16" align="absmiddle" alt="EN" /> EN</a>
  &nbsp;·&nbsp;
  <a href="./README.pt-BR.md"><img src="./assets/flags/br.svg" width="16" align="absmiddle" alt="PT-BR" /> PT-BR</a>
  &nbsp;·&nbsp;
  <img src="./assets/flags/jp.svg" width="16" align="absmiddle" alt="日本語" /> <strong>日本語</strong>
  &nbsp;·&nbsp;
  <a href="./README.zh-CN.md"><img src="./assets/flags/cn.svg" width="16" align="absmiddle" alt="中文" /> 中文</a>
</p>

# wgpu-voxel-arpg-core

**Intel HD 630 / 8 GB RAM 環境で 60 FPS 動作を目指して設計された、純粋 Rust + `wgpu` 24 製の Cube World 風ボクセル ARPG コアエンジン。**

![wgpu-voxel-arpg-core preview](assets/preview.png)

- `crates/world_sim` — 決定論的チャンク生成・バイオーム・戦闘シミュレーション
- `crates/voxel_mesh` — Greedy Meshing・面カリング・頂点 AO
- `crates/net_proto` — `lz4_flex` 圧縮付きマルチプレイ通信プロトコル
- `crates/client_render` — `wgpu` 24 描画・`winit`・`cpal` 音声・UI

```bash
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo run --release
```

## ライセンス

[MIT](LICENSE)
