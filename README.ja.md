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

**Cube World に着想を得た純 Rust + wgpu 24 モジュラー・ボクセル ARPG エンジン — Intel HD 630 内蔵 GPU・RAM 8 GB 環境で 60 FPS を維持する設計。**

多くのボクセル試作は重いゲームエンジンに依存し、描画距離を伸ばすと内蔵 GPU のノート PC では破綻します。**wgpu-voxel-arpg-core** は決定論的ワールド生成、Greedy Meshing＋頂点 AO、LZ4 圧縮 Co-op 通信、`wgpu` 24 レンダラー＆`cpal` プロシージャル音響を 4 つの独立した Rust クレートに分離しています。

![wgpu-voxel-arpg-core preview](assets/preview.png)

---

## なぜ純 Rust + wgpu 24 なのか

**共有メモリ 8 GB・Intel HD 630** の環境では、頂点バッファ 1 MB と不要なドローコールがそのままフレーム落ちに直結します。`world_sim` と `voxel_mesh` を描画層から完全に切り離すことで、ヘッドレス検証や高速な Greedy Meshing を実現しています。

| 項目 | wgpu-voxel-arpg-core | 一般的な汎用エンジン試作 |
| :--- | :--- | :--- |
| **言語・描画 API** | 純 Rust + `wgpu` 24（DX12 / Vulkan / Metal） | C# / スクリプト＋重量ランタイム |
| **動作ターゲット** | Intel HD 630 内蔵 GPU・8 GB RAM・60 FPS | 専用 GPU 推奨 |
| **メッシング** | Greedy Meshing + 面カリング + 頂点 AO | 単純キューブ配置や GC スパイク |
| **通信** | 独自バイナリ `net_proto` + `lz4_flex` 圧縮 | JSON / 重量レプリケーション |
| **オーディオ** | `cpal` リアルタイム合成（巨大 WAV 不要） | 大容量音声アセット |
| **構成** | 4 クレート分離設計 | シーン密結合スクリプト |

---

## ワークスペース構成

```mermaid
flowchart LR
    W["world_sim\nDeterministic Seed · Biomes · Combat · Loot"] --> M["voxel_mesh\nGreedy Meshing · Face Culling · Vertex AO"]
    W <--> N["net_proto\nBinary Co-op Packets + lz4_flex Chunks"]
    M --> R["client_render\nwgpu 24 · winit · cpal Audio · Menu UI"]
    N --> R
    R --> G["60 FPS on Integrated GPU\nIntel HD 630 · 8 GB RAM Budget"]
```

- **`crates/world_sim`** — 決定論的地形・バイオーム・物理・ARPG 戦闘・ルート・ヒーローデータを GPU 非依存で実装。
- **`crates/voxel_mesh`** — Greedy Quad 結合・不可視面除去・頂点 AO ベイクによる軽量メッシュ生成。
- **`crates/net_proto`** — `lz4_flex` チャンク圧縮を備えた省帯域 Co-op バイナリプロトコル。
- **`crates/client_render`** — `wgpu` 24 レンダリング、`winit` ウィンドウ、ゲームパッド、雲、UI（インベントリ・コーデックス）、メモリ計測、`cpal` 音響。

---

## 主要サブシステム

| サブシステム | パス | 役割 |
| :--- | :--- | :--- |
| **Greedy Mesher** | `crates/voxel_mesh` | 同一平面の結合・内部面削除・頂点 AO 計算 |
| **戦闘＆ヒットボックス** | `crates/client_render/src/combat/` | ボクセル武器メッシュ、近接攻撃、回避フィードバック |
| **プロシージャル音響** | `crates/client_render/src/audio.rs` | `cpal` による足音・攻撃・環境音のリアルタイム合成 |
| **UI・インベントリ** | `crates/client_render/src/menu_ui/` | 独自ビットマップフォント（`font_atlas.rle`）とメニュー |
| **Co-op 同期** | `crates/net_proto` + `coop.rs` | `lz4_flex` 圧縮チャンク配信 |
| **メモリ監視** | `crates/client_render/src/mem_stats.rs` | 8 GB 上限を守るリアルタイムメモリ計測 |

---

## クイックスタート

### 前提条件
- **Rust 1.80+**（[rustup.rs](https://rustup.rs)）
- **DirectX 12 / Vulkan / Metal** 対応 GPU ドライバ

### ビルド＆起動
```powershell
git clone https://github.com/scarabelotdev/wgpu-voxel-arpg-core.git
cd wgpu-voxel-arpg-core
cargo check --workspace
cargo run --release
```

---

## 操作方法と最適化のポイント

| 入力 | 操作 |
| :--- | :--- |
| `W / A / S / D` + マウス | 移動・カメラ回転（ゲームパッド対応） |
| 左クリック / 右クリック | 通常攻撃 / サブスキル・防御 |
| `Space` / `Shift` | ジャンプ / 回避ロール |
| `I` / `C` / `Esc` | インベントリ / コーデックス / ポーズ |

デバッグビルドはメッシュ生成が約 10 倍遅くなるため、必ず **`cargo run --release`** で実行してください。

---

## トラブルシューティング

- **FPS が低い場合:** `cargo run` ではなく `cargo run --release` を使用しているか確認してください。
- **GPU アダプタが見つからない場合:** `WGPU_BACKEND=dx12`（Windows）または `WGPU_BACKEND=vulkan`（Linux）を指定して起動してください。
- **音声デバイスがない環境:** `cargo check --workspace` はスピーカーなしでも正常終了します。

---

## ライセンス

MIT License — 詳細は [LICENSE](LICENSE) を参照してください。
