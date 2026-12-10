//! Sistema de Eventos Dinâmicos do Mundo (Solo & Co-op) — Voxel ARPG Core (Ciclo 4 Sprint 4):
//! 5 Eventos vivos com Feixe Vertical gigante no horizonte (guiando voos de asas!), Tracker na HUD e Pino no Mapa [M]:
//! 1) BloodMoon (Lua de Sangue / Eclipse Void: 2x XP & Essências + ondas de espectros)
//! 2) MeteorShower (Queda de Meteoro: abre cratera real com minérios Aether & Runic Gold + guardiões)
//! 3) GoblinRaid (Invasão Goblin em ondas com Arqueiros + Chefe Elite com Coroa)
//! 4) WanderingCaravan (Mercador Viajante com lanternas vendendo Aether/Runic/Relíquias por Ouro!)
//! 5) SkyRiftTrial (Fenda Celestial com feixe violeta e recompensa épica ao derrotar guardiões!)

use glam::{IVec3, Mat4, Vec3};
use voxel_mesh::micro_voxel::append_box;
use voxel_mesh::vertex::EntityVertex;
use world_sim::blocks::{
    BlockId, BLOCK_AETHER_CRYSTAL, BLOCK_AIR, BLOCK_MAGMA, BLOCK_RUNIC_GOLD, BLOCK_VOLCANIC_BASALT,
};
use world_sim::world_gen::{sample_surface_height, WorldConfig, SEA_LEVEL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldEventKind {
    BloodMoon,
    MeteorShower,
    GoblinRaid,
    WanderingCaravan,
    SkyRiftTrial,
}

impl WorldEventKind {
    pub const ALL: [WorldEventKind; 5] = [
        WorldEventKind::MeteorShower,
        WorldEventKind::GoblinRaid,
        WorldEventKind::WanderingCaravan,
        WorldEventKind::SkyRiftTrial,
        WorldEventKind::BloodMoon,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            WorldEventKind::BloodMoon => "BLOOD MOON ECLIPSE",
            WorldEventKind::MeteorShower => "FALLING METEOR CRATER",
            WorldEventKind::GoblinRaid => "GOBLIN WARBAND RAID",
            WorldEventKind::WanderingCaravan => "WANDERING CARAVAN",
            WorldEventKind::SkyRiftTrial => "SKY RIFT INCURSION",
        }
    }

    pub const fn color_rgba(self) -> [f32; 4] {
        match self {
            WorldEventKind::BloodMoon => [0.96, 0.22, 0.30, 1.0],
            WorldEventKind::MeteorShower => [1.0, 0.60, 0.18, 1.0],
            WorldEventKind::GoblinRaid => [0.46, 0.92, 0.34, 1.0],
            WorldEventKind::WanderingCaravan => [0.32, 0.92, 0.72, 1.0],
            WorldEventKind::SkyRiftTrial => [0.78, 0.44, 1.0, 1.0],
        }
    }

    pub const fn beam_rgb(self) -> [f32; 3] {
        let c = self.color_rgba();
        [c[0], c[1], c[2]]
    }

    pub const fn duration(self) -> f32 {
        match self {
            WorldEventKind::BloodMoon => 110.0,
            WorldEventKind::MeteorShower => 140.0,
            WorldEventKind::GoblinRaid => 120.0,
            WorldEventKind::WanderingCaravan => 150.0,
            WorldEventKind::SkyRiftTrial => 120.0,
        }
    }

    pub const fn kill_goal(self) -> u32 {
        match self {
            WorldEventKind::BloodMoon => 6,
            WorldEventKind::MeteorShower => 3,
            WorldEventKind::GoblinRaid => 6,
            WorldEventKind::WanderingCaravan => 0,
            WorldEventKind::SkyRiftTrial => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveWorldEvent {
    pub kind: WorldEventKind,
    pub pos: Vec3,
    pub timer: f32,
    pub max_timer: f32,
    pub kills_done: u32,
    pub kills_goal: u32,
    pub trades_left: u32,
    pub reward_claimed: bool,
}

pub struct WorldEventSystem {
    pub active: Option<ActiveWorldEvent>,
    pub cooldown: f32,
    pub base_cooldown: f32,
    next_idx: usize,
    pub blood_moon_intensity: f32,
}

impl Default for WorldEventSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldEventSystem {
    pub fn new() -> Self {
        Self {
            active: None,
            cooldown: 95.0, // Primeiro evento acontece ~1.5 min após entrar no mundo (ou imediato com [N]!)
            base_cooldown: 195.0,
            next_idx: 0,
            blood_moon_intensity: 0.0,
        }
    }

    pub fn set_frequency(&mut self, event_freq: u8) {
        self.base_cooldown = match event_freq {
            0 => 320.0, // Low
            2 => 75.0,  // Chaos
            _ => 195.0, // Normal
        };
        if self.active.is_none() {
            self.cooldown = self.base_cooldown * 0.55;
        }
    }

    pub fn is_blood_moon(&self) -> bool {
        self.active
            .as_ref()
            .is_some_and(|e| e.kind == WorldEventKind::BloodMoon)
    }

    /// Dispara o próximo evento dinâmico à frente do jogador e retorna edições de cratera (quando for Meteoro!).
    pub fn trigger_next(
        &mut self,
        player_pos: Vec3,
        cam_yaw: f32,
        cfg: &WorldConfig,
    ) -> (WorldEventKind, Vec3, Vec<(IVec3, BlockId)>) {
        let kind = WorldEventKind::ALL[self.next_idx % WorldEventKind::ALL.len()];
        self.next_idx = self.next_idx.wrapping_add(1);
        self.trigger_kind(kind, player_pos, cam_yaw, cfg)
    }

    pub fn trigger_kind(
        &mut self,
        kind: WorldEventKind,
        player_pos: Vec3,
        cam_yaw: f32,
        cfg: &WorldConfig,
    ) -> (WorldEventKind, Vec3, Vec<(IVec3, BlockId)>) {
        let dist = match kind {
            WorldEventKind::WanderingCaravan => 24.0,
            WorldEventKind::GoblinRaid | WorldEventKind::BloodMoon => 32.0,
            WorldEventKind::MeteorShower | WorldEventKind::SkyRiftTrial => 52.0,
        };
        let mut chosen = Vec3::new(
            player_pos.x + cam_yaw.sin() * dist,
            player_pos.y,
            player_pos.z + cam_yaw.cos() * dist,
        );
        // Garante terra firme acima do nível do mar
        for step in 0..8 {
            let ang = cam_yaw + (step as f32) * 0.78;
            let tx = player_pos.x + ang.sin() * dist;
            let tz = player_pos.z + ang.cos() * dist;
            let (sy, _) = sample_surface_height(tx.floor() as i32, tz.floor() as i32, cfg);
            if sy > SEA_LEVEL + 1 {
                chosen = Vec3::new(tx.floor() + 0.5, (sy + 1) as f32, tz.floor() + 0.5);
                break;
            }
        }

        let mut crater_edits = Vec::new();
        if kind == WorldEventKind::MeteorShower {
            let cx = chosen.x.floor() as i32;
            let cy = (chosen.y.floor() as i32) - 1;
            let cz = chosen.z.floor() as i32;
            // Cratera real de meteoro com Basalto, Magma no núcleo e veios de Aether + Runic Gold!
            for dx in -3i32..=3 {
                for dz in -3i32..=3 {
                    let d2 = dx * dx + dz * dz;
                    if d2 <= 10 {
                        crater_edits.push((IVec3::new(cx + dx, cy + 1, cz + dz), BLOCK_AIR));
                        crater_edits.push((IVec3::new(cx + dx, cy, cz + dz), BLOCK_AIR));
                        let bed_blk = if d2 <= 1 {
                            BLOCK_RUNIC_GOLD
                        } else if d2 <= 4 && (dx + dz).abs() % 2 == 0 {
                            BLOCK_AETHER_CRYSTAL
                        } else if d2 <= 4 {
                            BLOCK_MAGMA
                        } else {
                            BLOCK_VOLCANIC_BASALT
                        };
                        crater_edits.push((IVec3::new(cx + dx, cy - 1, cz + dz), bed_blk));
                    }
                }
            }
            crater_edits.push((IVec3::new(cx, cy, cz), BLOCK_AETHER_CRYSTAL));
        }

        let dur = kind.duration();
        self.active = Some(ActiveWorldEvent {
            kind,
            pos: chosen,
            timer: dur,
            max_timer: dur,
            kills_done: 0,
            kills_goal: kind.kill_goal(),
            trades_left: 5,
            reward_claimed: false,
        });
        self.cooldown = self.base_cooldown;
        (kind, chosen, crater_edits)
    }

    /// Atualiza timer do evento, intensidade da Lua de Sangue e retorna `true` se concluiu um objetivo de abate!
    pub fn update(&mut self, dt: f32, new_kills: u32) -> Option<(WorldEventKind, Vec3)> {
        let target_bm = if self.is_blood_moon() { 1.0 } else { 0.0 };
        self.blood_moon_intensity += (target_bm - self.blood_moon_intensity) * (1.0 - (-2.5 * dt).exp());

        if let Some(ev) = &mut self.active {
            ev.timer -= dt;
            if ev.kills_goal > 0 && new_kills > 0 {
                ev.kills_done = (ev.kills_done + new_kills).min(ev.kills_goal);
                if ev.kills_done >= ev.kills_goal && !ev.reward_claimed {
                    ev.reward_claimed = true;
                    let res = (ev.kind, ev.pos);
                    self.active = None;
                    return Some(res);
                }
            }
            if ev.timer <= 0.0 {
                self.active = None;
            }
        } else {
            self.cooldown = (self.cooldown - dt).max(0.0);
        }
        None
    }

    /// Retorna `(título, subtítulo/progresso, cor, ratio 0..1)` para o Tracker da HUD!
    pub fn hud_status(&self, player_pos: Vec3) -> Option<(String, String, [f32; 4], f32)> {
        let ev = self.active.as_ref()?;
        let dist = Vec3::new(ev.pos.x - player_pos.x, 0.0, ev.pos.z - player_pos.z).length();
        let sub = match ev.kind {
            WorldEventKind::WanderingCaravan => format!(
                "DIST {:.0}M  |  TRADES LEFT: {}  |  PRESS [F] NEAR MERCHANT",
                dist, ev.trades_left
            ),
            WorldEventKind::BloodMoon => format!(
                "2X XP & ESSENCE!  SLAY FOES: {}/{}  |  {:.0}S",
                ev.kills_done, ev.kills_goal, ev.timer
            ),
            _ => format!(
                "DIST {:.0}M  |  GUARDIANS: {}/{}  |  {:.0}S",
                dist, ev.kills_done, ev.kills_goal, ev.timer
            ),
        };
        let ratio = if ev.kills_goal > 0 {
            ev.kills_done as f32 / ev.kills_goal as f32
        } else {
            (ev.timer / ev.max_timer.max(1.0)).clamp(0.0, 1.0)
        };
        Some((ev.kind.title().to_string(), sub, ev.kind.color_rgba(), ratio))
    }

    pub fn active_map_pin(&self) -> Option<(Vec3, &'static str, [f32; 4])> {
        let ev = self.active.as_ref()?;
        Some((ev.pos, ev.kind.title(), ev.kind.color_rgba()))
    }

    /// Renderiza o Feixe Vertical gigante no horizonte (55m de altura!) + estrutura visual do Evento em 3D!
    pub fn append_to_mesh(
        &self,
        verts: &mut Vec<EntityVertex>,
        indices: &mut Vec<u32>,
        time_sec: f32,
    ) {
        let Some(ev) = &self.active else {
            return;
        };
        let col = ev.kind.beam_rgb();
        let pulse = 0.84 + 0.16 * (time_sec * 4.5).sin();
        let pcol = [col[0] * pulse, col[1] * pulse, col[2] * pulse];

        // Feixe vertical épico visível de centenas de metros no horizonte voando de asas!
        let beam_h = 56.0;
        let beam_r = 0.22 + 0.06 * (time_sec * 3.0).sin();
        append_box(
            verts,
            indices,
            Mat4::from_translation(ev.pos + Vec3::new(0.0, beam_h * 0.5, 0.0))
                * Mat4::from_rotation_y(time_sec * 1.4),
            Vec3::new(beam_r, beam_h * 0.5, beam_r),
            pcol,
            1.0,
        );

        match ev.kind {
            WorldEventKind::WanderingCaravan => {
                // Mercador Viajante com mochilhão dourado, chapéu de abas largas e lanterna esmeralda!
                let bob = (time_sec * 2.4).sin() * 0.04;
                let m = Mat4::from_translation(ev.pos + Vec3::new(0.0, bob, 0.0));
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 0.45, 0.0)), Vec3::new(0.24, 0.45, 0.18), [0.22, 0.34, 0.44], 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.15, 0.0)), Vec3::new(0.30, 0.38, 0.22), [0.18, 0.54, 0.46], 0.0);
                // Mochilão de tesouros nas costas!
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.18, -0.32)), Vec3::new(0.34, 0.42, 0.20), [0.56, 0.34, 0.18], 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.65, -0.32)), Vec3::new(0.18, 0.14, 0.14), [0.98, 0.80, 0.30], 0.85);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.72, 0.0)), Vec3::splat(0.22), [0.94, 0.78, 0.64], 0.0);
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.0, 1.98, 0.0)), Vec3::new(0.46, 0.05, 0.46), [0.36, 0.22, 0.16], 0.0);
                // Lanterna flutuante
                append_box(verts, indices, m * Mat4::from_translation(Vec3::new(0.65, 1.45, 0.25)) * Mat4::from_rotation_y(time_sec * 2.0), Vec3::splat(0.14), pcol, 1.0);
            }
            WorldEventKind::SkyRiftTrial | WorldEventKind::BloodMoon => {
                // Fenda / Orbe girando com anéis rúnicos no ar!
                let center = ev.pos + Vec3::new(0.0, 3.2 + (time_sec * 2.0).sin() * 0.35, 0.0);
                let core = Mat4::from_translation(center)
                    * Mat4::from_rotation_y(time_sec * 1.9)
                    * Mat4::from_rotation_x(time_sec * 1.1);
                append_box(verts, indices, core, Vec3::new(0.65, 1.15, 0.65), pcol, 1.0);
                let ring = Mat4::from_translation(center)
                    * Mat4::from_rotation_y(-time_sec * 2.4)
                    * Mat4::from_rotation_z(0.55);
                append_box(verts, indices, ring, Vec3::new(1.65, 0.10, 1.65), [1.0, 0.84, 0.36], 0.85);
            }
            _ => {
                // Anel pulsante no chão marcando o epicentro do Meteoro ou Raid!
                for k in 0..8 {
                    let ang = (k as f32) * (std::f32::consts::TAU / 8.0) + time_sec * 1.5;
                    let rp = ev.pos + Vec3::new(ang.cos() * 2.8, 0.4 + (time_sec * 3.0 + k as f32).sin() * 0.2, ang.sin() * 2.8);
                    append_box(verts, indices, Mat4::from_translation(rp) * Mat4::from_rotation_y(-ang), Vec3::splat(0.18), pcol, 1.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_events_cycle_and_meteor_generates_ore_crater() {
        let mut sys = WorldEventSystem::new();
        let cfg = WorldConfig::default();
        let (kind, pos, edits) = sys.trigger_kind(WorldEventKind::MeteorShower, Vec3::new(0.0, 14.0, 0.0), 0.0, &cfg);
        assert_eq!(kind, WorldEventKind::MeteorShower);
        assert!(pos.length() > 10.0);
        assert!(edits.iter().any(|(_, b)| *b == BLOCK_AETHER_CRYSTAL));
        assert!(edits.iter().any(|(_, b)| *b == BLOCK_RUNIC_GOLD));
        assert!(sys.hud_status(Vec3::ZERO).is_some());
    }
}
