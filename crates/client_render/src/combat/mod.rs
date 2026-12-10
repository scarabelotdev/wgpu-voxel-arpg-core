//! Sistema de Combate ARPG Zero-GC — Voxel ARPG Core:
//! Modularizado em `combat/{mod,types,mesh}.rs`.

mod mesh;
mod types;

pub use mesh::append_boss_showcase_mesh;
pub use types::*;

use crate::particles::ParticlePool;
use glam::Vec3;
use net_proto::{NetBoss, NetEnemy};
use world_sim::blocks::{BLOCK_STONE, BLOCK_WOOD};
use world_sim::profile::{
    GearItem, GearRarity, GearSlot, HeroClass, HeroRace, HeroSaveData, ItemEffect, ItemKind,
    MAT_AETHER, MAT_COPPER, MAT_ESSENCE, MAT_IRON, MAT_RUNIC_GOLD,
};
use world_sim::world_gen::{danger_level_at, sample_surface_height, Biome, WorldConfig, SEA_LEVEL};

const MAX_ENEMIES: usize = 22;
const MAX_DROPS: usize = 36;
const MAX_FLOATERS: usize = 36;

impl CombatSystem {
    pub fn from_save(
        hero_class: HeroClass,
        save: &HeroSaveData,
        spawn: Vec3,
        saved_respawn: Option<[f32; 3]>,
    ) -> Self {
        let mut pet = FoxPet::default();
        if save.has_fox_pet {
            pet.active = true;
            pet.pos = spawn + Vec3::new(1.6, 0.0, 1.4);
        }
        let mut minions = [SummonMinion::default(); 3];
        if hero_class == HeroClass::Summoner {
            for (k, m) in minions.iter_mut().enumerate() {
                let ang = (k as f32) * (std::f32::consts::TAU / 3.0);
                m.active = true;
                m.pos = spawn + Vec3::new(ang.cos() * 2.2, 0.8, ang.sin() * 2.2);
            }
        }
        Self {
            hero: HeroCombatStats::from_save(hero_class, save, spawn, saved_respawn),
            boss: ObsidianBoss::default(),
            pet,
            minions,
            enemies: [Enemy::default(); MAX_ENEMIES],
            drops: vec![LootDrop::default(); MAX_DROPS],
            loot_toasts: Vec::with_capacity(4),
            floaters: vec![FloatingText::default(); MAX_FLOATERS],
            slash_arcs: Vec::with_capacity(16),
            enemy_projectiles: [EnemyProjectile::default(); 36],
            camps: Vec::new(),
            cleared_camps: Vec::new(),
            quest: ActiveQuest::default(),
            remote_client_mode: false,
            peaceful_mode: false,
            pending_client_hits: Vec::new(),
            pending_shared_rewards: Vec::new(),
            recent_kills: 0,
            event_xp_bonus: false,
            is_night: false,
            rested_timer: 0.0,
            recall_cd: 0.0,
            dungeon_floor_y: None,
            pending_crit_sfx: false,
            spawn_timer: 1.0,
            camp_scan_timer: 0.4,
            drop_cursor: 0,
            floater_cursor: 0,
            rng: 0xC04B_A711,
        }
    }

    /// Verifica se ainda há algum inimigo vivo num raio ao redor de uma Câmara da Dungeon.
    pub fn has_active_enemy_near(&self, center: Vec3, radius: f32) -> bool {
        let r2 = radius * radius;
        self.enemies
            .iter()
            .any(|e| e.active && e.pos.distance_squared(center) <= r2)
    }

    /// Dispara um projétil 3D inimigo real e desviável (flechas, orbes arcanos, bolas de fogo de Boss!).
    pub fn spawn_enemy_projectile(
        &mut self,
        pos: Vec3,
        vel: Vec3,
        dmg: f32,
        radius: f32,
        ttl: f32,
        homing: f32,
        color: [f32; 3],
    ) {
        if let Some(slot) = self.enemy_projectiles.iter_mut().find(|p| !p.active) {
            *slot = EnemyProjectile {
                active: true,
                pos,
                vel,
                dmg,
                radius,
                ttl,
                homing,
                color,
            };
        }
    }

    /// Dispara um Arco 3D Luminoso de Golpe (espada, cleave, whirlwind ou combo finisher!)
    pub fn spawn_slash_arc(
        &mut self,
        pos: Vec3,
        yaw: f32,
        radius: f32,
        color: [f32; 3],
        tilt: f32,
        full_ring: bool,
    ) {
        if self.slash_arcs.len() >= 16 {
            self.slash_arcs.remove(0);
        }
        let dur = if full_ring { 0.30 } else { 0.22 };
        self.slash_arcs.push(SlashArc {
            pos,
            yaw,
            radius,
            tilt,
            color,
            life: dur,
            max_life: dur,
            full_ring,
        });
    }

    pub fn nearby_camp_prompt(&self, player_pos: Vec3) -> Option<String> {
        for c in &self.camps {
            if c.looted {
                continue;
            }
            if c.pos.distance(player_pos) < 4.8 {
                if c.unsealed || c.guards_alive == 0 {
                    return Some("[F] OPEN UNSEALED CAMP CHEST!".to_string());
                } else {
                    return Some(format!(
                        "SEALED CAMP CHEST - DEFEAT {} GUARD{} TO UNLOCK!",
                        c.guards_alive,
                        if c.guards_alive == 1 { "" } else { "S" }
                    ));
                }
            }
        }
        None
    }

    pub fn accept_next_quest(&mut self, npc_pos: Vec3, particles: &mut ParticlePool) {
        let next_seq = self.quest.quest_seq.wrapping_add(1);
        let kind = (self.quest.quest_seq % 4) as u8;
        let goal = match kind {
            0 => 5,
            1 => 1,
            2 => 8,
            _ => 1,
        };
        self.quest = ActiveQuest {
            active: true,
            kind,
            progress: 0,
            goal,
            quest_seq: next_seq,
        };
        self.spawn_floater(
            npc_pos + Vec3::new(0.0, 2.5, 0.0),
            format!("QUEST ACCEPTED: {}", self.quest.title()),
            [1.0, 0.88, 0.28, 1.0],
            1.35,
        );
        particles.spawn_magic_impact(npc_pos + Vec3::new(0.0, 1.4, 0.0), [1.0, 0.86, 0.30], 20);
    }

    pub fn advance_quest_progress(&mut self, event_kind: u8, amount: u32, player_pos: Vec3, particles: &mut ParticlePool) {
        if !self.quest.active || amount == 0 {
            return;
        }
        let matches = match (self.quest.kind, event_kind) {
            (0 | 2, 0) => true, // kills
            (1, 1) => true,     // chest / camp
            (3, 2) => true,     // boss kill
            _ => false,
        };
        if !matches {
            return;
        }
        self.quest.progress = (self.quest.progress + amount).min(self.quest.goal);
        if self.quest.progress >= self.quest.goal {
            let k = self.quest.kind;
            self.quest.active = false;
            let (xp, gold, rarity) = match k {
                0 => (180, 65, GearRarity::Rare),
                1 => (220, 80, GearRarity::Rare),
                2 => (280, 110, GearRarity::Epic),
                _ => (450, 180, GearRarity::Legendary),
            };
            self.hero.gold += gold;
            if k == 1 {
                self.hero.add_inv_item(ItemKind::Material(MAT_AETHER), 2);
            } else {
                let sd = self.next_rng() as u64;
                let slot = [GearSlot::Weapon, GearSlot::Helm, GearSlot::Chest, GearSlot::Accessory][(sd as usize) % 4];
                let item = GearItem::generate_drop(slot, rarity, self.hero.level + 1, self.hero.hero_class, sd);
                let lrar = match rarity {
                    GearRarity::Legendary => LootRarity::Legendary,
                    GearRarity::Epic => LootRarity::Epic,
                    _ => LootRarity::Rare,
                };
                self.spawn_drop(player_pos + Vec3::new(0.0, 1.0, 0.0), LootKind::Gear(item), lrar);
            }
            let _ = self.award_xp(xp, player_pos, particles);
            self.spawn_floater(
                player_pos + Vec3::new(0.0, 2.8, 0.0),
                format!("QUEST COMPLETE! +{}XP +{}G", xp, gold),
                [1.0, 0.90, 0.28, 1.0],
                1.55,
            );
            particles.spawn_magic_impact(player_pos + Vec3::new(0.0, 1.5, 0.0), [1.0, 0.86, 0.30], 34);
        }
    }

    pub fn try_open_camp_chest(&mut self, player_pos: Vec3, particles: &mut ParticlePool) -> bool {
        let idx = self.camps.iter().position(|c| {
            !c.looted && (c.unsealed || c.guards_alive == 0) && c.pos.distance(player_pos) < 4.8
        });
        let Some(ci) = idx else {
            return false;
        };
        self.camps[ci].looted = true;
        let cid = self.camps[ci].id;
        let cpos = self.camps[ci].pos;
        let zlv = self.camps[ci].zone_level;
        if !self.cleared_camps.contains(&cid) {
            self.cleared_camps.push(cid);
        }
        self.open_treasure_chest(cpos, particles);
        let bonus_xp = 75 + zlv * 18;
        let _ = self.award_xp(bonus_xp, player_pos, particles);
        self.advance_quest_progress(1, 1, player_pos, particles);
        self.spawn_floater(
            cpos + Vec3::new(0.0, 2.3, 0.0),
            format!("CAMP TREASURE! +{} XP", bonus_xp),
            [1.0, 0.86, 0.28, 1.0],
            1.45,
        );
        true
    }

