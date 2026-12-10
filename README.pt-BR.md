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

**Engine modular de ARPG voxel inspirada em Cube World escrita em Rust puro + wgpu 24 — projetada para cravar 60 FPS em GPU integrada Intel HD 630 e 8 GB de RAM.**

A maioria das engines voxel caseiras esconde peso de Unity/Unreal ou trava notebooks integrados assim que a distância de renderização sobe. O **wgpu-voxel-arpg-core** separa o motor em 4 crates Rust limpos: simulação determinística de mundo, greedy meshing com ambient occlusion por vértice, rede co-op compactada em LZ4 e renderizador `wgpu` 24 com áudio procedural em `cpal`.

![wgpu-voxel-arpg-core preview](assets/preview.png)

---

## Por que Rust puro + wgpu 24?

Quando a máquina alvo tem **8 GB de RAM compartilhada** e uma **Intel HD 630 integrada**, cada megabyte de vertex buffer e cada draw call sobrando cobra caro. Dividindo a arquitetura em crates Cargo desacoplados, `world_sim` e `voxel_mesh` rodam headless em servidor ou testes sem encostar em GPU, enquanto `client_render` mantém o frame time sob controle rígido.

| Métrica de Engenharia | wgpu-voxel-arpg-core | Protótipo Voxel em Engine Pesada |
| :--- | :--- | :--- |
| **Linguagem & API Gráfica** | Rust puro + `wgpu` 24 (DX12 / Vulkan / Metal) | C# / GDScript + runtime pesado |
| **Hardware Alvo** | Intel HD 630 integrada · 8 GB RAM · 60 FPS | GPU dedicada recomendada |
| **Pipeline de Malha** | Greedy meshing + face culling + vertex AO | Instancing ingênuo ou picos de GC |
| **Rede Co-op** | Protocolo binário `net_proto` + `lz4_flex` | JSON / replicação pesada |
| **Áudio** | Síntese procedural via `cpal` (zero bancos WAV) | Pacotes pesados de áudio |
| **Arquitetura** | 4 crates isolados (`world_sim`, `voxel_mesh`, `net_proto`, `client_render`) | Scripts acoplados à cena |

---

## Arquitetura do Workspace

```mermaid
flowchart LR
    W["world_sim\nDeterministic Seed · Biomes · Combat · Loot"] --> M["voxel_mesh\nGreedy Meshing · Face Culling · Vertex AO"]
    W <--> N["net_proto\nBinary Co-op Packets + lz4_flex Chunks"]
    M --> R["client_render\nwgpu 24 · winit · cpal Audio · Menu UI"]
    N --> R
    R --> G["60 FPS on Integrated GPU\nIntel HD 630 · 8 GB RAM Budget"]
```

- **`crates/world_sim`** — Terreno procedural determinístico, biomas, marcos, física, combate ARPG, loot e perfis de herói sem dependência gráfica.
- **`crates/voxel_mesh`** — Converte chunks em buffers indexados enxutos via greedy quad merging, descarte de faces internas e ambient occlusion por vértice.
- **`crates/net_proto`** — Protocolo binário compacto para co-op com compressão de chunks via `lz4_flex`.
- **`crates/client_render`** — Pipeline `wgpu` 24, janela `winit`, suporte a controle (`gamepad.rs`), nuvens (`clouds.rs`), HUD/codex/inventário (`menu_ui/`), telemetria de memória (`mem_stats.rs`) e áudio procedural (`audio.rs`).

---

## Subsistemas Principais

| Subsistema | Caminho | Responsabilidade |
| :--- | :--- | :--- |
| **Greedy Voxel Mesher** | `crates/voxel_mesh` | Funde faces coplanares, remove faces ocultas e assa AO nos vértices |
| **Combate & Hitboxes** | `crates/client_render/src/combat/` | Malhas voxel de armas, arcos corpo a corpo, esquiva e feedback |
| **Áudio Procedural** | `crates/client_render/src/audio.rs` | Passos, golpes, impactos e ambiência sintetizados em tempo real via `cpal` |
| **UI, Codex & Inventário** | `crates/client_render/src/menu_ui/` | Fonte bitmap própria (`font_atlas.rle`), inventário, codex e overlays |
| **Sincronização Co-op** | `crates/net_proto` + `coop.rs` | Pacotes binários enxutos com streaming de chunks em `lz4_flex` |
| **Telemetria de RAM** | `crates/client_render/src/mem_stats.rs` | Mede working set e alocações de malha para respeitar o teto de 8 GB |

---

## Início Rápido

### Pré-requisitos
- **Rust toolchain** (1.80+ via [rustup.rs](https://rustup.rs))
- Driver de vídeo com suporte a **DirectX 12**, **Vulkan** ou **Metal**

### Compilar e Rodar
```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core

# Validação rápida dos 4 crates
cargo check --workspace

# Executar em modo Release (essencial — modo debug é ~10x mais lento no meshing)
cargo run --release
```

---

## Controles e Dicas de Performance

| Entrada | Ação |
| :--- | :--- |
| `W / A / S / D` + Mouse | Movimentação e câmera (também aceita gamepad via `gamepad.rs`) |
| `Botão Esq.` / `Dir.` | Ataque primário / habilidade secundária ou defesa |
| `Espaço` / `Shift` | Pulo / esquiva |
| `I` / `C` / `Esc` | Inventário, Codex e menu de pausa |

Sempre avalie desempenho com **`cargo run --release`**: geração de ruído e greedy meshing dependem diretamente das otimizações de loop do LLVM.

---

## Solução de Problemas

- **FPS baixo na primeira execução:** Confirme que usou `cargo run --release` e não `cargo run` em debug.
- **Nenhum adaptador `wgpu` encontrado:** Atualize o driver gráfico ou force o backend com `WGPU_BACKEND=dx12` (Windows) ou `WGPU_BACKEND=vulkan` (Linux).
- **Ambiente sem saída de áudio:** `cpal` apenas registra aviso; `cargo check --workspace` compila normalmente sem placa de som.

---

## Licença

Licença MIT — veja [LICENSE](LICENSE).
