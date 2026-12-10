<p align="right">
  <a href="./README.md"><img src="./assets/flags/us.svg" width="16" align="absmiddle" alt="EN" /> EN</a>
  &nbsp;·&nbsp;
  <img src="./assets/flags/br.svg" width="16" align="absmiddle" alt="PT-BR" /> <strong>PT-BR</strong>
  &nbsp;·&nbsp;
  <a href="./README.ja.md"><img src="./assets/flags/jp.svg" width="16" align="absmiddle" alt="日本語" /> 日本語</a>
  &nbsp;·&nbsp;
  <a href="./README.zh-CN.md"><img src="./assets/flags/cn.svg" width="16" align="absmiddle" alt="中文" /> 中文</a>
</p>

# wgpu-voxel-arpg-core

**Engine modular de ARPG voxel inspirada em Cube World escrita em Rust puro + `wgpu` 24, otimizada para rodar a 60 FPS em Intel HD 630 e 8 GB de RAM.**

![wgpu-voxel-arpg-core preview](assets/preview.png)

## Crates do Workspace

- **`world_sim`** — geração determinística de chunks, biomas, combate, física e perfis
- **`voxel_mesh`** — greedy meshing, face culling e ambient occlusion por vértice
- **`net_proto`** — protocolo binário co-op com compressão `lz4_flex`
- **`client_render`** — pipeline `wgpu` 24, `winit`, áudio procedural `cpal` e interface

```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo run --release
```

## Licença

[MIT](LICENSE)
