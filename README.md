# wgpu-voxel-arpg-core

Four-crate Rust + `wgpu` 24 voxel engine workspace (`world_sim`, `voxel_mesh`, `net_proto`, `client_render`).

Built and tested on an integrated Intel HD 630 with 8 GB RAM, targeting 60 FPS with greedy meshing, baked per-vertex ambient occlusion, `lz4_flex` chunk compression, and procedural audio via `cpal`.

## Crates

- `crates/world_sim` — deterministic chunk generation, biomes, landmarks, entity physics, melee hitboxes, loot tables, and hero state. No GPU dependencies.
- `crates/voxel_mesh` — greedy quad merging across coplanar voxel faces, interior face culling, and corner AO baked directly into vertex attributes.
- `crates/net_proto` — binary co-op packet framing with `lz4_flex` chunk payload compression.
- `crates/client_render` — `wgpu` 24 render pipeline, `winit` window/input loop, gamepad input (`gamepad.rs`), cloud layer (`clouds.rs`), bitmap font & inventory/codex overlays (`menu_ui/`), working-set telemetry (`mem_stats.rs`), and real-time synthesized sound effects (`audio.rs`).

## Build & Run

Requires Rust 1.80+ and a DirectX 12, Vulkan, or Metal driver.

```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core

cargo check --workspace
cargo run --release
```

Always use `--release` when running: unoptimized debug builds slow chunk meshing and terrain noise generation by roughly an order of magnitude.

## Controls

- `W A S D` + mouse (or gamepad): move and orbit camera
- Left click / Right click: primary attack / secondary action
- `Space` / `Shift`: jump / dodge
- `I` / `C` / `Esc`: inventory, codex, pause

## Notes & Limitations

- If `wgpu` picks the wrong adapter on dual-GPU laptops, override with `WGPU_BACKEND=dx12` (Windows) or `WGPU_BACKEND=vulkan` (Linux).
- Headless CI runs `cargo check --workspace` on `windows-latest` without requiring an audio device or GPU adapter.

## License

MIT — see [LICENSE](LICENSE).
