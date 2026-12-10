<p align="right">
  <img src="./assets/flags/us.svg" width="16" align="absmiddle" alt="EN" /> <strong>EN</strong>
  &nbsp;·&nbsp;
  <a href="./README.pt-BR.md"><img src="./assets/flags/br.svg" width="16" align="absmiddle" alt="PT-BR" /> PT-BR</a>
  &nbsp;·&nbsp;
  <a href="./README.ja.md"><img src="./assets/flags/jp.svg" width="16" align="absmiddle" alt="日本語" /> 日本語</a>
  &nbsp;·&nbsp;
  <a href="./README.zh-CN.md"><img src="./assets/flags/cn.svg" width="16" align="absmiddle" alt="中文" /> 中文</a>
</p>

# wgpu-voxel-arpg-core

**Modular Cube World-inspired voxel ARPG engine written in pure Rust + `wgpu` 24, engineered to hold 60 FPS on integrated Intel HD 630 GPUs and 8 GB RAM.**

![wgpu-voxel-arpg-core preview](assets/preview.png)

## Workspace Crates

| Crate | Path | Responsibility |
| :--- | :--- | :--- |
| **`world_sim`** | [`crates/world_sim`](crates/world_sim) | Deterministic chunk generation, biomes, physics, combat, loot & hero profiles |
| **`voxel_mesh`** | [`crates/voxel_mesh`](crates/voxel_mesh) | Greedy voxel meshing, face culling & per-vertex ambient occlusion |
| **`net_proto`** | [`crates/net_proto`](crates/net_proto) | Compact binary co-op networking protocol with `lz4_flex` chunk compression |
| **`client_render`** | [`crates/client_render`](crates/client_render) | `wgpu` 24 rendering pipeline, `winit` windowing, procedural `cpal` audio & menu UI |

## Quickstart

```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo run --release
```

## License

[MIT](LICENSE)