    pub fn export_net_state(&self) -> (Vec<NetEnemy>, Option<NetBoss>) {
        let mut out = Vec::new();
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.active {
                continue;
            }
            let kind = e.kind.to_u8();
            out.push(NetEnemy {
                idx: i as u8,
                kind,
                pos: [e.pos.x, e.pos.y, e.pos.z],
                yaw: e.yaw,
                hp: e.hp,
                max_hp: e.max_hp,
                hit_flash: e.hit_flash,
                windup: e.windup_timer,
                anim_phase: e.anim_phase,
                color: e.color,
            });
        }
        let boss = if self.boss.active {
            Some(NetBoss {
                kind: self.boss.kind.to_u8(),
                pos: [self.boss.pos.x, self.boss.pos.y, self.boss.pos.z],
                yaw: self.boss.yaw,
                hp: self.boss.hp,
                max_hp: self.boss.max_hp,
                phase2: self.boss.phase2,
                hit_flash: self.boss.hit_flash,
                slam_timer: self.boss.slam_timer,
                slam_origin: [self.boss.slam_origin.x, self.boss.slam_origin.y, self.boss.slam_origin.z],
            })
        } else {
            None
        };
        (out, boss)
    }

    pub fn apply_net_state(&mut self, net_enemies: &[NetEnemy], net_boss: Option<&NetBoss>) {
        let mut seen = [false; MAX_ENEMIES];
        for ne in net_enemies {
            let idx = ne.idx as usize;
            if idx >= MAX_ENEMIES {
                continue;
            }
            seen[idx] = true;
            let kind = EnemyKind::from_u8(ne.kind);
            let e = &mut self.enemies[idx];
            e.active = true;
            e.kind = kind;
            let tgt = Vec3::new(ne.pos[0], ne.pos[1], ne.pos[2]);
            if e.pos.distance_squared(tgt) > 64.0 || !seen[idx] {
                e.pos = tgt;
            } else {
                e.pos = e.pos.lerp(tgt, 0.55);
            }
            e.yaw = ne.yaw;
            e.hp = ne.hp;
            e.max_hp = ne.max_hp;
            e.hit_flash = e.hit_flash.max(ne.hit_flash);
            e.windup_timer = ne.windup;
            e.anim_phase = ne.anim_phase;
            e.color = ne.color;
        }
        for i in 0..MAX_ENEMIES {
            if !seen[i] {
                self.enemies[i].active = false;
            }
        }
        if let Some(nb) = net_boss {
            let tgt = Vec3::new(nb.pos[0], nb.pos[1], nb.pos[2]);
            if !self.boss.active || self.boss.pos.distance_squared(tgt) > 100.0 {
                self.boss.pos = tgt;
            } else {
                self.boss.pos = self.boss.pos.lerp(tgt, 0.55);
            }
            self.boss.active = true;
            self.boss.kind = BossKind::from_u8(nb.kind);
            self.boss.yaw = nb.yaw;
            self.boss.hp = nb.hp;
            self.boss.max_hp = nb.max_hp;
            self.boss.phase2 = nb.phase2;
            self.boss.hit_flash = self.boss.hit_flash.max(nb.hit_flash);
            self.boss.slam_timer = nb.slam_timer;
            self.boss.slam_origin = Vec3::new(nb.slam_origin[0], nb.slam_origin[1], nb.slam_origin[2]);
        } else {
            self.boss.active = false;
        }
    }

    pub fn apply_remote_damage(
        &mut self,
        enemy_idx: u8,
        is_boss: bool,
        dmg: f32,
        push: Vec3,
        particles: &mut ParticlePool,
        host_pos: Vec3,
    ) {
        if is_boss {
            if self.boss.active {
                let _ = self.hit_boss(dmg, particles, host_pos);
            }
        } else {
            let idx = enemy_idx as usize;
            if idx < MAX_ENEMIES && self.enemies[idx].active {
                let _ = self.hit_enemy_idx(idx, dmg, push, 7.0, particles, host_pos);
            }
        }
    }

    pub fn receive_shared_reward(
        &mut self,
        xp: u32,
        gold: u32,
        essence: u32,
        potion: bool,
        pos: Vec3,
        reason: &str,
        player_pos: Vec3,
        particles: &mut ParticlePool,
    ) {
        if gold > 0 {
            self.hero.gold += gold;
        }
        if essence > 0 {
            self.hero.add_inv_item(ItemKind::Material(MAT_ESSENCE), essence);
        }
        if potion {
            self.hero.add_inv_item(ItemKind::Potion, 1);
        }
        if xp > 0 {
            let _ = self.award_xp(xp, player_pos, particles);
        }
        let msg = if !reason.is_empty() {
            format!("{reason} +{xp}XP +{gold}G")
        } else {
            format!("CO-OP LOOT +{xp}XP +{gold}G")
        };
        self.spawn_floater(player_pos + Vec3::new(0.0, 2.45, 0.0), msg, [0.36, 0.94, 1.0, 1.0], 1.2);
        particles.spawn_magic_impact(pos + Vec3::new(0.0, 1.0, 0.0), [1.0, 0.84, 0.34], 16);
    }

    #[inline]
    fn next_rng(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        self.next_rng() as f32 / u32::MAX as f32
    }

    #[inline]
    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand01()
    }

    pub fn spawn_floater(&mut self, pos: Vec3, text: String, color: [f32; 4], scale: f32) {
        self.floaters[self.floater_cursor] = FloatingText {
            active: true,
            pos,
            vel_y: 1.65,
            text,
            color,
            scale,
            life: 1.05,
            max_life: 1.05,
        };
        self.floater_cursor = (self.floater_cursor + 1) % MAX_FLOATERS;
    }

    pub fn spawn_drop(&mut self, pos: Vec3, kind: LootKind, rarity: LootRarity) {
        let is_gear = matches!(kind, LootKind::Gear(_));
        let spread = if is_gear { 3.3 } else { 2.6 };
        let vx = self.rand_range(-spread, spread);
        let vz = self.rand_range(-spread, spread);
        let vy = if is_gear { 7.6 } else { 5.8 };
        self.drops[self.drop_cursor] = LootDrop {
            active: true,
            pos: pos + Vec3::new(0.0, 0.75, 0.0),
            vel: Vec3::new(vx, vy, vz),
            kind,
            rarity,
            age: 0.0,
        };
        self.drop_cursor = (self.drop_cursor + 1) % MAX_DROPS;
    }

    /// Retorna o índice e distância do Equipamento ARPG no chão mais próximo (para etiqueta [F] e coleta Diablo!).
    pub fn nearest_gear_drop(&self, player_pos: Vec3) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, d) in self.drops.iter().enumerate() {
            if !d.active || !matches!(d.kind, LootKind::Gear(_)) || d.age < 0.28 {
                continue;
            }
            let dist = d.pos.distance(player_pos + Vec3::new(0.0, 0.8, 0.0));
            if dist <= 5.4 {
                if best.map(|(_, bd)| dist < bd).unwrap_or(true) {
                    best = Some((i, dist));
                }
            }
        }
        best
    }

    /// Coleta o Equipamento ARPG mais próximo com [F], compara com o slot equipado e dispara Toast Comparativo!
    pub fn pickup_nearest_gear_drop(
        &mut self,
        player_pos: Vec3,
        particles: &mut ParticlePool,
    ) -> Option<world_sim::profile::GearRarity> {
        let (idx, _) = self.nearest_gear_drop(player_pos)?;
        let kind = self.drops[idx].kind.clone();
        let drop_pos = self.drops[idx].pos;
        if let LootKind::Gear(item) = kind {
            self.drops[idx].active = false;
            let rar = item.rarity;
            let rc = rar.color_rgba();
            let cur_score = self
                .hero
                .equipped
                .get_slot(item.slot)
                .map(|g| g.total_score() as i32)
                .unwrap_or(0);
            let new_score = item.total_score() as i32;
            let diff = new_score - cur_score;
            let is_upgrade = diff > 0;
            let delta = if cur_score == 0 {
                format!("NEW SLOT (+{} PWR)", new_score)
            } else if diff > 0 {
                format!("UPGRADE +{} PWR", diff)
            } else if diff < 0 {
                format!("{} PWR VS EQUIPPED", diff)
            } else {
                "EQUAL POWER".to_string()
            };
            let title = format!("[{}] {}", rar.name(), item.name);
            let stats = item.stat_summary();

            if self.hero.gear_bag.len() < 24 {
                self.hero.gear_bag.push(item);
                if self.loot_toasts.len() >= 3 {
                    self.loot_toasts.remove(0);
                }
                self.loot_toasts.push(LootToast {
                    title: title.clone(),
                    stats,
                    delta,
                    color: rc,
                    is_upgrade,
                    timer: 4.8,
                });
                self.spawn_floater(player_pos + Vec3::new(0.0, 2.2, 0.0), title, rc, 1.28);
            } else {
                let g = rar.salvage_gold();
                self.hero.gold += g;
                self.spawn_floater(
                    player_pos + Vec3::new(0.0, 2.0, 0.0),
                    format!("BAG FULL -> +{}G", g),
                    [1.0, 0.84, 0.34, 1.0],
                    1.15,
                );
            }
            particles.spawn_magic_impact(drop_pos, rar.color_rgb(), 16);
            return Some(rar);
        }
        None
    }

    pub fn use_potion(&mut self, player_pos: Vec3, particles: &mut ParticlePool) -> bool {
        if self.hero.potions == 0 || self.hero.hp >= self.hero.max_hp - 0.5 {
            return false;
        }
        if !self.hero.consume_inv_item(ItemKind::Potion, 1) {
            return false;
        }
        let heal = (self.hero.max_hp * 0.45).round();
        self.hero.hp = (self.hero.hp + heal).min(self.hero.max_hp);
        self.spawn_floater(
            player_pos + Vec3::new(0.0, 2.2, 0.0),
            format!("+{:.0} HP", heal),
            [0.34, 0.96, 0.52, 1.0],
            1.2,
        );
        particles.spawn_magic_impact(player_pos + Vec3::new(0.0, 1.0, 0.0), [0.34, 0.96, 0.52], 14);
        true
    }

    /// Desperta um Boss Residente dentro de uma Grande Construção (Castelo/Pirâmide/Pagode/Cripta) SEM gastar Relíquia!
    pub fn summon_resident_boss(
        &mut self,
        kind: BossKind,
        arena_pos: Vec3,
        zone_level: u32,
        particles: &mut ParticlePool,
    ) -> bool {
        if self.boss.active {
            return false;
        }
        let scale = 0.72 + (zone_level.saturating_sub(1) as f32) * 0.08;
        let hp = (kind.max_hp() * scale.clamp(0.65, 2.2)).round();
        self.boss = ObsidianBoss {
            active: true,
            kind,
            pos: arena_pos,
            yaw: 0.0,
            hp,
            max_hp: hp,
            phase2: false,
            hit_flash: 0.0,
            slam_timer: 0.0,
            slam_max_timer: 1.15,
            slam_radius: 7.4,
            slam_origin: arena_pos,
            attack_cd: 1.6,
            pattern_step: 0,
            charge_timer: 0.0,
            charge_dir: Vec3::Z,
            is_flying: kind == BossKind::MagmaWyrm,
            fly_altitude: if kind == BossKind::MagmaWyrm { 5.2 } else { 0.0 },
            fly_timer: 7.5,
            orbit_angle: 0.0,
        };
        let (banner, pcol) = match kind {
            BossKind::ObsidianGuardian => ("CITADEL BOSS: OBSIDIAN GUARDIAN!", [0.88, 0.24, 0.98]),
            BossKind::SporeSovereign => ("LAIR BOSS: SPORE SOVEREIGN!", [0.92, 0.34, 0.78]),
            BossKind::FrostTitan => ("CITADEL BOSS: FROST TITAN!", [0.36, 0.88, 1.0]),
            BossKind::SandPharaoh => ("PYRAMID BOSS: SAND PHARAOH!", [0.98, 0.78, 0.24]),
            BossKind::MagmaWyrm => ("FORTRESS BOSS: CALDERA MAGMA LORD!", [1.0, 0.42, 0.14]),
            BossKind::BogLich => ("CRYPT BOSS: HAUNTED BOG LICH!", [0.28, 0.96, 0.56]),
        };
        self.spawn_floater(arena_pos + Vec3::new(0.0, 5.4, 0.0), banner.to_string(), [1.0, 0.82, 0.30, 1.0], 1.55);
        particles.spawn_magic_impact(arena_pos + Vec3::new(0.0, 2.2, 0.0), pcol, 34);
        true
    }

    pub fn summon_boss(&mut self, kind: BossKind, altar_pos: Vec3, particles: &mut ParticlePool) -> bool {
        if self.boss.active || self.hero.boss_relics == 0 {
            return false;
        }
        let _ = self.hero.consume_inv_item(ItemKind::BossRelic, 1);
        let spawn = altar_pos + Vec3::new(0.0, 0.5, 5.0);
        let hp = kind.max_hp();
        self.boss = ObsidianBoss {
            active: true,
            kind,
            pos: spawn,
            yaw: 0.0,
            hp,
            max_hp: hp,
            phase2: false,
            hit_flash: 0.0,
            slam_timer: 0.0,
            slam_max_timer: 1.15,
            slam_radius: 7.4,
            slam_origin: spawn,
            attack_cd: 1.4,
            pattern_step: 0,
            charge_timer: 0.0,
            charge_dir: Vec3::Z,
            is_flying: kind == BossKind::MagmaWyrm,
            fly_altitude: if kind == BossKind::MagmaWyrm { 8.0 } else { 0.0 },
            fly_timer: 7.5,
            orbit_angle: 0.0,
        };
        let (banner, pcol) = match kind {
            BossKind::ObsidianGuardian => ("OBSIDIAN GUARDIAN AWAKENS!", [0.88, 0.24, 0.98]),
            BossKind::SporeSovereign => ("SPORE SOVEREIGN AWAKENS!", [0.92, 0.34, 0.78]),
            BossKind::FrostTitan => ("FROST TITAN AWAKENS!", [0.36, 0.88, 1.0]),
            BossKind::SandPharaoh => ("SAND PHARAOH AWAKENS!", [0.98, 0.78, 0.24]),
            BossKind::MagmaWyrm => ("CALDERA MAGMA LORD AWAKENS!", [1.0, 0.42, 0.14]),
            BossKind::BogLich => ("HAUNTED BOG LICH AWAKENS!", [0.28, 0.96, 0.56]),
        };
        self.spawn_floater(spawn + Vec3::new(0.0, 5.2, 0.0), banner.to_string(), [1.0, 0.36, 0.34, 1.0], 1.55);
        particles.spawn_magic_impact(spawn + Vec3::new(0.0, 2.2, 0.0), pcol, 34);
        true
    }

    /// Congela/desacelera todos os inimigos na esfera (usado pela Frost Nova do Cryomancer!).
    pub fn freeze_enemies_in_sphere(&mut self, center: Vec3, radius: f32, duration: f32) {
        let r2 = radius * radius;
        for e in &mut self.enemies {
            if e.active && e.pos.distance_squared(center) <= r2 {
                e.slow_timer = e.slow_timer.max(duration);
            }
        }
    }

    pub fn tame_fox_pet(&mut self, fox_pos: Vec3, particles: &mut ParticlePool) {
        self.pet = FoxPet {
            active: true,
            pos: fox_pos,
            yaw: 0.0,
            hop_phase: 0.0,
            bite_cd: 0.0,
        };
        self.spawn_floater(fox_pos + Vec3::new(0.0, 1.2, 0.0), "FOX COMPANION TAMED!".to_string(), [1.0, 0.78, 0.32, 1.0], 1.25);
        particles.spawn_magic_impact(fox_pos + Vec3::new(0.0, 0.5, 0.0), [1.0, 0.68, 0.36], 18);
    }

    fn hit_boss(
        &mut self,
        base_dmg: f32,
        particles: &mut ParticlePool,
        player_pos: Vec3,
    ) -> (bool, bool) {
        let crit_thresh = 1.0 - self.hero.crit_chance();
        let fury_crit = self.hero.fury_buff_timer > 0.0;
        let is_crit = fury_crit || self.rand01() > crit_thresh;
        if is_crit {
            self.pending_crit_sfx = true;
        }
        self.hero.combo_count = self.hero.combo_count.saturating_add(1);
        self.hero.combo_timer = 4.5;
        let combo_mul = 1.0 + (self.hero.combo_count.min(12) as f32) * 0.04;
        let crit_mul = if fury_crit { 1.95 } else if is_crit { 1.72 } else { 1.0 };
        let dmg = (base_dmg * crit_mul * combo_mul * self.rand_range(0.92, 1.08)).round();
        let bp = self.boss.pos;
        if self.remote_client_mode {
            self.boss.hit_flash = 0.14;
            self.pending_client_hits.push((0, true, dmg, [0.0, 0.0, 0.0]));
            let txt = if is_crit { format!("{:.0} CRIT!", dmg) } else { format!("{:.0}", dmg) };
            let col = if is_crit { [1.0, 0.86, 0.24, 1.0] } else { [0.98, 0.96, 0.92, 1.0] };
            self.spawn_floater(bp + Vec3::new(0.0, 4.9, 0.0), txt, col, if is_crit { 1.62 } else { 1.12 });
            particles.spawn_magic_impact(bp + Vec3::new(0.0, 2.3, 0.0), if is_crit { [1.0, 0.86, 0.28] } else { [0.85, 0.34, 1.0] }, if is_crit { 16 } else { 9 });
            return (false, false);
        }
        self.boss.hp -= dmg;
        self.boss.hit_flash = 0.14;
        // Combo Mana Gain + Unique Item Effects contra World Boss!
        self.hero.mana = (self.hero.mana + 8.0).min(self.hero.max_mana);
        if self.hero.equipped.has_effect(ItemEffect::Vampiric) && self.hero.hp < self.hero.max_hp {
            let heal = (dmg * 0.10).max(2.0).round();
            self.hero.hp = (self.hero.hp + heal).min(self.hero.max_hp);
            if heal >= 4.0 {
                self.spawn_floater(player_pos + Vec3::new(0.4, 2.2, 0.0), format!("+{:.0} LEECH", heal), [0.96, 0.34, 0.44, 1.0], 0.92);
            }
        }
        if is_crit && self.hero.equipped.has_effect(ItemEffect::EmberNova) {
            let burn = (dmg * 0.35).max(4.0).round();
            self.boss.hp -= burn;
            self.spawn_floater(bp + Vec3::new(0.8, 5.4, 0.0), format!("EMBER NOVA {:.0}!", burn), [1.0, 0.56, 0.22, 1.0], 1.25);
            particles.spawn_magic_impact(bp + Vec3::new(0.0, 2.6, 0.0), [1.0, 0.48, 0.16], 18);
        }
        if !self.boss.phase2 && self.boss.hp <= self.boss.max_hp * 0.5 {
            self.boss.phase2 = true;
            let bp = self.boss.pos;
            let bkind = self.boss.kind;
            self.spawn_floater(bp + Vec3::new(0.0, 5.2, 0.0), "PHASE II - ENRAGED!".to_string(), [1.0, 0.28, 0.24, 1.0], 1.45);
            particles.spawn_magic_impact(bp + Vec3::new(0.0, 2.5, 0.0), [1.0, 0.24, 0.30], 28);
            // Rei Cogumelo invoca 2 Mini-Slimes esporo e Lich do Pântano invoca 2 Bog Wraiths na Fase II!
            if matches!(bkind, BossKind::SporeSovereign | BossKind::BogLich) {
                let (skind, scol) = if bkind == BossKind::BogLich {
                    (EnemyKind::BogWraith, [0.34, 0.96, 0.68])
                } else {
                    (EnemyKind::Slime, [0.88, 0.32, 0.76])
                };
                for side in [-3.2f32, 3.2f32] {
                    if let Some(slot) = self.enemies.iter().position(|e| !e.active) {
                        self.enemies[slot] = Enemy {
                            active: true,
                            kind: skind,
                            pos: bp + Vec3::new(side, 0.5, 2.2),
                            vel: Vec3::new(side * 1.4, 4.0, 1.2),
                            yaw: 0.0,
                            hp: 65.0,
                            max_hp: 65.0,
                            hit_flash: 0.0,
                            anim_phase: 0.0,
                            attack_cd: 0.8,
                            windup_timer: 0.0,
                            slow_timer: 0.0,
                            stun_timer: 0.0,
                            idle_timer: 1.0,
                            zone_level: 4,
                            is_elite: false,
                            camp_id: 0,
                            color: scol,
                        };
                    }
                }
            }
        }
        let txt = if is_crit { format!("{:.0} CRIT!", dmg) } else { format!("{:.0}", dmg) };
        let col = if is_crit { [1.0, 0.86, 0.24, 1.0] } else { [0.98, 0.96, 0.92, 1.0] };
        self.spawn_floater(bp + Vec3::new(0.0, 4.9, 0.0), txt, col, if is_crit { 1.62 } else { 1.12 });
        particles.spawn_magic_impact(bp + Vec3::new(0.0, 2.3, 0.0), if is_crit { [1.0, 0.86, 0.28] } else { [0.85, 0.34, 1.0] }, if is_crit { 16 } else { 9 });

        if self.boss.hp <= 0.0 {
            self.boss.active = false;
            // Marco Persistente estilo Terraria (0/6 Selos de Boss -> Bônus Passivo Permanente de Relíquia!)
            let seal_bit = 1u8 << self.boss.kind.to_u8();
            let newly_claimed = (self.hero.boss_seals_mask & seal_bit) == 0;
            if newly_claimed {
                self.hero.boss_seals_mask |= seal_bit;
                self.hero.recalc_derived_stats();
                let seals = self.hero.boss_seals_count();
                let bonus_lbl = match self.boss.kind {
                    BossKind::ObsidianGuardian => "+35 MAX HP",
                    BossKind::SporeSovereign => "+2.5 HP/S REGEN",
                    BossKind::FrostTitan => "+8% DEFENSE",
                    BossKind::SandPharaoh => "+10% CRIT CHANCE",
                    BossKind::MagmaWyrm => "+14% ATK POWER",
                    BossKind::BogLich => "+40 MANA & +10% SPD",
                };
                self.spawn_floater(
                    bp + Vec3::new(0.0, 6.4, 0.0),
                    format!("BOSS SEAL {}/6 CLAIMED! ({})", seals, bonus_lbl),
                    [0.36, 0.96, 0.62, 1.0],
                    1.55,
                );
            }
            self.spawn_floater(bp + Vec3::new(0.0, 5.2, 0.0), "BOSS DEFEATED! +350 XP".to_string(), [1.0, 0.88, 0.30, 1.0], 1.65);
            particles.spawn_magic_impact(bp + Vec3::new(0.0, 2.4, 0.0), [1.0, 0.82, 0.30], 40);
            self.spawn_drop(bp, LootKind::Gold(60), LootRarity::Legendary);
            self.spawn_drop(bp, LootKind::Resource(ResourceKind::RunicGold, 4), LootRarity::Legendary);
            self.spawn_drop(bp, LootKind::Resource(ResourceKind::Aether, 4), LootRarity::Epic);
            self.spawn_drop(bp, LootKind::Essence(4), LootRarity::Legendary);
            self.spawn_drop(bp, LootKind::Potion, LootRarity::Rare);
            // World Boss SEMPRE dropa 1 Equipamento Lendário + 1 Épico reais pro seu Herói!
            let zlv = self.hero.level.max(5);
            let s1 = self.next_rng() as u64;
            let s2 = self.next_rng() as u64;
            let leg_slot = [GearSlot::Weapon, GearSlot::Chest, GearSlot::Helm, GearSlot::Accessory][(s1 as usize) % 4];
            let epi_slot = [GearSlot::Helm, GearSlot::Accessory, GearSlot::Weapon, GearSlot::Chest][(s2 as usize) % 4];
            let leg_item = GearItem::generate_drop(leg_slot, GearRarity::Legendary, zlv + 3, self.hero.hero_class, s1);
            let epi_item = GearItem::generate_drop(epi_slot, GearRarity::Epic, zlv + 2, self.hero.hero_class, s2);
            self.spawn_drop(bp + Vec3::new(0.6, 0.0, 0.0), LootKind::Gear(leg_item), LootRarity::Legendary);
            self.spawn_drop(bp + Vec3::new(-0.6, 0.0, 0.0), LootKind::Gear(epi_item), LootRarity::Epic);
            // Progressão Glider -> Asas Reais! Bosses dropam upgrade de Asas (100% se ainda usa Glider, 55% nos tiers seguintes!)
            if self.hero.wings_tier < 4 && (self.hero.wings_tier == 0 || self.rand01() < 0.55) {
                let next_w = (self.hero.wings_tier + 1).min(4);
                let wing_drop = GearItem::from_forged_tier(GearSlot::Wings, next_w, self.hero.hero_class);
                let wrar = if next_w >= 4 { LootRarity::Legendary } else if next_w >= 2 { LootRarity::Epic } else { LootRarity::Rare };
                self.spawn_drop(bp + Vec3::new(0.0, 0.2, 0.8), LootKind::Gear(wing_drop), wrar);
                self.spawn_floater(
                    bp + Vec3::new(0.0, 5.2, 0.0),
                    "WINGS UPGRADE DROPPED!".to_string(),
                    [0.36, 0.96, 1.0, 1.0],
                    1.55,
                );
            }
            self.pending_shared_rewards.push((350, 60, 4, true, bp, "BOSS DEFEATED!".to_string()));
            let lvl = self.award_xp(350, player_pos, particles);
            self.advance_quest_progress(2, 1, player_pos, particles);
            return (true, lvl);
        }
        (false, false)
    }

    pub fn open_treasure_chest(&mut self, chest_pos: Vec3, particles: &mut ParticlePool) {
        let p = chest_pos + Vec3::new(0.0, 0.7, 0.0);
        self.spawn_drop(p, LootKind::Gold(25), LootRarity::Legendary);
        self.spawn_drop(p, LootKind::Potion, LootRarity::Rare);
        self.spawn_drop(p, LootKind::Essence(2), LootRarity::Epic);
        self.spawn_drop(p, LootKind::Resource(ResourceKind::Copper, 4), LootRarity::Common);
        if self.rand01() > 0.45 {
            self.spawn_drop(p, LootKind::Resource(ResourceKind::Aether, 2), LootRarity::Rare);
        } else {
            self.spawn_drop(p, LootKind::Resource(ResourceKind::Iron, 4), LootRarity::Rare);
        }
        if chest_pos.y > 42.0 {
            // Ilhas Flutuantes sempre dão Runic Gold + Equipamento Lendário!
            self.spawn_drop(p, LootKind::Resource(ResourceKind::RunicGold, 2), LootRarity::Legendary);
            let sd = self.next_rng() as u64;
            let slot = [GearSlot::Weapon, GearSlot::Helm, GearSlot::Chest, GearSlot::Accessory][(sd as usize) % 4];
            let item = GearItem::generate_drop(slot, GearRarity::Legendary, self.hero.level.max(3) + 2, self.hero.hero_class, sd);
            self.spawn_drop(p + Vec3::new(0.4, 0.0, 0.4), LootKind::Gear(item), LootRarity::Legendary);
        } else {
            // Todo Baú de Tesouro garante 1 Equipamento Raro ou Épico real!
            let sd = self.next_rng() as u64;
            let rarity = if self.rand01() > 0.65 { GearRarity::Epic } else { GearRarity::Rare };
            let lrar = if rarity == GearRarity::Epic { LootRarity::Epic } else { LootRarity::Rare };
            let slot = [GearSlot::Weapon, GearSlot::Helm, GearSlot::Chest, GearSlot::Accessory][(sd as usize) % 4];
            let item = GearItem::generate_drop(slot, rarity, self.hero.level.max(2) + 1, self.hero.hero_class, sd);
            self.spawn_drop(p + Vec3::new(0.4, 0.0, 0.0), LootKind::Gear(item), lrar);
        }
        self.spawn_floater(p + Vec3::new(0.0, 1.2, 0.0), "TREASURE FOUND!".to_string(), [1.0, 0.86, 0.32, 1.0], 1.35);
        particles.spawn_magic_impact(p, [1.0, 0.84, 0.32], 24);
    }

    pub fn in_base_safe_zone(&self, pos: Vec3) -> bool {
        pos.distance(self.hero.respawn_pos) <= 22.0
    }

    /// Target Inspector por raio da mira: identifica NPCs da Base, World Boss ou Inimigos sob a mira!
    pub fn inspect_ray(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_dist: f32,
    ) -> Option<(String, String, Option<f32>, [f32; 4])> {
        let mut best_t = max_dist;
        let mut result: Option<(String, String, Option<f32>, [f32; 4])> = None;

        // 1) NPCs Residentes da Base
        for (kind, pos) in self.active_base_npcs() {
            let center = pos + Vec3::new(0.0, 1.35, 0.0);
            let to = center - origin;
            let proj = to.dot(dir);
            if proj > 1.0 && proj < best_t && (to - dir * proj).length_squared() <= 1.25 * 1.25 {
                best_t = proj;
                result = Some((kind.name().to_string(), kind.prompt().to_string(), None, kind.accent()));
            }
        }
        // 2) World Boss ativo
        if self.boss.active {
            let center = self.boss.pos + Vec3::new(0.0, 3.6, 0.0);
            let to = center - origin;
            let proj = to.dot(dir);
            if proj > 1.5 && proj < best_t && (to - dir * proj).length_squared() <= 4.2 * 4.2 {
                best_t = proj;
                let hp_r = (self.boss.hp / self.boss.max_hp.max(1.0)).clamp(0.0, 1.0);
                result = Some((
                    self.boss.kind.title(self.boss.phase2).to_string(),
                    format!("World Boss  |  {:.0} / {:.0} HP", self.boss.hp.max(0.0), self.boss.max_hp),
                    Some(hp_r),
                    self.boss.kind.bar_color(self.boss.phase2),
                ));
            }
        }
        // 3) Inimigos vivos
        for e in &self.enemies {
            if !e.active {
                continue;
            }
            let center = e.pos + Vec3::new(0.0, 1.25, 0.0);
            let to = center - origin;
            let proj = to.dot(dir);
            let rad = if e.is_elite { 1.75 } else { 1.35 };
            if proj > 1.2 && proj < best_t && (to - dir * proj).length_squared() <= rad * rad {
                best_t = proj;
                let hp_r = (e.hp / e.max_hp.max(1.0)).clamp(0.0, 1.0);
                let tag = if e.is_elite { "Elite Hostile" } else { "Hostile Foe" };
                let col = if e.is_elite { [1.0, 0.80, 0.30, 1.0] } else { [0.96, 0.42, 0.42, 1.0] };
                result = Some((
                    format!("Lv.{} {}", e.zone_level, e.kind.name()),
                    format!("{}  |  {:.0} / {:.0} HP", tag, e.hp.max(0.0), e.max_hp),
                    Some(hp_r),
                    col,
                ));
            }
        }
        result
    }

    /// NPCs vivos atraídos pelas estações construídas na Base (Hearth -> Aldric, Forge -> Borin, Arcane -> Lyra)
    pub fn active_base_npcs(&self) -> Vec<(BaseNpcKind, Vec3)> {
        let mut out = Vec::with_capacity(3);
        let b = self.hero.respawn_pos;
        if self.hero.has_hearth() {
            out.push((BaseNpcKind::GuideAldric, b + Vec3::new(2.2, 0.0, -1.6)));
        }
        if self.hero.has_forge() {
            out.push((BaseNpcKind::BlacksmithBorin, b + Vec3::new(-3.2, 0.0, 1.4)));
        }
        if self.hero.has_arcane_table() {
            out.push((BaseNpcKind::AlchemistLyra, b + Vec3::new(3.2, 0.0, 2.2)));
        }
        out
    }

    /// Interação [F] com o NPC da Base mais próximo (<= 4.5m): dicas dinâmicas, forja de gear ou poções/buff!
    pub fn interact_base_npc(
        &mut self,
        player_pos: Vec3,
        particles: &mut ParticlePool,
    ) -> Option<(String, [f32; 4])> {
        let mut best: Option<(BaseNpcKind, Vec3, f32)> = None;
        for (kind, pos) in self.active_base_npcs() {
            let d = player_pos.distance(pos);
            if d <= 4.5 && best.map(|b| d < b.2).unwrap_or(true) {
                best = Some((kind, pos, d));
            }
        }
        let (kind, npos, _) = best?;
        match kind {
            BaseNpcKind::GuideAldric => {
                self.hero.hp = self.hero.max_hp;
                self.hero.mana = self.hero.max_mana;
                let tip = if !self.hero.has_forge() {
                    "ALDRIC: Mine 4 Copper + 10 Stone to build a Forge & call Borin!"
                } else if !self.hero.has_arcane_table() {
                    "ALDRIC: Gather 4 Essence + 2 Aether for an Arcane Table & Lyra!"
                } else if self.hero.wings_tier == 0 {
                    "ALDRIC: Hunt a Citadel Boss [M] & forge Wings at the Arcane Table!"
                } else {
                    "ALDRIC: Soar to outer biomes & slay the Caldera Magma Wyrm!"
                };
                if self.hero.potions == 0 {
                    self.hero.add_inv_item(ItemKind::Potion, 1);
                }
                particles.spawn_magic_impact(npos + Vec3::new(0.0, 1.5, 0.0), [0.36, 0.94, 0.56], 18);
                self.spawn_floater(npos + Vec3::new(0.0, 2.5, 0.0), tip.to_string(), [0.40, 0.96, 0.62, 1.0], 1.25);
                Some((tip.to_string(), [0.40, 0.96, 0.62, 1.0]))
            }
            BaseNpcKind::BlacksmithBorin => {
                if self.hero.gold >= 65 {
                    self.hero.gold -= 65;
                    let r1 = self.next_rng();
                    let slot = match (r1 % 5) as u8 {
                        0 => GearSlot::Weapon,
                        1 => GearSlot::Helm,
                        2 => GearSlot::Chest,
                        3 => GearSlot::Accessory,
                        _ => GearSlot::Pickaxe,
                    };
                    let rarity = if (self.next_rng() % 100) < 30 {
                        GearRarity::Epic
                    } else {
                        GearRarity::Rare
                    };
                    let sd = self.next_rng();
                    let item = GearItem::generate_drop(
                        slot,
                        rarity,
                        self.hero.level.max(2),
                        self.hero.hero_class,
                        sd as u64,
                    );
                    let label = format!("BORIN FORGED: [{}] {}!", rarity.name(), item.name);
                    let col = rarity.color_rgba();
                    if self.hero.gear_bag.len() < 27 {
                        self.hero.gear_bag.push(item);
                    }
                    particles.spawn_magic_impact(npos + Vec3::new(0.0, 1.6, 0.0), [1.0, 0.78, 0.30], 24);
                    self.spawn_floater(npos + Vec3::new(0.0, 2.5, 0.0), label.clone(), col, 1.3);
                    Some((label, col))
                } else {
                    let msg = "BORIN: Bring 65 Gold & I'll forge a Rare+ class piece!".to_string();
                    self.spawn_floater(npos + Vec3::new(0.0, 2.4, 0.0), msg.clone(), [0.99, 0.80, 0.36, 1.0], 1.15);
                    Some((msg, [0.99, 0.80, 0.36, 1.0]))
                }
            }
            BaseNpcKind::AlchemistLyra => {
                if self.hero.gold >= 30 {
                    self.hero.gold -= 30;
                    self.hero.add_inv_item(ItemKind::Potion, 3);
                    self.hero.arcane_might_timer = 300.0;
                    let msg = "LYRA: +3 Potions & Arcane Might (+15% ATK, 5m)!".to_string();
                    particles.spawn_magic_impact(npos + Vec3::new(0.0, 1.6, 0.0), [0.78, 0.44, 1.0], 24);
                    self.spawn_floater(npos + Vec3::new(0.0, 2.5, 0.0), msg.clone(), [0.80, 0.50, 1.0, 1.0], 1.28);
                    Some((msg, [0.80, 0.50, 1.0, 1.0]))
                } else {
                    let msg = "LYRA: 30 Gold for 3 Potions + 5m Arcane Might buff!".to_string();
                    self.spawn_floater(npos + Vec3::new(0.0, 2.4, 0.0), msg.clone(), [0.80, 0.50, 1.0, 1.0], 1.15);
                    Some((msg, [0.80, 0.50, 1.0, 1.0]))
                }
            }
        }
    }

    pub fn rest_at_campfire(&mut self, campfire_pos: Vec3, particles: &mut ParticlePool) {
        self.hero.hp = self.hero.max_hp;
        self.hero.mana = self.hero.max_mana;
        if self.hero.potions < 2 {
            self.hero.add_inv_item(ItemKind::Potion, 2 - self.hero.potions);
        }
        self.hero.respawn_pos = campfire_pos + Vec3::new(0.0, 0.6, 2.2);
        self.rested_timer = 300.0;
        self.spawn_floater(
            campfire_pos + Vec3::new(0.0, 1.8, 0.0),
            "BASE RESTED! (+5M RESTED BUFF)".to_string(),
            [1.0, 0.84, 0.36, 1.0],
            1.28,
        );
        particles.spawn_magic_impact(campfire_pos + Vec3::new(0.0, 0.6, 0.0), [1.0, 0.74, 0.28], 20);
    }

    pub fn award_xp(&mut self, amount: u32, pos: Vec3, particles: &mut ParticlePool) -> bool {
        let mut mult = 1.0f32;
        if self.hero.hero_race == HeroRace::Human {
            mult *= 1.12;
        }
        if self.is_night {
            mult *= 2.0; // Caçada Noturna: 2x XP por enfrentar o escuro!
        }
        if self.rested_timer > 0.0 {
            mult *= 1.15; // Buff de Descansado na Base!
        }
        let boosted = ((amount as f32) * mult).round() as u32;
        self.hero.xp += boosted;
        let mut leveled = false;
        while self.hero.xp >= self.hero.xp_to_next {
            self.hero.xp -= self.hero.xp_to_next;
            self.hero.level += 1;
            self.hero.talent_points += 1;
            self.hero.xp_to_next = 100 * self.hero.level;
            self.hero.max_hp += 20.0;
            self.hero.max_mana += 15.0;
            self.hero.hp = self.hero.max_hp;
            self.hero.mana = self.hero.max_mana;
            self.hero.level_up_timer = 3.2;
            leveled = true;
            self.spawn_floater(
                pos + Vec3::new(0.0, 2.6, 0.0),
                format!("LEVEL {}!", self.hero.level),
                [1.0, 0.86, 0.32, 1.0],
                1.6,
            );
            particles.spawn_magic_impact(pos + Vec3::new(0.0, 1.2, 0.0), [1.0, 0.84, 0.30], 24);
        }
        leveled
    }

    /// Aplica dano em área (usado por golpes corpo-a-corpo e skills Q/E!) e retorna `(hits, killed, leveled_up)`.
    pub fn damage_enemies_in_sphere(
        &mut self,
        center: Vec3,
        radius: f32,
        base_dmg: f32,
        knockback: f32,
        particles: &mut ParticlePool,
        player_pos: Vec3,
    ) -> (u32, bool, bool) {
        let mut hits = 0u32;
        let mut any_kill = false;
        let mut any_lvl = false;
        for i in 0..MAX_ENEMIES {
            if !self.enemies[i].active {
                continue;
            }
            let epos = self.enemies[i].pos + Vec3::new(0.0, self.enemies[i].kind.height() * 0.5, 0.0);
            let r = radius + self.enemies[i].kind.hit_radius();
            if epos.distance_squared(center) <= r * r {
                let (killed, lvl) = self.hit_enemy_idx(i, base_dmg, (epos - center).normalize_or_zero(), knockback, particles, player_pos);
                hits += 1;
                any_kill |= killed;
                any_lvl |= lvl;
            }
        }
        if self.boss.active {
            let bpos = self.boss.pos + Vec3::new(0.0, 3.4, 0.0);
            let r = radius + 3.4;
            if bpos.distance_squared(center) <= r * r {
                let (killed, lvl) = self.hit_boss(base_dmg, particles, player_pos);
                hits += 1;
                any_kill |= killed;
                any_lvl |= lvl;
            }
        }
        (hits, any_kill, any_lvl)
    }

    /// Testa colisão de um ponto de projétil contra os inimigos ativos e o World Boss!
    pub fn hit_enemy_at_point(
        &mut self,
        point: Vec3,
        proj_radius: f32,
        base_dmg: f32,
        dir: Vec3,
        particles: &mut ParticlePool,
        player_pos: Vec3,
    ) -> Option<(bool, bool)> {
        if self.boss.active {
            let bpos = self.boss.pos + Vec3::new(0.0, 3.4, 0.0);
            let r = proj_radius + 3.3;
            if bpos.distance_squared(point) <= r * r {
                return Some(self.hit_boss(base_dmg, particles, player_pos));
            }
        }
        for i in 0..MAX_ENEMIES {
            if !self.enemies[i].active {
                continue;
            }
            let epos = self.enemies[i].pos + Vec3::new(0.0, self.enemies[i].kind.height() * 0.5, 0.0);
            let r = proj_radius + self.enemies[i].kind.hit_radius();
            if epos.distance_squared(point) <= r * r {
                return Some(self.hit_enemy_idx(i, base_dmg, dir, 6.5, particles, player_pos));
            }
        }
        None
    }

    fn hit_enemy_idx(
        &mut self,
        idx: usize,
        base_dmg: f32,
        push_dir: Vec3,
        knockback: f32,
        particles: &mut ParticlePool,
        player_pos: Vec3,
    ) -> (bool, bool) {
        let crit_thresh = 1.0 - self.hero.crit_chance();
        let fury_crit = self.hero.fury_buff_timer > 0.0;
        let is_crit = fury_crit || self.rand01() > crit_thresh;
        if is_crit {
            self.pending_crit_sfx = true;
        }
        let shatter = self.hero.hero_class == HeroClass::Mage && self.enemies[idx].slow_timer > 0.0;
        self.hero.combo_count = self.hero.combo_count.saturating_add(1);
        self.hero.combo_timer = 4.5;
        let combo_mul = 1.0 + (self.hero.combo_count.min(12) as f32) * 0.04;
        let crit_mul = if fury_crit { 1.95 } else if is_crit { 1.72 } else { 1.0 };
        let shatter_mul = if shatter { self.hero.shatter_multiplier() } else { 1.0 };
        let dmg = (base_dmg * crit_mul * shatter_mul * combo_mul * self.rand_range(0.92, 1.08)).round();
        if shatter {
            self.enemies[idx].slow_timer = 0.0;
            let sp = self.enemies[idx].pos + Vec3::new(0.0, self.enemies[idx].kind.height() + 0.85, 0.0);
            self.spawn_floater(sp, "SHATTER!".to_string(), [0.40, 0.96, 1.0, 1.0], 1.38);
            particles.spawn_magic_impact(sp, [0.42, 0.96, 1.0], 18);
        }
        let horiz = Vec3::new(push_dir.x, 0.0, push_dir.z).normalize_or_zero();
        if self.remote_client_mode {
            let e = &mut self.enemies[idx];
            e.hit_flash = 0.16;
            let epos = e.pos;
            let eh = e.kind.height();
            let ecol = e.color;
            self.pending_client_hits.push((idx as u8, false, dmg, [horiz.x, 0.0, horiz.z]));
            let txt = if is_crit { format!("{:.0} CRIT!", dmg) } else { format!("{:.0}", dmg) };
            let col = if is_crit { [1.0, 0.86, 0.24, 1.0] } else { [0.98, 0.96, 0.92, 1.0] };
            self.spawn_floater(epos + Vec3::new(0.0, eh + 0.45, 0.0), txt, col, if is_crit { 1.56 } else { 1.05 });
            particles.spawn_magic_impact(epos + Vec3::new(0.0, eh * 0.55, 0.0), if is_crit { [1.0, 0.88, 0.30] } else { ecol }, if is_crit { 14 } else { 9 });
            return (false, false);
        }
        let e = &mut self.enemies[idx];
        e.hp -= dmg;
        e.hit_flash = 0.18;
        if is_crit || knockback >= 8.5 {
            e.stun_timer = e.stun_timer.max(0.22);
        }
        let apply_frostbite = self.hero.equipped.has_effect(ItemEffect::Frostbite);
        if apply_frostbite {
            e.slow_timer = e.slow_timer.max(2.5);
        }
        e.vel.x = horiz.x * (knockback * if is_crit { 1.25 } else { 1.0 });
        e.vel.z = horiz.z * (knockback * if is_crit { 1.25 } else { 1.0 });
        e.vel.y = if is_crit { 4.2 } else { 3.3 };

        let epos = e.pos;
        let eh = e.kind.height();
        let ecol = e.color;
        let ekind = e.kind;
        let ezone = e.zone_level.max(1);
        let elite = e.is_elite;
        let camp_id = e.camp_id;
        let dead = e.hp <= 0.0;
        if dead {
            e.active = false;
        }

        // Combo Mana Gain (+8 MP por acerto para alimentar RMB / Q / E!)
        self.hero.mana = (self.hero.mana + 8.0).min(self.hero.max_mana);
        if apply_frostbite {
            particles.spawn_magic_impact(epos + Vec3::new(0.0, eh * 0.6, 0.0), [0.56, 0.92, 1.0], 6);
        }
        // Efeito Único: Vampiric Leech (10% do dano vira cura real!)
        if self.hero.equipped.has_effect(ItemEffect::Vampiric) && self.hero.hp < self.hero.max_hp {
            let heal = (dmg * 0.10).max(2.0).round();
            self.hero.hp = (self.hero.hp + heal).min(self.hero.max_hp);
            if heal >= 4.0 {
                self.spawn_floater(player_pos + Vec3::new(0.4, 2.2, 0.0), format!("+{:.0} LEECH", heal), [0.96, 0.34, 0.44, 1.0], 0.90);
            }
        }
        // Efeito Único: Chain Lightning (28% de chance de raio em cadeia no inimigo vizinho até 10m!)
        if self.hero.equipped.has_effect(ItemEffect::ChainLightning) && self.rand01() < 0.28 {
            let mut best_j: Option<(usize, f32)> = None;
            for j in 0..MAX_ENEMIES {
                if j == idx || !self.enemies[j].active {
                    continue;
                }
                let d2 = self.enemies[j].pos.distance_squared(epos);
                if d2 <= 100.0 && best_j.map(|(_, bd)| d2 < bd).unwrap_or(true) {
                    best_j = Some((j, d2));
                }
            }
            if let Some((j, _)) = best_j {
                let zap = (dmg * 0.55).max(4.0).round();
                let zpos = self.enemies[j].pos;
                let zh = self.enemies[j].kind.height();
                self.enemies[j].hp -= zap;
                self.enemies[j].hit_flash = 0.20;
                self.enemies[j].stun_timer = self.enemies[j].stun_timer.max(0.20);
                if self.enemies[j].hp <= 0.0 {
                    self.enemies[j].active = false;
                    self.recent_kills += 1;
                    self.spawn_drop(zpos, LootKind::Gold(10), LootRarity::Common);
                }
                self.spawn_floater(zpos + Vec3::new(0.0, zh + 0.65, 0.0), format!("STORM ARC {:.0}!", zap), [0.40, 0.88, 1.0, 1.0], 1.18);
                particles.spawn_magic_impact(zpos + Vec3::new(0.0, zh * 0.6, 0.0), [0.38, 0.90, 1.0], 14);
            }
        }
        // Efeito Único: Ember Nova (Crits explodem fogo em 4.8m!)
        if is_crit && self.hero.equipped.has_effect(ItemEffect::EmberNova) {
            let nova = (dmg * 0.45).max(5.0).round();
            let mut burned = false;
            for j in 0..MAX_ENEMIES {
                if j == idx || !self.enemies[j].active {
                    continue;
                }
                if self.enemies[j].pos.distance_squared(epos) <= 4.8 * 4.8 {
                    let bpos = self.enemies[j].pos;
                    self.enemies[j].hp -= nova;
                    self.enemies[j].hit_flash = 0.18;
                    if self.enemies[j].hp <= 0.0 {
                        self.enemies[j].active = false;
                        self.recent_kills += 1;
                        self.spawn_drop(bpos, LootKind::Gold(10), LootRarity::Common);
                    }
                    burned = true;
                }
            }
            particles.spawn_magic_impact(epos + Vec3::new(0.0, eh * 0.5, 0.0), [1.0, 0.52, 0.18], 18);
            if burned {
                self.spawn_floater(epos + Vec3::new(0.0, eh + 0.95, 0.0), format!("EMBER NOVA {:.0}!", nova), [1.0, 0.56, 0.22, 1.0], 1.24);
            }
        }

        let txt = if is_crit { format!("{:.0} CRIT!", dmg) } else { format!("{:.0}", dmg) };
        let col = if is_crit { [1.0, 0.86, 0.24, 1.0] } else { [0.98, 0.96, 0.92, 1.0] };
        self.spawn_floater(epos + Vec3::new(0.0, eh + 0.45, 0.0), txt, col, if is_crit { 1.58 } else { 1.05 });
        particles.spawn_magic_impact(
            epos + Vec3::new(0.0, eh * 0.55, 0.0),
            if is_crit { [1.0, 0.86, 0.28] } else { ecol },
            if dead { 24 } else if is_crit { 15 } else { 10 },
        );
        if self.hero.combo_count >= 5 && self.hero.combo_count % 5 == 0 {
            self.spawn_floater(
                player_pos + Vec3::new(0.0, 2.5, 0.0),
                format!("COMBO X{}!", self.hero.combo_count),
                [1.0, 0.84, 0.26, 1.0],
                1.35,
            );
        }

        if dead {
            self.recent_kills += 1;
            // Se era guarda de um Acampamento com Baú Selado, destrava o baú quando cair o último guarda!
            if camp_id > 0 {
                let mut unsealed_pos: Option<Vec3> = None;
                for c in &mut self.camps {
                    if c.id == camp_id && !c.unsealed {
                        c.guards_alive = c.guards_alive.saturating_sub(1);
                        if c.guards_alive == 0 {
                            c.unsealed = true;
                            unsealed_pos = Some(c.pos);
                        }
                    }
                }
                if let Some(cp) = unsealed_pos {
                    self.spawn_floater(
                        cp + Vec3::new(0.0, 2.6, 0.0),
                        "CAMP CLEARED! CHEST UNSEALED!".to_string(),
                        [1.0, 0.88, 0.28, 1.0],
                        1.55,
                    );
                    particles.spawn_magic_impact(cp + Vec3::new(0.0, 1.2, 0.0), [1.0, 0.84, 0.28], 36);
                    self.spawn_slash_arc(cp + Vec3::new(0.0, 0.9, 0.0), 0.0, 3.6, [1.0, 0.86, 0.30], 0.0, true);
                }
            }
            let bm_mul = if self.event_xp_bonus { 2.0 } else { 1.0 };
            let night_xp_mul = if self.is_night { 2.0 } else { 1.0 };
            let zone_mul = (1.0 + (ezone.saturating_sub(1) as f32) * 0.16)
                * if elite { 2.4 } else { 1.0 }
                * bm_mul
                * night_xp_mul;
            let xp = ((ekind.xp_reward() as f32) * zone_mul).round() as u32;
            self.spawn_floater(
                epos + Vec3::new(0.0, eh + 0.95, 0.0),
                if elite { format!("ELITE SLAIN! +{} XP", xp) } else { format!("+{} XP", xp) },
                if elite { [1.0, 0.84, 0.28, 1.0] } else { [0.78, 0.52, 1.0, 1.0] },
                if elite { 1.32 } else { 1.05 },
            );
            // Chuva explosiva de moedas (2 pilhas saltando do bicho abatido!)
            let coins = ((6.0 + self.rand01() * 14.0) * zone_mul).round() as u32;
            let c1 = (coins / 2).max(2);
            let c2 = coins.saturating_sub(c1).max(2);
            self.spawn_drop(epos + Vec3::new(0.3, 0.2, 0.1), LootKind::Gold(c1), if elite { LootRarity::Epic } else { LootRarity::Common });
            self.spawn_drop(epos + Vec3::new(-0.3, 0.25, -0.2), LootKind::Gold(c2), LootRarity::Common);
            let r = self.rand01();
            let mut ess = 0u32;
            let mut pot = false;
            if elite || r > 0.82 {
                ess = if elite { 4 } else { 3 };
                self.spawn_drop(epos, LootKind::Essence(ess), LootRarity::Legendary);
            } else if r > 0.55 {
                ess = 1;
                self.spawn_drop(epos, LootKind::Essence(1), LootRarity::Epic);
            } else if r > 0.30 {
                pot = true;
                self.spawn_drop(epos, LootKind::Potion, LootRarity::Rare);
            }
            // Drop real de Equipamento ARPG! Elites sempre dropam Rare/Epic; à Noite chance e raridade sobem forte!
            let gear_roll = self.rand01();
            let gear_chance = if self.is_night { 0.52 } else { 0.30 };
            if elite || gear_roll < gear_chance {
                let sd = self.next_rng() as u64;
                let slot = [GearSlot::Weapon, GearSlot::Helm, GearSlot::Chest, GearSlot::Accessory][(sd as usize) % 4];
                let rarity = if elite {
                    if self.rand01() > if self.is_night { 0.40 } else { 0.55 } {
                        GearRarity::Epic
                    } else {
                        GearRarity::Rare
                    }
                } else if self.is_night && self.rand01() > 0.68 {
                    GearRarity::Rare
                } else if ezone >= 12 && self.rand01() > 0.72 {
                    GearRarity::Rare
                } else if ezone >= 4 || self.rand01() > 0.55 {
                    GearRarity::Uncommon
                } else {
                    GearRarity::Common
                };
                let lrar = match rarity {
                    GearRarity::Legendary => LootRarity::Legendary,
                    GearRarity::Epic => LootRarity::Epic,
                    GearRarity::Rare => LootRarity::Rare,
                    _ => LootRarity::Common,
                };
                let item = GearItem::generate_drop(slot, rarity, ezone.max(self.hero.level), self.hero.hero_class, sd);
                self.spawn_drop(epos + Vec3::new(0.0, 0.3, 0.0), LootKind::Gear(item), lrar);
            }
            self.pending_shared_rewards.push((xp, coins, ess, pot, epos, String::new()));
            let lvl = self.award_xp(xp, player_pos, particles);
            self.advance_quest_progress(0, 1, player_pos, particles);
            return (true, lvl);
        }
        (false, false)
    }

    pub fn update(
        &mut self,
        dt: f32,
        player_pos: Vec3,
        player_dashing: bool,
        cfg: &WorldConfig,
        particles: &mut ParticlePool,
    ) -> CombatEvents {
        let mut ev = CombatEvents::default();
        if self.pending_crit_sfx {
            ev.crit_landed = true;
            self.pending_crit_sfx = false;
        }

        // Regen de Mana, Regen Passivo de HP + Bônus de Santuário da Base & Buff de Descansado!
        self.rested_timer = (self.rested_timer - dt).max(0.0);
        self.hero.arcane_might_timer = (self.hero.arcane_might_timer - dt).max(0.0);
        self.recall_cd = (self.recall_cd - dt).max(0.0);
        let in_hearth = self.in_base_safe_zone(player_pos);
        let rested_mul = if self.rested_timer > 0.0 { 1.25 } else { 1.0 }
            * if self.hero.arcane_might_timer > 0.0 { 1.25 } else { 1.0 };
        let hearth_mp = if in_hearth { 12.0 } else { 0.0 };
        self.hero.mana = (self.hero.mana + (self.hero.mana_regen_rate() * rested_mul + hearth_mp) * dt).min(self.hero.max_mana);
        let hp_regen = self.hero.passive_hp_regen() * rested_mul + if in_hearth { 6.5 } else { 0.0 };
        if hp_regen > 0.0 && self.hero.hp > 0.0 && self.hero.hp < self.hero.max_hp {
            self.hero.hp = (self.hero.hp + hp_regen * dt).min(self.hero.max_hp);
        }
        self.hero.skill_q_cd = (self.hero.skill_q_cd - dt).max(0.0);
        self.hero.skill_e_cd = (self.hero.skill_e_cd - dt).max(0.0);
        self.hero.rmb_cd = (self.hero.rmb_cd - dt).max(0.0);
        self.hero.parry_window = (self.hero.parry_window - dt).max(0.0);
        self.hero.fury_buff_timer = (self.hero.fury_buff_timer - dt).max(0.0);
        self.hero.invuln_timer = (self.hero.invuln_timer - dt).max(0.0);
        self.hero.hurt_flash = (self.hero.hurt_flash - dt * 2.5).max(0.0);
        self.hero.level_up_timer = (self.hero.level_up_timer - dt).max(0.0);
        if self.hero.combo_timer > 0.0 {
            self.hero.combo_timer = (self.hero.combo_timer - dt).max(0.0);
            if self.hero.combo_timer <= 0.0 {
                self.hero.combo_count = 0;
            }
        }
        for arc in &mut self.slash_arcs {
            arc.life -= dt;
        }
        self.slash_arcs.retain(|a| a.life > 0.0);

        // 1) Spawner leve de fauna hostil + Acampamentos com Baú Selado (grade 112x112)!
        if !self.remote_client_mode && !self.peaceful_mode {
            self.camp_scan_timer -= dt;
            if self.camp_scan_timer <= 0.0 {
                self.camp_scan_timer = 1.4;
                self.scan_and_spawn_camps(player_pos, cfg);
            }
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                self.spawn_timer = if self.is_night { 2.1 } else { 3.8 };
                let max_alive = if self.is_night { 9 } else { 5 };
                let alive = self.enemies.iter().filter(|e| e.active).count();
                if alive < max_alive {
                    self.try_spawn_enemy(player_pos, cfg);
                }
            }
        }

        // 2) Atualiza IA e física dos Inimigos (no Client Co-op, apenas reduz flash/anim e aplica dano se encostar em ataque!)
        for i in 0..MAX_ENEMIES {
            if !self.enemies[i].active {
                continue;
            }
            if self.remote_client_mode {
                let e = &mut self.enemies[i];
                e.hit_flash = (e.hit_flash - dt).max(0.0);
                e.anim_phase += dt * 6.0;
                continue;
            }
            let dist = self.enemies[i].pos.distance(player_pos);
            if dist > 68.0 {
                self.enemies[i].active = false;
                continue;
            }
            let e = &mut self.enemies[i];
            e.hit_flash = (e.hit_flash - dt).max(0.0);
            e.attack_cd = (e.attack_cd - dt).max(0.0);
            e.slow_timer = (e.slow_timer - dt).max(0.0);
            if e.stun_timer > 0.0 {
                e.stun_timer = (e.stun_timer - dt).max(0.0);
                e.windup_timer = 0.0;
                continue;
            }
            e.anim_phase += dt * if e.slow_timer > 0.0 { 2.8 } else { 6.0 };

            let to_p = player_pos - e.pos;
            let horiz = Vec3::new(to_p.x, 0.0, to_p.z);
            let hdist = horiz.length();
            let dir = if hdist > 0.01 { horiz / hdist } else { Vec3::Z };

            // Ataque telegrafado!
            if e.windup_timer > 0.0 {
                e.windup_timer -= dt;
                e.yaw = dir.x.atan2(dir.z);
                if e.windup_timer <= 0.0 {
                    e.attack_cd = match e.kind {
                        EnemyKind::Golem | EnemyKind::FrostYeti => 2.1,
                        EnemyKind::GoblinArcher | EnemyKind::SkeletonMage | EnemyKind::MagmaElemental | EnemyKind::CrystalSentinel => 1.85,
                        EnemyKind::Skeleton | EnemyKind::CorruptedSamurai => 1.45,
                        _ => 1.35,
                    };
                    if e.kind.is_ranged() {
                        // FIM DO DANO TELEPÁTICO: dispara projétil 3D brilhante e 100% desviável!
                        let shot_origin = e.pos + Vec3::new(0.0, e.kind.height() * 0.65, 0.0);
                        let target_pos = player_pos + Vec3::new(0.0, 1.15, 0.0);
                        let shot_dir = (target_pos - shot_origin).normalize_or_zero();
                        let speed = match e.kind {
                            EnemyKind::GoblinArcher => 18.5,
                            EnemyKind::CrystalSentinel => 17.0,
                            EnemyKind::SkeletonMage => 14.5,
                            _ => 15.5,
                        };
                        let night_dmg_mul = if self.is_night { 1.35 } else { 1.0 };
                        let zone_atk = (1.0 + (e.zone_level.saturating_sub(1) as f32) * 0.10)
                            * if e.is_elite { 1.32 } else { 1.0 }
                            * night_dmg_mul;
                        let shot_dmg = (e.kind.damage() * zone_atk).round().max(4.0);
                        let shot_col = match e.kind {
                            EnemyKind::GoblinArcher => [0.98, 0.84, 0.36],
                            EnemyKind::SkeletonMage => [0.82, 0.36, 1.00],
                            EnemyKind::MagmaElemental => [1.00, 0.44, 0.14],
                            _ => [0.40, 0.90, 1.00],
                        };
                        particles.spawn_magic_impact(shot_origin, shot_col, 8);
                        self.spawn_enemy_projectile(shot_origin, shot_dir * speed, shot_dmg, 0.46, 2.8, 0.0, shot_col);
                    } else {
                    let atk_range = e.kind.hit_radius() + 1.55;
                    if hdist <= atk_range && (player_pos.y - e.pos.y).abs() < 4.5 {
                        if !player_dashing && self.hero.invuln_timer <= 0.0 {
                            if self.hero.is_guarding && self.hero.parry_window > 0.0 {
                                // PERFECT PARRY DO WARRIOR! Zero dano, atordoa inimigo e ativa FURY CRIT!
                                self.enemies[i].stun_timer = 2.0;
                                self.enemies[i].hit_flash = 0.35;
                                self.hero.fury_buff_timer = 5.5;
                                self.hero.invuln_timer = 0.55;
                                ev.parried = true;
                                particles.spawn_magic_impact(player_pos + Vec3::new(0.0, 1.3, 0.0), [1.0, 0.86, 0.30], 26);
                                self.spawn_floater(
                                    player_pos + Vec3::new(0.0, 2.5, 0.0),
                                    "PERFECT PARRY! +FURY CRIT".to_string(),
                                    [1.0, 0.88, 0.32, 1.0],
                                    1.42,
                                );
                            } else {
                                let guard_mul = if self.hero.is_guarding { 0.35 } else { 1.0 };
                                let night_dmg_mul = if self.is_night { 1.40 } else { 1.0 };
                                let zone_atk = (1.0 + (e.zone_level.saturating_sub(1) as f32) * 0.10)
                                    * if e.is_elite { 1.35 } else { 1.0 }
                                    * night_dmg_mul;
                                let dmg = (e.kind.damage() * zone_atk * (1.0 - self.hero.damage_reduction()) * guard_mul).max(1.0).round();
                                self.hero.hp = (self.hero.hp - dmg).max(0.0);
                                self.hero.invuln_timer = 0.75;
                                self.hero.hurt_flash = if self.hero.is_guarding { 0.35 } else { 1.0 };
                                ev.player_hurt = true;
                                let ppos = player_pos;
                                self.spawn_floater(
                                    ppos + Vec3::new(0.0, 2.2, 0.0),
                                    if self.hero.is_guarding { format!("BLOCK -{:.0}", dmg) } else { format!("-{:.0}", dmg) },
                                    if self.hero.is_guarding { [0.95, 0.84, 0.42, 1.0] } else { [1.0, 0.28, 0.32, 1.0] },
                                    if self.hero.is_guarding { 1.05 } else { 1.25 },
                                );
                                // Efeito Único: Aegis Ward (onda dourada de espinhos ao ser atingido!)
                                if self.hero.equipped.has_effect(ItemEffect::AegisWard) {
                                    let thorns = (self.hero.weapon_power() * 0.32).max(6.0).round();
                                    for j in 0..MAX_ENEMIES {
                                        if self.enemies[j].active && self.enemies[j].pos.distance_squared(ppos) <= 4.6 * 4.6 {
                                            let push = (self.enemies[j].pos - ppos).normalize_or_zero();
                                            self.enemies[j].hp -= thorns;
                                            self.enemies[j].hit_flash = 0.20;
                                            self.enemies[j].vel.x += push.x * 7.5;
                                            self.enemies[j].vel.z += push.z * 7.5;
                                            self.enemies[j].vel.y = 3.2;
                                            if self.enemies[j].hp <= 0.0 {
                                                self.enemies[j].active = false;
                                                self.recent_kills += 1;
                                            }
                                        }
                                    }
                                    particles.spawn_magic_impact(ppos + Vec3::new(0.0, 1.1, 0.0), [1.0, 0.84, 0.34], 20);
                                    self.spawn_floater(ppos + Vec3::new(0.0, 2.75, 0.0), format!("AEGIS THORNS {:.0}!", thorns), [1.0, 0.84, 0.36, 1.0], 1.15);
                                }
                                if self.hero.hp <= 0.0 {
                                    self.hero.hp = self.hero.max_hp;
                                    self.hero.mana = self.hero.max_mana;
                                    ev.player_died = true;
                                }
                            }
                        }
                    }
                    }
                }
            } else if e.pos.distance(self.hero.respawn_pos) < 20.5 {
                // Aura Sagrada da Base / Fogueira: repele monstros para fora da Zona Segura!
                let away = Vec3::new(e.pos.x - self.hero.respawn_pos.x, 0.0, e.pos.z - self.hero.respawn_pos.z).normalize_or_zero();
                e.yaw = away.x.atan2(away.z);
                e.vel.x += (away.x * 5.2 - e.vel.x) * (1.0 - (-6.0 * dt).exp());
                e.vel.z += (away.z * 5.2 - e.vel.z) * (1.0 - (-6.0 * dt).exp());
            } else if hdist < if self.is_night { 36.0 } else { 22.0 } {
                // Persegue o herói (à Noite: predadores mais rápidos e com agro muito maior!)
                let e = &mut self.enemies[i];
                e.yaw = dir.x.atan2(dir.z);
                let stop_r = if e.kind.is_ranged() { 13.5 } else { e.kind.hit_radius() + 0.95 };
                if hdist <= stop_r && e.attack_cd <= 0.0 {
                    e.windup_timer = if matches!(e.kind, EnemyKind::Golem | EnemyKind::FrostYeti) {
                        0.62
                    } else if e.kind.is_ranged() {
                        0.52
                    } else {
                        0.44
                    };
                } else if e.kind.is_ranged() && hdist < 6.2 {
                    // Kiting tático: arqueiros e necromages recuam se o jogador colar demais!
                    let back_spd = if e.slow_timer > 0.0 { 1.8 } else { 3.6 };
                    e.vel.x += (-dir.x * back_spd - e.vel.x) * (1.0 - (-6.0 * dt).exp());
                    e.vel.z += (-dir.z * back_spd - e.vel.z) * (1.0 - (-6.0 * dt).exp());
                } else if hdist > stop_r * 0.85 {
                    let base_spd = match e.kind {
                        EnemyKind::Slime => 3.4,
                        EnemyKind::Goblin | EnemyKind::GoblinArcher => 4.8,
                        EnemyKind::CorruptedSamurai => 5.3,
                        EnemyKind::BogWraith => 4.6,
                        EnemyKind::Skeleton | EnemyKind::SkeletonMage | EnemyKind::MummyScorpion => 4.0,
                        EnemyKind::MagmaElemental | EnemyKind::CrystalSentinel => 3.6,
                        EnemyKind::Golem | EnemyKind::FrostYeti => 2.9,
                    } * if self.is_night { 1.32 } else { 1.0 };
                    let spd = if e.slow_timer > 0.0 { base_spd * 0.42 } else { base_spd };
                    e.vel.x += (dir.x * spd - e.vel.x) * (1.0 - (-6.0 * dt).exp());
                    e.vel.z += (dir.z * spd - e.vel.z) * (1.0 - (-6.0 * dt).exp());
                }
            } else {
                // Patrulha calma
                let e = &mut self.enemies[i];
                e.idle_timer -= dt;
                if e.idle_timer <= 0.0 {
                    let a = self.rand_range(0.0, 6.28);
                    let e = &mut self.enemies[i];
                    e.yaw = a;
                    e.vel.x = a.sin() * 1.4;
                    e.vel.z = a.cos() * 1.4;
                    e.idle_timer = 2.4;
                }
            }

            // Integração no terreno (respeitando piso subterrâneo de Mega-Dungeons sem teleportar para a superfície!)
            let dfy_opt = self.dungeon_floor_y;
            let e = &mut self.enemies[i];
            e.vel.y -= 18.0 * dt;
            let nx = e.pos.x + e.vel.x * dt;
            let nz = e.pos.z + e.vel.z * dt;
            let (sy, _) = sample_surface_height(nx.floor() as i32, nz.floor() as i32, cfg);
            let surf_y = (sy.max(SEA_LEVEL) + 1) as f32;
            let in_dungeon_floor = dfy_opt.filter(|&dfy| (e.pos.y - dfy).abs() < 11.0 && dfy < surf_y - 3.0);
            let ground_y = in_dungeon_floor.unwrap_or(surf_y);
            if in_dungeon_floor.is_some() || sy > SEA_LEVEL {
                e.pos.x = nx;
                e.pos.z = nz;
            } else {
                e.vel.x = -e.vel.x;
                e.vel.z = -e.vel.z;
            }
            e.pos.y += e.vel.y * dt;
            if e.pos.y <= ground_y {
                e.pos.y = ground_y;
                e.vel.y = 0.0;
                e.vel.x *= (1.0 - 4.0 * dt).max(0.0);
                e.vel.z *= (1.0 - 4.0 * dt).max(0.0);
            }
        }

        // 2b) Atualiza World Boss Colossal (com Voo Alado + Rasante Aéreo no MagmaWyrm e na Fase II do Lich/Obsidian!)
        if self.boss.active {
            self.boss.hit_flash = (self.boss.hit_flash - dt).max(0.0);
            self.boss.attack_cd = (self.boss.attack_cd - dt).max(0.0);
            let can_fly = self.boss.kind == BossKind::MagmaWyrm
                || (self.boss.phase2 && matches!(self.boss.kind, BossKind::BogLich | BossKind::ObsidianGuardian));
            if can_fly {
                self.boss.fly_timer -= dt;
                if self.boss.fly_timer <= 0.0 && self.boss.slam_timer <= 0.0 {
                    self.boss.is_flying = !self.boss.is_flying;
                    self.boss.fly_timer = if self.boss.is_flying { 8.5 } else { 6.2 };
                    if self.boss.is_flying {
                        self.spawn_floater(
                            self.boss.pos + Vec3::new(0.0, 7.2, 0.0),
                            "SOARING FLIGHT!".to_string(),
                            [1.0, 0.62, 0.22, 1.0],
                            1.45,
                        );
                    } else {
                        self.spawn_floater(
                            self.boss.pos + Vec3::new(0.0, 5.2, 0.0),
                            "LANDED! STRIKE NOW!".to_string(),
                            [0.42, 0.96, 1.0, 1.0],
                            1.38,
                        );
                    }
                }
            } else {
                self.boss.is_flying = false;
            }
            let boss_dfy = self.dungeon_floor_y.filter(|&dfy| (self.boss.pos.y - dfy).abs() < 16.0);
            let target_alt = if self.boss.is_flying {
                if boss_dfy.is_some() {
                    if self.boss.phase2 { 6.2 } else { 4.8 }
                } else if self.boss.phase2 {
                    10.5
                } else {
                    7.8
                }
            } else {
                0.0
            };
            self.boss.fly_altitude += (target_alt - self.boss.fly_altitude) * (1.0 - (-3.2 * dt).exp());

            let to_p = player_pos - self.boss.pos;
            let horiz = Vec3::new(to_p.x, 0.0, to_p.z);
            let hdist = horiz.length();
            let dir = if hdist > 0.01 { horiz / hdist } else { Vec3::Z };
            self.boss.yaw = dir.x.atan2(dir.z);

            if self.boss.charge_timer > 0.0 {
                // Investida Blindada do Boss (Obsidian Guardian / Frost Titan) — desvie lateralmente!
                self.boss.charge_timer -= dt;
                let cspd = if self.boss.phase2 { 19.0 } else { 15.5 };
                let cdir = self.boss.charge_dir;
                self.boss.pos.x += cdir.x * cspd * dt;
                self.boss.pos.z += cdir.z * cspd * dt;
                self.boss.yaw = cdir.x.atan2(cdir.z);
                let (sy, _) = sample_surface_height(self.boss.pos.x.floor() as i32, self.boss.pos.z.floor() as i32, cfg);
                let base_gy = boss_dfy.unwrap_or((sy.max(SEA_LEVEL) + 1) as f32);
                self.boss.pos.y += (base_gy - self.boss.pos.y) * (1.0 - (-10.0 * dt).exp());
                particles.spawn_magic_impact(self.boss.pos + Vec3::new(0.0, 0.8, 0.0), [0.85, 0.62, 1.0], 2);
                if player_pos.distance(self.boss.pos) < 3.8 && !player_dashing && self.hero.invuln_timer <= 0.0 {
                    let guard_mul = if self.hero.is_guarding { 0.35 } else { 1.0 };
                    let dmg = (24.0 * (1.0 - self.hero.damage_reduction()) * guard_mul).max(3.0).round();
                    self.hero.hp = (self.hero.hp - dmg).max(0.0);
                    self.hero.invuln_timer = 0.85;
                    self.hero.hurt_flash = 1.0;
                    ev.player_hurt = true;
                    self.spawn_floater(player_pos + Vec3::new(0.0, 2.3, 0.0), format!("-{:.0} CHARGE!", dmg), [1.0, 0.25, 0.30, 1.0], 1.35);
                    if self.hero.hp <= 0.0 {
                        self.hero.hp = self.hero.max_hp;
                        self.hero.mana = self.hero.max_mana;
                        ev.player_died = true;
                    }
                }
            } else if self.boss.slam_timer > 0.0 {
                self.boss.slam_timer -= dt;
                if self.boss.slam_timer <= 0.0 {
                    // Onda de choque do Anel Telegrafado 3D no chão (desvie saindo do anel ou com Dash/Parry!)
                    let origin = self.boss.slam_origin;
                    let impact_r = self.boss.slam_radius.max(5.5);
                    let impact_col = if self.boss.kind == BossKind::MagmaWyrm {
                        [1.0, 0.44, 0.14]
                    } else if self.boss.kind == BossKind::FrostTitan {
                        [0.36, 0.88, 1.0]
                    } else if self.boss.kind == BossKind::BogLich {
                        [0.28, 0.96, 0.62]
                    } else {
                        [1.0, 0.30, 0.24]
                    };
                    particles.spawn_magic_impact(origin + Vec3::new(0.0, 0.6, 0.0), impact_col, 36);
                    if player_pos.distance(origin) <= impact_r && !player_dashing && self.hero.invuln_timer <= 0.0 {
                        if self.hero.is_guarding && self.hero.parry_window > 0.0 {
                            self.hero.fury_buff_timer = 6.0;
                            self.hero.invuln_timer = 0.7;
                            ev.parried = true;
                            particles.spawn_magic_impact(player_pos + Vec3::new(0.0, 1.4, 0.0), [1.0, 0.88, 0.32], 30);
                            self.spawn_floater(player_pos + Vec3::new(0.0, 2.6, 0.0), "BOSS PARRIED! +FURY".to_string(), [1.0, 0.88, 0.32, 1.0], 1.5);
                        } else {
                            let guard_mul = if self.hero.is_guarding { 0.38 } else { 1.0 };
                            let raw = if self.boss.phase2 { 34.0 } else { 24.0 };
                            let dmg = (raw * (1.0 - self.hero.damage_reduction()) * guard_mul).max(3.0).round();
                            self.hero.hp = (self.hero.hp - dmg).max(0.0);
                            self.hero.invuln_timer = 0.85;
                            self.hero.hurt_flash = if self.hero.is_guarding { 0.4 } else { 1.0 };
                            ev.player_hurt = true;
                            self.spawn_floater(player_pos + Vec3::new(0.0, 2.3, 0.0), if self.hero.is_guarding { format!("BLOCK -{:.0}", dmg) } else { format!("-{:.0}", dmg) }, [1.0, 0.22, 0.28, 1.0], 1.4);
                            if self.hero.hp <= 0.0 {
                                self.hero.hp = self.hero.max_hp;
                                self.hero.mana = self.hero.max_mana;
                                ev.player_died = true;
                            }
                        }
                    }
                    self.boss.attack_cd = if self.boss.phase2 { 1.9 } else { 2.6 };
                }
            } else if hdist < 30.0 && self.boss.attack_cd <= 0.0 {
                // === 3 PADRÕES ASSINATURA EXCLUSIVOS POR BOSS (Hades / Terraria / Cube World!) ===
                let pat = self.boss.pattern_step % 3;
                self.boss.pattern_step = self.boss.pattern_step.wrapping_add(1);
                let bpos = self.boss.pos + Vec3::new(0.0, 2.6, 0.0);
                let bkind = self.boss.kind;
                let p2 = self.boss.phase2;
                let (psy, _) = sample_surface_height(player_pos.x.floor() as i32, player_pos.z.floor() as i32, cfg);
                let ground_y = boss_dfy.unwrap_or((psy.max(SEA_LEVEL) + 1) as f32);
                match pat {
                    0 => {
                        // Padrão 0: Anel Telegrafado no Chão (legível e 100% esquivável!)
                        let dur = if p2 { 0.92 } else { 1.18 };
                        let rad = if matches!(bkind, BossKind::MagmaWyrm | BossKind::ObsidianGuardian) { 7.6 } else { 6.8 };
                        self.boss.slam_timer = dur;
                        self.boss.slam_max_timer = dur;
                        self.boss.slam_radius = rad;
                        self.boss.slam_origin = if self.boss.is_flying || hdist > 9.5 {
                            Vec3::new(player_pos.x, ground_y, player_pos.z)
                        } else {
                            Vec3::new(self.boss.pos.x, ground_y, self.boss.pos.z)
                        };
                        particles.spawn_magic_impact(bpos, [1.0, 0.58, 0.22], 18);
                    }
                    1 => {
                        // Padrão 1: Rajada Assinatura de Projéteis 3D Desviáveis exclusiva de cada um dos 6 Bosses!
                        let aim = (player_pos + Vec3::new(0.0, 1.1, 0.0) - bpos).normalize_or_zero();
                        let base_yaw = aim.x.atan2(aim.z);
                        match bkind {
                            BossKind::ObsidianGuardian => {
                                // Leque de 5 Estilhaços do Vazio!
                                for k in -2i32..=2 {
                                    let a = base_yaw + k as f32 * 0.24;
                                    let d = Vec3::new(a.sin(), aim.y * 0.45, a.cos()).normalize_or_zero();
                                    self.spawn_enemy_projectile(bpos, d * 16.5, if p2 { 20.0 } else { 15.0 }, 0.55, 3.2, 0.0, [0.84, 0.34, 1.0]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "VOID SHARD FAN!".to_string(), [0.86, 0.44, 1.0, 1.0], 1.3);
                            }
                            BossKind::SporeSovereign => {
                                // Nova 360° de 8 Esporos Tóxicos!
                                for k in 0..8 {
                                    let a = base_yaw + (k as f32) * (std::f32::consts::TAU / 8.0);
                                    let d = Vec3::new(a.sin(), 0.0, a.cos());
                                    self.spawn_enemy_projectile(bpos - Vec3::new(0.0, 1.0, 0.0), d * 12.0, if p2 { 18.0 } else { 13.0 }, 0.60, 3.6, 0.0, [0.94, 0.34, 0.78]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "TOXIC SPORE NOVA!".to_string(), [0.96, 0.40, 0.82, 1.0], 1.3);
                            }
                            BossKind::FrostTitan => {
                                // 3 Lanças Glaciais rápidas em leque fechado!
                                for k in -1i32..=1 {
                                    let a = base_yaw + k as f32 * 0.15;
                                    let d = Vec3::new(a.sin(), aim.y * 0.45, a.cos()).normalize_or_zero();
                                    self.spawn_enemy_projectile(bpos, d * 21.5, if p2 { 22.0 } else { 16.0 }, 0.52, 2.8, 0.0, [0.42, 0.92, 1.0]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "GLACIAL LANCES!".to_string(), [0.44, 0.92, 1.0, 1.0], 1.3);
                            }
                            BossKind::SandPharaoh => {
                                // 6 Dardos Solares em Leque Amplo!
                                for k in -2i32..=3 {
                                    let a = base_yaw + (k as f32 - 0.5) * 0.22;
                                    let d = Vec3::new(a.sin(), aim.y * 0.40, a.cos()).normalize_or_zero();
                                    self.spawn_enemy_projectile(bpos, d * 16.0, if p2 { 19.0 } else { 14.0 }, 0.50, 3.2, 0.0, [1.0, 0.82, 0.24]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "SOLAR BARRAGE!".to_string(), [1.0, 0.82, 0.28, 1.0], 1.3);
                            }
                            BossKind::MagmaWyrm => {
                                // Leque Aéreo de 5 Bolas de Fogo Infernais!
                                for k in -2i32..=2 {
                                    let a = base_yaw + k as f32 * 0.22;
                                    let d = Vec3::new(a.sin(), aim.y * 0.65, a.cos()).normalize_or_zero();
                                    self.spawn_enemy_projectile(bpos, d * 17.5, if p2 { 22.0 } else { 16.0 }, 0.62, 3.4, 0.0, [1.0, 0.46, 0.14]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "INFERNO BREATH!".to_string(), [1.0, 0.48, 0.16, 1.0], 1.35);
                            }
                            BossKind::BogLich => {
                                // 3 Orbes Espectrais Teleguiados (desvie com Dash ou rebata no Parry!)
                                for k in -1i32..=1 {
                                    let a = base_yaw + k as f32 * 0.45;
                                    let d = Vec3::new(a.sin(), 0.0, a.cos());
                                    self.spawn_enemy_projectile(bpos, d * 10.5, if p2 { 19.0 } else { 14.0 }, 0.56, 4.2, 2.4, [0.30, 0.98, 0.64]);
                                }
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "SPECTRAL ORBS!".to_string(), [0.34, 0.98, 0.66, 1.0], 1.3);
                            }
                        }
                        self.boss.attack_cd = if p2 { 2.0 } else { 2.7 };
                    }
                    _ => {
                        // Padrão 2: Especial Tático do Boss (Investida Blindada, Invocação + Pulso ou Mergulho Meteórico!)
                        match bkind {
                            BossKind::ObsidianGuardian | BossKind::FrostTitan => {
                                self.boss.charge_dir = dir;
                                self.boss.charge_timer = if p2 { 0.72 } else { 0.62 };
                                self.boss.attack_cd = if p2 { 2.2 } else { 2.9 };
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "TITAN CHARGE!".to_string(), [1.0, 0.76, 0.30, 1.0], 1.35);
                            }
                            BossKind::MagmaWyrm => {
                                let dur = if p2 { 0.95 } else { 1.15 };
                                self.boss.slam_timer = dur;
                                self.boss.slam_max_timer = dur;
                                self.boss.slam_radius = 8.0;
                                self.boss.slam_origin = Vec3::new(player_pos.x, ground_y, player_pos.z);
                                self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "METEOR DIVE!".to_string(), [1.0, 0.42, 0.14, 1.0], 1.38);
                            }
                            _ => {
                                let (mk, mc) = match bkind {
                                    BossKind::BogLich => (EnemyKind::BogWraith, [0.32, 0.96, 0.64]),
                                    BossKind::SandPharaoh => (EnemyKind::MummyScorpion, [0.94, 0.76, 0.34]),
                                    _ => (EnemyKind::Slime, [0.90, 0.34, 0.76]),
                                };
                                let alive_near = self.enemies.iter().filter(|e| e.active && e.pos.distance(self.boss.pos) < 26.0).count();
                                if alive_near < 4 {
                                    for side in [-3.4f32, 3.4f32] {
                                        self.spawn_event_enemy(mk, Vec3::new(self.boss.pos.x + side, ground_y + 0.2, self.boss.pos.z + 2.4), self.hero.level.max(2), false, mc);
                                    }
                                    self.spawn_floater(bpos + Vec3::new(0.0, 2.4, 0.0), "MINIONS SUMMONED!".to_string(), [0.96, 0.74, 0.32, 1.0], 1.3);
                                }
                                let dur = 1.05;
                                self.boss.slam_timer = dur;
                                self.boss.slam_max_timer = dur;
                                self.boss.slam_radius = 5.8;
                                self.boss.slam_origin = Vec3::new(self.boss.pos.x, ground_y, self.boss.pos.z);
                            }
                        }
                    }
                }
            } else if self.boss.is_flying {
                // Voo circular majestoso sobre a arena!
                self.boss.orbit_angle += dt * if self.boss.phase2 { 0.95 } else { 0.68 };
                let orbit_r = if boss_dfy.is_some() { 9.5 } else { 13.5 };
                let desired = Vec3::new(
                    player_pos.x + self.boss.orbit_angle.cos() * orbit_r,
                    player_pos.y,
                    player_pos.z + self.boss.orbit_angle.sin() * orbit_r,
                );
                let to_orb = Vec3::new(desired.x - self.boss.pos.x, 0.0, desired.z - self.boss.pos.z);
                let step_dir = to_orb.normalize_or_zero();
                let fly_spd = if self.boss.phase2 { 9.5 } else { 7.4 };
                self.boss.pos.x += step_dir.x * fly_spd * dt;
                self.boss.pos.z += step_dir.z * fly_spd * dt;
                if step_dir.length_squared() > 0.01 {
                    self.boss.yaw = step_dir.x.atan2(step_dir.z);
                }
                let (sy, _) = sample_surface_height(self.boss.pos.x.floor() as i32, self.boss.pos.z.floor() as i32, cfg);
                let base_gy = boss_dfy.unwrap_or((sy.max(SEA_LEVEL) + 1) as f32);
                let gy = base_gy + self.boss.fly_altitude;
                self.boss.pos.y += (gy - self.boss.pos.y) * (1.0 - (-5.5 * dt).exp());
            } else if hdist > 4.6 && hdist < 85.0 {
                let spd = if self.boss.phase2 { 4.5 } else { 3.2 };
                self.boss.pos.x += dir.x * spd * dt;
                self.boss.pos.z += dir.z * spd * dt;
                let (sy, _) = sample_surface_height(self.boss.pos.x.floor() as i32, self.boss.pos.z.floor() as i32, cfg);
                let base_gy = boss_dfy.unwrap_or((sy.max(SEA_LEVEL) + 1) as f32);
                let gy = base_gy + self.boss.fly_altitude;
                self.boss.pos.y += (gy - self.boss.pos.y) * (1.0 - (-8.0 * dt).exp());
            }
        }

        // 2c) Atualiza Projéteis 3D Inimigos & Bosses (100% desviáveis andando, com Dash ou Perfect Parry!)
        let player_chest = player_pos + Vec3::new(0.0, 1.05, 0.0);
        for pi in 0..self.enemy_projectiles.len() {
            if !self.enemy_projectiles[pi].active {
                continue;
            }
            let p = &mut self.enemy_projectiles[pi];
            p.ttl -= dt;
            if p.ttl <= 0.0 {
                p.active = false;
                continue;
            }
            if p.homing > 0.0 {
                let spd = p.vel.length().max(6.0);
                let desired = (player_chest - p.pos).normalize_or_zero() * spd;
                p.vel = p.vel.lerp(desired, (p.homing * dt).clamp(0.0, 0.14));
            }
            p.pos += p.vel * dt;
            let hit_r = p.radius + 0.62;
            if p.pos.distance_squared(player_chest) <= hit_r * hit_r {
                let shot_dmg = p.dmg;
                let shot_col = p.color;
                let hit_pos = p.pos;
                if player_dashing {
                    continue; // Dash atravessa projéteis com i-frames limpos!
                }
                p.active = false;
                if self.hero.is_guarding && self.hero.parry_window > 0.0 {
                    self.hero.fury_buff_timer = 5.0;
                    self.hero.invuln_timer = 0.45;
                    ev.parried = true;
                    particles.spawn_magic_impact(hit_pos, [1.0, 0.88, 0.32], 22);
                    self.spawn_floater(player_pos + Vec3::new(0.0, 2.5, 0.0), "DEFLECT PARRY! +FURY".to_string(), [1.0, 0.88, 0.32, 1.0], 1.38);
                } else if self.hero.invuln_timer <= 0.0 {
                    let guard_mul = if self.hero.is_guarding { 0.35 } else { 1.0 };
                    let dmg = (shot_dmg * (1.0 - self.hero.damage_reduction()) * guard_mul).max(1.0).round();
                    self.hero.hp = (self.hero.hp - dmg).max(0.0);
                    self.hero.invuln_timer = 0.62;
                    self.hero.hurt_flash = if self.hero.is_guarding { 0.35 } else { 0.95 };
                    ev.player_hurt = true;
                    particles.spawn_magic_impact(hit_pos, shot_col, 12);
                    self.spawn_floater(
                        player_pos + Vec3::new(0.0, 2.2, 0.0),
                        if self.hero.is_guarding { format!("BLOCK -{:.0}", dmg) } else { format!("-{:.0}", dmg) },
                        if self.hero.is_guarding { [0.95, 0.84, 0.42, 1.0] } else { [1.0, 0.28, 0.32, 1.0] },
                        if self.hero.is_guarding { 1.02 } else { 1.22 },
                    );
                    if self.hero.hp <= 0.0 {
                        self.hero.hp = self.hero.max_hp;
                        self.hero.mana = self.hero.max_mana;
                        ev.player_died = true;
                    }
                }
            }
        }

        // 2d) Lacaios 3D Autônomos do Summoner (3 Cavaleiros das Sombras lutando de verdade ao seu lado!)
        if self.hero.hero_class == HeroClass::Summoner {
            for mi in 0..3 {
                if !self.minions[mi].active {
                    self.minions[mi].active = true;
                    self.minions[mi].pos = player_pos + Vec3::new((mi as f32 - 1.0) * 2.0, 0.8, 1.5);
                }
                self.minions[mi].attack_cd = (self.minions[mi].attack_cd - dt).max(0.0);
                self.minions[mi].strike_flash = (self.minions[mi].strike_flash - dt).max(0.0);
                // Procura alvo mais próximo (Boss ou inimigo em até 20m!)
                let mut best_target: Option<(Vec3, Option<usize>, bool)> = None;
                let mut best_d = 20.0f32;
                if self.boss.active {
                    let bd = self.boss.pos.distance(player_pos);
                    if bd < best_d {
                        best_d = bd;
                        best_target = Some((self.boss.pos, None, true));
                    }
                }
                for (ei, en) in self.enemies.iter().enumerate() {
                    if en.active {
                        let d = en.pos.distance(player_pos);
                        if d < best_d {
                            best_d = d;
                            best_target = Some((en.pos, Some(ei), false));
                        }
                    }
                }
                if let Some((tpos, eidx_opt, is_boss)) = best_target {
                    let to_t = tpos - self.minions[mi].pos;
                    let hd = Vec3::new(to_t.x, 0.0, to_t.z).length();
                    let dir = Vec3::new(to_t.x, 0.0, to_t.z).normalize_or_zero();
                    self.minions[mi].yaw = dir.x.atan2(dir.z);
                    let desired_r = if is_boss { 2.8 } else { 1.65 };
                    if hd > desired_r {
                        let spd = 8.4;
                        self.minions[mi].pos.x += dir.x * spd * dt;
                        self.minions[mi].pos.z += dir.z * spd * dt;
                    } else if self.minions[mi].attack_cd <= 0.0 && !self.remote_client_mode {
                        self.minions[mi].attack_cd = 1.15;
                        self.minions[mi].strike_flash = 0.25;
                        let mdmg = (self.hero.weapon_power() * 0.44).max(6.0);
                        if let Some(ei) = eidx_opt {
                            let (_, lvl) = self.hit_enemy_idx(ei, mdmg, dir, 3.0, particles, player_pos);
                            if lvl { ev.leveled_up = true; }
                        } else if is_boss {
                            let (_, lvl) = self.hit_boss(mdmg, particles, player_pos);
                            if lvl { ev.leveled_up = true; }
                        }
                    }
                    let target_y = tpos.y + 0.65;
                    self.minions[mi].pos.y += (target_y - self.minions[mi].pos.y) * (1.0 - (-8.0 * dt).exp());
                } else {
                    let ang = (mi as f32) * (std::f32::consts::TAU / 3.0) + self.hero.guard_yaw;
                    let desired = player_pos + Vec3::new(ang.cos() * 2.4, 0.85, ang.sin() * 2.4);
                    let to_d = desired - self.minions[mi].pos;
                    if to_d.length() > 16.0 {
                        self.minions[mi].pos = desired;
                    } else {
                        self.minions[mi].pos += to_d * (1.0 - (-6.5 * dt).exp());
                        self.minions[mi].yaw = to_d.x.atan2(to_d.z);
                    }
                }
            }
        }

        // 2c) Atualiza Pet Raposinha Domada (segue o herói e ajuda a morder inimigos próximos!)
        if self.pet.active {
            self.pet.bite_cd = (self.pet.bite_cd - dt).max(0.0);
            // Procura inimigo próximo pra ajudar o herói
            let mut target_enemy: Option<(usize, Vec3)> = None;
            let mut best_d = 14.0f32;
            for i in 0..MAX_ENEMIES {
                if self.enemies[i].active {
                    let d = self.enemies[i].pos.distance(player_pos);
                    if d < best_d {
                        best_d = d;
                        target_enemy = Some((i, self.enemies[i].pos));
                    }
                }
            }
            let goal = if let Some((_, epos)) = target_enemy {
                epos
            } else {
                player_pos + Vec3::new(-1.8, 0.0, -1.6)
            };
            let to_g = Vec3::new(goal.x - self.pet.pos.x, 0.0, goal.z - self.pet.pos.z);
            let dist_g = to_g.length();
            if dist_g > 32.0 {
                self.pet.pos = player_pos + Vec3::new(-1.5, 0.5, -1.5);
            } else if dist_g > 1.3 {
                let dir = to_g / dist_g;
                let spd = if target_enemy.is_some() { 7.4 } else { 6.2 };
                self.pet.pos.x += dir.x * spd * dt;
                self.pet.pos.z += dir.z * spd * dt;
                self.pet.yaw = dir.x.atan2(dir.z);
                self.pet.hop_phase += dt * 11.0;
            } else {
                self.pet.hop_phase = 0.0;
                if let Some((ei, _)) = target_enemy {
                    if self.pet.bite_cd <= 0.0 {
                        self.pet.bite_cd = 1.25;
                        let push = (self.enemies[ei].pos - self.pet.pos).normalize_or_zero();
                        let _ = self.hit_enemy_idx(ei, 14.0, push, 4.5, particles, player_pos);
                    }
                }
            }
            let (sy, _) = sample_surface_height(self.pet.pos.x.floor() as i32, self.pet.pos.z.floor() as i32, cfg);
            let gy = (sy.max(SEA_LEVEL) + 1) as f32;
            self.pet.pos.y += (gy - self.pet.pos.y) * (1.0 - (-12.0 * dt).exp());
        }

        // 3) Atualiza Drops Físicos (arco + quique no chão; ímã suave p/ ouro/materiais; Gear pousa com feixe para [F]!)
        for toast in &mut self.loot_toasts {
            toast.timer -= dt;
        }
        self.loot_toasts.retain(|t| t.timer > 0.0);

        for i in 0..MAX_DROPS {
            if !self.drops[i].active {
                continue;
            }
            self.drops[i].age += dt;
            let is_gear = matches!(self.drops[i].kind, LootKind::Gear(_));
            let max_age = if is_gear { 180.0 } else { 55.0 };
            if self.drops[i].age > max_age {
                self.drops[i].active = false;
                continue;
            }
            let target = player_pos + Vec3::new(0.0, 1.15, 0.0);
            let d = self.drops[i].pos.distance(target);
            if !is_gear && d < 5.8 && self.drops[i].age > 0.38 {
                let pull = (target - self.drops[i].pos).normalize_or_zero();
                let pull_spd = 13.0 + (1.0 - (d / 5.8).clamp(0.0, 1.0)) * 11.0;
                self.drops[i].pos += pull * (pull_spd * dt);
                if d < 0.95 {
                    let kind = self.drops[i].kind.clone();
                    let rarity = self.drops[i].rarity;
                    self.drops[i].active = false;
                    ev.loot_picked = true;
                    if matches!(rarity, LootRarity::Rare | LootRarity::Epic | LootRarity::Legendary) {
                        ev.rare_loot_picked = true;
                    }
                    let col = rarity.color();
                    match kind {
                        LootKind::Gold(n) => {
                            self.hero.gold += n;
                            self.spawn_floater(target + Vec3::new(0.0, 1.1, 0.0), format!("+{} GOLD", n), [1.0, 0.84, 0.34, 1.0], 0.95);
                        }
                        LootKind::Potion => {
                            self.hero.add_inv_item(ItemKind::Potion, 1);
                            self.spawn_floater(target + Vec3::new(0.0, 1.1, 0.0), "+1 POTION".to_string(), [0.34, 0.96, 0.56, 1.0], 1.05);
                        }
                        LootKind::Essence(n) => {
                            self.hero.add_inv_item(ItemKind::Material(MAT_ESSENCE), n);
                            let lbl = if rarity == LootRarity::Legendary {
                                format!("+{} LEGENDARY CORE!", n)
                            } else {
                                format!("+{} VOID ESSENCE", n)
                            };
                            self.spawn_floater(target + Vec3::new(0.0, 1.2, 0.0), lbl, [col[0], col[1], col[2], 1.0], 1.15);
                        }
                        LootKind::Resource(rk, n) => {
                            let name = match rk {
                                ResourceKind::Wood => { self.hero.add_inv_item(ItemKind::Block(BLOCK_WOOD), n); "WOOD" }
                                ResourceKind::Stone => { self.hero.add_inv_item(ItemKind::Block(BLOCK_STONE), n); "STONE" }
                                ResourceKind::Copper => { self.hero.add_inv_item(ItemKind::Material(MAT_COPPER), n); "COPPER" }
                                ResourceKind::Iron => { self.hero.add_inv_item(ItemKind::Material(MAT_IRON), n); "IRON" }
                                ResourceKind::Aether => { self.hero.add_inv_item(ItemKind::Material(MAT_AETHER), n); "AETHER" }
                                ResourceKind::RunicGold => { self.hero.add_inv_item(ItemKind::Material(MAT_RUNIC_GOLD), n); "RUNIC GOLD" }
                            };
                            self.spawn_floater(target + Vec3::new(0.0, 1.1, 0.0), format!("+{} {}", n, name), [col[0], col[1], col[2], 1.0], 1.0);
                        }
                        LootKind::Gear(_) => {}
                    }
                    particles.spawn_magic_impact(target, col, 8);
                    continue;
                }
            } else {
                // Física de arco parabólico + quique elástico no chão!
                if self.drops[i].vel.length_squared() > 0.001 || self.drops[i].age < 1.2 {
                    self.drops[i].vel.y -= 19.0 * dt;
                    let dvel = self.drops[i].vel;
                    self.drops[i].pos += dvel * dt;
                    let (sy, _) = sample_surface_height(
                        self.drops[i].pos.x.floor() as i32,
                        self.drops[i].pos.z.floor() as i32,
                        cfg,
                    );
                    let gy = (sy.max(SEA_LEVEL) + 1) as f32 + 0.30;
                    if self.drops[i].pos.y < gy {
                        self.drops[i].pos.y = gy;
                        if self.drops[i].vel.y.abs() > 1.35 {
                            self.drops[i].vel.y = -self.drops[i].vel.y * 0.42;
                            self.drops[i].vel.x *= 0.56;
                            self.drops[i].vel.z *= 0.56;
                        } else {
                            self.drops[i].vel = Vec3::ZERO;
                        }
                    }
                }
            }
        }

        // 4) Atualiza Textos Flutuantes 3D
        for fl in &mut self.floaters {
            if !fl.active {
                continue;
            }
            fl.life -= dt;
            if fl.life <= 0.0 {
                fl.active = false;
                continue;
            }
            fl.pos.y += fl.vel_y * dt;
            fl.vel_y *= (1.0 - 2.2 * dt).max(0.0);
        }

        ev
    }

    fn try_spawn_enemy(&mut self, player_pos: Vec3, cfg: &WorldConfig) {
        let Some(slot) = self.enemies.iter().position(|e| !e.active) else {
            return;
        };
        let ang = self.rand_range(0.0, 6.28);
        let dist = self.rand_range(24.0, 48.0);
        let wx = player_pos.x + ang.cos() * dist;
        let wz = player_pos.z + ang.sin() * dist;
        // Mantém a clareira inicial E a Zona Segura da sua Base (26m) pacíficas!
        if (wx.abs() < 18.0 && wz.abs() < 18.0)
            || Vec3::new(wx, self.hero.respawn_pos.y, wz).distance(self.hero.respawn_pos) < 26.0
        {
            return;
        }
        let (sy, biome) = sample_surface_height(wx.floor() as i32, wz.floor() as i32, cfg);
        if sy <= SEA_LEVEL {
            return;
        }
        let r = self.rand01();
        let (kind, color) = match biome {
            Biome::VerdantForest => {
                if r < 0.45 {
                    (EnemyKind::Slime, [0.30, 0.86, 0.44])
                } else if r < 0.78 {
                    (EnemyKind::Goblin, [0.44, 0.68, 0.30])
                } else {
                    (EnemyKind::GoblinArcher, [0.24, 0.62, 0.34])
                }
            }
            Biome::AutumnForest => {
                if r < 0.42 {
                    (EnemyKind::Goblin, [0.52, 0.66, 0.26])
                } else if r < 0.76 {
                    (EnemyKind::GoblinArcher, [0.76, 0.42, 0.18])
                } else {
                    (EnemyKind::CorruptedSamurai, [0.78, 0.24, 0.18])
                }
            }
            Biome::SakuraValley => {
                if r < 0.52 {
                    (EnemyKind::CorruptedSamurai, [0.84, 0.20, 0.32])
                } else {
                    (EnemyKind::Slime, [0.96, 0.56, 0.76])
                }
            }
            Biome::MushroomGrove => {
                if r < 0.50 {
                    (EnemyKind::Slime, [0.28, 0.88, 0.90])
                } else {
                    (EnemyKind::SkeletonMage, [0.78, 0.42, 0.96])
                }
            }
            Biome::AlpinePeaks => {
                if r < 0.50 {
                    (EnemyKind::FrostYeti, [0.84, 0.92, 0.98])
                } else {
                    (EnemyKind::Golem, [0.54, 0.58, 0.64])
                }
            }
            Biome::SunlitDesert => {
                if r < 0.60 {
                    (EnemyKind::MummyScorpion, [0.88, 0.76, 0.48])
                } else {
                    (EnemyKind::Skeleton, [0.84, 0.74, 0.56])
                }
            }
            Biome::VoidCorruption => {
                if r < 0.50 {
                    (EnemyKind::SkeletonMage, [0.74, 0.32, 0.98])
                } else {
                    (EnemyKind::CrystalSentinel, [0.46, 0.24, 0.76])
                }
            }
            Biome::HauntedBog => {
                if r < 0.65 {
                    (EnemyKind::BogWraith, [0.30, 0.94, 0.62])
                } else {
                    (EnemyKind::SkeletonMage, [0.48, 0.88, 0.68])
                }
            }
            Biome::TropicalJungle => {
                if r < 0.55 {
                    (EnemyKind::GoblinArcher, [0.22, 0.72, 0.34])
                } else {
                    (EnemyKind::Goblin, [0.32, 0.78, 0.26])
                }
            }
            Biome::CrystalBadlands => {
                if r < 0.58 {
                    (EnemyKind::CrystalSentinel, [0.42, 0.92, 1.0])
                } else {
                    (EnemyKind::MummyScorpion, [0.78, 0.42, 0.26])
                }
            }
            Biome::FrozenGlacier => {
                if r < 0.60 {
                    (EnemyKind::FrostYeti, [0.68, 0.90, 1.0])
                } else {
                    (EnemyKind::CrystalSentinel, [0.46, 0.86, 1.0])
                }
            }
            Biome::VolcanicCaldera => {
                if r < 0.65 {
                    (EnemyKind::MagmaElemental, [1.0, 0.42, 0.14])
                } else {
                    (EnemyKind::Golem, [0.42, 0.24, 0.22])
                }
            }
        };
        let zone_level = danger_level_at(wx, wz, cfg);
        // Elites com Coroa NÃO nascem mais aleatoriamente no mato: moram em Torres, Castelos, Ruínas e Eventos!
        let is_elite = false;
        let hp = (kind.max_hp() * (1.0 + (zone_level.saturating_sub(1) as f32) * 0.12)).round();
        self.enemies[slot] = Enemy {
            active: true,
            kind,
            pos: Vec3::new(wx, (sy + 1) as f32, wz),
            vel: Vec3::ZERO,
            yaw: ang,
            hp,
            max_hp: hp,
            hit_flash: 0.0,
            anim_phase: self.rand_range(0.0, 6.28),
            attack_cd: 0.8,
            windup_timer: 0.0,
            slow_timer: 0.0,
            stun_timer: 0.0,
            idle_timer: 1.5,
            zone_level,
            is_elite,
            camp_id: 0,
            color,
        };
    }

    fn scan_and_spawn_camps(&mut self, player_pos: Vec3, cfg: &WorldConfig) {
        self.camps.retain(|c| !c.looted && c.pos.distance(player_pos) < 150.0);
        if self.camps.len() >= 2 {
            return;
        }
        let cell_sz = 112i32;
        let pcx = (player_pos.x.floor() as i32).div_euclid(cell_sz);
        let pcz = (player_pos.z.floor() as i32).div_euclid(cell_sz);
        for dcx in -1..=1 {
            for dcz in -1..=1 {
                let gx = pcx + dcx;
                let gz = pcz + dcz;
                if gx == 0 && gz == 0 {
                    continue;
                }
                let camp_id = ((gx as i64 as u64).wrapping_mul(73856093))
                    ^ ((gz as i64 as u64).wrapping_mul(19349663))
                    ^ cfg.seed
                    ^ 0xCA4B_5EA1;
                if camp_id == 0
                    || self.cleared_camps.contains(&camp_id)
                    || self.camps.iter().any(|c| c.id == camp_id)
                {
                    continue;
                }
                let wx = gx * cell_sz + 32 + ((camp_id & 31) as i32) * 2;
                let wz = gz * cell_sz + 32 + (((camp_id >> 5) & 31) as i32) * 2;
                let dist = Vec3::new(wx as f32, player_pos.y, wz as f32).distance(player_pos);
                if !(26.0..=78.0).contains(&dist) {
                    continue;
                }
                let (sy, biome) = sample_surface_height(wx, wz, cfg);
                if sy <= SEA_LEVEL + 1 {
                    continue;
                }
                let cpos = Vec3::new(wx as f32 + 0.5, (sy + 1) as f32, wz as f32 + 0.5);
                let zlv = danger_level_at(cpos.x, cpos.z, cfg);
                let (k_cap, k_grd, col_cap, col_grd) = match biome {
                    Biome::VerdantForest => (EnemyKind::Goblin, EnemyKind::GoblinArcher, [0.36, 0.72, 0.28], [0.24, 0.62, 0.34]),
                    Biome::AutumnForest => (EnemyKind::CorruptedSamurai, EnemyKind::GoblinArcher, [0.80, 0.26, 0.20], [0.76, 0.44, 0.20]),
                    Biome::SakuraValley => (EnemyKind::CorruptedSamurai, EnemyKind::Slime, [0.88, 0.22, 0.38], [0.96, 0.58, 0.78]),
                    Biome::MushroomGrove => (EnemyKind::SkeletonMage, EnemyKind::Slime, [0.78, 0.42, 0.96], [0.28, 0.88, 0.90]),
                    Biome::AlpinePeaks | Biome::FrozenGlacier => (EnemyKind::FrostYeti, EnemyKind::Skeleton, [0.82, 0.92, 1.0], [0.78, 0.84, 0.92]),
                    Biome::SunlitDesert | Biome::CrystalBadlands => (EnemyKind::MummyScorpion, EnemyKind::Skeleton, [0.90, 0.74, 0.42], [0.84, 0.74, 0.56]),
                    Biome::HauntedBog => (EnemyKind::BogWraith, EnemyKind::SkeletonMage, [0.30, 0.94, 0.62], [0.46, 0.86, 0.68]),
                    Biome::TropicalJungle => (EnemyKind::Goblin, EnemyKind::GoblinArcher, [0.26, 0.78, 0.30], [0.20, 0.68, 0.34]),
                    Biome::VolcanicCaldera => (EnemyKind::MagmaElemental, EnemyKind::Golem, [1.0, 0.44, 0.14], [0.44, 0.26, 0.24]),
                    Biome::VoidCorruption => (EnemyKind::CrystalSentinel, EnemyKind::SkeletonMage, [0.56, 0.28, 0.92], [0.74, 0.36, 0.98]),
                };
                let mut spawned = 0u8;
                let offsets = [(3.4f32, 0.0f32, true), (-2.6, 2.8, false), (-2.6, -2.8, false)];
                for (ox, oz, is_cap) in offsets {
                    if let Some(slot) = self.enemies.iter().position(|e| !e.active) {
                        let gx_p = cpos.x + ox;
                        let gz_p = cpos.z + oz;
                        let (gy, _) = sample_surface_height(gx_p.floor() as i32, gz_p.floor() as i32, cfg);
                        let kind = if is_cap { k_cap } else { k_grd };
                        let hp = (kind.max_hp() * (1.0 + (zlv.saturating_sub(1) as f32) * 0.12) * if is_cap { 1.85 } else { 1.0 }).round();
                        self.enemies[slot] = Enemy {
                            active: true,
                            kind,
                            pos: Vec3::new(gx_p, (gy.max(SEA_LEVEL) + 1) as f32, gz_p),
                            vel: Vec3::ZERO,
                            yaw: 0.0,
                            hp,
                            max_hp: hp,
                            hit_flash: 0.0,
                            anim_phase: self.rand_range(0.0, 6.28),
                            attack_cd: 0.8,
                            windup_timer: 0.0,
                            slow_timer: 0.0,
                            stun_timer: 0.0,
                            idle_timer: 1.0,
                            zone_level: zlv,
                            is_elite: is_cap,
                            camp_id,
                            color: if is_cap { col_cap } else { col_grd },
                        };
                        spawned += 1;
                    }
                }
                if spawned > 0 {
                    self.camps.push(SealedCamp {
                        id: camp_id,
                        pos: cpos,
                        zone_level: zlv,
                        guards_alive: spawned,
                        unsealed: false,
                        looted: false,
                    });
                    return;
                }
            }
        }
    }

    pub fn spawn_event_enemy(
        &mut self,
        kind: EnemyKind,
        pos: Vec3,
        zone_level: u32,
        is_elite: bool,
        color: [f32; 3],
    ) {
        let slot = self.enemies.iter().position(|e| !e.active).unwrap_or(0);
        let hp = (kind.max_hp() * (1.0 + (zone_level.saturating_sub(1) as f32) * 0.12) * if is_elite { 2.5 } else { 1.1 }).round();
        self.enemies[slot] = Enemy {
            active: true,
            kind,
            pos,
            vel: Vec3::ZERO,
            yaw: 0.0,
            hp,
            max_hp: hp,
            hit_flash: 0.0,
            anim_phase: self.rand_range(0.0, 6.28),
            attack_cd: 0.7,
            windup_timer: 0.0,
            slow_timer: 0.0,
            stun_timer: 0.0,
            idle_timer: 1.0,
            zone_level,
            is_elite,
            camp_id: 0,
            color,
        };
    }

}
