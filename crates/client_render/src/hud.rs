//! HUD 2D ARPG Cozy / Void & Ember renderizado direto na GPU:
//! - Retículo central, Hotbar 1-6 flanqueada pelas Skills [Q] e [E] da classe com cooldown visual
//! - Placa de Herói (Level, HP, Mana, XP, Poções [R], Ouro/Essências)
//! - Bússola no topo apontando N/E/S/W + Fogueiras, Moinhos e Ilhas Flutuantes próximos
//! - Banner elegante de Descoberta de Bioma (estilo Zelda / Elden Ring) + Banner de Level Up
//! - Barras de HP 3D->2D sobre inimigos + Números de Dano Flutuantes + Prompt de Fogueira [F]!

use crate::combat::{CombatSystem, HeroCombatStats};
use crate::font::{draw_text, draw_text_centered};
use crate::ui_assets::IconId;
use crate::world_map::{WorldMapState, MINI_GRID, MINI_STEP};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use world_sim::blocks::{
    BLOCK_AETHER_CRYSTAL, BLOCK_EMBER_TORCH, BLOCK_GRASS, BLOCK_RUNIC_GOLD, BLOCK_SAND,
    BLOCK_STONE, BLOCK_VOID_OBSIDIAN, BLOCK_WOOD,
};
use world_sim::physics::MovementMode;
use world_sim::profile::{
    HeroClass, ItemKind, MAT_AETHER, MAT_COPPER, MAT_ESSENCE, MAT_IRON, MAT_RUNIC_GOLD,
};
use world_sim::world_gen::{AnimatedLandmark, AnimatedLandmarkKind};

