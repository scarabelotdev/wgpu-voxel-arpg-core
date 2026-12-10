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

**受 Cube World 启发的纯 Rust + wgpu 24 模块化体素 ARPG 引擎——专为 Intel HD 630 核显与 8 GB 内存下稳跑 60 FPS 而打造。**

多数体素原型要么背负沉重的商业引擎运行时，要么在拉高视距后把核显笔记本直接拖垮。**wgpu-voxel-arpg-core** 采用 4 个解耦的 Rust Crate，将确定性世界模拟、带顶点环境光遮蔽的贪婪网格合并、`lz4_flex` 联机协议与 `wgpu` 24 渲染器 + `cpal` 程序化音频彻底分离。

![wgpu-voxel-arpg-core preview](assets/preview.png)

---

## 为什么选择纯 Rust + wgpu 24？

在 **8 GB 共享内存 + Intel HD 630 核显** 的极限硬件预算下，每一兆顶点缓冲与多余的 Draw Call 都至关重要。通过严格的 Cargo Workspace 分层，`world_sim` 与 `voxel_mesh` 可在无 GPU 环境下独立运行与测试，`client_render` 则专注于极致帧率。

| 工程指标 | wgpu-voxel-arpg-core | 常见商业引擎体素原型 |
| :--- | :--- | :--- |
| **语言与图形 API** | 纯 Rust + `wgpu` 24（DX12 / Vulkan / Metal） | C# / 脚本 + 重型引擎运行时 |
| **硬件下限** | Intel HD 630 核显 · 8 GB RAM · 60 FPS | 通常需要独立显卡 |
| **网格构建** | 贪婪网格合并 + 面剔除 + 顶点 AO 烘焙 | 朴素逐块实例化或频繁 GC 卡顿 |
| **联机协议** | 自定义二进制 `net_proto` + `lz4_flex` 区块压缩 | JSON 或重型引擎同步 |
| **音频方案** | `cpal` 实时程序化合成（零臃肿 WAV 包） | 庞大音频资源库 |
| **架构解耦** | 4 个独立 Crate | 场景强耦合脚本 |

---

## 工作区架构

```mermaid
flowchart LR
    W["world_sim\nDeterministic Seed · Biomes · Combat · Loot"] --> M["voxel_mesh\nGreedy Meshing · Face Culling · Vertex AO"]
    W <--> N["net_proto\nBinary Co-op Packets + lz4_flex Chunks"]
    M --> R["client_render\nwgpu 24 · winit · cpal Audio · Menu UI"]
    N --> R
    R --> G["60 FPS on Integrated GPU\nIntel HD 630 · 8 GB RAM Budget"]
```

- **`crates/world_sim`** — 确定性种子地形、生物群落、物理、ARPG 战斗判定、战利品与角色档案，零图形依赖。
- **`crates/voxel_mesh`** — 贪婪四边形合并、隐藏面剔除与顶点级环境光遮蔽。
- **`crates/net_proto`** — 基于 `lz4_flex` 区块压缩的紧凑二进制合作联机协议。
- **`crates/client_render`** — `wgpu` 24 渲染管线、`winit` 窗口、手柄支持、云层、HUD/图鉴/背包、内存监控与 `cpal` 合成音效。

---

## 核心子系统

| 子系统 | 路径 | 功能说明 |
| :--- | :--- | :--- |
| **贪婪体素网格器** | `crates/voxel_mesh` | 合并共面四边形、剔除内部隐藏面并烘焙角点 AO |
| **战斗与判定** | `crates/client_render/src/combat/` | 体素武器网格、近战挥砍弧线与闪避反馈 |
| **程序化音频** | `crates/client_render/src/audio.rs` | 基于 `cpal` 实时合成脚步、挥砍与环境音 |
| **界面与背包** | `crates/client_render/src/menu_ui/` | 自研点阵字体（`font_atlas.rle`）、背包与图鉴 |
| **联机同步** | `crates/net_proto` + `coop.rs` | 紧凑二进制包 + `lz4_flex` 区块流式传输 |
| **实时内存监控** | `crates/client_render/src/mem_stats.rs` | 跟踪工作集与网格内存以守住 8 GB 红线 |

---

## 快速开始

### 环境要求
- **Rust 1.80+**（通过 [rustup.rs](https://rustup.rs) 安装）
- 支持 **DirectX 12 / Vulkan / Metal** 的显卡驱动

### 编译与运行
```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo check --workspace
cargo run --release
```

---

## 操作与性能建议

| 按键 | 功能 |
| :--- | :--- |
| `W / A / S / D` + 鼠标 | 移动与视角旋转（支持手柄） |
| 鼠标左键 / 右键 | 普通攻击 / 副技能或格挡 |
| `Space` / `Shift` | 跳跃 / 翻滚闪避 |
| `I` / `C` / `Esc` | 背包 / 图鉴 / 暂停菜单 |

务必使用 **`cargo run --release`** 运行——Debug 模式下未优化的网格生成会慢约 10 倍。

---

## 常见问题

- **帧率偏低：** 确认使用 `cargo run --release` 而非 Debug 构建。
- **找不到图形适配器：** 更新显卡驱动，或设置 `WGPU_BACKEND=dx12`（Windows）/ `WGPU_BACKEND=vulkan`（Linux）。
- **无声卡环境：** `cargo check --workspace` 与单元测试可在无音频设备上正常运行。

---

## 许可证

MIT 协议 — 详见 [LICENSE](LICENSE)。
