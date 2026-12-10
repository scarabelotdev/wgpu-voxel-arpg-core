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

**Cube World-inspired modular voxel ARPG engine written in pure Rust + wgpu 24 — engineered to hold 60 FPS on integrated Intel HD 630 GPUs and 8 GB RAM.**

Most hobby voxel engines either hide behind Unity/Unreal overhead or choke integrated laptops as soon as chunk view distance rises. **wgpu-voxel-arpg-core** is a clean 4-crate Rust workspace separating deterministic world simulation, greedy voxel meshing with per-vertex ambient occlusion, LZ4-compressed co-op networking, and a raw `wgpu` 24 renderer with procedural `cpal` audio.

![wgpu-voxel-arpg-core preview](assets/preview.png)

---

## Why Build a Pure Rust + wgpu Voxel Core?

When your target machine has **8 GB of shared system RAM** and an **Intel HD 630 integrated GPU**, every megabyte of vertex buffers and every redundant draw call matters. By splitting the engine into strictly decoupled Cargo crates, `world_sim` and `voxel_mesh` can run headless on a server or in unit tests with zero GPU dependencies while `client_render` stays lean and deterministic.

| Engineering Metric | wgpu-voxel-arpg-core | Typical Managed Engine Voxel Prototype |
| :--- | :--- | :--- |
| **Language & Graphics API** | Pure Rust + `wgpu` 24 (DX12 / Vulkan / Metal) | C# / GDScript + high-level engine runtime |
| **Target Hardware Floor** | Integrated Intel HD 630 · 8 GB RAM · 60 FPS | Dedicated GPU recommended |
| **Meshing Pipeline** | Greedy meshing + neighbor face culling + baked vertex AO | Naive per-cube instancing or heavy GC rebuilds |
| **Networking** | Custom binary `net_proto` + `lz4_flex` chunk compression | JSON / heavyweight engine replication |
| **Audio Engine** | Procedural synthesis via `cpal` (zero bulky WAV packs) | Large bundled audio banks |
| **Workspace Decoupling** | 4 focused crates (`world_sim`, `voxel_mesh`, `net_proto`, `client_render`) | Monolithic scene-coupled scripts |

---

## Workspace Architecture

```mermaid
flowchart LR
    W["world_sim\nDeterministic Seed · Biomes · Combat · Loot"] --> M["voxel_mesh\nGreedy Meshing · Face Culling · Vertex AO"]
    W <--> N["net_proto\nBinary Co-op Packets + lz4_flex Chunks"]
    M --> R["client_render\nwgpu 24 · winit · cpal Audio · Menu UI"]
    N --> R
    R --> G["60 FPS on Integrated GPU\nIntel HD 630 · 8 GB RAM Budget"]
```

- **`crates/world_sim`** — Deterministic procedural terrain, biomes, landmarks, entity physics, ARPG combat hitboxes, loot drops, and hero profiles with zero graphics coupling.
- **`crates/voxel_mesh`** — Turns raw voxel chunks into compact indexed triangle buffers using greedy quad merging, internal face culling, and smooth per-vertex ambient occlusion.
- **`crates/net_proto`** — Lightweight binary co-op wire protocol with `lz4_flex` chunk compression for low-bandwidth multiplayer sync.
- **`crates/client_render`** — `wgpu` 24 rendering pipeline, `winit` window & input loop, gamepad support (`gamepad.rs`), cloud layer (`clouds.rs`), HUD/codex/inventory UI (`menu_ui/`), memory telemetry (`mem_stats.rs`), and procedural sound (`audio.rs`).

---

## Core Subsystems

| Subsystem | Module Path | What It Implements |
| :--- | :--- | :--- |
| **Greedy Voxel Mesher** | `crates/voxel_mesh` | Merges coplanar faces, strips hidden interior faces, bakes corner AO into vertices |
| **Combat & Hitboxes** | `crates/client_render/src/combat/` | Voxel weapon meshes, melee arcs, stamina/dodge feedback & hit telemetry |
| **Procedural Audio** | `crates/client_render/src/audio.rs` | Real-time synthesized footsteps, swings, impacts & ambient tones via `cpal` |
| **UI, Codex & Inventory** | `crates/client_render/src/menu_ui/` | Custom bitmap font (`font_atlas.rle`), inventory grid, codex & overlays |
| **Co-op Sync** | `crates/net_proto` + `coop.rs` | Compact binary packets with `lz4_flex` compressed chunk streaming |
| **Live Memory Telemetry** | `crates/client_render/src/mem_stats.rs` | Tracks working set and chunk/mesh allocations to guard the 8 GB ceiling |

---

## Quickstart

### Prerequisites
- **Rust toolchain** (1.80+ via [rustup.rs](https://rustup.rs))
- A GPU driver supporting **DirectX 12**, **Vulkan**, or **Metal** (integrated GPUs work great)

### Build & Run
```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core

# Fast compile verification across all 4 crates
cargo check --workspace

# Run in Release mode (recommended — debug builds are ~10x slower for meshing)
cargo run --release
```

---

## Controls & Profiling Tips

| Input | Action |
| :--- | :--- |
| `W / A / S / D` + Mouse | Move & orbit camera (gamepad also supported via `gamepad.rs`) |
| `Left Click` / `Right Click` | Primary attack / secondary skill or block |
| `Space` / `Shift` | Jump / dodge roll |
| `I` / `C` / `Esc` | Inventory, Codex, and Pause menu |

Always benchmark with **`cargo run --release`** — greedy chunk meshing and noise generation rely heavily on LLVM loop optimizations.

---

## Troubleshooting

- **Low FPS on first launch:** Verify you ran `cargo run --release` instead of debug mode (`cargo run`). Unoptimized voxel meshing in debug builds drops frame times dramatically.
- **No suitable `wgpu` adapter found:** Update your Intel/AMD/NVIDIA GPU driver or force a backend with `WGPU_BACKEND=dx12` (Windows) or `WGPU_BACKEND=vulkan` (Linux).
- **Audio device warning in headless CI:** `cpal` gracefully logs if no audio output device is present; `cargo check --workspace` and `cargo test --workspace` run fine without speakers.

---

## License

MIT License — see [LICENSE](LICENSE).