/// Retorna o ícone 16x16 do Atlas GPU e a cor de tint (para Tiers de Arma/Picareta e Blocos!).
pub fn item_icon_and_tint(kind: ItemKind, class: HeroClass) -> (IconId, [f32; 4]) {
    let tier_tint = |t: u8| match t {
        1 => [1.0, 0.72, 0.46, 1.0], // Copper
        2 => [0.92, 0.96, 1.0, 1.0], // Iron
        3 => [0.46, 0.94, 1.0, 1.0], // Aether
        4 => [1.0, 0.84, 0.34, 1.0], // Runic Gold
        _ => [0.84, 0.84, 0.88, 1.0],
    };
    match kind {
        ItemKind::ClassWeapon(t) => {
            let ic = match class {
                HeroClass::Warrior => IconId::Sword,
                HeroClass::Rogue => IconId::Bow,
                HeroClass::Mage => IconId::Staff,
                HeroClass::Summoner => IconId::Orb,
            };
            (ic, if t == 0 { [1.0; 4] } else { tier_tint(t) })
        }
        ItemKind::Pickaxe(t) => (IconId::Pickaxe, tier_tint(t)),
        ItemKind::Potion => (IconId::Potion, [1.0; 4]),
        ItemKind::BossRelic => (IconId::Relic, [1.0; 4]),
        ItemKind::Block(id) => match id {
            BLOCK_WOOD => (IconId::Wood, [1.0; 4]),
            BLOCK_STONE => (IconId::Stone, [1.0; 4]),
            BLOCK_EMBER_TORCH => (IconId::Torch, [1.0; 4]),
            BLOCK_VOID_OBSIDIAN => (IconId::Obsidian, [1.0; 4]),
            BLOCK_AETHER_CRYSTAL => (IconId::Aether, [1.0; 4]),
            BLOCK_RUNIC_GOLD => (IconId::RunicGold, [1.0; 4]),
            BLOCK_GRASS => (IconId::GrassBlock, [1.0; 4]),
            BLOCK_SAND => (IconId::SandBlock, [1.0; 4]),
            _ => (IconId::Stone, [0.85, 0.80, 0.74, 1.0]),
        },
        ItemKind::Material(m) => match m {
            MAT_COPPER => (IconId::Copper, [1.0; 4]),
            MAT_IRON => (IconId::Iron, [1.0; 4]),
            MAT_AETHER => (IconId::Aether, [1.0; 4]),
            MAT_RUNIC_GOLD => (IconId::RunicGold, [1.0; 4]),
            MAT_ESSENCE => (IconId::Essence, [1.0; 4]),
            _ => (IconId::GoldCoin, [1.0; 4]),
        },
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct HudVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub border_color: [f32; 4],
    pub params: [f32; 4],
}

pub struct HudBuilder {
    w: f32,
    h: f32,
    pub verts: Vec<HudVertex>,
    pub indices: Vec<u32>,
}

impl HudBuilder {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            w: width.max(1) as f32,
            h: height.max(1) as f32,
            verts: Vec::with_capacity(512),
            indices: Vec::with_capacity(768),
        }
    }

    fn push_quad(
        &mut self,
        x: f32,
        y: f32,
        rw: f32,
        rh: f32,
        uv: [f32; 4],
        color: [f32; 4],
        border_color: [f32; 4],
        params: [f32; 4],
    ) {
        let x0 = (x / self.w) * 2.0 - 1.0;
        let x1 = ((x + rw) / self.w) * 2.0 - 1.0;
        let y0 = 1.0 - (y / self.h) * 2.0;
        let y1 = 1.0 - ((y + rh) / self.h) * 2.0;
        let [u0, v0, u1, v1] = uv;

        let base = self.verts.len() as u32;
        self.verts.extend_from_slice(&[
            HudVertex { pos: [x0, y1], uv: [u0, v1], color, border_color, params },
            HudVertex { pos: [x1, y1], uv: [u1, v1], color, border_color, params },
            HudVertex { pos: [x1, y0], uv: [u1, v0], color, border_color, params },
            HudVertex { pos: [x0, y0], uv: [u0, v0], color, border_color, params },
        ]);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Desenha um retângulo flat em pixels a partir do topo-esquerdo.
    pub fn rect_px(&mut self, x: f32, y: f32, rw: f32, rh: f32, color: [f32; 4]) {
        self.push_quad(x, y, rw, rh, [0.0, 0.0, 1.0, 1.0], color, color, [0.0, rw, rh, 0.0]);
    }

    /// Retângulo com gradiente vertical suave (topo -> base).
    pub fn rect_grad_px(
        &mut self,
        x: f32,
        y: f32,
        rw: f32,
        rh: f32,
        top_color: [f32; 4],
        bot_color: [f32; 4],
    ) {
        self.push_quad(x, y, rw, rh, [0.0, 0.0, 1.0, 1.0], top_color, bot_color, [0.0, rw, rh, 0.0]);
    }

    /// Scrim / gradiente horizontal suave (esquerda -> direita) para contrastar o Main Menu sobre o 3D!
    pub fn rect_hgrad_px(
        &mut self,
        x: f32,
        y: f32,
        rw: f32,
        rh: f32,
        left_color: [f32; 4],
        right_color: [f32; 4],
    ) {
        let x0 = (x / self.w) * 2.0 - 1.0;
        let x1 = ((x + rw) / self.w) * 2.0 - 1.0;
        let y0 = 1.0 - (y / self.h) * 2.0;
        let y1 = 1.0 - ((y + rh) / self.h) * 2.0;
        let params = [0.0, rw, rh, 0.0];
        let base = self.verts.len() as u32;
        self.verts.extend_from_slice(&[
            HudVertex { pos: [x0, y1], uv: [0.0, 0.0], color: left_color, border_color: left_color, params },
            HudVertex { pos: [x1, y1], uv: [1.0, 0.0], color: right_color, border_color: right_color, params },
            HudVertex { pos: [x1, y0], uv: [1.0, 0.0], color: right_color, border_color: right_color, params },
            HudVertex { pos: [x0, y0], uv: [0.0, 0.0], color: left_color, border_color: left_color, params },
        ]);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Painel em Vidro Escuro Translúcido + Fantasia SDF (cantos arredondados anti-aliased, sombra projetada, brilho chanfrado e filete!).
    pub fn glass_panel_px(
        &mut self,
        x: f32,
        y: f32,
        rw: f32,
        rh: f32,
        radius: f32,
        fill: [f32; 4],
        border: [f32; 4],
    ) {
        let pad = 10.0;
        self.push_quad(
            x - pad,
            y - pad,
            rw + pad * 2.0,
            rh + pad * 2.0,
            [0.0, 0.0, 1.0, 1.0],
            fill,
            border,
            [1.0, rw, rh, radius],
        );
    }

    /// Botão ou Slot arredondado SDF com chanfro suave e borda anti-aliased.
    pub fn rounded_btn_px(
        &mut self,
        x: f32,
        y: f32,
        rw: f32,
        rh: f32,
        radius: f32,
        fill: [f32; 4],
        border: [f32; 4],
    ) {
        let pad = 4.0;
        self.push_quad(
            x - pad,
            y - pad,
            rw + pad * 2.0,
            rh + pad * 2.0,
            [0.0, 0.0, 1.0, 1.0],
            fill,
            border,
            [4.0, rw, rh, radius],
        );
    }

    /// Logo ilustrado `VoxelCore — VOXEL REALMS` texturizado em alta definição com transparência real.
    pub fn logo_px(&mut self, x: f32, y: f32, rw: f32, rh: f32, tint: [f32; 4]) {
        self.push_quad(x, y, rw, rh, [0.0, 0.0, 1.0, 1.0], tint, tint, [2.0, rw, rh, 0.0]);
    }

    /// Ícone 16x16 pixel-art do Atlas da GPU (espada, arco, cajado, orbe, picareta, poção, recursos, etc.).
    pub fn icon_px(&mut self, x: f32, y: f32, rw: f32, rh: f32, icon: IconId, tint: [f32; 4]) {
        self.push_quad(x, y, rw, rh, icon.uv_rect(), tint, tint, [3.0, rw, rh, 0.0]);
    }

    /// Glifo tipográfico anti-aliased da GPU (Candara Bold + sombra limpa em 1 único quad!).
    pub fn glyph_px(&mut self, x: f32, y: f32, rw: f32, rh: f32, uv: [f32; 4], color: [f32; 4]) {
        self.push_quad(x, y, rw, rh, uv, color, color, [5.0, rw, rh, 0.0]);
    }

    pub fn border_px(&mut self, x: f32, y: f32, rw: f32, rh: f32, t: f32, color: [f32; 4]) {
        self.rect_px(x, y, rw, t, color);
        self.rect_px(x, y + rh - t, rw, t, color);
        self.rect_px(x, y + t, t, rh - 2.0 * t, color);
        self.rect_px(x + rw - t, y + t, t, rh - 2.0 * t, color);
    }
}

fn project_world_to_screen(world: Vec3, view_proj: Mat4, w: f32, h: f32) -> Option<(f32, f32)> {
    let clip = view_proj * Vec4::new(world.x, world.y, world.z, 1.0);
    if clip.w <= 0.1 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.x < -1.15 || ndc.x > 1.15 || ndc.y < -1.15 || ndc.y > 1.15 {
        return None;
    }
    let sx = (ndc.x * 0.5 + 0.5) * w;
    let sy = (0.5 - ndc.y * 0.5) * h;
    Some((sx, sy))
}

fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

pub struct HudContext<'a> {
    pub width: u32,
    pub height: u32,
    pub view_proj: Mat4,
    pub player_pos: Vec3,
    pub cam_yaw: f32,
    pub hero_class: HeroClass,
    pub selected_slot: usize,
    pub dash_ratio: f32,
    pub stamina: f32,
    pub stamina_exhausted: bool,
    pub mode: MovementMode,
    pub aiming_at_block: bool,
    pub combat: &'a CombatSystem,
    pub world_map: &'a WorldMapState,
    pub landmarks: &'a [AnimatedLandmark],
    pub interact_prompt: Option<&'a str>,
    pub biome_banner_name: &'a str,
    pub biome_banner_timer: f32,
    pub zone_danger_level: u32,
    pub event_status: Option<(String, String, [f32; 4], f32)>,
    pub event_pin: Option<(Vec3, &'static str, [f32; 4])>,
    pub fps_badge: Option<f32>,
    pub peers: &'a [(String, Vec3, f32, f32)],
    pub coop_badge: Option<&'a str>,
    pub chat_lines: &'a [(String, String, f32, bool)],
    pub chat_open: bool,
    pub chat_draft: &'a str,
    /// Target Inspector ao passar a mira sobre Fauna, NPCs da Base, Inimigos ou Bosses: (nome, subtitulo, hp_ratio_opt, cor)
    pub inspected_target: Option<(String, String, Option<f32>, [f32; 4])>,
    /// Progresso de cooldown do ataque basico (0.0 = pronto, 0.0..1.0 = recarregando)
    pub attack_cd_ratio: f32,
    /// Banner de Mega-Dungeon ativa quando o jogador está dentro das câmaras subterrâneas: (título, status)
    pub dungeon_banner: Option<(String, String)>,
}

pub fn build_hud_mesh(ctx: &HudContext) -> (Vec<HudVertex>, Vec<u32>) {
    let mut hud = HudBuilder::new(ctx.width, ctx.height);
    let w = ctx.width.max(1) as f32;
    let h = ctx.height.max(1) as f32;
    let scale = (h / 720.0).clamp(0.76, 1.25);

    let bg_slate = [0.065, 0.072, 0.105, 0.78];
    let slot_bg = [0.095, 0.105, 0.148, 0.86];
    let gold = [0.95, 0.80, 0.44, 1.0];
    let gold_dim = [0.76, 0.64, 0.38, 0.56];
    let cyan = [0.28, 0.84, 1.0, 1.0];
    let crimson = [0.88, 0.24, 0.28, 1.0];
    let emerald = [0.32, 0.86, 0.48, 1.0];
    let cream = [0.97, 0.95, 0.90, 1.0];
    let shadow = [0.0, 0.0, 0.0, 0.65];

    // 0) Flash carmesim sutil nas bordas ao tomar dano!
    if ctx.combat.hero.hurt_flash > 0.02 {
        let a = ctx.combat.hero.hurt_flash * 0.32;
        let t = (18.0 * scale).round();
        let col = [0.92, 0.14, 0.18, a];
        hud.rect_px(0.0, 0.0, w, t, col);
        hud.rect_px(0.0, h - t, w, t, col);
        hud.rect_px(0.0, t, t, h - 2.0 * t, col);
        hud.rect_px(w - t, t, t, h - 2.0 * t, col);
    }

    // 1) Barras de HP + Nome + Nível 3D->2D sobre inimigos feridos ou próximos (< 18m) + Números de Dano!
    for e in &ctx.combat.enemies {
        if !e.active {
            continue;
        }
        let dist = e.pos.distance(ctx.player_pos);
        let damaged = e.hp < e.max_hp - 0.1;
        if !damaged && dist > 18.0 {
            continue;
        }
        let head = e.pos + Vec3::new(0.0, e.kind.height() + if e.is_elite { 0.68 } else { 0.42 }, 0.0);
        if let Some((sx, sy)) = project_world_to_screen(head, ctx.view_proj, w, h) {
            let bw = ((if e.is_elite { 76.0 } else { 58.0 }) * scale).round();
            let bh = ((if e.is_elite { 8.0 } else { 6.0 }) * scale).round();
            let bx = (sx - bw * 0.5).floor();
            let by = (sy - bh).floor();
            let tag = if e.is_elite {
                format!("LV.{} {} *", e.zone_level.max(1), e.kind.name())
            } else {
                format!("LV.{} {}", e.zone_level.max(1), e.kind.name())
            };
            draw_text_centered(
                &mut hud,
                sx,
                by - 12.0 * scale,
                (1.02 * scale).max(1.0),
                &tag,
                if e.is_elite { gold } else { cream },
            );
            hud.rect_px(bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, [0.05, 0.04, 0.08, 0.85]);
            let fill = (bw * (e.hp / e.max_hp).clamp(0.0, 1.0)).round();
            if fill > 0.0 {
                hud.rect_px(bx, by, fill, bh, if e.is_elite { [1.0, 0.56, 0.16, 1.0] } else { crimson });
            }
            hud.border_px(bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, 1.0, if e.is_elite { gold } else { gold_dim });
        }
    }

    // 1a) Badge pulsante de COMBO X# na direita da tela quando em sequência de golpes!
    let chero = &ctx.combat.hero;
    if chero.combo_count >= 2 && chero.combo_timer > 0.0 {
        let cw = (138.0 * scale).round();
        let ch = (48.0 * scale).round();
        let cx = (w - cw - 18.0 * scale).floor();
        let cy = (h * 0.44).floor();
        let hot = chero.combo_count >= 5;
        let border = if hot { gold } else { cyan };
        hud.glass_panel_px(cx, cy, cw, ch, 10.0 * scale, [0.09, 0.07, 0.14, 0.82], border);
        draw_text_centered(
            &mut hud,
            cx + cw * 0.5,
            cy + 7.0 * scale,
            (2.0 * scale).round().max(1.5),
            &format!("{}X COMBO", chero.combo_count),
            if hot { gold } else { cream },
        );
        let bonus_pct = (chero.combo_count.min(12) * 4) as u32;
        draw_text_centered(
            &mut hud,
            cx + cw * 0.5,
            cy + 27.0 * scale,
            (1.05 * scale).max(1.0),
            &format!("+{}% DMG", bonus_pct),
            if hot { [1.0, 0.64, 0.24, 1.0] } else { cyan },
        );
        let ratio = (chero.combo_timer / 4.5).clamp(0.0, 1.0);
        let bw = cw - 16.0 * scale;
        hud.rect_px(cx + 8.0 * scale, cy + ch - 7.0 * scale, bw, 3.0 * scale, [0.06, 0.06, 0.10, 0.9]);
        hud.rect_px(cx + 8.0 * scale, cy + ch - 7.0 * scale, (bw * ratio).round(), 3.0 * scale, border);
    }
    for fl in &ctx.combat.floaters {
        if !fl.active {
            continue;
        }
        if let Some((sx, sy)) = project_world_to_screen(fl.pos, ctx.view_proj, w, h) {
            let alpha = (fl.life / (fl.max_life * 0.45)).clamp(0.0, 1.0);
            let px = (2.0 * fl.scale * scale).round().max(1.5);
            let col = [fl.color[0], fl.color[1], fl.color[2], fl.color[3] * alpha];
            draw_text_centered(&mut hud, sx + 1.5, sy + 1.5, px, &fl.text, [0.0, 0.0, 0.0, 0.65 * alpha]);
            draw_text_centered(&mut hud, sx, sy, px, &fl.text, col);
        }
    }

    // 1a-bis) Rótulos Flutuantes Diablo/Cube World sobre Equipamentos no Chão + [F] PICK UP!
    {
        let nearest_idx = ctx.combat.nearest_gear_drop(ctx.player_pos).map(|(i, _)| i);
        for (i, d) in ctx.combat.drops.iter().enumerate() {
            if !d.active {
                continue;
            }
            if let crate::combat::LootKind::Gear(ref item) = d.kind {
                let dist = d.pos.distance(ctx.player_pos);
                if dist > 26.0 {
                    continue;
                }
                if let Some((sx, sy)) = project_world_to_screen(d.pos + Vec3::new(0.0, 1.45, 0.0), ctx.view_proj, w, h) {
                    let is_near = nearest_idx == Some(i);
                    let rc = item.rarity.color_rgba();
                    let cur_sc = ctx.combat.hero.equipped.get_slot(item.slot).map(|g| g.total_score() as i32).unwrap_or(0);
                    let diff = item.total_score() as i32 - cur_sc;
                    let title = if is_near {
                        format!("[F] [{}] {}", item.rarity.name(), item.name)
                    } else {
                        format!("[{}] {}", item.rarity.name(), item.name)
                    };
                    let mut delta_str = if cur_sc == 0 {
                        format!("NEW {} (+{} PWR)", item.slot.label(), item.total_score())
                    } else if diff > 0 {
                        format!("+{} PWR UPGRADE", diff)
                    } else if diff < 0 {
                        format!("{} PWR", diff)
                    } else {
                        "EQUAL PWR".to_string()
                    };
                    if item.effect != world_sim::profile::ItemEffect::None {
                        delta_str.push_str(&format!(" | {}", item.effect.name()));
                    }
                    let lpx = (1.06 * scale).max(0.95);
                    let pill_w = ((title.len().max(delta_str.len()) as f32) * 6.8 * scale + 18.0 * scale).max(118.0 * scale);
                    let pill_h = (32.0 * scale).round();
                    let px_b = (sx - pill_w * 0.5).floor();
                    let py_b = (sy - pill_h).floor();
                    hud.rounded_btn_px(
                        px_b,
                        py_b,
                        pill_w,
                        pill_h,
                        6.0 * scale,
                        if is_near { [0.09, 0.08, 0.14, 0.94] } else { [0.05, 0.06, 0.10, 0.84] },
                        if is_near { gold } else { rc },
                    );
                    draw_text_centered(&mut hud, sx, py_b + 4.5 * scale, lpx, &title, rc);
                    let dcol = if diff > 0 || cur_sc == 0 { emerald } else if diff < 0 { crimson } else { cream };
                    draw_text_centered(&mut hud, sx, py_b + 17.5 * scale, (0.94 * scale).max(0.88), &delta_str, dcol);
                }
            }
        }
    }

    // 1a-quater) Nameplates 3D->2D dos NPCs Vivos da Base (Guide Aldric, Blacksmith Borin, Alchemist Lyra!)
    for (nkind, npos) in ctx.combat.active_base_npcs() {
        let d = ctx.player_pos.distance(npos);
        if d > 18.0 {
            continue;
        }
        if let Some((sx, sy)) = project_world_to_screen(npos + Vec3::new(0.0, 2.75, 0.0), ctx.view_proj, w, h) {
            let acc = nkind.accent();
            let near = d <= 4.5;
            let title = nkind.name();
            let sub = if near { nkind.prompt() } else { "Base Resident NPC" };
            let px_t = (1.12 * scale).max(0.96);
            let px_s = (0.94 * scale).max(0.86);
            let pw = ((title.len().max(sub.len()) as f32) * 6.8 * scale + 20.0 * scale).max(122.0 * scale);
            let ph = (34.0 * scale).round();
            let px0 = (sx - pw * 0.5).floor();
            let py0 = (sy - ph).floor();
            hud.rounded_btn_px(
                px0,
                py0,
                pw,
                ph,
                7.0 * scale,
                if near { [0.12, 0.095, 0.072, 0.94] } else { [0.08, 0.065, 0.052, 0.84] },
                if near { gold } else { acc },
            );
            draw_text_centered(&mut hud, sx, py0 + 5.0 * scale, px_t, title, acc);
            draw_text_centered(&mut hud, sx, py0 + 19.0 * scale, px_s, sub, if near { gold } else { cream });
        }
    }

    // 1a-ter) Toasts Comparativos de Loot (canto direito abaixo do minimapa!)
    if !ctx.combat.loot_toasts.is_empty() {
        let tw = (248.0 * scale).round();
        let th = (56.0 * scale).round();
        let tx = (w - tw - 18.0 * scale).floor();
        let mut ty = (242.0 * scale).round();
        for toast in &ctx.combat.loot_toasts {
            let alpha = (toast.timer / 0.7).clamp(0.0, 1.0);
            let bg = [0.06, 0.07, 0.11, 0.90 * alpha];
            let border = [toast.color[0], toast.color[1], toast.color[2], 0.92 * alpha];
            hud.rounded_btn_px(tx, ty, tw, th, 8.0 * scale, bg, border);
            hud.rect_px(tx + 3.0, ty + 6.0 * scale, (4.0 * scale).round(), th - 12.0 * scale, border);
            draw_text(&mut hud, tx + 13.0 * scale, ty + 6.0 * scale, (1.06 * scale).max(0.95), &toast.title, [toast.color[0], toast.color[1], toast.color[2], alpha]);
            draw_text(&mut hud, tx + 13.0 * scale, ty + 23.0 * scale, (0.95 * scale).max(0.88), &toast.stats, [cream[0], cream[1], cream[2], alpha]);
            let dcol = if toast.is_upgrade { emerald } else { gold };
            draw_text(&mut hud, tx + 13.0 * scale, ty + 39.0 * scale, (0.95 * scale).max(0.88), &toast.delta, [dcol[0], dcol[1], dcol[2], alpha]);
            ty += th + 7.0 * scale;
        }
    }

    // 1b) Placas de Nome 3D->2D + barra de HP sobre cada parceiro Co-op!
    for (pname, ppos, php, pmax) in ctx.peers {
        let head = *ppos + Vec3::new(0.0, 2.28, 0.0);
        if let Some((sx, sy)) = project_world_to_screen(head, ctx.view_proj, w, h) {
            let dist = ppos.distance(ctx.player_pos);
            let lbl = format!("{} ({:.0}M)", pname, dist);
            let npx = (1.45 * scale).round().max(1.0);
            let bw = (74.0 * scale).max(lbl.len() as f32 * 5.2 * npx);
            let bh = (24.0 * scale).round();
            let bx = (sx - bw * 0.5).floor();
            let by = (sy - bh).floor();
            hud.rect_px(bx, by, bw, bh, [0.06, 0.08, 0.14, 0.80]);
            hud.border_px(bx, by, bw, bh, 1.0, cyan);
            draw_text_centered(&mut hud, sx, by + 4.0 * scale, npx, &lbl, cyan);
            let hbw = bw - 10.0;
            let hbh = (4.0 * scale).round().max(3.0);
            let hbx = bx + 5.0;
            let hby = by + bh - hbh - 3.0;
            hud.rect_px(hbx, hby, hbw, hbh, [0.08, 0.04, 0.06, 0.95]);
            let fill = (hbw * (*php / (*pmax).max(1.0)).clamp(0.0, 1.0)).round();
            if fill > 0.0 {
                hud.rect_px(hbx, hby, fill, hbh, emerald);
            }
        }
    }

    // 2) Bússola em Vidro Translúcido arredondado no topo!
    let comp_w = (336.0 * scale).round();
    let comp_h = (28.0 * scale).round();
    let comp_x = ((w - comp_w) * 0.5).floor();
    let comp_y = (14.0 * scale).round();
    hud.glass_panel_px(comp_x, comp_y, comp_w, comp_h, 12.0 * scale, [0.06, 0.07, 0.11, 0.72], gold_dim);
    hud.rect_px(comp_x + comp_w * 0.5 - 1.0, comp_y + comp_h - 4.0, 2.0, 4.0, gold);

    let cardinals = [
        ("N", std::f32::consts::PI),
        ("NE", std::f32::consts::FRAC_PI_4 * 3.0),
        ("E", std::f32::consts::FRAC_PI_2),
        ("SE", std::f32::consts::FRAC_PI_4),
        ("S", 0.0f32),
        ("SW", -std::f32::consts::FRAC_PI_4),
        ("W", -std::f32::consts::FRAC_PI_2),
        ("NW", -std::f32::consts::FRAC_PI_4 * 3.0),
    ];
    let fov_span = 1.65f32;
    let c_px = (1.5 * scale).round().max(1.0);
    let sub_px = (1.1 * scale).max(1.0);
    for (lbl, ang) in cardinals {
        let diff = wrap_angle(ctx.cam_yaw - ang);
        if diff.abs() < fov_span {
            let tx = comp_x + comp_w * 0.5 + (diff / fov_span) * (comp_w * 0.46);
            let is_main = lbl.len() == 1;
            let col = if lbl == "N" { gold } else if is_main { cream } else { [0.68, 0.66, 0.72, 0.75] };
            draw_text_centered(
                &mut hud,
                tx,
                comp_y + if is_main { 6.0 } else { 8.0 } * scale,
                if is_main { c_px } else { sub_px },
                lbl,
                col,
            );
        }
    }
    for lm in ctx.landmarks {
        let d = lm.pos - ctx.player_pos;
        if d.length_squared() < 9.0 {
            continue;
        }
        let ang = d.x.atan2(d.z);
        let diff = wrap_angle(ctx.cam_yaw - ang);
        if diff.abs() < fov_span {
            let tx = comp_x + comp_w * 0.5 + (diff / fov_span) * (comp_w * 0.46);
            let col = match lm.kind {
                AnimatedLandmarkKind::Campfire => [1.0, 0.58, 0.22, 1.0],
                AnimatedLandmarkKind::Windmill => gold,
                AnimatedLandmarkKind::SkySanctuary => cyan,
                AnimatedLandmarkKind::TreasureChest => [1.0, 0.88, 0.34, 1.0],
                AnimatedLandmarkKind::VillageNpc => emerald,
                AnimatedLandmarkKind::WindObelisk => [0.42, 0.96, 1.0, 1.0],
                AnimatedLandmarkKind::WaterfallBase => continue,
            };
            let ds = (7.0 * scale).round();
            hud.rect_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, col);
            hud.border_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, 1.0, [0.05, 0.04, 0.08, 0.9]);
        }
    }
    // Pinos Ciano brilhantes dos parceiros Co-op na Bússola!
    for (_pname, ppos, _, _) in ctx.peers {
        let d = *ppos - ctx.player_pos;
        if d.length_squared() < 4.0 {
            continue;
        }
        let ang = d.x.atan2(d.z);
        let diff = wrap_angle(ctx.cam_yaw - ang);
        if diff.abs() < fov_span {
            let tx = comp_x + comp_w * 0.5 + (diff / fov_span) * (comp_w * 0.46);
            let ds = (9.0 * scale).round();
            hud.rect_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, cyan);
            hud.border_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, 1.5, cream);
        }
    }
    // Pino brilhante do Evento Dinâmico ativo na Bússola!
    if let Some((ev_pos, _, ev_col)) = ctx.event_pin {
        let d = ev_pos - ctx.player_pos;
        if d.length_squared() >= 9.0 {
            let ang = d.x.atan2(d.z);
            let diff = wrap_angle(ctx.cam_yaw - ang);
            if diff.abs() < fov_span {
                let tx = comp_x + comp_w * 0.5 + (diff / fov_span) * (comp_w * 0.46);
                let ds = (11.0 * scale).round();
                hud.rect_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, ev_col);
                hud.border_px(tx - ds * 0.5, comp_y + (comp_h - ds) * 0.5, ds, ds, 1.5, gold);
            }
        }
    }

    // Tag de Bioma atual + Nível de Perigo da Zona logo abaixo da Bússola!
    {
        let zlv = ctx.zone_danger_level.max(1);
        let zcol = if zlv >= 18 {
            [0.86, 0.36, 0.98, 1.0]
        } else if zlv >= 10 {
            crimson
        } else if zlv >= 5 {
            gold
        } else {
            emerald
        };
        let z_txt = format!("{}  |  ZONE LV.{}", ctx.biome_banner_name.to_uppercase(), zlv);
        let zpill_w = ((z_txt.len() as f32) * 7.4 * scale + 22.0 * scale).min(comp_w + 48.0 * scale);
        hud.rounded_btn_px(
            w * 0.5 - zpill_w * 0.5,
            comp_y + comp_h + 3.0 * scale,
            zpill_w,
            (17.0 * scale).round(),
            7.0 * scale,
            [0.04, 0.05, 0.08, 0.72],
            [zcol[0], zcol[1], zcol[2], 0.45],
        );
        draw_text_centered(
            &mut hud,
            w * 0.5,
            comp_y + comp_h + 6.5 * scale,
            (1.12 * scale).max(1.0),
            &z_txt,
            zcol,
        );
        // Faixa sutil de Santuário da Base OU Perigo Noturno (2X XP & Rare Loot | [H] Base)!
        let in_base = ctx.combat.in_base_safe_zone(ctx.player_pos);
        if in_base || ctx.combat.is_night {
            let (st_txt, st_col) = if in_base {
                let r_tag = if ctx.combat.rested_timer > 0.0 { "  |  RESTED" } else { "" };
                (format!("BASE SANCTUARY (SAFE){}  |  [F] REST/SLEEP", r_tag), emerald)
            } else {
                ("NIGHTFALL DANGER  |  2X XP & RARE LOOT  |  [H] BASE".to_string(), [0.94, 0.42, 0.88, 1.0])
            };
            let sp_w = ((st_txt.len() as f32) * 6.4 * scale + 20.0 * scale).min(w - 80.0);
            let sp_y = comp_y + comp_h + 23.0 * scale;
            hud.rounded_btn_px(
                w * 0.5 - sp_w * 0.5,
                sp_y,
                sp_w,
                (16.0 * scale).round(),
                6.0 * scale,
                [0.04, 0.045, 0.08, 0.76],
                [st_col[0], st_col[1], st_col[2], 0.48],
            );
            draw_text_centered(&mut hud, w * 0.5, sp_y + 3.5 * scale, (0.98 * scale).max(0.90), &st_txt, st_col);
        }
    }

    // 2b) Barra Épica de World Boss no topo central (com pill de leitura sob o título e folga limpa!)
    if ctx.combat.boss.active {
        let boss = &ctx.combat.boss;
        let b_w = (460.0 * scale).min(w - 80.0);
        let b_h = (16.0 * scale).round();
        let bx = ((w - b_w) * 0.5).floor();
        let by = comp_y + comp_h + 50.0 * scale;
        let title = boss.kind.title(boss.phase2);
        let tpill_w = ((title.len() as f32) * 8.6 * scale + 26.0 * scale).min(b_w + 30.0 * scale);
        hud.rounded_btn_px(
            w * 0.5 - tpill_w * 0.5,
            by - 21.0 * scale,
            tpill_w,
            (18.0 * scale).round(),
            6.0 * scale,
            [0.05, 0.04, 0.08, 0.76],
            if boss.phase2 { crimson } else { gold_dim },
        );
        draw_text_centered(&mut hud, w * 0.5, by - 16.5 * scale, (1.42 * scale).round().max(1.0), title, if boss.phase2 { crimson } else { gold });
        hud.rounded_btn_px(bx - 4.0, by - 4.0, b_w + 8.0, b_h + 8.0, 6.0 * scale, [0.05, 0.04, 0.08, 0.92], gold);
        let fill = (b_w * (boss.hp / boss.max_hp).clamp(0.0, 1.0)).round();
        if fill > 0.0 {
            let bcol = boss.kind.bar_color(boss.phase2);
            hud.rect_px(bx, by, fill, b_h, bcol);
            hud.rect_px(bx, by, fill, 3.0, [1.0, 0.90, 0.96, 0.38]);
        }
        draw_text_centered(&mut hud, w * 0.5, by + 3.0 * scale, (1.2 * scale).max(1.0), &format!("{:.0} / {:.0}", boss.hp, boss.max_hp), cream);
    }

    // 2c) Minimapa Circular RPG AAA (Alta Resolução 41x41 com Relevo Topográfico, Anel Dourado N/S/E/W fora do mapa, POIs & Seta Rotativa!)
    {
        let map_d = (148.0 * scale).round().clamp(112.0, 186.0);
        let map_r = map_d * 0.5;
        let cx = (w - map_r - 28.0 * scale).floor();
        let cy = (map_r + 24.0 * scale).floor();

        // Sombra externa + Moldura Circular Dupla Dourada (GPU SDF perfeito!)
        let outer_d = map_d + 16.0 * scale;
        hud.rounded_btn_px(cx - outer_d * 0.5, cy - outer_d * 0.5 + 3.0, outer_d, outer_d, outer_d * 0.5, [0.02, 0.025, 0.045, 0.65], [0.0, 0.0, 0.0, 0.0]);
        hud.rounded_btn_px(cx - outer_d * 0.5, cy - outer_d * 0.5, outer_d, outer_d, outer_d * 0.5, [0.07, 0.08, 0.12, 0.96], gold);
        let inner_d = map_d + 4.0 * scale;
        hud.rounded_btn_px(cx - inner_d * 0.5, cy - inner_d * 0.5, inner_d, inner_d, inner_d * 0.5, [0.04, 0.06, 0.09, 1.0], gold_dim);

        // Grade Topográfica Local 41x41 com overscan de 2 células nas bordas (ZERO cantinhos pretos durante movimento!)
        let half_g = (MINI_GRID as i32) / 2;
        let vis_cells = (MINI_GRID.saturating_sub(4)).max(1) as f32;
        let cell_px = map_d / vis_cells;
        let world_r = (vis_cells * 0.5) * (MINI_STEP as f32);
        let sub_ox = (ctx.player_pos.x - ctx.world_map.mini_center_x as f32) / (MINI_STEP as f32);
        let sub_oz = (ctx.player_pos.z - ctx.world_map.mini_center_z as f32) / (MINI_STEP as f32);
        let clip_r = map_r - cell_px * 0.52;
        let clip_r2 = clip_r * clip_r;
        for gz in 0..MINI_GRID {
            let dz = (gz as f32 - half_g as f32) - sub_oz;
            let py = cy + dz * cell_px;
            let dy = py - cy;
            let dy2 = dy * dy;
            if dy2 > clip_r2 {
                continue;
            }
            let mut gx = 0usize;
            while gx < MINI_GRID {
                let dx = (gx as f32 - half_g as f32) - sub_ox;
                let px = cx + dx * cell_px;
                let dist_sq = (px - cx) * (px - cx) + dy2;
                let col = ctx.world_map.mini_cells[gz * MINI_GRID + gx];
                if dist_sq > clip_r2 || col[3] <= 0.1 {
                    gx += 1;
                    continue;
                }
                let edge = (dist_sq.sqrt() / clip_r).clamp(0.0, 1.0);
                let vig = 1.0 - edge * edge * edge * 0.24;
                let base_c = [col[0] * vig, col[1] * vig, col[2] * vig, 1.0];
                let mut run_len = 1usize;
                while gx + run_len < MINI_GRID {
                    let ngx = gx + run_len;
                    let ndx = (ngx as f32 - half_g as f32) - sub_ox;
                    let npx = cx + ndx * cell_px;
                    let nd2 = (npx - cx) * (npx - cx) + dy2;
                    let ncol = ctx.world_map.mini_cells[gz * MINI_GRID + ngx];
                    if nd2 > clip_r2 || ncol[3] <= 0.1 {
                        break;
                    }
                    let nedge = (nd2.sqrt() / clip_r).clamp(0.0, 1.0);
                    let nvig = 1.0 - nedge * nedge * nedge * 0.24;
                    let nr = ncol[0] * nvig;
                    let ng = ncol[1] * nvig;
                    let nb = ncol[2] * nvig;
                    if (nr - base_c[0]).abs() < 0.028
                        && (ng - base_c[1]).abs() < 0.028
                        && (nb - base_c[2]).abs() < 0.028
                    {
                        run_len += 1;
                    } else {
                        break;
                    }
                }
                hud.rect_px(
                    px - cell_px * 0.5,
                    py - cell_px * 0.5,
                    cell_px * (run_len as f32) + 0.65,
                    cell_px + 0.65,
                    base_c,
                );
                gx += run_len;
            }
        }

        // Helper para projetar posição de mundo no disco circular do minimapa (com clamp opcional na borda!)
        let map_pin = |target: Vec3, clamp_rim: bool| -> Option<(f32, f32)> {
            let dx = target.x - ctx.player_pos.x;
            let dz = target.z - ctx.player_pos.z;
            let nx = dx / world_r;
            let nz = dz / world_r;
            let d = (nx * nx + nz * nz).sqrt();
            if d <= 0.94 {
                Some((cx + nx * (map_r - 4.0), cy + nz * (map_r - 4.0)))
            } else if clamp_rim && d > 0.001 {
                Some((cx + (nx / d) * (map_r - 3.0), cy + (nz / d) * (map_r - 3.0)))
            } else {
                None
            }
        };

        // Marcador da Vila / Spawn (0,0) quando perto ou na borda
        if let Some((vx, vy)) = map_pin(Vec3::ZERO, false) {
            hud.rounded_btn_px(vx - 4.5, vy - 4.5, 9.0, 9.0, 4.5, [0.98, 0.84, 0.34, 0.96], [0.06, 0.05, 0.08, 1.0]);
        }

        // Acampamentos com Baú Selado próximos (diamante âmbar!)
        for camp in &ctx.combat.camps {
            if !camp.looted {
                if let Some((kx, ky)) = map_pin(camp.pos, false) {
                    let ccol = if camp.unsealed { gold } else { [1.0, 0.44, 0.18, 1.0] };
                    hud.rect_px(kx - 3.5, ky - 3.5, 7.0, 7.0, ccol);
                    hud.border_px(kx - 4.5, ky - 4.5, 9.0, 9.0, 1.0, [0.05, 0.04, 0.08, 0.95]);
                }
            }
        }

        // Inimigos ativos no radar próximo (pontinhos carmesim sutis!)
        for e in &ctx.combat.enemies {
            if e.active {
                if let Some((ex, ey)) = map_pin(e.pos, false) {
                    let sz = if e.is_elite { 6.0 } else { 4.0 };
                    let ecol = if e.is_elite { gold } else { crimson };
                    hud.rect_px(ex - sz * 0.5, ey - sz * 0.5, sz, sz, ecol);
                }
            }
        }

        // Parceiros Co-op (pino ciano brilhante com clamp na borda!)
        for (_pname, ppos, _, _) in ctx.peers {
            if let Some((px_c, py_c)) = map_pin(*ppos, true) {
                hud.rounded_btn_px(px_c - 4.5, py_c - 4.5, 9.0, 9.0, 4.5, cyan, cream);
            }
        }

        // Evento Dinâmico ativo (clamp na borda se distante!)
        if let Some((ev_pos, _, ev_col)) = ctx.event_pin {
            if let Some((ex_c, ey_c)) = map_pin(ev_pos, true) {
                hud.rounded_btn_px(ex_c - 5.0, ey_c - 5.0, 10.0, 10.0, 5.0, ev_col, gold);
            }
        }

        // World Boss ativo (farol carmesim com anel dourado!)
        if ctx.combat.boss.active {
            if let Some((bx_px, by_px)) = map_pin(ctx.combat.boss.pos, true) {
                let bsz = if ctx.combat.boss.phase2 { 12.0 } else { 10.5 };
                hud.rounded_btn_px(bx_px - bsz * 0.5, by_px - bsz * 0.5, bsz, bsz, bsz * 0.5, crimson, gold);
            }
        }

        // Seta Direcional Rotativa do Herói no centro (apontando para onde a câmera olha!)
        let fx = ctx.cam_yaw.sin();
        let fz = ctx.cam_yaw.cos();
        let rx = -fz;
        let rz = fx;
        // Cone sutil de visão + seta dourada em 3 pontos com contorno escuro
        hud.rounded_btn_px(cx + fx * 9.0 - 4.0, cy + fz * 9.0 - 4.0, 8.0, 8.0, 4.0, [1.0, 0.96, 0.72, 0.32], [0.0; 4]);
        hud.rect_px(cx + fx * 6.5 - 2.5, cy + fz * 6.5 - 2.5, 5.0, 5.0, [0.05, 0.04, 0.08, 0.95]);
        hud.rect_px(cx + fx * 6.5 - 1.7, cy + fz * 6.5 - 1.7, 3.4, 3.4, cream);
        hud.rect_px(cx - fx * 3.0 + rx * 3.2 - 2.0, cy - fz * 3.0 + rz * 3.2 - 2.0, 4.0, 4.0, gold);
        hud.rect_px(cx - fx * 3.0 - rx * 3.2 - 2.0, cy - fz * 3.0 - rz * 3.2 - 2.0, 4.0, 4.0, gold);
        hud.rounded_btn_px(cx - 4.5, cy - 4.5, 9.0, 9.0, 4.5, gold, [0.05, 0.04, 0.08, 0.95]);

        // Badges Cardinais N / S / W / E montados LIMPOS na borda externa do anel dourado (ZERO sobreposição no mapa!)
        let rim_r = map_r + 7.5 * scale;
        let b_sz = (18.0 * scale).round();
        let c_px = (1.12 * scale).max(1.0);
        // Norte em destaque dourado!
        hud.rounded_btn_px(cx - b_sz * 0.55, cy - rim_r - b_sz * 0.5, b_sz * 1.1, b_sz, b_sz * 0.5, [0.16, 0.12, 0.05, 0.96], gold);
        draw_text_centered(&mut hud, cx, cy - rim_r - 3.5 * scale, c_px, "N", gold);
        for &(ox, oy, lbl) in &[(0.0, rim_r, "S"), (-rim_r, 0.0, "W"), (rim_r, 0.0, "E")] {
            let bx = cx + ox;
            let by = cy + oy;
            hud.rounded_btn_px(bx - b_sz * 0.46, by - b_sz * 0.46, b_sz * 0.92, b_sz * 0.92, b_sz * 0.46, [0.06, 0.07, 0.11, 0.94], gold_dim);
            draw_text_centered(&mut hud, bx, by - 3.5 * scale, (1.02 * scale).max(1.0), lbl, cream);
        }

        // Plaquinha translúcida elegante de coordenadas + atalho [M] abaixo do anel circular!
        let pill_w = (map_d + 12.0 * scale).round();
        let pill_h = (22.0 * scale).round();
        let pill_y = cy + rim_r + b_sz * 0.5 + 5.0 * scale;
        hud.rounded_btn_px(cx - pill_w * 0.5, pill_y, pill_w, pill_h, 8.0 * scale, bg_slate, gold_dim);
        let coord_txt = format!("X:{:.0}  Z:{:.0}  [M]", ctx.player_pos.x, ctx.player_pos.z);
        draw_text_centered(&mut hud, cx, pill_y + 6.0 * scale, (1.06 * scale).max(1.0), &coord_txt, gold);

        // Badge Co-op abaixo da plaquinha de coordenadas!
        if let Some(badge) = ctx.coop_badge {
            let by_b = pill_y + pill_h + 6.0 * scale;
            let bh_b = (22.0 * scale).round();
            hud.rounded_btn_px(cx - pill_w * 0.5, by_b, pill_w, bh_b, 7.0 * scale, [0.06, 0.14, 0.19, 0.88], cyan);
            draw_text_centered(&mut hud, cx, by_b + 6.0 * scale, (1.06 * scale).max(1.0), badge, cyan);
        }
    }

    // 2d) Badge opcional de FPS + Card Glass-Fantasy de Evento Dinâmico Ativo no canto superior esquerdo!
    let mut tl_y = (16.0 * scale).round();
    if let Some(fps) = ctx.fps_badge {
        let fw = (92.0 * scale).round();
        let fh = (24.0 * scale).round();
        let fx = (18.0 * scale).round();
        let fcol = if fps >= 55.0 { emerald } else if fps >= 35.0 { gold } else { crimson };
        hud.rounded_btn_px(fx, tl_y, fw, fh, 7.0 * scale, [0.055, 0.062, 0.098, 0.80], fcol);
        draw_text_centered(&mut hud, fx + fw * 0.5, tl_y + 6.0 * scale, (1.15 * scale).max(1.0), &format!("{:.0} FPS", fps), fcol);
        tl_y += fh + 8.0 * scale;
    }
    if ctx.combat.is_night {
        let nw = (196.0 * scale).round();
        let nh = (24.0 * scale).round();
        let nx = (18.0 * scale).round();
        hud.rounded_btn_px(nx, tl_y, nw, nh, 7.0 * scale, [0.14, 0.06, 0.08, 0.86], [0.98, 0.44, 0.34, 0.90]);
        draw_text_centered(&mut hud, nx + nw * 0.5, tl_y + 6.0 * scale, (1.02 * scale).max(0.92), "NIGHT: 2X XP & RARE LOOT", [1.0, 0.66, 0.44, 1.0]);
        tl_y += nh + 6.0 * scale;
    }
    if let Some((ref d_title, ref d_sub)) = ctx.dungeon_banner {
        let dw = (312.0 * scale).round();
        let dh = (48.0 * scale).round();
        let dx = (18.0 * scale).round();
        hud.glass_panel_px(dx, tl_y, dw, dh, 9.0 * scale, [0.095, 0.068, 0.062, 0.88], [0.96, 0.72, 0.30, 0.90]);
        draw_text(&mut hud, dx + 12.0 * scale, tl_y + 8.0 * scale, (1.14 * scale).max(1.0), d_title, gold);
        draw_text(&mut hud, dx + 12.0 * scale, tl_y + 26.0 * scale, (0.98 * scale).max(0.90), d_sub, cream);
        tl_y += dh + 8.0 * scale;
    } else if !ctx.combat.quest.active {
        // Trilha de Jornada Terraria sempre visível desde o Minuto 1 (0/6 Selos de Boss!)
        let (j_title, j_sub) = ctx.combat.hero.journey_status();
        let jw = (296.0 * scale).round();
        let jh = (46.0 * scale).round();
        let jx = (18.0 * scale).round();
        hud.glass_panel_px(jx, tl_y, jw, jh, 9.0 * scale, [0.075, 0.068, 0.062, 0.82], gold_dim);
        draw_text(&mut hud, jx + 11.0 * scale, tl_y + 7.0 * scale, (1.08 * scale).max(0.96), &j_title, gold);
        draw_text(&mut hud, jx + 11.0 * scale, tl_y + 24.0 * scale, (0.94 * scale).max(0.88), &j_sub, cream);
        tl_y += jh + 8.0 * scale;
    }
    if ctx.combat.quest.active {
        let q = ctx.combat.quest;
        let qw = (248.0 * scale).round();
        let qh = (52.0 * scale).round();
        let qx = (18.0 * scale).round();
        hud.glass_panel_px(qx, tl_y, qw, qh, 9.0 * scale, [0.06, 0.07, 0.11, 0.82], gold);
        draw_text(&mut hud, qx + 10.0 * scale, tl_y + 7.0 * scale, (1.10 * scale).max(1.0), &format!("{} ({}/{})", q.title(), q.progress, q.goal), gold);
        draw_text(&mut hud, qx + 10.0 * scale, tl_y + 23.0 * scale, (0.98 * scale).max(1.0), q.reward_hint(), emerald);
        let bw = qw - 20.0 * scale;
        let by = tl_y + qh - 10.0 * scale;
        hud.rect_px(qx + 10.0 * scale, by, bw, 4.0 * scale, [0.05, 0.05, 0.09, 0.9]);
        let ratio = (q.progress as f32 / q.goal.max(1) as f32).clamp(0.0, 1.0);
        if ratio > 0.0 {
            hud.rect_px(qx + 10.0 * scale, by, (bw * ratio).round(), 4.0 * scale, gold);
        }
        tl_y += qh + 8.0 * scale;
    }
    if let Some((ref ev_title, ref ev_sub, ev_col, ev_ratio)) = ctx.event_status {
        let ew = (324.0 * scale).round();
        let eh = (56.0 * scale).round();
        let ex = (18.0 * scale).round();
        let ey = tl_y;
        hud.glass_panel_px(ex, ey, ew, eh, 11.0 * scale, [0.065, 0.065, 0.108, 0.84], ev_col);
        let isz = (22.0 * scale).round();
        hud.icon_px(ex + 10.0 * scale, ey + 9.0 * scale, isz, isz, IconId::Sparkle, ev_col);
        draw_text(&mut hud, ex + 16.0 * scale + isz, ey + 8.0 * scale, (1.35 * scale).round().max(1.1), ev_title, ev_col);
        draw_text(&mut hud, ex + 16.0 * scale + isz, ey + 26.0 * scale, (1.04 * scale).max(1.0), ev_sub, cream);
        let pb_x = ex + 12.0 * scale;
        let pb_y = ey + eh - 11.0 * scale;
        let pb_w = ew - 24.0 * scale;
        let pb_h = (5.0 * scale).round().max(4.0);
        hud.rect_px(pb_x, pb_y, pb_w, pb_h, [0.05, 0.04, 0.08, 0.90]);
        let fill_w = (pb_w * ev_ratio.clamp(0.0, 1.0)).round();
        if fill_w > 0.0 {
            hud.rect_px(pb_x, pb_y, fill_w, pb_h, ev_col);
        }
    }

    // 3) Banner de Descoberta de Bioma (estilo Zelda / Elden Ring!) + Level Up Banner (sempre abaixo da barra de Boss se ativa!)
    let banner_offset = if ctx.combat.boss.active { 76.0 * scale } else { 28.0 * scale };
    if ctx.biome_banner_timer > 0.02 && !ctx.biome_banner_name.is_empty() {
        let fade_in = ((3.4 - ctx.biome_banner_timer) / 0.45).clamp(0.0, 1.0);
        let fade_out = (ctx.biome_banner_timer / 0.75).clamp(0.0, 1.0);
        let alpha = fade_in.min(fade_out);
        let by = comp_y + comp_h + banner_offset;
        let bw = (390.0 * scale).round();
        let bh = (46.0 * scale).round();
        let bx = ((w - bw) * 0.5).floor();
        hud.glass_panel_px(
            bx,
            by,
            bw,
            bh,
            12.0 * scale,
            [0.07, 0.07, 0.11, 0.72 * alpha],
            [0.95, 0.78, 0.40, 0.78 * alpha],
        );
        let b_px = (2.3 * scale).round().max(2.0);
        draw_text_centered(&mut hud, w * 0.5, by + 13.0 * scale, b_px, &ctx.biome_banner_name.to_uppercase(), [0.98, 0.90, 0.68, alpha]);
    } else if ctx.combat.hero.level_up_timer > 0.02 {
        let alpha = (ctx.combat.hero.level_up_timer / 0.6).clamp(0.0, 1.0);
        let by = comp_y + comp_h + banner_offset;
        let bw = (420.0 * scale).round();
        let bx = ((w - bw) * 0.5).floor();
        hud.glass_panel_px(bx, by, bw, (40.0 * scale).round(), 11.0 * scale, [0.10, 0.08, 0.14, 0.74 * alpha], [1.0, 0.84, 0.36, 0.85 * alpha]);
        let lbl = format!("LEVEL {} REACHED!  +HP  +MANA  +POWER", ctx.combat.hero.level);
        draw_text_centered(&mut hud, w * 0.5, by + 12.0 * scale, (1.85 * scale).round().max(1.4), &lbl, [1.0, 0.86, 0.34, alpha]);
    }

    // 3b) Target Inspector HUD ao mirar em Fauna (Capybara, Fox, Stag...), NPCs da Base, Inimigos ou Bosses!
    if let Some((ref t_name, ref t_sub, t_hp, t_col)) = ctx.inspected_target {
        let tw = ((t_name.len().max(t_sub.len()) as f32) * 7.2 * scale + 36.0 * scale).clamp(186.0 * scale, 340.0 * scale).round();
        let th = (if t_hp.is_some() { 54.0 } else { 42.0 } * scale).round();
        let tx = ((w - tw) * 0.5).floor();
        let ty = (comp_y + comp_h + if ctx.combat.boss.active { 84.0 } else { 32.0 } * scale).round();
        hud.glass_panel_px(tx, ty, tw, th, 9.0 * scale, [0.085, 0.072, 0.062, 0.88], [t_col[0], t_col[1], t_col[2], 0.85]);
        draw_text_centered(&mut hud, tx + tw * 0.5, ty + 7.0 * scale, (1.35 * scale).round().max(1.1), t_name, t_col);
        draw_text_centered(&mut hud, tx + tw * 0.5, ty + 23.0 * scale, (0.98 * scale).max(0.90), t_sub, cream);
        if let Some(hp_r) = t_hp {
            let bw = tw - 24.0 * scale;
            let bx = tx + 12.0 * scale;
            let by = ty + th - 11.0 * scale;
            hud.rect_px(bx, by, bw, (5.0 * scale).round().max(4.0), [0.05, 0.04, 0.06, 0.92]);
            let fw = (bw * hp_r.clamp(0.0, 1.0)).round();
            if fw > 0.0 {
                hud.rect_px(bx, by, fw, (5.0 * scale).round().max(4.0), t_col);
            }
        }
    }

    // 4) Crosshair central Void & Ember
    let cx = (w * 0.5).floor();
    let cy = (h * 0.5).floor();
    let ch_col = if ctx.aiming_at_block {
        gold
    } else {
        [0.95, 0.96, 1.0, 0.88]
    };
    let arm = if ctx.aiming_at_block { 8.0 } else { 6.0 };
    let gap = 4.0;
    hud.rect_px(cx - gap - arm - 1.0, cy - 2.0, arm + 2.0, 4.0, shadow);
    hud.rect_px(cx + gap - 1.0, cy - 2.0, arm + 2.0, 4.0, shadow);
    hud.rect_px(cx - 2.0, cy - gap - arm - 1.0, 4.0, arm + 2.0, shadow);
    hud.rect_px(cx - 2.0, cy + gap - 1.0, 4.0, arm + 2.0, shadow);
    hud.rect_px(cx - gap - arm, cy - 1.0, arm, 2.0, ch_col);
    hud.rect_px(cx + gap, cy - 1.0, arm, 2.0, ch_col);
    hud.rect_px(cx - 1.0, cy - gap - arm, 2.0, arm, ch_col);
    hud.rect_px(cx - 1.0, cy + gap, 2.0, arm, ch_col);
    hud.rect_px(cx - 1.0, cy - 1.0, 2.0, 2.0, ch_col);

    // Arco/Barra de Carga do Tiro Carregado do Arqueiro ou Barra sutil de Cadência de Ataque logo abaixo do crosshair!
    if ctx.combat.hero.bow_charge > 0.02 {
        let chg = ctx.combat.hero.bow_charge.clamp(0.0, 1.0);
        let cw = (84.0 * scale).round();
        let ch = (6.0 * scale).round();
        let ch_x = (cx - cw * 0.5).floor();
        let ch_y = cy + 20.0 * scale;
        let full = chg >= 0.85;
        hud.rect_px(ch_x - 2.0, ch_y - 2.0, cw + 4.0, ch + 4.0, bg_slate);
        hud.rect_px(ch_x, ch_y, (cw * chg).round(), ch, if full { gold } else { emerald });
        hud.border_px(ch_x - 2.0, ch_y - 2.0, cw + 4.0, ch + 4.0, 1.0, if full { gold } else { gold_dim });
        if full {
            draw_text_centered(&mut hud, cx, ch_y + 10.0 * scale, (1.1 * scale).max(1.0), "MAX POWER!", gold);
        }
    } else if ctx.attack_cd_ratio > 0.02 {
        let ready = (1.0 - ctx.attack_cd_ratio).clamp(0.0, 1.0);
        let cw = (34.0 * scale).round();
        let ch = (3.5 * scale).round().max(3.0);
        let ch_x = (cx - cw * 0.5).floor();
        let ch_y = cy + 16.0 * scale;
        hud.rect_px(ch_x - 1.0, ch_y - 1.0, cw + 2.0, ch + 2.0, [0.05, 0.04, 0.06, 0.78]);
        hud.rect_px(ch_x, ch_y, (cw * ready).round(), ch, [gold[0], gold[1], gold[2], 0.90]);
    }

    // 5) Placa de Vitalidade do Herói em Vidro Translúcido arredondado com ícones reais!
    let vp_w = (248.0 * scale).round();
    let vp_h = (96.0 * scale).round();
    let vp_x = (18.0 * scale).round();
    let vp_y = (h - vp_h - 18.0 * scale).floor();
    hud.glass_panel_px(vp_x, vp_y, vp_w, vp_h, 11.0 * scale, bg_slate, gold_dim);

    let hero = &ctx.combat.hero;
    let lv_s = (38.0 * scale).round();
    hud.rounded_btn_px(vp_x + 10.0 * scale, vp_y + 10.0 * scale, lv_s, lv_s, 8.0 * scale, [0.22, 0.16, 0.11, 0.92], gold);
    draw_text_centered(&mut hud, vp_x + 10.0 * scale + lv_s * 0.5, vp_y + 14.0 * scale, (1.1 * scale).max(1.0), "LV", gold_dim);
    draw_text_centered(&mut hud, vp_x + 10.0 * scale + lv_s * 0.5, vp_y + 26.0 * scale, (1.8 * scale).round().max(1.5), &format!("{}", hero.level), gold);

    let bx = vp_x + lv_s + 26.0 * scale;
    let bw = vp_w - lv_s - 36.0 * scale;
    // HP Bar com gradiente + ícone de Coração
    let hp_y = vp_y + 11.0 * scale;
    let bar_h_sm = (15.0 * scale).round();
    hud.icon_px(bx - 16.0 * scale, hp_y, 14.0 * scale, 14.0 * scale, IconId::Heart, [1.0; 4]);
    hud.rounded_btn_px(bx, hp_y, bw, bar_h_sm, 5.0 * scale, [0.05, 0.04, 0.07, 0.92], [1.0, 1.0, 1.0, 0.14]);
    let hp_fill = ((bw - 2.0) * (hero.hp / hero.max_hp).clamp(0.0, 1.0)).round();
    if hp_fill > 1.0 {
        hud.rect_grad_px(bx + 1.0, hp_y + 1.0, hp_fill, bar_h_sm - 2.0, [0.98, 0.34, 0.36, 1.0], [0.72, 0.14, 0.22, 1.0]);
    }
    draw_text_centered(&mut hud, bx + bw * 0.5, hp_y + 3.5 * scale, (1.25 * scale).round().max(1.0), &format!("{:.0}/{:.0}", hero.hp, hero.max_hp), cream);

    // Mana Bar com gradiente + ícone de Gota de Mana
    let mp_y = hp_y + bar_h_sm + 5.0 * scale;
    hud.icon_px(bx - 16.0 * scale, mp_y, 14.0 * scale, 14.0 * scale, IconId::ManaDrop, [1.0; 4]);
    hud.rounded_btn_px(bx, mp_y, bw, bar_h_sm, 5.0 * scale, [0.04, 0.06, 0.11, 0.92], [1.0, 1.0, 1.0, 0.14]);
    let mp_fill = ((bw - 2.0) * (hero.mana / hero.max_mana).clamp(0.0, 1.0)).round();
    if mp_fill > 1.0 {
        hud.rect_grad_px(bx + 1.0, mp_y + 1.0, mp_fill, bar_h_sm - 2.0, [0.34, 0.80, 1.0, 1.0], [0.14, 0.44, 0.86, 1.0]);
    }
    draw_text_centered(&mut hud, bx + bw * 0.5, mp_y + 3.5 * scale, (1.25 * scale).round().max(1.0), &format!("{:.0} MP", hero.mana), cream);

    // XP Bar fininha com gradiente violeta
    let xp_y = mp_y + bar_h_sm + 7.0 * scale;
    let xp_h = (6.0 * scale).round();
    hud.rect_px(vp_x + 10.0 * scale, xp_y, vp_w - 20.0 * scale, xp_h, [0.05, 0.04, 0.09, 0.92]);
    let xp_fill = ((vp_w - 20.0 * scale) * (hero.xp as f32 / hero.xp_to_next.max(1) as f32).clamp(0.0, 1.0)).round();
    if xp_fill > 0.0 {
        hud.rect_grad_px(vp_x + 10.0 * scale, xp_y, xp_fill, xp_h, [0.88, 0.56, 1.0, 1.0], [0.56, 0.28, 0.88, 1.0]);
    }

    // Rodapé da placa com ícones 16x16 de Poção & Moeda!
    let info_y = xp_y + xp_h + 7.0 * scale;
    let inf_px = (1.25 * scale).round().max(1.0);
    hud.icon_px(vp_x + 10.0 * scale, info_y - 3.0 * scale, 15.0 * scale, 15.0 * scale, IconId::Potion, [1.0; 4]);
    draw_text(&mut hud, vp_x + 28.0 * scale, info_y, inf_px, &format!("[R] {}", hero.potions), emerald);
    hud.icon_px(vp_x + 88.0 * scale, info_y - 3.0 * scale, 15.0 * scale, 15.0 * scale, IconId::GoldCoin, [1.0; 4]);
    draw_text(&mut hud, vp_x + 106.0 * scale, info_y, inf_px, &format!("{}", hero.gold), gold);
    draw_text(&mut hud, vp_x + 162.0 * scale, info_y, inf_px, "[I] BAG", cyan);

    // 5b) Chat Rápido Co-op [ENTER] acima da placa do Herói!
    let visible_chat: Vec<&(String, String, f32, bool)> = ctx
        .chat_lines
        .iter()
        .filter(|(_, _, age, _)| ctx.chat_open || *age < 12.0)
        .collect();
    if ctx.chat_open || !visible_chat.is_empty() {
        let ch_w = (330.0 * scale).round();
        let line_h = (16.0 * scale).round();
        let input_h = if ctx.chat_open { (24.0 * scale).round() } else { 0.0 };
        let ch_h = (visible_chat.len() as f32 * line_h) + input_h + 10.0 * scale;
        let ch_x = vp_x;
        let ch_y = vp_y - ch_h - 8.0 * scale;
        hud.rounded_btn_px(
            ch_x,
            ch_y,
            ch_w,
            ch_h,
            9.0 * scale,
            [0.06, 0.07, 0.11, if ctx.chat_open { 0.86 } else { 0.58 }],
            if ctx.chat_open { cyan } else { [0.78, 0.66, 0.42, 0.25] },
        );
        let cpx = (1.22 * scale).round().max(1.0);
        for (i, (sender, text, age, is_sys)) in visible_chat.iter().enumerate() {
            let fade = if ctx.chat_open { 1.0 } else { (1.0 - ((*age - 9.0) / 3.0).clamp(0.0, 1.0)).clamp(0.0, 1.0) };
            let ly = ch_y + 5.0 * scale + i as f32 * line_h;
            let col = if *is_sys {
                [cyan[0], cyan[1], cyan[2], fade]
            } else {
                [cream[0], cream[1], cream[2], fade]
            };
            let line = format!("{}: {}", sender, text);
            draw_text(&mut hud, ch_x + 8.0 * scale, ly, cpx, &line, col);
        }
        if ctx.chat_open {
            let iy = ch_y + ch_h - input_h - 3.0 * scale;
            hud.rounded_btn_px(ch_x + 5.0, iy, ch_w - 10.0, input_h - 2.0, 6.0 * scale, [0.10, 0.12, 0.18, 0.94], gold);
            let txt = format!("> {}_", ctx.chat_draft);
            draw_text(&mut hud, ch_x + 11.0 * scale, iy + 6.0 * scale, (1.3 * scale).round().max(1.0), &txt, gold);
        }
    }

    // 6) Hotbar 1-9 Unificada estilo Terraria/Minecraft + Slots de Skill [Q] e [E] nas pontas!
    let slot_sz = (40.0 * scale).round();
    let pad = (5.0 * scale).round();
    let outer_pad = (7.0 * scale).round();
    let bar_w = 9.0 * slot_sz + 8.0 * pad + 2.0 * outer_pad;
    let bar_h = slot_sz + 2.0 * outer_pad;
    let bar_x = ((w - bar_w) * 0.5).floor();
    let bar_y = (h - bar_h - 18.0 * scale).floor();

    hud.glass_panel_px(bar_x, bar_y, bar_w, bar_h, 11.0 * scale, bg_slate, gold_dim);

    // Skill Q (esquerda da hotbar) & Skill E (direita da hotbar) em vidro arredondado!
    let (q_name, e_name) = HeroCombatStats::skill_names(ctx.hero_class, hero.subclass);
    let ac = ctx.hero_class.accent_rgb();
    let sk_sz = bar_h;
    for (sx, key_lbl, sk_lbl, cd, max_cd) in [
        (bar_x - sk_sz - 10.0 * scale, "Q", q_name, hero.skill_q_cd, hero.skill_q_max),
        (bar_x + bar_w + 10.0 * scale, "E", e_name, hero.skill_e_cd, hero.skill_e_max),
    ]
    .iter()
    {
        let ready = *cd <= 0.01;
        let fill = if ready {
            [ac[0] * 0.26 + 0.05, ac[1] * 0.26 + 0.06, ac[2] * 0.26 + 0.09, 0.86]
        } else {
            bg_slate
        };
        hud.rounded_btn_px(*sx, bar_y, sk_sz, sk_sz, 10.0 * scale, fill, if ready { gold } else { gold_dim });
        if !ready {
            let ratio = (*cd / (*max_cd).max(0.1)).clamp(0.0, 1.0);
            let ch = ((sk_sz - 8.0) * ratio).round();
            hud.rect_px(*sx + 4.0, bar_y + sk_sz - 4.0 - ch, sk_sz - 8.0, ch, [0.03, 0.03, 0.06, 0.72]);
        }
        draw_text_centered(&mut hud, *sx + sk_sz * 0.5, bar_y + 10.0 * scale, (2.1 * scale).round().max(1.5), key_lbl, if ready { gold } else { [0.6, 0.6, 0.65, 0.8] });
        if ready {
            let short_lbl = match *sk_lbl {
                "WHIRLWIND" => "WHIRL",
                "LEAP SLAM" => "LEAP",
                "WAR CRY" => "CRY",
                "BLOOD SPIN" => "SPIN",
                "HOLY AEGIS" => "HEAL",
                "ARROW VOLLEY" => "VOLLEY",
                "WIND STEP" => "STEP",
                "SNIPER SHOT" => "SNIPE",
                "GALE VOLLEY" => "GALE",
                "ARCANE NOVA" => "NOVA",
                "METEOR DROP" => "METEOR",
                "BLAZE NOVA" => "BLAZE",
                "FROST NOVA" => "FROST",
                "SPIRIT BARRAGE" => "SWARM",
                "SOUL PULSE" => "PULSE",
                "DARK VORTEX" => "VORTEX",
                "HEAL PULSE" => "HEAL",
                other => &other[..other.len().min(6)],
            };
            draw_text_centered(&mut hud, *sx + sk_sz * 0.5, bar_y + sk_sz - 16.0 * scale, (1.02 * scale).max(1.0), short_lbl, cream);
        } else {
            draw_text_centered(&mut hud, *sx + sk_sz * 0.5, bar_y + sk_sz - 18.0 * scale, (1.35 * scale).round().max(1.0), &format!("{:.1}S", cd), cyan);
        }
    }
    // Slot RMB da Mecânica Exclusiva da Classe (logo à direita do [E]!)
    {
        let rx = bar_x + bar_w + sk_sz + 18.0 * scale;
        let rmb_lbl = match ctx.hero_class {
            HeroClass::Warrior => if hero.is_guarding { "GUARD" } else { "PARRY" },
            HeroClass::Rogue => "CHARGE",
            HeroClass::Mage => "BLINK",
            HeroClass::Summoner => "SURGE",
        };
        let rmb_ready = hero.rmb_cd <= 0.01;
        let active_hl = hero.is_guarding || hero.bow_charge > 0.05 || hero.fury_buff_timer > 0.0;
        let fill = if active_hl {
            [0.34, 0.24, 0.10, 0.94]
        } else if rmb_ready {
            [ac[0] * 0.22 + 0.05, ac[1] * 0.22 + 0.06, ac[2] * 0.22 + 0.09, 0.86]
        } else {
            bg_slate
        };
        hud.rounded_btn_px(rx, bar_y, sk_sz, sk_sz, 10.0 * scale, fill, if active_hl { gold } else if rmb_ready { cyan } else { gold_dim });
        if !rmb_ready {
            let ratio = (hero.rmb_cd / hero.rmb_max_cd.max(0.1)).clamp(0.0, 1.0);
            let ch = ((sk_sz - 8.0) * ratio).round();
            hud.rect_px(rx + 4.0, bar_y + sk_sz - 4.0 - ch, sk_sz - 8.0, ch, [0.03, 0.03, 0.06, 0.72]);
        }
        draw_text_centered(&mut hud, rx + sk_sz * 0.5, bar_y + 11.0 * scale, (1.45 * scale).round().max(1.1), "RMB", if active_hl { gold } else { cyan });
        if rmb_ready {
            draw_text_centered(&mut hud, rx + sk_sz * 0.5, bar_y + sk_sz - 16.0 * scale, (1.02 * scale).max(1.0), rmb_lbl, cream);
        } else {
            draw_text_centered(&mut hud, rx + sk_sz * 0.5, bar_y + sk_sz - 18.0 * scale, (1.3 * scale).round().max(1.0), &format!("{:.1}S", hero.rmb_cd), cyan);
        }
    }

    for i in 0..9 {
        let sx = bar_x + outer_pad + (i as f32) * (slot_sz + pad);
        let sy = bar_y + outer_pad;
        let is_sel = i == ctx.selected_slot;

        hud.rounded_btn_px(
            sx,
            sy,
            slot_sz,
            slot_sz,
            7.0 * scale,
            if is_sel { [0.18, 0.16, 0.25, 0.96] } else { slot_bg },
            if is_sel { gold } else { [0.60, 0.64, 0.78, 0.26] },
        );

        if let Some(stack) = hero.inventory.get(i) {
            let (ic, tint) = item_icon_and_tint(stack.kind, ctx.hero_class);
            let inset = (6.0 * scale).round();
            let icon_sz = slot_sz - 2.0 * inset;
            hud.icon_px(sx + inset, sy + inset, icon_sz, icon_sz, ic, tint);
            if stack.count > 1 || stack.kind.is_stackable() {
                let qty_txt = format!("{}", stack.count);
                let qpx = (1.15 * scale).max(1.0);
                let qw = crate::font::measure_text_px(&qty_txt, qpx);
                draw_text(&mut hud, sx + slot_sz - qw - 3.0, sy + slot_sz - 10.0 * scale, qpx, &qty_txt, cream);
            }
        }

        let kpx = (1.05 * scale).max(1.0);
        let dcol = if is_sel { gold } else { [0.72, 0.75, 0.84, 0.72] };
        draw_text(&mut hud, sx + 4.0 * scale, sy + 3.0 * scale, kpx, &format!("{}", i + 1), dcol);
    }

    // Nome do item atualmente na mão acima da barra de Dash!
    let held_label = hero
        .inventory
        .get(ctx.selected_slot)
        .map(|st| st.kind.display_name(ctx.hero_class))
        .unwrap_or_else(|| "EMPTY HAND".to_string());

    // 7) Barra de Dash + Stamina + Prompt de Fogueira [F] acima da hotbar!
    let dash_w = (bar_w * 0.58).round();
    let dash_h = (7.0 * scale).round();
    let dash_x = ((w - dash_w) * 0.5).floor();
    let dash_y = bar_y - dash_h - (8.0 * scale).round();

    hud.rect_px(dash_x - 2.0, dash_y - 2.0, dash_w + 4.0, dash_h + 4.0, bg_slate);
    let fill_w = (dash_w * ctx.dash_ratio.clamp(0.0, 1.0)).round();
    let dash_col = if ctx.dash_ratio >= 0.999 { cyan } else { [0.22, 0.48, 0.68, 0.95] };
    if fill_w > 0.0 {
        hud.rect_px(dash_x, dash_y, fill_w, dash_h, dash_col);
    }
    hud.border_px(dash_x - 2.0, dash_y - 2.0, dash_w + 4.0, dash_h + 4.0, 1.0, gold_dim);

    let show_stamina = ctx.stamina < 0.992 || matches!(ctx.mode, MovementMode::Climbing | MovementMode::Gliding);
    let mut top_anchor_y = dash_y;
    if show_stamina {
        let st_w = (bar_w * 0.58).round();
        let st_h = (6.0 * scale).round();
        let st_x = ((w - st_w) * 0.5).floor();
        let st_y = dash_y - st_h - (6.0 * scale).round();
        top_anchor_y = st_y;

        hud.rect_px(st_x - 2.0, st_y - 2.0, st_w + 4.0, st_h + 4.0, bg_slate);
        let st_fill = (st_w * ctx.stamina.clamp(0.0, 1.0)).round();
        let st_col = if ctx.stamina_exhausted {
            [0.95, 0.28, 0.30, 1.0]
        } else if ctx.stamina < 0.30 {
            [1.0, 0.70, 0.24, 1.0]
        } else {
            emerald
        };
        if st_fill > 0.0 {
            hud.rect_px(st_x, st_y, st_fill, st_h, st_col);
        }
        hud.border_px(st_x - 2.0, st_y - 2.0, st_w + 4.0, st_h + 4.0, 1.0, gold_dim);
    }

    if let Some(prompt) = ctx.interact_prompt {
        let py = top_anchor_y - (36.0 * scale).round();
        let pw = (360.0 * scale).round();
        let px = ((w - pw) * 0.5).floor();
        hud.glass_panel_px(px, py, pw, (28.0 * scale).round(), 10.0 * scale, [0.08, 0.08, 0.13, 0.84], gold);
        draw_text_centered(
            &mut hud,
            w * 0.5,
            py + 8.0 * scale,
            (1.4 * scale).round().max(1.0),
            prompt,
            gold,
        );
    } else if hero.fury_buff_timer > 0.0 {
        let py = top_anchor_y - (30.0 * scale).round();
        let pw = (240.0 * scale).round();
        hud.glass_panel_px(((w - pw) * 0.5).floor(), py, pw, (22.0 * scale).round(), 8.0 * scale, [0.16, 0.11, 0.05, 0.86], gold);
        draw_text_centered(
            &mut hud,
            w * 0.5,
            py + 6.0 * scale,
            (1.32 * scale).round().max(1.0),
            &format!("FURY CRIT READY! ({:.1}S)", hero.fury_buff_timer),
            gold,
        );
    } else {
        let lpx = (1.18 * scale).max(1.0);
        let tw = crate::font::measure_text_px(&held_label, lpx);
        let pw = (tw + 22.0 * scale).max(96.0 * scale);
        let ph = (20.0 * scale).round();
        let py = top_anchor_y - ph - (7.0 * scale).round();
        hud.glass_panel_px(((w - pw) * 0.5).floor(), py, pw, ph, 7.0 * scale, [0.06, 0.07, 0.11, 0.72], [0.76, 0.64, 0.38, 0.36]);
        draw_text_centered(
            &mut hud,
            w * 0.5,
            py + 6.0 * scale,
            lpx,
            &held_label,
            cream,
        );
    }

    (hud.verts, hud.indices)
}
